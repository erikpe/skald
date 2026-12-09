"""Independent hyperbolic definitions, finite recipes and retained consumers.

Input selection and special cases use exact bits/rationals. Only generate.py
calls MPFR; production algorithms and host libm never supply expected values.
"""
from fractions import Fraction
from exact_binary64 import SIGN, FRACTION, encode_exact, power
from reference import ROOT, ordered, category

NAMES = ('sinh', 'cosh', 'tanh', 'asinh', 'acosh', 'atanh')
BUDGETS = dict.fromkeys(NAMES, 4)
ONE, INFINITY = 0x3ff0000000000000, 0x7ff0000000000000


def special(name, bits):
    magnitude = bits & (SIGN - 1)
    if magnitude > INFINITY:
        return True, None
    if name in ('sinh', 'asinh'):
        if magnitude == 0 or magnitude == INFINITY:
            return True, bits
    elif name == 'cosh':
        if magnitude == 0:
            return True, ONE
        if magnitude == INFINITY:
            return True, INFINITY
    elif name == 'tanh':
        if magnitude == 0:
            return True, bits
        if magnitude == INFINITY:
            return True, (bits & SIGN) | ONE
    elif name == 'acosh':
        if bits & SIGN or magnitude < ONE:
            return True, None
        if bits == ONE:
            return True, 0
        if magnitude == INFINITY:
            return True, INFINITY
    elif name == 'atanh':
        if magnitude > ONE:
            return True, None
        if magnitude == ONE:
            return True, (bits & SIGN) | INFINITY
        if magnitude == 0:
            return True, bits
    else:
        raise ValueError('unknown hyperbolic function')
    return False, None


def inputs(name):
    values = {0, 1, 2, FRACTION, 0x0010000000000000, 0x0010000000000001,
              0x7fefffffffffffff, INFINITY, INFINITY | 1, 0x7ff8000000000042}
    # Both sides of the acosh domain and atanh poles, plus ordinary dyadics.
    values.update(range(ONE - 4, ONE + 5))
    values.update(encode_exact(Fraction(n, 32)) for n in range(1, 65))
    for exponent in (-1074, -1073, -1022, -100, -55, -54, -53, -52, -28, -27, -26, -10):
        bits = encode_exact(power(exponent))
        values.update(v for v in range(max(1, bits - 1), bits + 2))
    for exponent in range(1, 2047, 64):
        values.update((exponent << 52) | fraction for fraction in (0, 1, FRACTION))
    if name in ('sinh', 'cosh', 'tanh'):
        # Finite overflow and tanh saturation neighborhoods, selected without
        # computing a native transcendental expectation.
        for integer in (3, 10, 18, 19, 20, 21, 22, 100, 708, 709, 710, 711, 712):
            bits = encode_exact(Fraction(integer))
            values.update(range(bits - 2, bits + 3))
        # Independently selected rounded ln(2*max_finite) neighborhood.
        values.update(range(0x408633ce8fb9f87d - 4, 0x408633ce8fb9f87d + 5))
    else:
        # Huge inverse inputs explicitly straddle the square-overflow scale.
        for exponent in (1279, 1280, 1534, 1535, 1536, 1537, 2045, 2046):
            values.update((exponent << 52) | fraction for fraction in (0, 1, FRACTION))
    state = 1515
    for _ in range(64):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        if name in ('sinh', 'cosh'):
            values.add(encode_exact(Fraction(state % 12033, 16)))
        elif name == 'tanh':
            values.add(encode_exact(Fraction(state % 4097, 128)))
        elif name == 'atanh':
            values.add(encode_exact(Fraction((state % 8191) + 1, 8192)))
        else:
            values.add(state & (SIGN - 1))
    return sorted(v | s for v in values for s in (0, SIGN))


def recipes():
    exact, unary = [], []
    for name in NAMES:
        for index, bits in enumerate(inputs(name)):
            handled, output = special(name, bits)
            base = dict(id=f'hyperbolic_{name}_{index:04d}', identity=f'std::math::{name}',
                        inputs=[f'{bits:016x}'], policy='qualified', budget=4)
            if handled:
                exact.append({**base, 'expected': '7ff8000000000000' if output is None else f'{output:016x}',
                              'policy': 'nan' if output is None else 'bits', 'budget': 0,
                              'provenance': 'binary64-definition'})
            else:
                unary.append({**base, 'operation': name})
    return exact, unary


def records(corpus):
    identities = {f'std::math::{name}' for name in NAMES}
    return [r for r in corpus['records'] if r['identity'] in identities]


def range_failures(cases, observations):
    failures = dict.fromkeys(NAMES, 0)
    for case, actual in zip(cases, observations):
        bits = int(actual, 16)
        if category(bits) == 'nan':
            continue  # Common qualification rejects unexpected NaNs.
        name = case['identity'].split('::')[-1]
        outside = (name == 'cosh' and ordered(bits) < ordered(ONE)
                   or name == 'acosh' and ordered(bits) < ordered(0)
                   or name == 'tanh' and not ordered(SIGN | ONE) <= ordered(bits) <= ordered(ONE))
        failures[name] += int(outside)
    return failures


def consumer_text(corpus):
    cases = records(corpus)
    lines = [f'hyperbolic-reference-v1|{len(cases)}']
    indices = {name: index for index, name in enumerate(NAMES)}
    for case in cases:
        index = indices[case['identity'].split('::')[-1]]
        expected = 'nan' if case['policy'] == 'nan' else str(int(case['expected'], 16))
        lines.append(f'{index}|{int(case["inputs"][0], 16)}|{expected}|{case["budget"]}')
    return '\n'.join(lines) + '\n'


def c_header(corpus):
    lines = ['/* Generated from independent MPFR/definition records; see the oracle README. */',
             'enum HyperbolicOperation { ' + ', '.join('HYPERBOLIC_' + n.upper() for n in NAMES) + ' };',
             'static const struct HyperbolicCase { enum HyperbolicOperation operation; double (*function)(double); uint64_t input, expected; unsigned budget; int nan; } hyperbolic_cases[] = {']
    for case in records(corpus):
        name = case['identity'].split('::')[-1]
        lines.append(f'    {{ HYPERBOLIC_{name.upper()}, ska_rt_math_{name}, UINT64_C(0x{case["inputs"][0]}), '
                     f'UINT64_C(0x{case["expected"]}), {case["budget"]}, {int(case["policy"] == "nan")} }},')
    return '\n'.join(lines + ['};', ''])


def write_consumers(corpus):
    (ROOT.parents[1] / 'standard_math/hyperbolic_input.txt').write_text(consumer_text(corpus))
    (ROOT.parents[2] / 'runtime/hyperbolic_reference_cases.h').write_text(c_header(corpus))
