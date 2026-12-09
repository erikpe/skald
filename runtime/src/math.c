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

/* Independently nearest-rounded mathematical angles, not arithmetic on an
   already rounded pi. Hexadecimal literals specify the exact binary64 values. */
static const double math_pi = 0x1.921fb54442d18p+1;
static const double math_half_pi = 0x1.921fb54442d18p+0;
static const double math_quarter_pi = 0x1.921fb54442d18p-1;
static const double math_three_quarter_pi = 0x1.2d97c7f3321d2p+1;

double ska_rt_math_asin(double x) {
    if (isnan(x) || fabs(x) > 1.0) {
        return NAN;
    }
    if (x == 0.0) {
        return x;
    }
    if (fabs(x) == 1.0) {
        return copysign(math_half_pi, x);
    }
    return asin(x);
}

double ska_rt_math_acos(double x) {
    if (isnan(x) || fabs(x) > 1.0) {
        return NAN;
    }
    if (x == 1.0) {
        return 0.0;
    }
    if (x == -1.0) {
        return math_pi;
    }
    return acos(x);
}

double ska_rt_math_atan(double x) {
    if (isnan(x)) {
        return NAN;
    }
    if (x == 0.0) {
        return x;
    }
    if (isinf(x)) {
        return copysign(math_half_pi, x);
    }
    return atan(x);
}

double ska_rt_math_atan2(double y, double x) {
    if (isnan(y) || isnan(x)) {
        return NAN;
    }
    if (y == 0.0) {
        return signbit(x) ? copysign(math_pi, y) : y;
    }
    if (x == 0.0) {
        return copysign(math_half_pi, y);
    }
    if (isinf(y)) {
        double angle = math_half_pi;
        if (isinf(x)) {
            angle = signbit(x) ? math_three_quarter_pi : math_quarter_pi;
        }
        return copysign(angle, y);
    }
    if (isinf(x)) {
        return copysign(signbit(x) ? math_pi : 0.0, y);
    }
    return atan2(y, x);
}

/* Use the native stable algorithms for finite arguments, including tiny inputs
   and inverse inputs whose intermediate square would overflow. */
double ska_rt_math_sinh(double x) {
    if (isnan(x)) {
        return NAN;
    }
    if (x == 0.0 || isinf(x)) {
        return x;
    }
    return sinh(x);
}

double ska_rt_math_cosh(double x) {
    if (isnan(x)) {
        return NAN;
    }
    if (x == 0.0) {
        return 1.0;
    }
    if (isinf(x)) {
        return INFINITY;
    }
    return cosh(x);
}

double ska_rt_math_tanh(double x) {
    if (isnan(x)) {
        return NAN;
    }
    if (x == 0.0) {
        return x;
    }
    if (isinf(x)) {
        return copysign(1.0, x);
    }
    return tanh(x);
}

double ska_rt_math_asinh(double x) {
    if (isnan(x)) {
        return NAN;
    }
    if (x == 0.0 || isinf(x)) {
        return x;
    }
    return asinh(x);
}

double ska_rt_math_acosh(double x) {
    if (isnan(x) || x < 1.0) {
        return NAN;
    }
    if (x == 1.0) {
        return 0.0;
    }
    if (isinf(x)) {
        return INFINITY;
    }
    return acosh(x);
}

double ska_rt_math_atanh(double x) {
    if (isnan(x) || fabs(x) > 1.0) {
        return NAN;
    }
    if (x == 0.0) {
        return x;
    }
    if (fabs(x) == 1.0) {
        return copysign(INFINITY, x);
    }
    return atanh(x);
}

/* The complementary tail has its own native algorithm: subtracting erf from
   one would lose small positive results long before gradual underflow. */
double ska_rt_math_erf(double x) {
    if (isnan(x)) {
        return NAN;
    }
    if (x == 0.0) {
        return x;
    }
    if (isinf(x)) {
        return copysign(1.0, x);
    }
    return erf(x);
}

double ska_rt_math_erfc(double x) {
    if (isnan(x)) {
        return NAN;
    }
    if (x == 0.0) {
        return 1.0;
    }
    if (isinf(x)) {
        return signbit(x) ? 2.0 : 0.0;
    }
    /* First binary64 input whose mathematical erfc rounds to zero. Directed
       MPFR certificates for this input and its predecessor establish the
       boundary; erfc is decreasing. Some libm implementations retain the least
       subnormal past it because their tail calculation rounds twice. */
    if (x >= 0x1.b39dc41e48bfdp+4) {
        return 0.0;
    }
    return erfc(x);
}
