#define _POSIX_C_SOURCE 200809L
#include "skald_runtime.h"
#include <errno.h>
#include <fenv.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef uint64_t (*Kernel)(int64_t, uint64_t);
#ifdef SKALD_KERNELS
#define KERNEL(name) bench_##name
#else
#define KERNEL(name) reference_##name
#endif
#define DECLARE(name) extern uint64_t KERNEL(name)(int64_t, uint64_t);
DECLARE(baseline) DECLARE(cheap) DECLARE(sin_direct) DECLARE(sin_indirect)
DECLARE(sin_chain) DECLARE(pair) DECLARE(mixed) DECLARE(powi)

static volatile uint64_t allocations;
static volatile uint64_t consumed;
extern void* __real_ska_rt_alloc(uint64_t);
void* __wrap_ska_rt_alloc(uint64_t size) {
    ++allocations;
    return __real_ska_rt_alloc(size);
}
static uint64_t now_ns(void) {
    struct timespec value;
    if (clock_gettime(CLOCK_MONOTONIC, &value) != 0) abort();
    return (uint64_t)value.tv_sec * UINT64_C(1000000000) + (uint64_t)value.tv_nsec;
}
int main(int argc, char** argv) {
    static const char* names[] = { "baseline", "cheap", "sin_direct", "sin_indirect", "sin_chain", "pair", "mixed", "powi" };
    static Kernel kernels[] = { KERNEL(baseline), KERNEL(cheap), KERNEL(sin_direct), KERNEL(sin_indirect), KERNEL(sin_chain), KERNEL(pair), KERNEL(mixed), KERNEL(powi) };
    if (argc != 4 || fesetround(FE_TONEAREST) != 0) return 2;
    SKALD_RUNTIME_ABI_MARKER();
    if (strcmp(argv[1], "allocation-control") == 0) {
        allocations = 0;
        void* pointer = ska_rt_alloc(8);
        ska_rt_free(pointer);
        if (allocations != 1) return 3;
        puts("1");
        return 0;
    }
    char* end;
    errno = 0;
    int64_t iterations = strtoll(argv[2], &end, 10);
    if (errno || *end || iterations < 0) return 2;
    errno = 0;
    uint64_t seed = strtoull(argv[3], &end, 16);
    if (errno || *end) return 2;
    for (size_t i = 0; i < sizeof(names) / sizeof(names[0]); ++i) {
        if (strcmp(argv[1], names[i]) != 0) continue;
        allocations = 0;
        uint64_t start = now_ns();
        uint64_t value = kernels[i](iterations, seed);
        uint64_t elapsed = now_ns() - start;
        uint64_t count = allocations;
        consumed = value;
        printf("%" PRIu64 "|%" PRIu64 "|%" PRIu64 "\n", value, elapsed, count);
        return 0;
    }
    return 2;
}
