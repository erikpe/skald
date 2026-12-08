"""Definition-based remainder cases, exactness certificates and retained consumers."""
import unittest
from exact_binary64 import SIGN, decode
from remainders import ROOT, INFINITY, expected, records, c_header, sweep_inputs, sweep_text
from reference import load


class RemainderTests(unittest.TestCase):
    def test_quotient_policies_and_special_values(self):
        seven, three, four = 0x401c000000000000, 0x4008000000000000, 0x4010000000000000
        self.assertEqual(expected(seven | SIGN, three, False), 0xbff0000000000000)
        self.assertEqual(expected(seven, four, True), 0xbff0000000000000)
        self.assertEqual(expected(0x4018000000000000, four, True), 0xc000000000000000)
        self.assertEqual(expected(0x4000000000000000, four, True), 0x4000000000000000)
        self.assertEqual(expected(3, 2, True), SIGN | 1)
        self.assertEqual(expected(5, 2, True), 1)
        for nearest in (False, True):
            self.assertEqual(expected(SIGN, three, nearest), SIGN)
            self.assertEqual(expected(0xc018000000000000, three, nearest), SIGN)
            self.assertEqual(expected(SIGN | 1, INFINITY, nearest), SIGN | 1)
            self.assertIsNone(expected(INFINITY, three, nearest))
            self.assertIsNone(expected(seven, 0, nearest))
            self.assertIsNone(expected(seven, INFINITY | 1, nearest))

    def test_finite_results_have_exact_quotient_and_distance_certificates(self):
        for x, y in sweep_inputs():
            a, b = decode(x), decode(y)
            if a is None or b is None or b == 0:
                continue
            for nearest in (False, True):
                bits = expected(x, y, nearest)
                remainder = decode(bits)
                quotient = (a - remainder) / b
                self.assertEqual(quotient.denominator, 1)
                if nearest:
                    self.assertLessEqual(abs(2 * remainder), abs(b))
                    if abs(2 * remainder) == abs(b):
                        self.assertEqual(quotient.numerator % 2, 0)
                else:
                    self.assertLess(abs(remainder), abs(b))
                    self.assertGreaterEqual(a * remainder, 0)
                if remainder == 0:
                    self.assertEqual(bits & SIGN, x & SIGN)

    def test_retained_records_and_consumers_are_current(self):
        self.assertEqual([r for r in load('corpus.json')['records']
                          if r['identity'] in ('std::math::rem_trunc', 'std::math::remainder_nearest')], records())
        self.assertEqual((ROOT.parents[1] / 'standard_math/remainders_input.txt').read_text(), sweep_text())
        self.assertEqual((ROOT.parents[2] / 'runtime/remainder_reference_cases.h').read_text(), c_header())
