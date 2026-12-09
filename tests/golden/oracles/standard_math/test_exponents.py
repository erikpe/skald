"""Definition-based decomposition, single-rounding scaling and retained consumers."""
import unittest
from exact_binary64 import SIGN, decode, power
from exponents import (ROOT, INFINITY, MIN_I64, MAX_I64, decompose, scale,
                       decomposition_inputs, records, decomposition_text, scaling_text, c_header)
from reference import load


class ExponentTests(unittest.TestCase):
    def test_endpoints_and_final_rounding_ties(self):
        self.assertEqual(decompose(1), (0x3fe0000000000000, -1073))
        self.assertEqual(decompose(0x0010000000000000), (0x3fe0000000000000, -1021))
        self.assertEqual(decompose(0x7fefffffffffffff), (0x3fefffffffffffff, 1024))
        for bits in (0, SIGN, INFINITY, SIGN | INFINITY):
            self.assertEqual(decompose(bits), (bits, 0))
            self.assertEqual(scale(bits, MIN_I64), bits)
            self.assertEqual(scale(bits, MAX_I64), bits)
        self.assertIsNone(decompose(INFINITY | 1)[0])
        for bits, exponent, result in [(1, -1, 0), (3, -1, 2), (5, -1, 2), (7, -1, 4),
                                       (0x001fffffffffffff, -1, 0x0010000000000000),
                                       (1, 1074, 0x3ff0000000000000),
                                       (1, MAX_I64, INFINITY), (0x7fefffffffffffff, MIN_I64, 0)]:
            self.assertEqual(scale(bits, exponent), result)
            self.assertEqual(scale(bits | SIGN, exponent), result | SIGN)

    def test_decomposition_certificates_and_recomposition(self):
        for bits in decomposition_inputs():
            significand, exponent = decompose(bits)
            if significand is None:
                self.assertEqual(exponent, 0)
                continue
            value = decode(bits)
            if value is not None and value != 0:
                normalized = decode(significand)
                self.assertGreaterEqual(abs(normalized), power(-1))
                self.assertLess(abs(normalized), 1)
                self.assertEqual(normalized * power(exponent), value)
                self.assertGreaterEqual(exponent, -1073)
                self.assertLessEqual(exponent, 1024)
            else:
                self.assertEqual(exponent, 0)
            self.assertEqual(scale(significand, exponent), bits)

    def test_retained_records_and_consumers_are_current(self):
        self.assertEqual([r for r in load('corpus.json')['records']
                          if r['identity'] in ('std::math::split_exponent', 'std::math::scale_pow2')], records())
        self.assertEqual((ROOT.parents[1] / 'standard_math/decomposition_input.txt').read_text(), decomposition_text())
        self.assertEqual((ROOT.parents[1] / 'standard_math/scaling_input.txt').read_text(), scaling_text())
        self.assertEqual((ROOT.parents[2] / 'runtime/scaling_reference_cases.h').read_text(), c_header())
