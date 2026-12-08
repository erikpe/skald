"""Retained square-root fixtures and independent exact rounding certificates."""
import unittest
from fractions import Fraction
from exact_binary64 import decode, encode_exact
from square_root import ROOT, SIGN, expected, records, sweep_inputs, sweep_text
from reference import load


class SquareRootTests(unittest.TestCase):
    def test_fixed_values_and_special_classes(self):
        for bits, result in [(0, 0), (SIGN, SIGN), (1, 0x1e60000000000000),
                             (0x0010000000000000, 0x2000000000000000),
                             (0x4000000000000000, 0x3ff6a09e667f3bcd),
                             (0x4010000000000000, 0x4000000000000000),
                             (0x7ff0000000000000, 0x7ff0000000000000)]:
            self.assertEqual(expected(bits), result)
        for bits in [SIGN | 1, 0xbff0000000000000, 0xfff0000000000000,
                     0x7ff0000000000001, 0xfff8000000000042]:
            self.assertIsNone(expected(bits))
        for n in range(1, 65):
            self.assertEqual(expected(encode_exact(Fraction(n * n, 16))), encode_exact(Fraction(n, 4)))

    def test_every_finite_result_has_exact_midpoint_certificate(self):
        for bits in sweep_inputs():
            value = decode(bits)
            result = expected(bits)
            if value is None or value <= 0:
                continue
            root = decode(result)
            previous = decode(result - 1)
            following = decode(result + 1)
            lower_squared = ((previous + root) / 2) ** 2
            upper_squared = ((root + following) / 2) ** 2
            # Independent neighboring-encoding certificate: sqrt(x) lies in
            # this result's rounding cell; even outputs own boundary ties.
            if result % 2 == 0:
                self.assertLessEqual(lower_squared, value)
                self.assertLessEqual(value, upper_squared)
            else:
                self.assertLess(lower_squared, value)
                self.assertLess(value, upper_squared)

    def test_retained_records_and_sweep_are_current(self):
        retained = [r for r in load('corpus.json')['records'] if r['id'].startswith('square_root_')]
        self.assertEqual(retained, records())
        self.assertEqual((ROOT.parents[1] / 'standard_math/square_root_input.txt').read_text(), sweep_text())
        self.assertEqual({(b >> 52) & 2047 for b in sweep_inputs()}, set(range(2048)))
        self.assertEqual({b >> 63 for b in sweep_inputs()}, {0, 1})


if __name__ == '__main__':
    unittest.main()
