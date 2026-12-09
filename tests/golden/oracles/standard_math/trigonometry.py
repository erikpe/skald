"""Independent forward-angle, paired-component and one-multiply recipes."""
from fractions import Fraction
from exact_binary64 import SIGN, FRACTION, decode, encode_exact, round_nearest, power
from reference import ROOT

BUDGETS = {'sin': 4, 'cos': 4, 'tan': 4}
ONE, INFINITY = 0x3ff0000000000000, 0x7ff0000000000000
FACTORS = {
    'to_radians': dict(bits=0x3f91df46a2529d39, expression=['div', ['pi'], '4066800000000000']),
    'to_degrees': dict(bits=0x404ca5dc1a63c1f8, expression=['div', '4066800000000000', ['pi']]),
}


def inputs():
    values = {0, 1, 2, FRACTION, 0x0010000000000000, 0x0010000000000001,
              ONE - 1, ONE, ONE + 1, 0x7fefffffffffffff, INFINITY,
              INFINITY | 1, 0x7ff8000000000042}
    # Rounded angular constants are input selections, never exact roots/poles.
    for bits in (0x3fe921fb54442d18, 0x3ff921fb54442d18, 0x400921fb54442d18,
                 0x4012d97c7f3321d2, 0x401921fb54442d18):
        values.update(range(bits - 2, bits + 3))
    for exponent in range(1, 2047, 64):
        for fraction in (0, 1, FRACTION):
            values.add((exponent << 52) | fraction)
    for exponent in (1075, 1076, 1100, 1536, 1984, 2045, 2046):
        for fraction in (0, 1, FRACTION):
            values.add((exponent << 52) | fraction)
    for exponent in (-1074, -1022, -100, -54, -26, -10):
        values.add(encode_exact(power(exponent)))
    state = 1313
    for _ in range(64):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        values.add(state & (SIGN - 1))
    return sorted({bits | sign for bits in values for sign in (0, SIGN)})


def special(name, bits):
    magnitude = bits & (SIGN - 1)
    if magnitude >= INFINITY:
        return True, None
    if magnitude == 0:
        return True, ONE if name == 'cos' else bits
    return False, None


def conversion(name, bits):
    magnitude = bits & (SIGN - 1)
    if magnitude > INFINITY:
        return None
    if magnitude == 0 or magnitude == INFINITY:
        return bits
    return round_nearest(decode(bits) * decode(FACTORS[name]['bits']))


def recipes():
    exact, unary, paired = [], [], []
    values = inputs()
    for name in BUDGETS:
        for index, bits in enumerate(values):
            handled, output = special(name, bits)
            base = dict(id=f'trig_{name}_{index:04d}', identity=f'std::math::{name}',
                        inputs=[f'{bits:016x}'], policy='qualified', budget=4)
            if handled:
                exact.append({**base, 'expected': '7ff8000000000000' if output is None else f'{output:016x}',
                              'policy': 'nan' if output is None else 'bits', 'budget': 0,
                              'provenance': 'binary64-definition'})
            else:
                unary.append({**base, 'operation': name})
    for index, bits in enumerate(values):
        handled, sine = special('sin', bits)
        _, cosine = special('cos', bits)
        base = dict(id=f'trig_sin_cos_{index:04d}', identity='std::math::sin_cos',
                    inputs=[f'{bits:016x}'], policy='qualified', budget=4)
        if handled:
            exact.append({**base, 'expected': dict(sine='7ff8000000000000' if sine is None else f'{sine:016x}',
                                                  cosine='7ff8000000000000' if cosine is None else f'{cosine:016x}'),
                          'policy': 'exact', 'budget': 0, 'provenance': 'binary64-definition'})
        else:
            paired.append({**base, 'components': dict(sine=f'trig_sin_{index:04d}', cosine=f'trig_cos_{index:04d}')})
    for name in FACTORS:
        for index, bits in enumerate(values):
            output = conversion(name, bits)
            exact.append(dict(id=f'angle_{name}_{index:04d}', identity=f'std::math::{name}',
                inputs=[f'{bits:016x}'], expected='7ff8000000000000' if output is None else f'{output:016x}',
                policy='nan' if output is None else 'bits', budget=0, provenance='binary64-definition'))
    return exact, unary, paired


def scalar_records(corpus):
    return [r for r in corpus['records'] if r['identity'] in {f'std::math::{name}' for name in BUDGETS}]


def paired_records(corpus):
    return [r for r in corpus['records'] if r['identity'] == 'std::math::sin_cos']


def conversion_records(corpus):
    return [r for r in corpus['records'] if r['identity'] in {f'std::math::{name}' for name in FACTORS}]


def text_expected(bits, nan=False):
    return 'nan' if nan else str(int(bits, 16))


def scalar_text(corpus):
    cases = scalar_records(corpus)
    indices = {name: index for index, name in enumerate(BUDGETS)}
    lines = [f'trig-reference-v1|{len(cases)}']
    for case in cases:
        name = case['identity'].split('::')[-1]
        expected = text_expected(case['expected'], case['policy'] == 'nan')
        lines.append(f'{indices[name]}|{int(case["inputs"][0], 16)}|{expected}|{case["budget"]}')
    return '\n'.join(lines) + '\n'


def paired_text(corpus):
    cases = paired_records(corpus)
    lines = [f'sin-cos-reference-v1|{len(cases)}']
    for case in cases:
        expected = case['expected']
        fields = [text_expected(expected[field], int(expected[field], 16) & (SIGN - 1) > INFINITY)
                  for field in ('sine', 'cosine')]
        lines.append('|'.join([str(int(case['inputs'][0], 16)), *fields, str(case['budget'])]))
    return '\n'.join(lines) + '\n'


def conversion_text(corpus):
    cases = conversion_records(corpus)
    lines = [f'angle-conversion-reference-v1|{len(cases)}']
    for case in cases:
        index = 0 if case['identity'].endswith('to_radians') else 1
        lines.append(f'{index}|{int(case["inputs"][0], 16)}|{text_expected(case["expected"], case["policy"] == "nan")}|0')
    return '\n'.join(lines) + '\n'


def c_header(corpus):
    lines = ['/* Generated from independent MPFR/definition records; see the oracle README. */',
             'static const struct TrigonometryCase { double (*function)(double); uint64_t input, expected; unsigned budget; int nan; } trigonometry_cases[] = {']
    for case in scalar_records(corpus):
        name = case['identity'].split('::')[-1]
        lines.append(f'    {{ ska_rt_math_{name}, UINT64_C(0x{case["inputs"][0]}), '
                     f'UINT64_C(0x{case["expected"]}), {case["budget"]}, {int(case["policy"] == "nan")} }},')
    return '\n'.join(lines + ['};', ''])


def write_consumers(corpus):
    (ROOT.parents[1] / 'standard_math/trigonometry_input.txt').write_text(scalar_text(corpus))
    (ROOT.parents[1] / 'standard_math/sin_cos_input.txt').write_text(paired_text(corpus))
    (ROOT.parents[1] / 'standard_math/angle_conversion_input.txt').write_text(conversion_text(corpus))
    (ROOT.parents[2] / 'runtime/trigonometry_reference_cases.h').write_text(c_header(corpus))
