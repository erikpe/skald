#ifndef SKALD_MATH_H
#define SKALD_MATH_H

/* Additive primitive math surface of runtime ABI version 9. */
#include <float.h>
#include "skald_runtime.h"

#if defined(__FAST_MATH__) || (defined(__FINITE_MATH_ONLY__) && __FINITE_MATH_ONLY__ > 0) || \
    defined(__NO_SIGNED_ZEROS__) || defined(__ASSOCIATIVE_MATH__) || defined(__RECIPROCAL_MATH__)
#error "Skald math requires strict floating-point compilation"
#endif
#if FLT_RADIX != 2 || DBL_MANT_DIG != 53 || DBL_MAX_EXP != 1024 || DBL_MIN_EXP != -1021
#error "Skald math requires IEEE-754 binary64 double"
#endif
_Static_assert(sizeof(double) == 8, "Skald math requires 64-bit double");

/* Round the exact product plus addend once; NaN encodings are unspecified. */
double ska_rt_math_fma(double x, double y, double z);

/* Exact remainders: quotient truncated toward zero, or nearest/ties-even. */
double ska_rt_math_rem_trunc(double x, double y);
double ska_rt_math_remainder_nearest(double x, double y);

/* Full-width exponent, mathematical scaling with one final rounding. */
double ska_rt_math_scale_pow2(double x, int64_t exponent);

/* Qualified exponential/logarithmic scalar surface. */
double ska_rt_math_exp(double x);
double ska_rt_math_exp2(double x);
double ska_rt_math_exp_m1(double x);
double ska_rt_math_ln(double x);
double ska_rt_math_log2(double x);
double ska_rt_math_log10(double x);
double ska_rt_math_ln_1p(double x);

/* Real root, scaled magnitude and ordered floating-power special cases. */
double ska_rt_math_cbrt(double x);
double ska_rt_math_hypot(double x, double y);
double ska_rt_math_pow(double base, double exponent);

/* Forward trigonometry; radians, full finite range reduction, no paired ABI. */
double ska_rt_math_sin(double x);
double ska_rt_math_cos(double x);
double ska_rt_math_tan(double x);

/* Principal inverse angles and ordered signed-zero/infinity branch cuts. */
double ska_rt_math_asin(double x);
double ska_rt_math_acos(double x);
double ska_rt_math_atan(double x);
double ska_rt_math_atan2(double y, double x);

/* Qualified real hyperbolic functions with explicit special cases. */
double ska_rt_math_sinh(double x);
double ska_rt_math_cosh(double x);
double ska_rt_math_tanh(double x);
double ska_rt_math_asinh(double x);
double ska_rt_math_acosh(double x);
double ska_rt_math_atanh(double x);

/* Error function and independently evaluated complementary tails. */
double ska_rt_math_erf(double x);
double ska_rt_math_erfc(double x);

#endif
