"""Independent hyperbolic fixtures and class/range-sensitive qualification."""
import copy
import unittest
from hyperbolic import (NAMES, BUDGETS, SIGN, ONE, INFINITY, inputs, recipes,
                        records, special, consumer_text, c_header, range_failures)
from reference import ROOT, category, load
from qualification import summarize
from qualify_hyperbolic import validate_report


class HyperbolicTests(unittest.TestCase):
    def test_retained_recipes_and_consumers_are_current(self):
        corpus, recipe = load('corpus.json'), load('recipes.json')
        for key, expected in zip(('exact', 'unary'), recipes()):
            self.assertEqual([r for r in recipe[key] if r['id'].startswith('hyperbolic_')], expected)
        self.assertEqual(len(records(corpus)), 3778)
        self.assertEqual((ROOT.parents[1] / 'standard_math/hyperbolic_input.txt').read_text(), consumer_text(corpus))
        self.assertEqual((ROOT.parents[2] / 'runtime/hyperbolic_reference_cases.h').read_text(), c_header(corpus))
        for name in ('acosh', 'atanh'):
            for endpoint in (ONE - 1, ONE, ONE + 1):
                self.assertIn(endpoint, inputs(name))
                self.assertIn(endpoint | SIGN, inputs(name))

    def test_special_classes_zero_signs_domains_and_poles(self):
        for sign in (0, SIGN):
            for name in ('sinh', 'tanh', 'asinh', 'atanh'):
                self.assertEqual(special(name, sign), (True, sign))
            self.assertEqual(special('cosh', sign), (True, ONE))
            self.assertEqual(special('acosh', sign), (True, None))
            for name in ('sinh', 'asinh'):
                self.assertEqual(special(name, sign | INFINITY), (True, sign | INFINITY))
            self.assertEqual(special('cosh', sign | INFINITY), (True, INFINITY))
            self.assertEqual(special('tanh', sign | INFINITY), (True, sign | ONE))
            self.assertEqual(special('atanh', sign | ONE), (True, sign | INFINITY))
            self.assertEqual(special('atanh', sign | (ONE + 1)), (True, None))
            self.assertEqual(special('atanh', sign | INFINITY), (True, None))
        self.assertEqual(special('acosh', ONE), (True, 0))
        self.assertEqual(special('acosh', INFINITY), (True, INFINITY))
        self.assertEqual(special('acosh', SIGN | INFINITY), (True, None))
        for name in NAMES:
            for nan in (INFINITY | 1, SIGN | INFINITY | 1, 0x7ff8000000000042, 0xfff8000000000042):
                self.assertEqual(special(name, nan), (True, None))

    def test_finite_targets_cover_symmetry_tiny_inputs_and_huge_inverses(self):
        selected = {(r['identity'].split('::')[-1], int(r['inputs'][0], 16)): r
                    for r in records(load('corpus.json'))}
        half = 0x3fe0000000000000
        for name in ('sinh', 'tanh', 'asinh', 'atanh'):
            positive = int(selected[name, half]['expected'], 16)
            negative = int(selected[name, SIGN | half]['expected'], 16)
            self.assertEqual(negative, positive | SIGN)
            for bits in (1, SIGN | 1):
                self.assertEqual(int(selected[name, bits]['expected'], 16), bits)
        self.assertEqual(selected['cosh', half]['expected'], selected['cosh', SIGN | half]['expected'])
        huge = 0x7fefffffffffffff
        for name, bits in [('asinh', huge), ('asinh', SIGN | huge), ('acosh', huge)]:
            self.assertEqual(category(int(selected[name, bits]['expected'], 16)), 'finite')
            self.assertEqual(selected[name, bits]['provenance'], 'mpfr-directed-enclosure')

    def test_qualification_rejects_range_escapes_within_accuracy_budget(self):
        cases = records(load('corpus.json'))
        report = load('hyperbolic_qualification.json')
        self.assertEqual(set(validate_report(report, cases)), set(BUDGETS))
        for name, input_bits, wrong in [('cosh', '0000000000000001', ONE - 1),
                                        ('tanh', '7fefffffffffffff', ONE + 1)]:
            with self.subTest(name=name):
                bad = copy.deepcopy(report)
                index = next(i for i, c in enumerate(cases) if c['identity'] == f'std::math::{name}'
                             and c['inputs'] == [input_bits])
                bad['observations'][index] = f'{wrong:016x}'
                bad['summary'] = summarize(cases, bad['observations'], BUDGETS)
                self.assertEqual(bad['summary'][name]['accuracy_failures'], 0)
                bad['range_failures'] = range_failures(cases, bad['observations'])
                self.assertEqual(bad['range_failures'][name], 1)
                with self.assertRaises(ValueError):
                    validate_report(bad, cases)
