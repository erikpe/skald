"""Exact rational FMA expectations and replayable C/native consumers."""
import unittest
from fractions import Fraction
from exact_binary64 import SIGN, round_nearest
from fma import ROOT, INFINITY, expected, records, c_header, sweep_text
from reference import load


class FmaTests(unittest.TestCase):
    def test_rounding_underflow_ties_and_overflow(self):
        self.assertEqual(round_nearest(Fraction(1, 1 << 1075)), 0)
        self.assertEqual(round_nearest(Fraction(3, 1 << 1075)), 2)
        self.assertEqual(round_nearest(Fraction(-1, 1 << 1075)), SIGN)
        self.assertEqual(round_nearest(Fraction((1 << 54) - 1, 1 << 53)), 0x4000000000000000)
        self.assertEqual(round_nearest(Fraction((1 << 1024) - (1 << 970))), INFINITY)
        self.assertEqual(round_nearest(Fraction((1 << 1024) - (1 << 970) - 1)), 0x7fefffffffffffff)

    def test_fusion_and_special_value_rules(self):
        self.assertEqual(expected(0x3ff0000000000001, 0x3feffffffffffffe, 0xbff0000000000000), 0xb970000000000000)
        self.assertEqual(expected(0x7fefffffffffffff, 0x4000000000000000, 0xffefffffffffffff), 0x7fefffffffffffff)
        self.assertEqual(expected(1, 0x3fe0000000000000, 1), 2)
        self.assertEqual(expected(SIGN, 0x3ff0000000000000, SIGN), SIGN)
        self.assertEqual(expected(SIGN, 0x3ff0000000000000, 0), 0)
        self.assertIsNone(expected(INFINITY, 0, INFINITY))
        self.assertIsNone(expected(INFINITY, 0x3ff0000000000000, SIGN | INFINITY))

    def test_retained_records_and_consumers_are_current(self):
        self.assertEqual([r for r in load('corpus.json')['records'] if r['id'].startswith('fused_')], records())
        self.assertEqual((ROOT.parents[1] / 'standard_math/fma_input.txt').read_text(), sweep_text())
        self.assertEqual((ROOT.parents[2] / 'runtime/math_reference_cases.h').read_text(), c_header())
