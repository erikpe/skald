#include "skald_math.h"
#include <assert.h>
#include <stdint.h>
#include <string.h>
#include "math_reference_cases.h"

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
int main(void) {
    for (size_t i = 0; i < sizeof(fma_cases) / sizeof(fma_cases[0]); ++i) {
        const struct FmaCase* test = &fma_cases[i];
        uint64_t result = to_bits(ska_rt_math_fma(from_bits(test->x), from_bits(test->y), from_bits(test->z)));
        if (test->nan) {
            assert((result & UINT64_C(0x7fffffffffffffff)) > UINT64_C(0x7ff0000000000000));
        } else {
            assert(result == test->expected);
        }
    }
    /* Ordinary arithmetic remains a two-rounding operation. */
    volatile double x = from_bits(UINT64_C(0x3ff0000000000001));
    volatile double y = from_bits(UINT64_C(0x3feffffffffffffe));
    volatile double product = x * y;
    assert(to_bits(product - 1.0) == 0);
    assert(to_bits(ska_rt_math_fma(x, y, -1.0)) == UINT64_C(0xb970000000000000));
    return 0;
}
