"""Dependency-free replay of exp/log recipes, certificates and native evidence."""
import copy
import unittest
from unittest.mock import Mock
from exp_log import OPERATIONS, recipes, records, consumer_text, c_header, special
from generate import Number, Oracle, validate_expression
from qualify_exp_log import validate_report
from reference import ROOT, load, validate


class ExpLogTests(unittest.TestCase):
    def test_retained_recipes_and_consumers(self):
        exact, unary = recipes()
        recipe, corpus = load('recipes.json'), load('corpus.json')
        self.assertEqual([r for r in recipe['exact'] if r['id'].startswith('exp_log_')], exact)
        self.assertEqual([r for r in recipe['unary'] if r['id'].startswith('exp_log_')], unary)
        self.assertEqual(len(records(corpus)), 1248)
        for case in records(corpus):
            handled, output = special(case['identity'].split('::')[-1], int(case['inputs'][0], 16))
            if handled:
                self.assertEqual(case['expected'], '7ff8000000000000' if output is None else f'{output:016x}')
                self.assertEqual(case['budget'], 0)
            else:
                self.assertEqual(case['policy'], 'qualified')
                self.assertEqual(case['budget'], 4)
                self.assertEqual(case['certificate']['lower_bits'], case['certificate']['upper_bits'])
        self.assertEqual((ROOT.parents[1] / 'standard_math/exp_log_input.txt').read_text(), consumer_text(corpus))
        self.assertEqual((ROOT.parents[2] / 'runtime/exp_log_reference_cases.h').read_text(), c_header(corpus))
        self.assertEqual({r['identity'] for r in records(corpus)}, {f'std::math::{name}' for name, _ in OPERATIONS})

    def test_native_qualification_and_corruption(self):
        cases = records(load('corpus.json'))
        report = load('exp_log_qualification.json')
        summary = validate_report(report, cases)
        self.assertTrue(all(row['worst_steps'] <= 4 for row in summary.values()))
        for corruption in ('digest', 'target', 'summary', 'observation'):
            bad = copy.deepcopy(report)
            if corruption == 'digest':
                bad['family_corpus_sha256'] = '0' * 64
            elif corruption == 'target':
                bad['target'] = 'unsupported'
            elif corruption == 'summary':
                bad['summary']['exp']['worst_steps'] = 5
            else:
                bad['observations'][0] = '7ff0000000000000'
            with self.assertRaises(ValueError):
                validate_report(bad, cases)

    def test_flat_signed_unary_does_not_weaken_positive_expression_rules(self):
        oracle = Oracle.__new__(Oracle)
        oracle.lib = Mock()
        for operation, bits in [('unknown', '3ff0000000000000'), ('exp', '7ff0000000000000')]:
            with self.assertRaises(ValueError):
                oracle.evaluate_unary(operation, bits, 128, 3)
        with self.assertRaises(ValueError):
            validate_expression(['exp', 'bff0000000000000'])
        with self.assertRaises(ValueError):
            validate_expression(['log', '3fe0000000000000'])
        oracle.evaluate_unary = Mock(side_effect=lambda *args: Number())
        oracle.lib.mpfr_get_d.side_effect = [0.0, 1.0] * 6
        with self.assertRaisesRegex(ValueError, 'unresolved'):
            oracle.certify_unary('exp', 'bff0000000000000')
        self.assertEqual(oracle.lib.mpfr_clear.call_count, 12)

    def test_unresolved_unary_certificate_is_rejected(self):
        corpus = load('corpus.json')
        record = next(r for r in corpus['records'] if r['id'].startswith('exp_log_') and 'certificate' in r)
        record['certificate']['upper_bits'] = '0000000000000000'
        with self.assertRaises(ValueError):
            validate(load('manifest.json'), corpus)
