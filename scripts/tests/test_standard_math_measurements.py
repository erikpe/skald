"""Offline structural and integrity checks; never run timed workloads here."""
import json
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

from standard_math_measurements.structure import (  # noqa: E402
    CHEAP, CLASSIFICATION, KERNELS, bridge, c_functions, check_probes, functions,
)
from standard_math_measurements.verify import verify_record  # noqa: E402

RECORDS = SCRIPTS.parent / 'tests/measurements/standard_math/efficiency_8401f7c9'


def body(name, symbol, instructions='ret'):
    return (f'# source f0: {name}\n.type {symbol}, @function\n'
            f'{symbol}:\n{instructions}\n.size {symbol}, .-{symbol}\n')


def probes():
    assembly = ''.join(body('probes::probe_' + name, '.Lska_' + name)
                       for name in CHEAP + CLASSIFICATION)
    assembly += body('probes::probe_sin', '.Lska_sin', 'call ska_rt_math_sin\nret')
    assembly += body('probes::probe_pair', '.Lska_pair', 'call .Lska_ctor\ncall ska_rt_math_sin\ncall ska_rt_math_cos\nret')
    assembly += body('probes::probe_parts', '.Lska_parts', 'call .Lska_ctor\nret')
    assembly += body('std::math::SinCos.init(f64,f64)', '.Lska_ctor', 'call .Lska_finalizer\nret').replace('# source f0:', '# source c0:init0:')
    assembly += '.type .Lska_finalizer, @function\n.Lska_finalizer:\nret\n.size .Lska_finalizer, .-.Lska_finalizer\n'
    return assembly


class MathStructureTests(unittest.TestCase):
    def test_constructor_and_unannotated_helpers_are_in_pair_closure(self):
        result = check_probes(probes(), ['sin'])
        self.assertIn('std::math::SinCos.init(f64,f64)', result['pair_closure'])
        self.assertIn('helper::.Lska_finalizer', result['pair_closure'])
        self.assertEqual(result['call_free_primitives'], 12)
        self.assertEqual(result['paired_skald_allocation_sites'], 0)

    def test_direct_and_transitive_structural_violations_are_rejected(self):
        changes = [
            ('.Lska_abs:\nret', '.Lska_abs:\ncall .Lska_sin\nret'),
            ('call ska_rt_math_sin\nret', 'call ska_rt_math_sin\ncall ska_rt_math_cos\nret'),
            ('.Lska_finalizer:\nret', '.Lska_finalizer:\ncall ska_rt_alloc\nret'),
            ('call .Lska_ctor', 'call .Lska_unknown'),
        ]
        for old, new in changes:
            with self.subTest(new=new), self.assertRaises(ValueError):
                check_probes(probes().replace(old, new), ['sin'])

    def test_bridge_preserves_instructions_private_entry_and_literal(self):
        original = ''.join(body('kernels::' + name, '.Lska_' + name, 'mov rax, rdi\nret')
                           for name in KERNELS)
        original += body('kernels::main', '.Lska_private_main')
        original += '.globl main\n.type main, @function\nmain:\ncall .Lska_private_main\nret\n.size main, .-main\n.ascii "main"\n'
        changed = bridge(original)
        self.assertEqual(functions(original)['kernels::main'], functions(changed)['kernels::main'])
        self.assertIn('.ascii "main"', changed)
        self.assertIn('bench_unused_skald_entry:\ncall .Lska_private_main', changed)
        for name in KERNELS:
            self.assertEqual(functions(original)['kernels::' + name], functions(changed)['kernels::' + name])
            self.assertIn(f'.set bench_{name}, .Lska_{name}', changed)

    def test_c_metrics_count_explicit_stack_operands_and_calls(self):
        assembly = '\t.type reference, @function\nreference:\n.L1:\n movq %rax, 8(%rsp)\n call sin@PLT\n ret\n\t.size reference, .-reference\n'
        row = c_functions(assembly)['reference']
        self.assertEqual(row['instructions'], 3)
        self.assertEqual(row['stack_references'], 1)
        self.assertEqual(row['calls'], ['sin@PLT'])


class RetainedMathMeasurementTests(unittest.TestCase):
    def test_both_retained_runs_replay_without_native_execution(self):
        for name in ('run-a', 'run-b'):
            with self.subTest(run=name):
                report = verify_record(RECORDS / name)
                self.assertEqual(len(report['observations']), 720)
                self.assertEqual(len(report['validation']), 144)
                self.assertEqual(report['iterations'], 200000)
                self.assertEqual(report['repeats'], 5)

    def test_corrupted_artifact_is_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary) / 'record'
            shutil.copytree(RECORDS / 'run-a', directory)
            with (directory / 'default.s.gz').open('ab') as stream:
                stream.write(b'corrupt')
            with self.assertRaisesRegex(ValueError, 'hash mismatch'):
                verify_record(directory)

    def test_corrupted_observations_and_summaries_are_rejected(self):
        changes = {
            'allocation': lambda r: r['observations'][0].update(skald_allocations=1),
            'control': lambda r: r['products']['default'].update(allocation_control=0),
            'missing': lambda r: r['observations'].pop(),
            'checksum': lambda r: r['observations'][0].update(checksum='1'),
            'timing': lambda r: r['summaries'][0]['timing'].update(median_ms=-1),
            'untimed': lambda r: r['validation'][0].update(checksum='1'),
            'c_structure': lambda r: r['products']['c']['c_bodies'].clear(),
            'traced_structure': lambda r: r['products']['default']['structure_traced'].clear(),
        }
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary) / 'record'
            shutil.copytree(RECORDS / 'run-a', directory)
            original = (directory / 'report.json').read_text()
            for name, change in changes.items():
                with self.subTest(change=name):
                    report = json.loads(original)
                    change(report)
                    (directory / 'report.json').write_text(json.dumps(report))
                    with self.assertRaises(ValueError):
                        verify_record(directory)
