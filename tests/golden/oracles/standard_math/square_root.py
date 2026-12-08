"""Correctly rounded binary64 square root from exact integer midpoint tests."""
from math import isqrt
from pathlib import Path
from exact_binary64 import SIGN, FRACTION, decode, power

ROOT = Path(__file__).parent


def expected(bits):
    magnitude = bits & (SIGN - 1)
    if magnitude == 0:
        return bits
    if bits & SIGN or magnitude > 0x7ff0000000000000:
        return None
    if magnitude == 0x7ff0000000000000:
        return bits
    value = decode(bits)
    exponent = value.numerator.bit_length() - value.denominator.bit_length()
    if value < power(exponent):
        exponent -= 1
    root_exponent = exponent // 2
    # Every positive finite binary64 input has a normal finite square root.
    squared_significand = value * power(2 * (52 - root_exponent))
    numerator, denominator = squared_significand.numerator, squared_significand.denominator
    significand = isqrt(numerator // denominator)
    # Compare sqrt(n/d) to s+1/2 by squaring positive exact rationals.
    midpoint = denominator * (2 * significand + 1) ** 2
    rounded = significand + (4 * numerator > midpoint or
                             4 * numerator == midpoint and significand % 2 == 1)
    if rounded == 1 << 53:
        rounded >>= 1
        root_exponent += 1
    return ((root_exponent + 1023) << 52) | (rounded - (1 << 52))


def sample_inputs():
    return [0, SIGN, 1, SIGN | 1, FRACTION, 1 << 52,
            0x3fefffffffffffff, 0x3ff0000000000000, 0x3ff0000000000001,
            0x4000000000000000, 0x400fffffffffffff, 0x4010000000000000,
            0x4010000000000001, 0xbff0000000000000, 0x7fefffffffffffff,
            0x7ff0000000000000, 0xfff0000000000000, 0x7ff0000000000001,
            0xfff8000000000042]


def sweep_inputs():
    values = set(sample_inputs())
    for exponent in range(2048):
        for fraction in (0, 1, FRACTION):
            value = (exponent << 52) | fraction
            values.update((value, value | SIGN))
    # Neighbors of exact squares exercise rounding near binade transitions.
    from exact_binary64 import encode_exact
    from fractions import Fraction
    for n in range(1, 65):
        center = encode_exact(Fraction(n * n, 16))
        values.update((center - 1, center, center + 1))
    state = 707
    for _ in range(512):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        values.add(state)
    return sorted(values)


def records():
    records = []
    for bits in sorted(sample_inputs()):
        output = expected(bits)
        records.append(dict(id=f'square_root_{bits:016x}', identity='std::math::sqrt',
            inputs=[f'{bits:016x}'], expected='7ff8000000000000' if output is None else f'{output:016x}',
            policy='nan' if output is None else 'bits', budget=0, provenance='binary64-definition'))
    return records


def sweep_text():
    inputs = sweep_inputs()
    rows = [f'square-root-reference-v1|{len(inputs)}']
    for bits in inputs:
        output = expected(bits)
        rows.append(f'{bits}|{"nan" if output is None else output}')
    return '\n'.join(rows) + '\n'


def write_sweep():
    (ROOT.parents[1] / 'standard_math/square_root_input.txt').write_text(sweep_text())


if __name__ == '__main__':
    write_sweep()
