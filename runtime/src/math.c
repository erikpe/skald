#include "skald_math.h"
#include <math.h>
#include <string.h>

double ska_rt_math_fma(double x, double y, double z) {
    return fma(x, y, z);
}

double ska_rt_math_rem_trunc(double x, double y) {
    return fmod(x, y);
}

double ska_rt_math_remainder_nearest(double x, double y) {
    return remainder(x, y);
}

double ska_rt_math_scale_pow2(double x, int64_t exponent) {
    if (!isfinite(x) || x == 0.0) {
        return x;
    }
    /* Finite nonzero binary64 magnitudes lie in [2^-1074, 2^1024).
       Outside these conservative bounds every result is infinity or zero;
       inside them the exponent fits even a minimum-width C int. */
    if (exponent > 2098) {
        return copysign(INFINITY, x);
    }
    if (exponent < -2098) {
        return copysign(0.0, x);
    }
    return scalbn(x, (int)exponent);
}

double ska_rt_math_exp(double x) {
    return exp(x);
}

double ska_rt_math_exp2(double x) {
    return exp2(x);
}

double ska_rt_math_exp_m1(double x) {
    return expm1(x);
}

double ska_rt_math_ln(double x) {
    return log(x);
}

double ska_rt_math_log2(double x) {
    return log2(x);
}

double ska_rt_math_log10(double x) {
    return log10(x);
}

double ska_rt_math_ln_1p(double x) {
    return log1p(x);
}

double ska_rt_math_cbrt(double x) {
    if (x == 0.0 || isinf(x)) {
        return x;
    }
    return cbrt(x);
}

double ska_rt_math_hypot(double x, double y) {
    /* Infinity takes precedence over every NaN, including signaling encodings. */
    if (isinf(x) || isinf(y)) {
        return INFINITY;
    }
    if (isnan(x) || isnan(y)) {
        return NAN;
    }
    if (x == 0.0 && y == 0.0) {
        return 0.0;
    }
    return hypot(x, y);
}

enum IntegerParity { NOT_INTEGER, EVEN_INTEGER, ODD_INTEGER };

/* The caller has established a finite nonzero exponent. Inspecting its bits
   avoids lossy integer casts, including at and beyond the 2^53 parity boundary. */
static enum IntegerParity integer_parity(double exponent) {
    uint64_t bits;
    memcpy(&bits, &exponent, sizeof(bits));
    unsigned biased = (unsigned)((bits >> 52) & UINT64_C(0x7ff));
    if (biased < 1023) {
        return NOT_INTEGER;
    }
    if (biased >= 1076) {
        return EVEN_INTEGER;
    }
    unsigned shift = 1075 - biased; /* 0..52, before either shift below. */
    uint64_t significand = (bits & UINT64_C(0x000fffffffffffff)) | (UINT64_C(1) << 52);
    if ((significand & ((UINT64_C(1) << shift) - 1)) != 0) {
        return NOT_INTEGER;
    }
    return ((significand >> shift) & 1) != 0 ? ODD_INTEGER : EVEN_INTEGER;
}

double ska_rt_math_pow(double base, double exponent) {
    if (exponent == 0.0 || base == 1.0) {
        return 1.0;
    }
    if (base == -1.0 && isinf(exponent)) {
        return 1.0;
    }
    if (isnan(base) || isnan(exponent)) {
        return NAN;
    }
    double magnitude = fabs(base);
    if (isinf(exponent)) {
        return (magnitude > 1.0) == (exponent > 0.0) ? INFINITY : 0.0;
    }
    enum IntegerParity parity = signbit(base) ? integer_parity(exponent) : EVEN_INTEGER;
    int negative = signbit(base) && parity == ODD_INTEGER;
    if (base == 0.0 || isinf(base)) {
        int infinite = isinf(base) ? exponent > 0.0 : exponent < 0.0;
        return copysign(infinite ? INFINITY : 0.0, negative ? -1.0 : 1.0);
    }
    if (base < 0.0 && parity == NOT_INTEGER) {
        return NAN;
    }
    /* A positive native base leaves domain/parity decisions with this adapter
       and gives signed finite underflow/overflow the same explicit sign rule. */
    return copysign(pow(magnitude, exponent), negative ? -1.0 : 1.0);
}

double ska_rt_math_sin(double x) {
    if (x == 0.0) {
        return x;
    }
    if (!isfinite(x)) {
        return NAN;
    }
    return sin(x);
}

double ska_rt_math_cos(double x) {
    if (x == 0.0) {
        return 1.0;
    }
    if (!isfinite(x)) {
        return NAN;
    }
    return cos(x);
}

double ska_rt_math_tan(double x) {
    if (x == 0.0) {
        return x;
    }
    if (!isfinite(x)) {
        return NAN;
    }
    return tan(x);
}
