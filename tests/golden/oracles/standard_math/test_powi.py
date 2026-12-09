"""Integer-power composition, rational rounding and separate real-error evidence."""
import copy
import unittest
from powi import (SIGN, ONE, INFINITY, MIN_I64, MAX_I64, multiply, reciprocal,
                  sequence, recipes, records, inputs, consumer_text, validate_real_errors)
from reference import ROOT, load


class IntegerPowerTests(unittest.TestCase):
    def test_retained_recipes_and_consumer_are_current(self):
        corpus, recipe = load('corpus.json'), load('recipes.json')
        self.assertEqual([r for r in recipe['exact'] if r['id'].startswith('powi_')], recipes())
        self.assertEqual(len(records(corpus)), 3540)
        self.assertEqual((ROOT.parents[1] / 'standard_math/powi_input.txt').read_text(), consumer_text(corpus))
        for bit in range(63):
            self.assertIn((ONE + 1, 1 << bit), inputs())
            self.assertIn((ONE + 1, -(1 << bit)), inputs())

    def test_zero_exponent_and_full_width_special_base_parity(self):
        for base in (0, SIGN, ONE, SIGN | ONE, INFINITY, SIGN | INFINITY,
                     INFINITY | 1, 0xfff8000000000042):
            self.assertEqual(sequence(base, 0), ONE)
        for exponent in (MIN_I64, MIN_I64 + 1, MAX_I64, (1 << 53) + 1, -(1 << 53) - 1):
            sign = SIGN if exponent % 2 else 0
            self.assertEqual(sequence(SIGN | ONE, exponent), sign | ONE)
            self.assertEqual(sequence(SIGN, exponent), sign | (INFINITY if exponent < 0 else 0))
            self.assertEqual(sequence(SIGN | INFINITY, exponent), sign | (0 if exponent < 0 else INFINITY))
        self.assertIsNone(sequence(INFINITY | 1, MIN_I64))
        self.assertEqual(multiply(SIGN, ONE), SIGN)
        self.assertIsNone(multiply(0, INFINITY))
        self.assertEqual(reciprocal(SIGN | INFINITY), SIGN)
        self.assertEqual(reciprocal(SIGN), SIGN | INFINITY)
        with self.assertRaises(ValueError):
            sequence(ONE, MAX_I64 + 1)

    def test_reciprocal_first_and_multiplication_order_are_observable(self):
        huge = 0x5ff0000000000000  # 2^512; square overflows, inverse square does not.
        self.assertEqual(sequence(huge, -2), 0x0004000000000000)
        self.assertEqual(reciprocal(sequence(huge, 2)), 0)
        base = 0x3ff199999999999a  # Independently selected rounded 1.1 input.
        linear = ONE
        for _ in range(5):
            linear = multiply(linear, base)
        self.assertEqual(sequence(base, 5), 0x3ff9c4a6223e186c)
        self.assertEqual(linear, 0x3ff9c4a6223e186d)

    def test_real_power_error_has_evidence_but_no_acceptance_budget(self):
        corpus = load('corpus.json')
        report = load('powi_real_error.json')
        summary = validate_real_errors(report, corpus)
        self.assertEqual(summary['cases'], 460)
        self.assertGreater(summary['worst_steps'], 4)
        self.assertGreater(summary['class_or_sign_differences'], 0)
        for corruption in ('digest', 'summary', 'bound'):
            bad = copy.deepcopy(report)
            if corruption == 'digest':
                bad['sequence_corpus_sha256'] = '0' * 64
            elif corruption == 'summary':
                bad['summary']['worst_steps'] = 0
            else:
                bad['observations'][0]['certificate']['upper_bits'] = '0000000000000000'
            with self.assertRaises(ValueError):
                validate_real_errors(bad, corpus)
