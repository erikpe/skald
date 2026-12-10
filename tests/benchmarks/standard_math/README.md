# Scalar math measurements

Run `make math-benchmark` from the repository root. This opt-in target builds the
runtime and compiler, compares consumed results with strict C, inspects native
code, then records repeated timings. The ordinary gate only replays retained
records through `make math-benchmark-check`; it never runs timing workloads.

`kernels.ska` and `reference.c` own matched dynamic kernels: a loop/checksum
baseline, cheap primitives, direct and indirect sine, a dependent sine chain,
inline sine/cosine results, mixed operations and specified integer power.
`inputs.json` fixes the seeds, iteration count and repeats. Each loop consumes
all result bits in an integer checksum. The input generator varies the fraction
while preserving the supplied sign/exponent. The retained finite inputs exercise
positive and negative values around ordinary magnitudes. They are throughput
inputs, not a numerical conformance corpus. All seeds select sine in the indirect
kernel and exponent -3 in the integer-power kernel; both selections remain
dynamic at compilation. The indirect path therefore has comparable work to the
direct path. The power case emphasizes overhead for a small exponent.

`driver.c` measures only the kernel using `CLOCK_MONOTONIC`, sets nearest/ties-even
rounding and prints the consumed checksum. Parsing, process startup and output
are outside the timing window. GNU linker wrapping counts Skald allocator calls,
with an allocating positive control in every executable; this does not count
libc/libm allocations. Zero-iteration runs expose timer/call overhead without
subtracting it from reported timings. C and both MIR profiles run in alternating
forward/reverse order. Untimed checksum agreement precedes measurements and is
checked again on every sample. Exact agreement here verifies matched workload
plumbing; the independent math reference corpus owns numerical qualification.

The measurement harness is `scripts/measure_standard_math.py`, with assembly and
record validation in `scripts/standard_math_measurements/`. Generated files go to
a unique ignored directory under `build/measurements/standard-math/`. For example:

```sh
make math-benchmark MATH_BENCHMARK_ARGS='--iterations 200000 --repeats 5'
make math-benchmark-check
```

This procedure supports the current Linux x86-64 SysV/GNU toolchain. A
benchmark-only assembly bridge renames the unused public `main` and adds aliases
to the eight integer-interface kernel bodies so the C timer can call them. It
preserves every kernel instruction. Original and bridged assembly are retained
and compared during replay. No production foreign-function interface or runtime
export is introduced. These kernels require no source static initialization;
the driver supplies the runtime ABI check. Source `main` only retains the kernels.

Timings omit runtime tracing to expose math and ordinary compiler costs. Separate
probes inspect all direct primitive/classification paths and all scalar runtime
adapters with tracing enabled and omitted in both profiles. Transitive inspection
includes both inline result constructors and their cleanup helpers. No broad
inliner, fast-math, vectorization, or host-specific ISA is required. Strict C
uses baseline x86-64, disabled contraction, scalar loops and explicit math calls;
its paired and integer-power helpers remain ordinary calls. Differences in the
aggregate ABI and cleanup machinery are part of the observed cost.

The [retained evidence](../../measurements/standard_math/README.md) records flags,
provenance, assembly, code sizes, call sites, allocation counts, checksums and raw
samples. Timing ratios are observations, never universal pass thresholds. Retain
only a report and its hashed inputs/assembly, not generated objects/executables.
