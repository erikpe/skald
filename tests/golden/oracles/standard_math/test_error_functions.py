"""Independent complementary tails, certified cutoffs and range replay."""
import copy
import unittest
from error_functions import (NAMES, BUDGETS, SIGN, ONE, TWO, INFINITY,
                             ERFC_SUBNORMAL_BOUNDARY, ERFC_ZERO_BOUNDARY,
                             recipes, records, special, consumer_text, c_header,
                             range_failures, check_boundaries)
from reference import ROOT, category, load
from qualification import summarize
from qualify_error_functions import validate_report


class ErrorFunctionTests(unittest.TestCase):
    def test_retained_recipes_and_consumers_are_current(self):
        corpus, recipe = load('corpus.json'), load('recipes.json')
        for key, expected in zip(('exact', 'unary'), recipes()):
            self.assertEqual([r for r in recipe[key] if r['id'].startswith('error_functions_')], expected)
        self.assertEqual(len(records(corpus)), 3760)
        self.assertEqual(len([r for r in records(corpus) if not r['id'].startswith('error_functions_')]), 2)
        self.assertEqual((ROOT.parents[1] / 'standard_math/error_functions_input.txt').read_text(), consumer_text(corpus))
        self.assertEqual((ROOT.parents[2] / 'runtime/error_functions_reference_cases.h').read_text(), c_header(corpus))

    def test_specified_classes_zero_signs_and_infinities(self):
        for sign in (0, SIGN):
            self.assertEqual(special('erf', sign), (True, sign))
            self.assertEqual(special('erf', sign | INFINITY), (True, sign | ONE))
            self.assertEqual(special('erfc', sign), (True, ONE))
            self.assertEqual(special('erfc', sign | INFINITY), (True, TWO if sign else 0))
        for name in NAMES:
            for nan in (INFINITY | 1, SIGN | INFINITY | 1, 0x7ff8000000000042, 0xfff8000000000042):
                self.assertEqual(special(name, nan), (True, None))

    def test_positive_tails_and_independent_adjacent_boundary_certificates(self):
        corpus = load('corpus.json')
        check_boundaries(corpus)
        selected = {(r['identity'].split('::')[-1], int(r['inputs'][0], 16)): r
                    for r in records(corpus)}
        six = 0x4018000000000000
        self.assertEqual(int(selected['erf', six]['expected'], 16), ONE)
        self.assertGreater(int(selected['erfc', six]['expected'], 16), 0)
        for boundary in (ERFC_SUBNORMAL_BOUNDARY, ERFC_ZERO_BOUNDARY):
            for bits in range(boundary - 4, boundary + 5):
                self.assertEqual(selected['erfc', bits]['provenance'], 'mpfr-directed-enclosure')
        self.assertEqual(int(selected['erfc', ERFC_ZERO_BOUNDARY - 1]['expected'], 16), 1)
        self.assertEqual(category(int(selected['erfc', ERFC_ZERO_BOUNDARY]['expected'], 16)), 'zero')
        bad = copy.deepcopy(corpus)
        endpoint = next(r for r in bad['records'] if r['identity'] == 'std::math::erfc'
                        and r['inputs'] == [f'{ERFC_ZERO_BOUNDARY:016x}'])
        endpoint['certificate']['upper_bits'] = '0000000000000001'
        with self.assertRaises(ValueError):
            check_boundaries(bad)

    def test_qualification_rejects_range_escapes_inside_accuracy_budget(self):
        cases = records(load('corpus.json'))
        report = load('error_functions_qualification.json')
        self.assertEqual(set(validate_report(report, cases)), set(BUDGETS))
        for name, input_bits, wrong in [('erf', '7fefffffffffffff', ONE + 1),
                                        ('erfc', 'ffefffffffffffff', TWO + 1)]:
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
