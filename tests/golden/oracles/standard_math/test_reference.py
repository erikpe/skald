"""Retained-data checks run without MPFR or any third-party Python package."""
import copy
import re
import unittest
from unittest.mock import Mock
from generate import Number, Oracle
from pathlib import Path

from generate import validate_expression
from reference import constant_checks, compare_value, bits, category, check_value, load, matches, validate


class ReferenceTests(unittest.TestCase):
    def setUp(self):
        self.manifest = load('manifest.json')
        self.corpus = load('corpus.json')

    def test_retained_corpus(self):
        self.assertEqual(validate(self.manifest, self.corpus), (90, 21694))
        recipe = load('recipes.json')
        self.assertEqual(len(recipe['exact']) + len(recipe['mpfr']) + len(recipe.get('unary', [])) + len(recipe.get('binary', [])) + len(recipe.get('paired', [])), len(self.corpus['records']))
        actual = {r['id']: r for r in self.corpus['records']}
        for case in recipe['exact'] + recipe['mpfr'] + recipe.get('unary', []) + recipe.get('binary', []) + recipe.get('paired', []):
            record = actual[case['id']]
            for key, value in case.items():
                if key not in ('expression', 'operation'):
                    self.assertEqual(record[key], value)

    def test_functions_match_frozen_contract(self):
        contract = (Path(__file__).resolve().parents[4] / 'docs/language/MATH.md').read_text()
        found = {}
        for module, start, end in [('math', '## Frozen numerical API', '## Representation API'),
                                    ('f64', '### Additions to `std::f64`', '### Mathematical constants')]:
            for line in contract.split(start)[1].split(end)[0].splitlines():
                if line.startswith('| `'):
                    columns = line.split('|')
                    signature = re.search('`([^`]+)`', columns[2]).group(1)
                    for name in re.findall('`([^`]+)`', columns[1]):
                        found[f'std::{module}::{name}'] = signature
        manifest = {e['identity']: e['signature'] for e in self.manifest['entries']
                    if e['category'] not in ('constant', 'layout')}
        self.assertEqual(manifest, found)

    def test_generated_constant_consumer_is_current(self):
        from reference import ROOT
        consumer = ROOT.parents[1] / 'standard_math/cases/constant_checks.ska'
        self.assertEqual(consumer.read_text(), constant_checks(self.manifest, self.corpus))

    def test_generated_representation_consumer_is_current(self):
        from reference import ROOT, representation_checks
        consumer = ROOT.parents[1] / 'standard_math/cases/representation_checks.ska'
        self.assertEqual(consumer.read_text(), representation_checks(self.manifest, self.corpus))
        records = [r for r in self.corpus['records'] if r['id'].startswith('representation_')]
        expected = {e['identity'] for e in self.manifest['entries']
                    if e['identity'].startswith('std::f64::') and e['category'] == 'exact'}
        self.assertEqual({r['identity'] for r in records}, expected)

    def test_generated_selection_consumer_is_current(self):
        from reference import ROOT, selection_checks
        consumer = ROOT.parents[1] / 'standard_math/cases/selection_checks.ska'
        self.assertEqual(consumer.read_text(), selection_checks(self.manifest, self.corpus))
        records = [r for r in self.corpus['records'] if r['id'].startswith('selection_')]
        expected = {f'std::math::{name}' for name in
                    ('copysign', 'signum', 'min', 'max', 'min_number', 'max_number', 'clamp')}
        self.assertTrue(expected <= {e['identity'] for e in self.manifest['entries']})
        self.assertEqual({r['identity'] for r in records}, expected)

    def test_constants_and_layout_inventory(self):
        entries = {e['identity']: e for e in self.manifest['entries']}
        self.assertEqual(sum(e['category'] == 'constant' for e in entries.values()), 24)
        self.assertEqual(sum(e['category'] == 'layout' for e in entries.values()), 6)
        expected = {'radix': 2, 'significand_bits': 53,
                    'min_normal_exponent': -1022, 'max_normal_exponent': 1023}
        for name, value in expected.items():
            self.assertEqual(entries['std::f64::Limits.' + name]['value'], value)
            expected_type = 'i64' if 'exponent' in name else 'u64'
            self.assertEqual(entries['std::f64::Limits.' + name]['signature'], expected_type)
        records = {r['id']: r for r in self.corpus['records']}
        self.assertEqual(records['constant_pi']['expected'], '400921fb54442d18')
        self.assertEqual(records['constant_inv_sqrt_2']['expected'], '3fe6a09e667f3bcd')

    def test_corruption_rejected(self):
        for field, value in [('expected', 'xyz'), ('budget', 4), ('policy', 'unknown'),
                             ('identity', 'missing'), ('inputs', ['0000000000000000'])]:
            corpus = copy.deepcopy(self.corpus)
            corpus['records'][0][field] = value
            with self.subTest(field=field), self.assertRaises((ValueError, KeyError)):
                validate(self.manifest, corpus)
        manifest = copy.deepcopy(self.manifest)
        manifest['entries'][0]['category'] = 'mystery'
        with self.assertRaises(ValueError):
            validate(manifest, self.corpus)
        manifest = copy.deepcopy(self.manifest)
        manifest['entries'].append(manifest['entries'][0])
        with self.assertRaises(ValueError):
            validate(manifest, self.corpus)

    def test_unresolved_enclosure_rejected(self):
        record = next(r for r in self.corpus['records'] if 'certificate' in r)
        record['certificate']['upper_bits'] = '0000000000000000'
        with self.assertRaises(ValueError):
            validate(self.manifest, self.corpus)

    def test_comparison_rejects_nonfinite_and_zero_sign_errors(self):
        one, nan, inf, zero = '3ff0000000000000', '7ff8000000000001', '7ff0000000000000', '0000000000000000'
        for actual, expected in [(nan, one), (inf, one), (one, inf), ('fff0000000000000', inf), ('8000000000000000', zero)]:
            self.assertFalse(matches(actual, expected, 'qualified', 8))
        self.assertTrue(matches(nan, nan, 'nan'))
        self.assertFalse(matches(one, nan, 'nan'))
        self.assertTrue(matches('3ff0000000000004', one, 'qualified', 4))
        self.assertFalse(matches('3ff0000000000005', one, 'qualified', 4))
        self.assertFalse(matches('3ff0000000000001', one, 'exact'))

    def test_generator_refuses_unresolved_rounding(self):
        oracle = Oracle.__new__(Oracle)
        oracle.evaluate = Mock(side_effect=lambda *args: Number())
        oracle.lib = Mock()
        oracle.lib.mpfr_get_d.side_effect = [0.0, 1.0] * 6
        with self.assertRaisesRegex(ValueError, 'unresolved'):
            oracle.certify(['sqrt', '4000000000000000'])
        self.assertEqual(oracle.lib.mpfr_clear.call_count, 12)

    def test_inline_result_comparisons(self):
        expected = {'significand': '3fe0000000000000', 'exponent': -1073}
        self.assertTrue(compare_value(expected, expected, 'ExponentParts', 'exact'))
        changed = {**expected, 'exponent': -1072}
        self.assertFalse(compare_value(changed, expected, 'ExponentParts', 'exact'))
        self.assertFalse(compare_value({}, expected, 'ExponentParts', 'exact'))
        pair = {'sine': '3ff0000000000000', 'cosine': '0000000000000000'}
        changed = {**pair, 'sine': '3ff0000000000004'}
        self.assertTrue(compare_value(changed, pair, 'SinCos', 'qualified', 4))
        self.assertFalse(compare_value(changed, pair, 'SinCos', 'exact'))

    def test_expression_domain_and_arity(self):
        for case in load('recipes.json')['mpfr']:
            validate_expression(case['expression'])
        for expression in [['sin', ['exp', '3ff0000000000000']],
                           ['div', ['cos', '4000000000000000'], '3ff0000000000000'],
                           ['log', '3fe0000000000000'], ['unknown', '3ff0000000000000'],
                           ['pi', '3ff0000000000000'], '7ff0000000000000']:
            with self.subTest(expression=expression), self.assertRaises(ValueError):
                validate_expression(expression)

    def test_typed_records_and_encodings(self):
        check_value({'significand': '3fe0000000000000', 'exponent': -1073}, 'ExponentParts')
        for value, typ in [(True, 'i64'), (1 << 64, 'u64'), (1, 'bool'), ({}, 'SinCos')]:
            with self.assertRaises(ValueError):
                check_value(value, typ)
        for text in ['0', '0x0000000000000000', 'ABCDEF0000000000', -1]:
            with self.assertRaises(ValueError):
                bits(text)
        self.assertEqual(category(bits('7ff0000000000001')), 'nan')


if __name__ == '__main__':
    unittest.main()
