"""Independent error-function definitions, tails and retained consumers."""
from fractions import Fraction
from exact_binary64 import SIGN, FRACTION, encode_exact, power
from reference import ROOT, ordered, category, check_enclosure

NAMES = ('erf', 'erfc')
BUDGETS = dict.fromkeys(NAMES, 4)
ONE, TWO, INFINITY = 0x3ff0000000000000, 0x4000000000000000, 0x7ff0000000000000
# Independently selected with directed MPFR erfc enclosures: first positive
# binary64 argument rounding to a subnormal result, and first rounding to zero.
# The zero boundary also certifies the adapter correction for native tail
# double rounding; expected results still come only from independent MPFR.
ERFC_SUBNORMAL_BOUNDARY = 0x403a8b12fc6e4892
ERFC_ZERO_BOUNDARY = 0x403b39dc41e48bfd


def special(name, bits):
    magnitude = bits & (SIGN - 1)
    if magnitude > INFINITY:
        return True, None
    if name == 'erf':
        if magnitude == 0:
            return True, bits
        if magnitude == INFINITY:
            return True, (bits & SIGN) | ONE
    elif name == 'erfc':
        if magnitude == 0:
            return True, ONE
        if magnitude == INFINITY:
            return True, TWO if bits & SIGN else 0
    else:
        raise ValueError('unknown error function')
    return False, None


def inputs(name):
    values = {0, 1, 2, FRACTION, 0x0010000000000000, 0x0010000000000001,
              0x7fefffffffffffff, INFINITY, INFINITY | 1, 0x7ff8000000000042}
    values.update(encode_exact(Fraction(n, 16)) for n in range(1, 129))
    for value in (Fraction(27, 32), Fraction(5, 4), 2, 3, 4, 6, 8, 16, 24, 26, 27, 28):
        bits = encode_exact(Fraction(value))
        values.update(range(bits - 2, bits + 3))
    for exponent in (-1074, -1073, -1022, -100, -56, -55, -54, -53, -28, -27, -26, -10):
        bits = encode_exact(power(exponent))
        values.update(range(max(1, bits - 1), bits + 2))
    for exponent in range(1, 2047, 96):
        values.update((exponent << 52) | fraction for fraction in (0, 1, FRACTION))
    if name == 'erfc':
        # Ordinary complementary tails, then dense encodings near gradual
        # underflow; no native approximation supplies an expected result.
        values.update(encode_exact(Fraction(n, 16)) for n in range(129, 449))
        for n in range(26 * 128, 28 * 128 + 1):
            bits = encode_exact(Fraction(n, 128))
            values.update(range(bits - 1, bits + 2))
        for boundary in (ERFC_SUBNORMAL_BOUNDARY, ERFC_ZERO_BOUNDARY):
            values.update(range(boundary - 4, boundary + 5))
    state = 1616
    for _ in range(64):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        values.add(state & (SIGN - 1))
        values.add(encode_exact(Fraction(state % (7169 if name == 'erfc' else 2049), 256)))
    return sorted(v | s for v in values for s in (0, SIGN))


def recipes():
    exact, unary = [], []
    for name in NAMES:
        for index, bits in enumerate(inputs(name)):
            handled, output = special(name, bits)
            base = dict(id=f'error_functions_{name}_{index:04d}', identity=f'std::math::{name}',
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
        lower, upper = (SIGN | ONE, ONE) if name == 'erf' else (0, TWO)
        failures[name] += int(not ordered(lower) <= ordered(bits) <= ordered(upper))
    return failures


def consumer_text(corpus):
    cases = records(corpus)
    lines = [f'error-functions-reference-v1|{len(cases)}']
    indices = {name: index for index, name in enumerate(NAMES)}
    for case in cases:
        index = indices[case['identity'].split('::')[-1]]
        expected = 'nan' if case['policy'] == 'nan' else str(int(case['expected'], 16))
        lines.append(f'{index}|{int(case["inputs"][0], 16)}|{expected}|{case["budget"]}')
    return '\n'.join(lines) + '\n'


def c_header(corpus):
    lines = ['/* Generated from independent MPFR/definition records; see the oracle README. */',
             'enum ErrorFunctionOperation { ' + ', '.join('ERROR_FUNCTION_' + n.upper() for n in NAMES) + ' };',
             'static const struct ErrorFunctionCase { enum ErrorFunctionOperation operation; double (*function)(double); uint64_t input, expected; unsigned budget; int nan; } error_functions_cases[] = {']
    for case in records(corpus):
        name = case['identity'].split('::')[-1]
        lines.append(f'    {{ ERROR_FUNCTION_{name.upper()}, ska_rt_math_{name}, UINT64_C(0x{case["inputs"][0]}), '
                     f'UINT64_C(0x{case["expected"]}), {case["budget"]}, {int(case["policy"] == "nan")} }},')
    return '\n'.join(lines + ['};', ''])


def check_boundaries(corpus):
    selected = {int(r['inputs'][0], 16): r for r in records(corpus)
                if r['identity'] == 'std::math::erfc'}
    for boundary, before_class, after_class in (
        (ERFC_SUBNORMAL_BOUNDARY, 'finite', 'finite'),
        (ERFC_ZERO_BOUNDARY, 'finite', 'zero'),
    ):
        before, after = selected[boundary - 1], selected[boundary]
        if any(r['provenance'] != 'mpfr-directed-enclosure' for r in (before, after)):
            raise ValueError('error-function boundary requires independent enclosures')
        for record in (before, after):
            check_enclosure(record['certificate'], record['expected'])
        before_bits, after_bits = int(before['expected'], 16), int(after['expected'], 16)
        if category(before_bits) != before_class or category(after_bits) != after_class:
            raise ValueError('error-function boundary requires numerical review')
        if boundary == ERFC_SUBNORMAL_BOUNDARY:
            if not before_bits >= 0x0010000000000000 > after_bits > 0:
                raise ValueError('stale erfc gradual-underflow boundary')
        elif before_bits != 1 or after_bits != 0:
            raise ValueError('stale erfc zero boundary')


def write_consumers(corpus):
    check_boundaries(corpus)
    (ROOT.parents[1] / 'standard_math/error_functions_input.txt').write_text(consumer_text(corpus))
    (ROOT.parents[2] / 'runtime/error_functions_reference_cases.h').write_text(c_header(corpus))
