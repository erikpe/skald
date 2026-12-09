"""Deterministic exponential/logarithmic recipes and retained-data consumers.

Only generate.py calls MPFR. This module selects inputs and classifies specified
special values using bits; it never computes a transcendental expectation.
"""
from fractions import Fraction
from exact_binary64 import SIGN, FRACTION, encode_exact, power
from reference import ROOT

OPERATIONS = (('exp', 'exp'), ('exp2', 'exp2'), ('exp_m1', 'expm1'),
              ('ln', 'log'), ('log2', 'log2'), ('log10', 'log10'), ('ln_1p', 'log1p'))
INFINITY = 0x7ff0000000000000
ONE = 0x3ff0000000000000


def special(name, bits):
    magnitude = bits & (SIGN - 1)
    if magnitude > INFINITY:
        return True, None
    if name in ('exp', 'exp2'):
        if magnitude == 0:
            return True, ONE
        if magnitude == INFINITY:
            return True, 0 if bits & SIGN else INFINITY
    elif name == 'exp_m1':
        if magnitude == 0:
            return True, bits
        if magnitude == INFINITY:
            return True, (SIGN | ONE) if bits & SIGN else INFINITY
    elif name in ('ln', 'log2', 'log10'):
        if magnitude == 0:
            return True, SIGN | INFINITY
        if bits & SIGN:
            return True, None
        if magnitude == INFINITY:
            return True, INFINITY
        if bits == ONE:
            return True, 0
    elif name == 'ln_1p':
        if magnitude == 0:
            return True, bits
        if bits == SIGN | ONE:
            return True, SIGN | INFINITY
        if bits & SIGN and magnitude > ONE:
            return True, None
        if bits == INFINITY:
            return True, INFINITY
    else:
        raise ValueError('unknown exponential/logarithmic function')
    return False, None


def inputs(name):
    values = {0, SIGN, 1, SIGN | 1, FRACTION, SIGN | FRACTION,
              0x0010000000000000, 0x8010000000000000, 0x7fefffffffffffff,
              0xffefffffffffffff, INFINITY, SIGN | INFINITY,
              0x7ff0000000000001, 0xfff8000000000042}
    for value in (Fraction(1, 2), Fraction(1), Fraction(2), Fraction(3), Fraction(10)):
        bits = encode_exact(value)
        for neighbor in (bits - 1, bits, bits + 1):
            values.add(neighbor)
            values.add(neighbor | SIGN)
    for exponent in (-1074, -1022, -100, -55, -54, -53, -52, -26, -10):
        bits = encode_exact(power(exponent))
        for sign in (0, SIGN):
            values.add(bits | sign)
    if name.startswith('exp'):
        for integer in (-1076, -1075, -1074, -1073, -1023, -1022, -746, -745,
                        -744, -710, -709, -708, -100, -10, -1, 1, 10, 100,
                        708, 709, 710, 1022, 1023, 1024, 1025):
            bits = encode_exact(Fraction(integer))
            values.update((bits - 1, bits, bits + 1))
        # Rounded ln(max_finite), ln(min_normal), ln(min_subnormal), and the
        # half-minimum-subnormal exponential boundary, with encoding neighbors.
        for bits in (0x40862e42fefa39ef, 0xc086232bdd7abcd2,
                     0xc0874385446d71c3, 0xc0874910d52d3051):
            values.update(range(bits - 2, bits + 3))
    else:
        for exponent in (1, 2, 52, 512, 1022, 1023, 1024, 1536, 2045, 2046):
            for fraction in (0, 1, FRACTION):
                values.add((exponent << 52) | fraction)
    if name == 'exp2':
        for exponent in range(-1075, 1025, 32):
            values.add(encode_exact(Fraction(exponent)))
    # Dyadic arguments sample useful finite exp ranges, avoiding a corpus
    # dominated by huge arguments with inevitable overflow/underflow.
    state = 1111
    for _ in range(64):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        if name.startswith('exp'):
            values.add(encode_exact(Fraction(int(state % 24577) - 12288, 16)))
        else:
            values.add(state & (SIGN - 1))
    return sorted(values)


def recipes():
    exact, unary = [], []
    for name, operation in OPERATIONS:
        for index, bits in enumerate(inputs(name)):
            handled, output = special(name, bits)
            base = dict(id=f'exp_log_{name}_{index:03d}', identity=f'std::math::{name}',
                        inputs=[f'{bits:016x}'], policy='qualified', budget=4)
            if handled:
                exact.append({**base, 'expected': '7ff8000000000000' if output is None else f'{output:016x}',
                              'policy': 'nan' if output is None else 'bits', 'budget': 0,
                              'provenance': 'binary64-definition'})
            else:
                unary.append({**base, 'operation': operation})
    return exact, unary


def records(corpus):
    selected = {r['id']: r for r in corpus['records'] if r['id'].startswith('exp_log_')}
    exact, unary = recipes()
    return [selected[r['id']] for r in exact + unary]


def consumer_text(corpus):
    cases = records(corpus)
    lines = [f'exp-log-reference-v1|{len(cases)}']
    indices = {name: index for index, (name, _) in enumerate(OPERATIONS)}
    for case in cases:
        index = indices[case['identity'].split('::')[-1]]
        expected = 'nan' if case['policy'] == 'nan' else str(int(case['expected'], 16))
        lines.append(f'{index}|{int(case["inputs"][0], 16)}|{expected}|{case["budget"]}')
    return '\n'.join(lines) + '\n'


def c_header(corpus):
    lines = ['/* Generated from independent MPFR/definition records; see the oracle README. */',
             'static const struct ExpLogCase { double (*function)(double); uint64_t input, expected; unsigned budget; int nan; } exp_log_cases[] = {']
    for case in records(corpus):
        name = case['identity'].split('::')[-1]
        lines.append(f'    {{ ska_rt_math_{name}, UINT64_C(0x{case["inputs"][0]}), '
                     f'UINT64_C(0x{case["expected"]}), {case["budget"]}, {int(case["policy"] == "nan")} }},')
    return '\n'.join(lines + ['};', ''])


def write_consumers(corpus):
    (ROOT.parents[1] / 'standard_math/exp_log_input.txt').write_text(consumer_text(corpus))
    (ROOT.parents[2] / 'runtime/exp_log_reference_cases.h').write_text(c_header(corpus))
