"""Exact rational oracle for binary64 rounding; no host floating arithmetic."""
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).parent
SIGN = 1 << 63
FRACTION = (1 << 52) - 1
OPERATIONS = ('floor', 'ceil', 'trunc', 'round_ties_even', 'round_ties_away', 'fract')


def power(exponent):
    return Fraction(1 << exponent) if exponent >= 0 else Fraction(1, 1 << -exponent)


def decode(bits):
    exponent = (bits >> 52) & 2047
    fraction = bits & FRACTION
    if exponent == 2047:
        return None
    magnitude = (fraction if exponent == 0 else (1 << 52) + fraction)
    value = magnitude * power(-1074 if exponent == 0 else exponent - 1075)
    return -value if bits & SIGN else value


def encode_exact(value, negative_zero=False):
    """Encode a representable rational, rejecting any need for rounding."""
    sign = SIGN if value < 0 or value == 0 and negative_zero else 0
    value = abs(value)
    if not value:
        return sign
    exponent = value.numerator.bit_length() - value.denominator.bit_length()
    if value < power(exponent):
        exponent -= 1
    significand = value / power(max(exponent, -1022) - 52)
    if significand.denominator != 1 or exponent > 1023:
        raise ValueError('oracle result is not exactly representable')
    significand = significand.numerator
    if exponent < -1022:
        return sign | significand
    return sign | ((exponent + 1023) << 52) | (significand - (1 << 52))


def expected(bits):
    value = decode(bits)
    if value is None:
        nan = bits & FRACTION != 0
        return [None if nan else bits] * 5 + [None]
    magnitude = abs(value)
    integer, remainder = divmod(magnitude.numerator, magnitude.denominator)
    direction = -1 if bits & SIGN else 1
    trunc = direction * integer
    twice = remainder * 2
    even = direction * (integer + (twice > magnitude.denominator or
                                   twice == magnitude.denominator and integer % 2 == 1))
    away = direction * (integer + (twice >= magnitude.denominator))
    results = [value.numerator // value.denominator,
               -(-value.numerator // value.denominator), trunc, even, away, value - trunc]
    return [encode_exact(Fraction(result), bool(bits & SIGN)) for result in results]


def boundary_inputs():
    # Halfway neighbors and carry boundaries, with both signs. The rational
    # definition supplies expectations independently of the compiler's bit mask.
    positive = {0, 1, FRACTION, 1 << 52, 0x7fefffffffffffff,
                0x7ff0000000000000, 0x7ff0000000000001, 0x7ff8000000000042}
    for value in [Fraction(n, 2) for n in range(1, 18)] + [Fraction(1 << 51), Fraction(1 << 52)]:
        center = encode_exact(value)
        positive.update((center - 1, center, center + 1))
    return sorted(positive | {value | SIGN for value in positive})


def sweep_inputs():
    values = set(boundary_inputs())
    # Every exponent field, both signs, with zero and maximal trailing bits.
    for exponent in range(2048):
        for fraction in (0, FRACTION):
            value = (exponent << 52) | fraction
            values.update((value, value | SIGN))
    # Fixed integer recurrence broadens mantissa coverage reproducibly.
    state = 606
    for _ in range(512):
        state = (state * 6364136223846793005 + 1442695040888963407) & ((1 << 64) - 1)
        values.add(state)
    return sorted(values)


def sweep_text():
    inputs = sweep_inputs()
    lines = [f'rounding-reference-v1|{len(inputs)}']
    for bits in inputs:
        results = ['nan' if result is None else str(result) for result in expected(bits)]
        lines.append('|'.join([str(bits)] + results))
    return '\n'.join(lines) + '\n'


def records():
    result = []
    # Keep compact metadata samples in the general corpus; the retained sweep
    # carries the complete exponent/boundary/mantissa data without duplicating
    # thousands of JSON records in both the recipe and certified corpus.
    samples = [0, SIGN, 1, SIGN | 1, 0x3fdfffffffffffff, 0x3fe0000000000000,
               0x3fe0000000000001, 0xbfe0000000000000, 0x4004000000000000,
               0xc00c000000000000, 0x432fffffffffffff, 0x4330000000000000,
               0x7ff0000000000000, 0xfff0000000000000, 0x7ff8000000000042,
               0xfff0000000000001]
    for bits in sorted(samples):
        for name, output in zip(OPERATIONS, expected(bits)):
            result.append(dict(id=f'rounding_{name}_{bits:016x}', identity=f'std::math::{name}',
                inputs=[f'{bits:016x}'], expected='7ff8000000000000' if output is None else f'{output:016x}',
                policy='nan' if output is None else 'bits', budget=0, provenance='binary64-definition'))
    return result


def write_sweep():
    (ROOT.parents[1] / 'standard_math/rounding_input.txt').write_text(sweep_text())


if __name__ == '__main__':
    write_sweep()
