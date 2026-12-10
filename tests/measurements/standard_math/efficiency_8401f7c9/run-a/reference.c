#include <math.h>
#include <stdint.h>
#include <string.h>
static double from_bits(uint64_t u) { double x; memcpy(&x, &u, 8); return x; }
static uint64_t to_bits(double x) { uint64_t u; memcpy(&u, &x, 8); return u; }
struct Pair { double sine, cosine; };
__attribute__((noinline)) static struct Pair paired(double x) {
    struct Pair p = { sin(x), cos(x) }; return p;
}
__attribute__((noinline)) static double integer_power(double base, int64_t exponent) {
    if (exponent == 0) return 1.0;
    uint64_t magnitude = (uint64_t)exponent; double factor = base;
    if (exponent < 0) { magnitude = UINT64_C(0) - magnitude; factor = 1.0 / base; }
    double accumulator = 1.0;
    while (magnitude != 0) {
        if (magnitude & 1) accumulator = accumulator * factor;
        magnitude >>= 1;
        if (magnitude != 0) factor = factor * factor;
    }
    return accumulator;
}

uint64_t reference_baseline(int64_t iterations, uint64_t seed) {
    uint64_t state = seed, checksum = seed;
    for (int64_t index = 0; index < iterations; ++index) {
        state = state * UINT64_C(6364136223846793005) + UINT64_C(1442695040888963407);
        double x = from_bits(seed ^ (state & UINT64_C(0x000fffffffffffff)));
        checksum = (checksum * UINT64_C(33)) ^ (to_bits(x));
    }
    return checksum;
}

uint64_t reference_cheap(int64_t iterations, uint64_t seed) {
    uint64_t state = seed, checksum = seed;
    for (int64_t index = 0; index < iterations; ++index) {
        state = state * UINT64_C(6364136223846793005) + UINT64_C(1442695040888963407);
        double x = from_bits(seed ^ (state & UINT64_C(0x000fffffffffffff)));
        double sign = signbit(x) ? -1.0 : 1.0;
        double value = copysign(sqrt(fabs(x)), sign);
        if (!isfinite(x)) value = x;
        checksum = (checksum * UINT64_C(33)) ^ (to_bits(value));
    }
    return checksum;
}

uint64_t reference_sin_direct(int64_t iterations, uint64_t seed) {
    uint64_t state = seed, checksum = seed;
    for (int64_t index = 0; index < iterations; ++index) {
        state = state * UINT64_C(6364136223846793005) + UINT64_C(1442695040888963407);
        double x = from_bits(seed ^ (state & UINT64_C(0x000fffffffffffff)));
        checksum = (checksum * UINT64_C(33)) ^ (to_bits(sin(x)));
    }
    return checksum;
}

uint64_t reference_sin_indirect(int64_t iterations, uint64_t seed) {
    uint64_t state = seed, checksum = seed;
    double (*operation)(double) = (seed & 1) ? cos : sin;
    for (int64_t index = 0; index < iterations; ++index) {
        state = state * UINT64_C(6364136223846793005) + UINT64_C(1442695040888963407);
        double x = from_bits(seed ^ (state & UINT64_C(0x000fffffffffffff)));
        checksum = (checksum * UINT64_C(33)) ^ (to_bits(operation(x)));
    }
    return checksum;
}

uint64_t reference_sin_chain(int64_t iterations, uint64_t seed) {
    uint64_t checksum = seed;
    double x = from_bits(seed);
    for (int64_t index = 0; index < iterations; ++index) {
        x = sin(x);
        checksum = (checksum * UINT64_C(33)) ^ (to_bits(x));
    }
    return checksum;
}

uint64_t reference_pair(int64_t iterations, uint64_t seed) {
    uint64_t state = seed, checksum = seed;
    for (int64_t index = 0; index < iterations; ++index) {
        state = state * UINT64_C(6364136223846793005) + UINT64_C(1442695040888963407);
        double x = from_bits(seed ^ (state & UINT64_C(0x000fffffffffffff)));
        struct Pair value = paired(x);
        checksum = (checksum * UINT64_C(33)) ^ (to_bits(value.sine) ^ to_bits(value.cosine));
    }
    return checksum;
}

uint64_t reference_mixed(int64_t iterations, uint64_t seed) {
    uint64_t state = seed, checksum = seed;
    for (int64_t index = 0; index < iterations; ++index) {
        state = state * UINT64_C(6364136223846793005) + UINT64_C(1442695040888963407);
        double x = from_bits(seed ^ (state & UINT64_C(0x000fffffffffffff)));
        checksum = (checksum * UINT64_C(33)) ^ (to_bits(fma(sin(x), cos(x), hypot(x, sqrt(fabs(x))))));
    }
    return checksum;
}

uint64_t reference_powi(int64_t iterations, uint64_t seed) {
    uint64_t state = seed, checksum = seed;
    for (int64_t index = 0; index < iterations; ++index) {
        state = state * UINT64_C(6364136223846793005) + UINT64_C(1442695040888963407);
        double x = from_bits(seed ^ (state & UINT64_C(0x000fffffffffffff)));
        checksum = (checksum * UINT64_C(33)) ^ (to_bits(integer_power(x, (int64_t)(seed & 7) - 3)));
    }
    return checksum;
}

