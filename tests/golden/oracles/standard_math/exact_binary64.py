"""Exact rational binary64 primitives for independent math reference tooling."""
from fractions import Fraction

SIGN = 1 << 63
FRACTION = (1 << 52) - 1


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

