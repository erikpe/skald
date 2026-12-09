"""Binary decomposition and scaling from exact rational arithmetic."""
from pathlib import Path
from exact_binary64 import SIGN, FRACTION, decode, encode_exact, round_nearest, power

ROOT = Path(__file__).parent
INFINITY = 0x7ff0000000000000
MIN_I64, MAX_I64 = -(1 << 63), (1 << 63) - 1


def floor_log2(value):
    value = abs(value)
    exponent = value.numerator.bit_length() - value.denominator.bit_length()
    return exponent - (value < power(exponent))


def decompose(bits):
    magnitude = bits & (SIGN - 1)
    if magnitude >= INFINITY or magnitude == 0:
        return (None if magnitude > INFINITY else bits), 0
    value = decode(bits)
    exponent = floor_log2(value) + 1
    return encode_exact(value / power(exponent)), exponent


def scale(bits, exponent):
    magnitude = bits & (SIGN - 1)
    if magnitude >= INFINITY or magnitude == 0:
        return None if magnitude > INFINITY else bits
    value = decode(bits)
    # Check the result's exact magnitude, not a narrowed exponent or a native
    # power. This also keeps full-width exponent fixtures cheap to regenerate.
    result_exponent = floor_log2(value) + exponent
    if result_exponent >= 1024:
        return (bits & SIGN) | INFINITY
    if result_exponent < -1075:
        return bits & SIGN
    return round_nearest(value * power(exponent))


def sample_inputs():
    values = [0, 1, 2, 3, 5, FRACTION, 0x0010000000000000,
              0x0010000000000001, 0x3fefffffffffffff, 0x3ff0000000000000,
              0x3ff0000000000001, 0x7fefffffffffffff, INFINITY,
              0x7ff0000000000001, 0x7ff8000000000042]
    return sorted({v | sign for v in values for sign in (0, SIGN)})


def sample_scalings():
    exponents = [MIN_I64, MAX_I64, -2099, -2098, -1075, -1, 0, 1, 1024, 2098, 2099]
    pairs = {(bits, exponent) for bits in sample_inputs() for exponent in exponents}
    # Specific final-rounding ties and normal/subnormal boundary carries.
    for bits, exponent in [(3, -1), (5, -1), (7, -1), (1, -1),
                           (0x0010000000000001, -1), (0x001fffffffffffff, -1),
                           (1, 1074), (0x7fefffffffffffff, -2098)]:
        pairs.add((bits, exponent))
        pairs.add((bits | SIGN, exponent))
    return sorted(pairs)


def decomposition_inputs():
    values = set(sample_inputs())
    for exponent in range(1, 2047):
        for fraction in (0, 1, FRACTION):
            for sign in (0, SIGN):
                values.add(sign | (exponent << 52) | fraction)
    for bit in range(52):
        for fraction in ((1 << bit) - 1, 1 << bit, (1 << bit) + 1):
            values.add(fraction)
            values.add(fraction | SIGN)
    state = 1010
    for _ in range(512):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        values.add(state)
    return sorted(values)


def scaling_inputs():
    pairs = set(sample_scalings())
    for exponent in range(-1076, 1026):
        for sign in (0, SIGN):
            pairs.add((sign | 0x3ff0000000000001, exponent))
    for exponent in range(1, 2047):
        for fraction in (1, FRACTION):
            for sign in (0, SIGN):
                pairs.add((sign | (exponent << 52) | fraction, -exponent))
    # Recomposition spans all decomposition transitions, not only ordinary 1.x.
    for bits in decomposition_inputs():
        significand, exponent = decompose(bits)
        if significand is not None:
            pairs.add((significand, exponent))
    return sorted(pairs)


def records():
    result = []
    for index, bits in enumerate(sample_inputs()):
        significand, exponent = decompose(bits)
        result.append(dict(id=f'decompose_{index:03d}', identity='std::math::split_exponent',
            inputs=[f'{bits:016x}'], expected=dict(significand='7ff8000000000000' if significand is None else f'{significand:016x}', exponent=exponent),
            policy='exact', budget=0, provenance='binary64-definition'))
    for index, (bits, exponent) in enumerate(sample_scalings()):
        output = scale(bits, exponent)
        result.append(dict(id=f'scale_{index:03d}', identity='std::math::scale_pow2',
            inputs=[f'{bits:016x}', exponent], expected='7ff8000000000000' if output is None else f'{output:016x}',
            policy='nan' if output is None else 'bits', budget=0, provenance='binary64-definition'))
    return result


def decomposition_text():
    inputs = decomposition_inputs()
    lines = [f'decomposition-reference-v1|{len(inputs)}']
    for bits in inputs:
        significand, exponent = decompose(bits)
        lines.append(f'{bits}|{"nan" if significand is None else significand}|{exponent}')
    return '\n'.join(lines) + '\n'


def scaling_text():
    inputs = scaling_inputs()
    lines = [f'scaling-reference-v1|{len(inputs)}']
    for bits, exponent in inputs:
        output = scale(bits, exponent)
        lines.append(f'{bits}|{exponent}|{"nan" if output is None else output}')
    return '\n'.join(lines) + '\n'


def c_header():
    lines = ['/* Generated by the independent rational scaling oracle; see its README. */',
             'static const struct ScalingCase { uint64_t bits; int64_t exponent; uint64_t expected; int nan; } scaling_cases[] = {']
    for bits, exponent in sample_scalings():
        output = scale(bits, exponent)
        integer = 'INT64_MIN' if exponent == MIN_I64 else f'INT64_C({exponent})'
        lines.append(f'    {{ UINT64_C(0x{bits:016x}), {integer}, UINT64_C(0x{0 if output is None else output:016x}), {int(output is None)} }},')
    return '\n'.join(lines + ['};', ''])


def write_consumers():
    (ROOT.parents[1] / 'standard_math/decomposition_input.txt').write_text(decomposition_text())
    (ROOT.parents[1] / 'standard_math/scaling_input.txt').write_text(scaling_text())
    (ROOT.parents[2] / 'runtime/scaling_reference_cases.h').write_text(c_header())


if __name__ == '__main__':
    write_consumers()
