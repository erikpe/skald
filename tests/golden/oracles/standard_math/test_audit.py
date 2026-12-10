"""Complete inventory, typed consumers and independently replayed native evidence."""
import copy
import shutil
import tempfile
import unittest
from pathlib import Path
from audit_inventory import REPO, PROFILES, reconcile, source_text, consumer_text
from audit_qualification import validate_report, summarize, markdown
from qualification import corpus_digest
from reference import ROOT, load


class CompleteMathAuditTests(unittest.TestCase):
    def test_inventory_and_generated_consumers_are_current(self):
        manifest, corpus = load('manifest.json'), load('corpus.json')
        self.assertEqual(reconcile(manifest, corpus), dict(entries=90, functions=60, constants=24,
                         layouts=2, fields=4, private_leaves=56, runtime_exports=29))
        directory = REPO / 'tests/golden/standard_math'
        self.assertEqual((directory / 'complete_corpus.ska').read_text(), source_text(manifest))
        self.assertEqual((directory / 'complete_corpus_input.txt').read_text(), consumer_text(manifest, corpus))
        identities = {r['identity'] for r in corpus['records']}
        self.assertTrue({e['identity'] for e in manifest['entries'] if e['category'] != 'layout'} <= identities)

    def test_source_signature_and_runtime_inventory_drift_are_rejected(self):
        manifest, corpus = load('manifest.json'), load('corpus.json')
        with tempfile.TemporaryDirectory() as temporary:
            repo = Path(temporary)
            paths = ['std/std/math.ska', 'std/std/f64.ska', 'runtime/src/math.c',
                     'runtime/include/skald_math.h', 'tests/runtime/check_runtime_symbols.sh']
            for path in paths:
                destination = repo / path
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(REPO / path, destination)
            for path, old, new in [
                ('std/std/math.ska', 'public fn abs(x: f64) -> f64', 'public fn abs(x: i64) -> f64'),
                ('runtime/include/skald_math.h', 'double ska_rt_math_atan2(double y, double x);', ''),
                ('std/std/math.ska', 'intrinsic fn _erfc(x: f64)', 'intrinsic fn _erfc(ref x: f64)'),
                ('runtime/src/math.c', 'double ska_rt_math_erf(double x)', 'double ska_rt_math_erf(float x)'),
                ('runtime/src/math.c', 'double ska_rt_math_erfc(', 'double ska_rt_math_hidden_erfc('),
            ]:
                with self.subTest(path=path):
                    file = repo / path
                    original = file.read_text()
                    self.assertIn(old, original)
                    file.write_text(original.replace(old, new))
                    with self.assertRaises(ValueError):
                        reconcile(manifest, corpus, repo)
                    file.write_text(original)

    def test_complete_native_report_and_per_entry_table_are_current(self):
        manifest, corpus = load('manifest.json'), load('corpus.json')
        report = load('complete_qualification.json')
        self.assertEqual(validate_report(report, manifest, corpus)['entries'], 90)
        self.assertEqual({r['profile'] for r in report['runs']}, set(PROFILES))
        self.assertEqual((ROOT / 'COMPLETE_NUMERICAL_AUDIT.md').read_text(), markdown(report, manifest))
        for corruption in ('digest', 'missing_run', 'missing_layout', 'summary'):
            with self.subTest(corruption=corruption):
                bad = copy.deepcopy(report)
                if corruption == 'digest':
                    bad['corpus_sha256'] = '0' * 64
                elif corruption == 'missing_run':
                    bad['runs'].pop()
                elif corruption == 'missing_layout':
                    bad['layout_runs'].pop()
                else:
                    bad['runs'][0]['summary']['std::math::sqrt']['cases'] = 0
                with self.assertRaises(ValueError):
                    validate_report(bad, manifest, corpus)

    def test_recomputed_streams_cannot_hide_numeric_or_range_failures(self):
        manifest, corpus = load('manifest.json'), load('corpus.json')
        report = load('complete_qualification.json')
        for identity, inputs, wrong in [('std::math::erfc', ['4018000000000000'], '0000000000000000'),
                                        ('std::math::erf', ['7fefffffffffffff'], '3ff0000000000001')]:
            with self.subTest(identity=identity):
                bad = copy.deepcopy(report)
                previous = bad['runs'][0]['stream']
                stream = bad['streams'].pop(previous)
                index = next(i for i, c in enumerate(corpus['records']) if c['identity'] == identity and c['inputs'] == inputs)
                stream[index] = wrong
                identifier = corpus_digest(stream)
                bad['streams'][identifier] = stream
                for run in bad['runs']:
                    if run['stream'] == previous:
                        run['stream'] = identifier
                        run['summary'] = summarize(manifest, corpus, stream)
                with self.assertRaises(ValueError):
                    validate_report(bad, manifest, corpus)
