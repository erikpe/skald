"""Independent inverse-angle recipes, exact branch cuts and retained consumers."""
from fractions import Fraction
from exact_binary64 import SIGN, FRACTION, encode_exact
from reference import ROOT, ordered, category

ONE, INFINITY = 0x3ff0000000000000, 0x7ff0000000000000
BUDGETS = dict(asin=4, acos=4, atan=4, atan2=4)
ANGLES = {
    'pi': dict(bits=0x400921fb54442d18, expression=['pi']),
    'half_pi': dict(bits=0x3ff921fb54442d18, expression=['div', ['pi'], '4000000000000000']),
    'quarter_pi': dict(bits=0x3fe921fb54442d18, expression=['div', ['pi'], '4010000000000000']),
    'three_quarter_pi': dict(bits=0x4002d97c7f3321d2, expression=['mul', ['pi'], '3fe8000000000000']),
}
PI, HALF, QUARTER, THREE_QUARTER = [a['bits'] for a in ANGLES.values()]


def special(name, inputs):
    y = inputs[0]
    a, sign = y & (SIGN - 1), y & SIGN
    if name != 'atan2':
        if a > INFINITY or name in ('asin', 'acos') and a > ONE:
            return True, None
        if name == 'acos':
            if y == ONE:
                return True, 0
            if y == (SIGN | ONE):
                return True, PI
        else:
            if a == 0:
                return True, y
            if name == 'asin' and a == ONE or name == 'atan' and a == INFINITY:
                return True, sign | HALF
        return False, None
    x = inputs[1]
    b = x & (SIGN - 1)
    if a > INFINITY or b > INFINITY:
        return True, None
    if a == 0:
        return True, sign | PI if x & SIGN else y
    if b == 0:
        return True, sign | HALF
    if a == INFINITY:
        angle = THREE_QUARTER if x & SIGN else QUARTER
        return True, sign | (angle if b == INFINITY else HALF)
    if b == INFINITY:
        return True, sign | (PI if x & SIGN else 0)
    return False, None


def inputs(name):
    magnitudes = {0, 1, 2, FRACTION, 0x0010000000000000, 0x0010000000000001,
                  0x7fefffffffffffff, INFINITY, INFINITY | 1, 0x7ff8000000000042}
    magnitudes.update(range(ONE - 3, ONE + 4))
    magnitudes.update(encode_exact(Fraction(n, 32)) for n in range(1, 33))
    for exponent in range(1, 2047, 64):
        magnitudes.update((exponent << 52) | fraction for fraction in (0, 1, FRACTION))
    state = 1414
    for _ in range(64):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        magnitudes.add(state & (SIGN - 1))
    values = sorted(v | s for v in magnitudes for s in (0, SIGN))
    if name != 'atan2':
        return [(v,) for v in values]
    axes = [0, 1, FRACTION, 0x0010000000000000, ONE, 0x4000000000000000,
            0x7fefffffffffffff, INFINITY, INFINITY | 1, 0x7ff8000000000042]
    axes = [v | s for v in axes for s in (0, SIGN)]
    cases = {(y, x) for y in axes for x in axes}
    # Near-axis, unbalanced and ordinary finite quadrants without dividing first.
    for value in values:
        for unit in (ONE, ONE | SIGN):
            cases.add((value, unit))
            cases.add((unit, value))
    for _ in range(64):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        y = state
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        cases.add((y, state))
    return sorted(cases)


def recipes():
    exact, unary, binary = [], [], []
    for name in BUDGETS:
        for index, values in enumerate(inputs(name)):
            handled, output = special(name, values)
            base = dict(id=f'inverse_angles_{name}_{index:04d}', identity=f'std::math::{name}',
                        inputs=[f'{v:016x}' for v in values], policy='qualified', budget=4)
            if handled:
                exact.append({**base, 'expected': '7ff8000000000000' if output is None else f'{output:016x}',
                              'policy': 'nan' if output is None else 'bits', 'budget': 0,
                              'provenance': 'binary64-definition'})
            else:
                (binary if name == 'atan2' else unary).append({**base, 'operation': name})
    return exact, unary, binary


def range_failures(cases, observations):
    failures = dict.fromkeys(BUDGETS, 0)
    for case, actual in zip(cases, observations):
        bits = int(actual, 16)
        if category(bits) == 'nan':
            continue  # The independent classifier rejects unexpected NaNs.
        name = case['identity'].split('::')[-1]
        lower, upper = (0, PI) if name == 'acos' else (SIGN | HALF, HALF)
        if name == 'atan2':
            lower, upper = SIGN | PI, PI
        outside = not ordered(lower) <= ordered(bits) <= ordered(upper)
        wrong_sign = name == 'atan2' and (bits ^ int(case['inputs'][0], 16)) & SIGN != 0
        failures[name] += int(outside or wrong_sign)
    return failures


def records(corpus):
    identities = {f'std::math::{name}' for name in BUDGETS}
    return [r for r in corpus['records'] if r['identity'] in identities]


def consumer_text(corpus):
    cases = records(corpus)
    indices = {name: index for index, name in enumerate(BUDGETS)}
    lines = [f'inverse-angles-reference-v1|{len(cases)}']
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
             'static const struct InverseAnglesCase { unsigned operation; double (*unary)(double); double (*binary)(double, double); uint64_t first, second, expected; unsigned budget; int nan; } inverse_angles_cases[] = {']
    for case in records(corpus):
        name = case['identity'].split('::')[-1]
        functions = f'ska_rt_math_{name}, NULL' if name != 'atan2' else f'NULL, ska_rt_math_{name}'
        values = case['inputs'] + ['0000000000000000'] if name != 'atan2' else case['inputs']
        lines.append(f'    {{ {list(BUDGETS).index(name)}, {functions}, UINT64_C(0x{values[0]}), UINT64_C(0x{values[1]}), '
                     f'UINT64_C(0x{case["expected"]}), {case["budget"]}, {int(case["policy"] == "nan")} }},')
    return '\n'.join(lines + ['};', ''])


def write_consumers(corpus):
    (ROOT.parents[1] / 'standard_math/inverse_angles_input.txt').write_text(consumer_text(corpus))
    (ROOT.parents[2] / 'runtime/inverse_angles_reference_cases.h').write_text(c_header(corpus))
