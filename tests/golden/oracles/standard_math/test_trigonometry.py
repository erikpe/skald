"""Forward-angle evidence, paired enclosures and exact conversion composition."""
import copy
import unittest
from unittest.mock import Mock
from exact_binary64 import SIGN
from generate import Oracle
from reference import ROOT, check_enclosure, load, validate
from trigonometry import (BUDGETS, FACTORS, INFINITY, ONE, inputs, recipes, conversion,
                          scalar_records, paired_records, conversion_records,
                          scalar_text, paired_text, conversion_text, c_header)
from qualify_trigonometry import validate_report


class TrigonometryTests(unittest.TestCase):
    def test_recipes_and_all_consumers_are_current(self):
        exact, unary, paired = recipes()
        recipe, corpus = load('recipes.json'), load('corpus.json')
        for key, expected in [('exact', exact), ('unary', unary), ('paired', paired)]:
            self.assertEqual([r for r in recipe[key] if r['id'].startswith(('trig_', 'angle_'))], expected)
        self.assertEqual(len(scalar_records(corpus)), 1323)
        self.assertEqual(len(paired_records(corpus)), 440)
        self.assertEqual(len(conversion_records(corpus)), 880)
        self.assertTrue({'sin_ordinary', 'cos_ordinary', 'tan_ordinary'} <= {r['id'] for r in scalar_records(corpus)})
        for filename, text in [('trigonometry_input.txt', scalar_text(corpus)), ('sin_cos_input.txt', paired_text(corpus)),
                               ('angle_conversion_input.txt', conversion_text(corpus))]:
            self.assertEqual((ROOT.parents[1] / 'standard_math' / filename).read_text(), text)
        self.assertEqual((ROOT.parents[2] / 'runtime/trigonometry_reference_cases.h').read_text(), c_header(corpus))
        self.assertIn(0x7fefffffffffffff, inputs())
        self.assertIn(0x3ff921fb54442d19, inputs())

    def test_component_enclosures_require_matching_scalar_input_and_identity(self):
        corpus = load('corpus.json')
        case = next(r for r in paired_records(corpus) if r['provenance'] == 'mpfr-component-enclosures')
        validate(load('manifest.json'), corpus)
        for corruption in ('bound', 'field', 'shape', 'identity', 'input', 'scalar_provenance'):
            bad = copy.deepcopy(corpus)
            record = next(r for r in bad['records'] if r['id'] == case['id'])
            if corruption == 'bound':
                record['certificate']['sine']['upper_bits'] = '0000000000000000'
            elif corruption == 'field':
                del record['certificate']['cosine']
            elif corruption == 'shape':
                record['components'] = ['sine', 'cosine']
            elif corruption == 'identity':
                record['components']['sine'] = record['components']['cosine']
            elif corruption == 'input':
                record['inputs'] = ['3ff0000000000000']
            else:
                record['provenance'] = 'mpfr-directed-enclosure'
            with self.assertRaises((ValueError, KeyError)):
                validate(load('manifest.json'), bad)

    def test_independent_factors_and_exact_product_edge_cases(self):
        evidence = load('angle_factors.json')
        self.assertEqual(evidence['schema'], 1)
        self.assertEqual(evidence['oracle'], load('corpus.json')['oracle'])
        for name, factor in FACTORS.items():
            record = evidence['factors'][name]
            self.assertEqual(record['expression'], factor['expression'])
            self.assertEqual(record['expected'], f'{factor["bits"]:016x}')
            check_enclosure(record['certificate'], record['expected'])
            self.assertEqual(conversion(name, ONE), factor['bits'])
            self.assertEqual(conversion(name, SIGN), SIGN)
            self.assertEqual(conversion(name, SIGN | INFINITY), SIGN | INFINITY)
            self.assertIsNone(conversion(name, INFINITY | 1))
        self.assertEqual(conversion('to_radians', 1), 0)
        self.assertEqual(conversion('to_radians', SIGN | 1), SIGN)
        self.assertEqual(conversion('to_degrees', 1), 57)
        self.assertLess(conversion('to_radians', 0x7fefffffffffffff), INFINITY)
        self.assertEqual(conversion('to_degrees', 0x7fefffffffffffff), INFINITY)

    def test_qualification_and_no_aggregate_native_oracle_admission(self):
        corpus = load('corpus.json')
        report = load('trigonometry_qualification.json')
        summary = validate_report(report, scalar_records(corpus))
        self.assertEqual(set(summary), set(BUDGETS))
        bad = copy.deepcopy(report)
        bad['family_corpus_sha256'] = '0' * 64
        with self.assertRaises(ValueError):
            validate_report(bad, scalar_records(corpus))
        oracle = Oracle.__new__(Oracle)
        oracle.lib = Mock()
        with self.assertRaises(ValueError):
            oracle.evaluate_unary('sin_cos', '3ff0000000000000', 128, 3)
        with self.assertRaises(ValueError):
            oracle.evaluate_unary('sin', '7ff0000000000000', 128, 3)
