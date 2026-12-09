"""Independent real-root, magnitude and power recipes and retained consumers."""
from fractions import Fraction
from exact_binary64 import SIGN, FRACTION, decode, encode_exact, power
from reference import ROOT

ONE, INFINITY = 0x3ff0000000000000, 0x7ff0000000000000
BUDGETS = {'cbrt': 4, 'hypot': 4, 'pow': 8}


def special(name, inputs):
    x = inputs[0]
    a = x & (SIGN - 1)
    if name == 'cbrt':
        if a > INFINITY:
            return True, None
        return (True, x) if a == 0 or a == INFINITY else (False, None)
    y = inputs[1]
    b = y & (SIGN - 1)
    if name == 'hypot':
        if a == INFINITY or b == INFINITY:
            return True, INFINITY
        if a > INFINITY or b > INFINITY:
            return True, None
        if a == 0 and b == 0:
            return True, 0
        return False, None
    if name != 'pow':
        raise ValueError('unknown root/magnitude/power function')
    if b == 0 or x == ONE or x == (SIGN | ONE) and b == INFINITY:
        return True, ONE
    if a > INFINITY or b > INFINITY:
        return True, None
    if b == INFINITY:
        return True, INFINITY if (a > ONE) == (y & SIGN == 0) else 0
    exponent = decode(y)
    integral = exponent.denominator == 1
    odd = integral and exponent.numerator % 2 != 0
    sign = SIGN if x & SIGN and odd else 0
    if a == 0 or a == INFINITY:
        infinite = exponent > 0 if a == INFINITY else exponent < 0
        return True, sign | (INFINITY if infinite else 0)
    if x & SIGN and not integral:
        return True, None
    if a == ONE:
        return True, sign | ONE
    return False, None


def basic_inputs():
    values = [0, 1, FRACTION, 0x0010000000000000, ONE - 1, ONE, ONE + 1,
              0x3fe0000000000000, 0x4000000000000000, 0x4020000000000000,
              0x7fefffffffffffff, INFINITY, INFINITY | 1, 0x7ff8000000000042]
    return sorted({v | sign for v in values for sign in (0, SIGN)})


def inputs(name):
    basic = basic_inputs()
    if name == 'cbrt':
        cases = {(x,) for x in basic}
        for exponent in range(1, 2047, 64):
            for fraction in (0, 1, FRACTION):
                for sign in (0, SIGN):
                    cases.add((sign | (exponent << 52) | fraction,))
        for integer in (-125, -27, -8, -1, 1, 8, 27, 125):
            cases.add((encode_exact(Fraction(integer)),))
    elif name == 'hypot':
        cases = {(x, y) for x in basic for y in basic}
        for exponent in (-1074, -1073, -1022, -1000, -512, -1, 0, 1, 512, 1000, 1023):
            bits = encode_exact(power(exponent))
            for sign in (0, SIGN):
                cases.add((bits | sign, bits))
                cases.add((bits, bits | sign))
        cases.add((encode_exact(Fraction(3)), encode_exact(Fraction(4))))
    else:
        exponents = {0, SIGN, INFINITY, SIGN | INFINITY, INFINITY | 1, SIGN | INFINITY | 1,
                     0x7ff8000000000042, 0xfff8000000000042}
        for value in [Fraction(1, 2), Fraction(-1, 2), 1, -1, 2, -2, 3, -3,
                      -1075, -1074, 1023, 1024, 1025, (1 << 52) - 1, 1 << 52,
                      (1 << 52) + 1, Fraction((1 << 53) - 1, 2), (1 << 53) - 1, 1 << 53, (1 << 53) + 2]:
            bits = encode_exact(Fraction(value))
            exponents.add(bits)
            exponents.add(bits ^ SIGN)
        exponents.update((1, SIGN | 1, 0x4008000000000001, 0x7fefffffffffffff, 0xffefffffffffffff))
        cases = {(x, y) for x in basic for y in exponents}
    state = 1212
    for _ in range(64):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        x = state
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        if name == 'cbrt':
            cases.add((x,))
        elif name == 'hypot':
            cases.add((x, state))
        else:
            base = encode_exact(Fraction((x % 8192) + 1, 2048)) | (x & SIGN)
            exponent = encode_exact(Fraction(int(state % 2049) - 1024, 64))
            cases.add((base, exponent))
    return sorted(cases)


def recipes():
    exact, unary, binary = [], [], []
    for name in BUDGETS:
        for index, values in enumerate(inputs(name)):
            handled, output = special(name, values)
            base = dict(id=f'roots_power_{name}_{index:04d}', identity=f'std::math::{name}',
                        inputs=[f'{v:016x}' for v in values], policy='qualified', budget=BUDGETS[name])
            if handled:
                exact.append({**base, 'expected': '7ff8000000000000' if output is None else f'{output:016x}',
                              'policy': 'nan' if output is None else 'bits', 'budget': 0,
                              'provenance': 'binary64-definition'})
            else:
                (unary if name == 'cbrt' else binary).append({**base, 'operation': name})
    return exact, unary, binary


def records(corpus):
    selected = {r['id']: r for r in corpus['records']}
    # Retain/replay the original foundation's cbrt qualification as well.
    seeds = [r for r in corpus['records'] if r['identity'] in {f'std::math::{name}' for name in BUDGETS}
             and not r['id'].startswith('roots_power_')]
    exact, unary, binary = recipes()
    return seeds + [selected[r['id']] for r in exact + unary + binary]


def consumer_text(corpus):
    cases = records(corpus)
    indices = {name: index for index, name in enumerate(BUDGETS)}
    lines = [f'roots-power-reference-v1|{len(cases)}']
    for case in cases:
        name = case['identity'].split('::')[-1]
        operands = [int(value, 16) for value in case['inputs']]
        if len(operands) == 1:
            operands.append(0)
        expected = 'nan' if case['policy'] == 'nan' else str(int(case['expected'], 16))
        lines.append(f'{indices[name]}|{operands[0]}|{operands[1]}|{expected}|{case["budget"]}')
    return '\n'.join(lines) + '\n'


def c_header(corpus):
    lines = ['/* Generated from independent MPFR/definition records; see the oracle README. */',
             'static const struct RootsPowerCase { double (*unary)(double); double (*binary)(double, double); uint64_t x, y, expected; unsigned budget; int nan; } roots_power_cases[] = {']
    for case in records(corpus):
        name = case['identity'].split('::')[-1]
        functions = f'ska_rt_math_{name}, NULL' if name == 'cbrt' else f'NULL, ska_rt_math_{name}'
        values = case['inputs'] + ['0000000000000000'] if name == 'cbrt' else case['inputs']
        lines.append(f'    {{ {functions}, UINT64_C(0x{values[0]}), UINT64_C(0x{values[1]}), '
                     f'UINT64_C(0x{case["expected"]}), {case["budget"]}, {int(case["policy"] == "nan")} }},')
    return '\n'.join(lines + ['};', ''])


def write_consumers(corpus):
    (ROOT.parents[1] / 'standard_math/roots_power_input.txt').write_text(consumer_text(corpus))
    (ROOT.parents[2] / 'runtime/roots_power_reference_cases.h').write_text(c_header(corpus))
