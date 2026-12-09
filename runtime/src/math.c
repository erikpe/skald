#include "skald_math.h"
#include <math.h>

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
