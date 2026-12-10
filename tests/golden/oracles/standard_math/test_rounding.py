"""Definition and retained-fixture checks for the exact rational rounding oracle."""
import unittest
from fractions import Fraction
from exact_binary64 import decode, encode_exact
from rounding import ROOT, OPERATIONS, expected, records, sweep_inputs, sweep_text
from reference import load


class RoundingTests(unittest.TestCase):
    def test_exact_encoding(self):
        for bits in sweep_inputs():
            value = decode(bits)
            if value is not None:
                self.assertEqual(encode_exact(value, bool(bits >> 63)), bits)
        with self.assertRaises(ValueError):
            encode_exact(Fraction(1, 3))

    def test_frozen_halfway_examples(self):
        for bits, values in [
            (0x4004000000000000, [2, 3, 2, 2, 3, Fraction(1, 2)]),
            (0x400c000000000000, [3, 4, 3, 4, 4, Fraction(1, 2)]),
            (0xc004000000000000, [-3, -2, -2, -2, -3, Fraction(-1, 2)]),
            (0xbfe0000000000000, [-1, 0, 0, 0, -1, Fraction(-1, 2)]),
        ]:
            self.assertEqual(expected(bits), [encode_exact(Fraction(v), bool(bits >> 63)) for v in values])
        self.assertEqual(expected(0x8000000000000000), [0x8000000000000000] * 6)
        self.assertEqual(expected(0x7ff0000000000000), [0x7ff0000000000000] * 5 + [None])
        self.assertEqual(expected(0xfff0000000000001), [None] * 6)

    def test_boundary_records_and_sweep_are_current(self):
        retained = [r for r in load('corpus.json')['records'] if r['id'].startswith('rounding_')]
        self.assertEqual(retained, records())
        self.assertEqual((ROOT.parents[1] / 'standard_math/rounding_input.txt').read_text(), sweep_text())
        self.assertEqual({(b >> 52) & 2047 for b in sweep_inputs()}, set(range(2048)))
        self.assertEqual({b >> 63 for b in sweep_inputs()}, {0, 1})
        identities = {f'std::math::{name}' for name in OPERATIONS}
        self.assertTrue(identities <= {e['identity'] for e in load('manifest.json')['entries']})
        self.assertEqual({r['identity'] for r in retained}, identities)


if __name__ == '__main__':
    unittest.main()
