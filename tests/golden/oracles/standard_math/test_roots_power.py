"""Independent ordered special cases, qualification and exact-operand MPFR gates."""
import copy
import unittest
from unittest.mock import Mock
from fractions import Fraction
from exact_binary64 import SIGN, encode_exact
from generate import Number, Oracle
from roots_power import BUDGETS, ONE, INFINITY, special, recipes, records, consumer_text, c_header
from reference import ROOT, load, validate
from qualify_roots_power import validate_report
from qualification import corpus_digest, summarize


class RootsPowerTests(unittest.TestCase):
    def test_ordered_special_values_and_fractional_parity(self):
        nan = INFINITY | 1
        for pair in [(nan, 0), (ONE, nan), (SIGN | ONE, INFINITY), (SIGN | ONE, SIGN | INFINITY)]:
            self.assertEqual(special('pow', pair), (True, ONE))
        for pair in [(nan, INFINITY), (INFINITY, nan), (SIGN | INFINITY, nan)]:
            self.assertEqual(special('hypot', pair), (True, INFINITY))
        self.assertEqual(special('hypot', (SIGN, SIGN)), (True, 0))
        self.assertEqual(special('cbrt', (SIGN,)), (True, SIGN))
        self.assertEqual(special('cbrt', (SIGN | INFINITY,)), (True, SIGN | INFINITY))
        for value, expected in [(Fraction(1, 2), 0), (3, SIGN), ((1 << 52) + 1, SIGN),
                                ((1 << 53) - 1, SIGN), (1 << 53, 0), ((1 << 53) + 2, 0)]:
            self.assertEqual(special('pow', (SIGN, encode_exact(Fraction(value)))), (True, expected))
        self.assertEqual(special('pow', (SIGN | ONE, encode_exact(Fraction((1 << 53) - 1, 2)))), (True, None))
        self.assertEqual(special('pow', (SIGN, encode_exact(Fraction(-3)))), (True, SIGN | INFINITY))
        self.assertEqual(special('pow', (SIGN | INFINITY, encode_exact(Fraction(-3)))), (True, SIGN))

    def test_recipes_certificates_and_consumers(self):
        exact, unary, binary = recipes()
        recipe, corpus = load('recipes.json'), load('corpus.json')
        for key, expected in [('exact', exact), ('unary', unary), ('binary', binary)]:
            self.assertEqual([r for r in recipe[key] if r['id'].startswith('roots_power_')], expected)
        cases = records(corpus)
        self.assertEqual(len(cases), 2478)
        self.assertTrue(any(r['id'] == 'cbrt_ordinary' for r in cases))
        for case in cases:
            name = case['identity'].split('::')[-1]
            handled, output = special(name, tuple(int(x, 16) for x in case['inputs']))
            if handled:
                self.assertEqual(case['expected'], '7ff8000000000000' if output is None else f'{output:016x}')
                self.assertEqual(case['budget'], 0)
            else:
                self.assertEqual(case['budget'], BUDGETS[name])
                self.assertEqual(case['certificate']['lower_bits'], case['certificate']['upper_bits'])
        self.assertEqual((ROOT.parents[1] / 'standard_math/roots_power_input.txt').read_text(), consumer_text(corpus))
        self.assertEqual((ROOT.parents[2] / 'runtime/roots_power_reference_cases.h').read_text(), c_header(corpus))

    def test_qualification_replay_and_per_function_limits(self):
        cases = records(load('corpus.json'))
        report = load('roots_power_qualification.json')
        validate_report(report, cases)
        bad = copy.deepcopy(report)
        bad['observations'][0] = '7ff0000000000000'
        with self.assertRaises(ValueError):
            validate_report(bad, cases)
        # Prove the generic checker permits eight power steps without weakening
        # the four-step root/magnitude contract; special classifications stay exact.
        for name, limit in BUDGETS.items():
            case = dict(id='witness', identity=f'std::math::{name}', inputs=[], expected='3ff0000000000000', policy='qualified', budget=limit)
            for distance in (limit, limit + 1):
                observations = [f'{ONE + distance:016x}']
                witness = dict(schema=1, target='x86_64-sysv', machine='x86_64',
                    family_corpus_sha256=corpus_digest([case]), observations=observations,
                    summary=summarize([case], observations, BUDGETS))
                if distance == limit:
                    validate_report(witness, [case])
                else:
                    with self.assertRaises(ValueError):
                        validate_report(witness, [case])

    def test_binary_oracle_rejects_bad_arity_nonfinite_and_unresolved_results(self):
        oracle = Oracle.__new__(Oracle)
        oracle.lib = Mock()
        for operation, operands in [('unknown', ['3ff0000000000000'] * 2), ('pow', ['3ff0000000000000']),
                                     ('hypot', ['3ff0000000000000', '7ff0000000000000'])]:
            with self.assertRaises(ValueError):
                oracle.evaluate_binary(operation, operands, 128, 3)
        oracle.evaluate_binary = Mock(side_effect=lambda *args: Number())
        oracle.lib.mpfr_get_d.side_effect = [0.0, 1.0] * 6
        with self.assertRaisesRegex(ValueError, 'unresolved'):
            oracle.certify_binary('pow', ['4000000000000000', '4008000000000000'])
        self.assertEqual(oracle.lib.mpfr_clear.call_count, 12)
        corpus = load('corpus.json')
        record = next(r for r in corpus['records'] if r['id'].startswith('roots_power_') and 'certificate' in r)
        record['certificate']['upper_bits'] = '0000000000000000'
        with self.assertRaises(ValueError):
            validate(load('manifest.json'), corpus)
