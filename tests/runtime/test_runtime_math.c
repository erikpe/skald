#include "skald_math.h"
#include <assert.h>
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <string.h>
#include "math_reference_cases.h"
#include "remainder_reference_cases.h"
#include "scaling_reference_cases.h"
#include "exp_log_reference_cases.h"
#include "roots_power_reference_cases.h"
#include "trigonometry_reference_cases.h"
#include "inverse_angles_reference_cases.h"
#include "hyperbolic_reference_cases.h"
#include "error_functions_reference_cases.h"

static double from_bits(uint64_t bits) {
    double value;
    memcpy(&value, &bits, sizeof(value));
    return value;
}
static uint64_t to_bits(double value) {
    uint64_t bits;
    memcpy(&bits, &value, sizeof(bits));
    return bits;
}
static void check_result(double actual, uint64_t expected, int nan) {
    uint64_t bits = to_bits(actual);
    if (nan) {
        assert((bits & UINT64_C(0x7fffffffffffffff)) > UINT64_C(0x7ff0000000000000));
    } else {
        assert(bits == expected);
    }
}
static void check_qualified_result(uint64_t actual, uint64_t expected, unsigned budget, int nan) {
    if (nan || budget == 0) {
        check_result(from_bits(actual), expected, nan);
        return;
    }
    uint64_t magnitude = expected & UINT64_C(0x7fffffffffffffff);
    if (magnitude == 0 || magnitude == UINT64_C(0x7ff0000000000000)) {
        assert(actual == expected);
        return;
    }
    uint64_t actual_magnitude = actual & UINT64_C(0x7fffffffffffffff);
    assert(actual_magnitude != 0 && actual_magnitude < UINT64_C(0x7ff0000000000000));
    assert((actual >> 63) == (expected >> 63));
    uint64_t distance = actual > expected ? actual - expected : expected - actual;
    assert(distance <= budget);
}
int main(int argc, char** argv) {
    int observe = argc == 2 && strcmp(argv[1], "--observe-exp-log") == 0;
    int observe_roots_power = argc == 2 && strcmp(argv[1], "--observe-roots-power") == 0;
    int observe_trigonometry = argc == 2 && strcmp(argv[1], "--observe-trigonometry") == 0;
    int observe_inverse_angles = argc == 2 && strcmp(argv[1], "--observe-inverse-angles") == 0;
    int observe_hyperbolic = argc == 2 && strcmp(argv[1], "--observe-hyperbolic") == 0;
    int observe_error_functions = argc == 2 && strcmp(argv[1], "--observe-error-functions") == 0;
    assert(argc == 1 || observe || observe_roots_power || observe_trigonometry || observe_inverse_angles || observe_hyperbolic || observe_error_functions);
    for (size_t i = 0; i < sizeof(fma_cases) / sizeof(fma_cases[0]); ++i) {
        const struct FmaCase* test = &fma_cases[i];
        check_result(ska_rt_math_fma(from_bits(test->x), from_bits(test->y), from_bits(test->z)),
                     test->expected, test->nan);
    }
    for (size_t i = 0; i < sizeof(remainder_cases) / sizeof(remainder_cases[0]); ++i) {
        const struct RemainderCase* test = &remainder_cases[i];
        double x = from_bits(test->x);
        double y = from_bits(test->y);
        check_result(ska_rt_math_rem_trunc(x, y), test->truncated, test->nan);
        check_result(ska_rt_math_remainder_nearest(x, y), test->nearest, test->nan);
    }
    for (size_t i = 0; i < sizeof(scaling_cases) / sizeof(scaling_cases[0]); ++i) {
        const struct ScalingCase* test = &scaling_cases[i];
        check_result(ska_rt_math_scale_pow2(from_bits(test->bits), test->exponent), test->expected, test->nan);
    }
    for (size_t i = 0; i < sizeof(exp_log_cases) / sizeof(exp_log_cases[0]); ++i) {
        const struct ExpLogCase* test = &exp_log_cases[i];
        uint64_t actual = to_bits(test->function(from_bits(test->input)));
        check_qualified_result(actual, test->expected, test->budget, test->nan);
        if (observe) { printf("%zu|%016" PRIx64 "\n", i, actual); }
    }
    for (size_t i = 0; i < sizeof(roots_power_cases) / sizeof(roots_power_cases[0]); ++i) {
        const struct RootsPowerCase* test = &roots_power_cases[i];
        double x = from_bits(test->x);
        double y = from_bits(test->y);
        uint64_t actual = to_bits(test->unary != NULL ? test->unary(x) : test->binary(x, y));
        check_qualified_result(actual, test->expected, test->budget, test->nan);
        if (observe_roots_power) { printf("%zu|%016" PRIx64 "\n", i, actual); }
    }
    for (size_t i = 0; i < sizeof(trigonometry_cases) / sizeof(trigonometry_cases[0]); ++i) {
        const struct TrigonometryCase* test = &trigonometry_cases[i];
        uint64_t actual = to_bits(test->function(from_bits(test->input)));
        check_qualified_result(actual, test->expected, test->budget, test->nan);
        if (observe_trigonometry) { printf("%zu|%016" PRIx64 "\n", i, actual); }
    }
    for (size_t i = 0; i < sizeof(inverse_angles_cases) / sizeof(inverse_angles_cases[0]); ++i) {
        const struct InverseAnglesCase* test = &inverse_angles_cases[i];
        double first = from_bits(test->first);
        double second = from_bits(test->second);
        double result = test->unary != NULL ? test->unary(first) : test->binary(first, second);
        uint64_t actual = to_bits(result);
        check_qualified_result(actual, test->expected, test->budget, test->nan);
        if (!test->nan) {
            double bound = from_bits(test->operation == 1 || test->operation == 3
                ? UINT64_C(0x400921fb54442d18) : UINT64_C(0x3ff921fb54442d18));
            assert(result <= bound && result >= (test->operation == 1 ? 0.0 : -bound));
            if (test->operation == 3) { assert((actual >> 63) == (test->first >> 63)); }
        }
        if (observe_inverse_angles) { printf("%zu|%016" PRIx64 "\n", i, actual); }
    }
    for (size_t i = 0; i < sizeof(hyperbolic_cases) / sizeof(hyperbolic_cases[0]); ++i) {
        const struct HyperbolicCase* test = &hyperbolic_cases[i];
        double result = test->function(from_bits(test->input));
        uint64_t actual = to_bits(result);
        check_qualified_result(actual, test->expected, test->budget, test->nan);
        if (!test->nan) {
            if (test->operation == HYPERBOLIC_COSH) { assert(result >= 1.0); }
            if (test->operation == HYPERBOLIC_TANH) { assert(result >= -1.0 && result <= 1.0); }
            if (test->operation == HYPERBOLIC_ACOSH) { assert(result >= 0.0); }
        }
        if (observe_hyperbolic) { printf("%zu|%016" PRIx64 "\n", i, actual); }
    }
    for (size_t i = 0; i < sizeof(error_functions_cases) / sizeof(error_functions_cases[0]); ++i) {
        const struct ErrorFunctionCase* test = &error_functions_cases[i];
        double result = test->function(from_bits(test->input));
        uint64_t actual = to_bits(result);
        check_qualified_result(actual, test->expected, test->budget, test->nan);
        if (!test->nan) {
            if (test->operation == ERROR_FUNCTION_ERF) { assert(result >= -1.0 && result <= 1.0); }
            if (test->operation == ERROR_FUNCTION_ERFC) { assert(result >= 0.0 && result <= 2.0); }
        }
        if (observe_error_functions) { printf("%zu|%016" PRIx64 "\n", i, actual); }
    }
    /* Ordinary arithmetic remains a two-rounding operation. */
    volatile double x = from_bits(UINT64_C(0x3ff0000000000001));
    volatile double y = from_bits(UINT64_C(0x3feffffffffffffe));
    volatile double product = x * y;
    assert(to_bits(product - 1.0) == 0);
    assert(to_bits(ska_rt_math_fma(x, y, -1.0)) == UINT64_C(0xb970000000000000));
    return 0;
}
