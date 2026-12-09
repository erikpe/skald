"""Inverse-angle definitions, independent evidence and range-sensitive replay."""
import copy
import unittest
from inverse_angles import (ANGLES, BUDGETS, HALF, PI, QUARTER, THREE_QUARTER,
                            INFINITY, ONE, SIGN, recipes, records, inputs, special,
                            consumer_text, c_header, range_failures)
from reference import ROOT, load, check_enclosure
from qualification import summarize
from qualify_inverse_angles import validate_report


class InverseAngleTests(unittest.TestCase):
    def test_retained_recipes_and_consumers_are_current(self):
        corpus, recipe = load('corpus.json'), load('recipes.json')
        for key, expected in zip(('exact', 'unary', 'binary'), recipes()):
            self.assertEqual([r for r in recipe[key] if r['id'].startswith('inverse_angles_')], expected)
        self.assertEqual(len(records(corpus)), 3276)
        self.assertEqual((ROOT.parents[1] / 'standard_math/inverse_angles_input.txt').read_text(), consumer_text(corpus))
        self.assertEqual((ROOT.parents[2] / 'runtime/inverse_angles_reference_cases.h').read_text(), c_header(corpus))
        for name in ('asin', 'acos'):
            for endpoint in (ONE - 1, ONE, ONE + 1):
                self.assertIn((endpoint,), inputs(name))
                self.assertIn((endpoint | SIGN,), inputs(name))

    def test_all_zero_infinity_quadrants_and_nan_precedence(self):
        for sign in (0, SIGN):
            for xsign in (0, SIGN):
                for xmag in (0, ONE, INFINITY):
                    self.assertEqual(special('atan2', [sign, xsign | xmag]), (True, sign | PI if xsign else sign))
                self.assertEqual(special('atan2', [sign | ONE, xsign]), (True, sign | HALF))
                self.assertEqual(special('atan2', [sign | INFINITY, xsign | INFINITY]),
                                 (True, sign | (THREE_QUARTER if xsign else QUARTER)))
                self.assertEqual(special('atan2', [sign | INFINITY, xsign | ONE]), (True, sign | HALF))
                self.assertEqual(special('atan2', [sign | ONE, xsign | INFINITY]),
                                 (True, sign | PI if xsign else sign))
        for nan in (INFINITY | 1, SIGN | INFINITY | 1, 0x7ff8000000000042):
            for value in (0, SIGN, INFINITY, SIGN | INFINITY):
                self.assertEqual(special('atan2', [nan, value]), (True, None))
                self.assertEqual(special('atan2', [value, nan]), (True, None))

    def test_angular_constants_have_independent_directed_enclosures(self):
        evidence = load('inverse_angle_constants.json')
        self.assertEqual(evidence['oracle'], load('corpus.json')['oracle'])
        for name, angle in ANGLES.items():
            row = evidence['angles'][name]
            self.assertEqual(row['expression'], angle['expression'])
            self.assertEqual(row['expected'], f'{angle["bits"]:016x}')
            check_enclosure(row['certificate'], row['expected'])

    def test_principal_range_is_stricter_than_accuracy_budget(self):
        cases = records(load('corpus.json'))
        report = load('inverse_angles_qualification.json')
        self.assertEqual(set(validate_report(report, cases)), set(BUDGETS))
        index = next(i for i, c in enumerate(cases) if c['identity'] == 'std::math::atan'
                     and c['inputs'] == ['7fefffffffffffff'])
        bad = copy.deepcopy(report)
        bad['observations'][index] = f'{HALF + 1:016x}'
        bad['summary'] = summarize(cases, bad['observations'], BUDGETS)
        self.assertEqual(bad['summary']['atan']['accuracy_failures'], 0)
        bad['principal_range_failures'] = range_failures(cases, bad['observations'])
        self.assertEqual(bad['principal_range_failures']['atan'], 1)
        with self.assertRaises(ValueError):
            validate_report(bad, cases)
