# BigInt Measurements and Reference Validation

This is the non-gating measurement protocol for `std::bigint::BigInt`. The
[library contract](../language/BIGINT.md) owns semantics and asymptotic bounds;
these observations characterize one machine and compiler snapshot.

## Reproduction

```sh
make bigint-reference-check
make golden-filter GOLDEN_FILTER='standard_bigint/**'
make measurement-support-test
make bigint-benchmark
```

The Makefile builds the runtime and optimized assertion-enabled tools for the
benchmark. To reproduce the retained five-sample report explicitly, after
`make runtime golden-tools`:

```sh
python3 scripts/measure_bigint.py --compiler target/golden/skac \
  --compiler-profile golden --warmups 1 --repeats 5 \
  --output tests/measurements/bigint/measurement.json
```

The permanent [worker](../../tests/benchmarks/bigint/operations.ska) and
[collector](../../scripts/measure_bigint.py) need Python 3.10+ and Linux for
optional host identification. The worker itself uses only the Skald library.
Generated input files, executable, assembly, and full JSON report are retained
in a unique ignored `build/measurements/bigint/run-*` directory. The checked-in
[report](../../tests/measurements/bigint/measurement.json) retains raw samples,
all workload counts/checksums/input hashes, CPU/platform/toolchain details,
compiler/runtime/source/artifact identities, flags, and allocation-call findings.
Its repository dirty flag is true because the new measurement/test files had
not yet been committed; source hashes pin the measured content.
That capture predates the optional-return verifier correction: the measured
parser used named locals before returning produced BigInt values as optionals.
The current parser returns those values directly. Retain the report as a
historical baseline and capture fresh source identities when comparing changes.
The current division correction loop also uses its short-circuit comparison
condition directly following the generic-lookahead correction; the measured
version expressed the same guarded comparison with named intermediates and a
loop-body break.

## Protocol and limits

Each child first reads the same two decimal inputs and parses both. The timed
batch then invokes its selected operation repeatedly. Copy passes an owning
BigInt argument and returns an owning value; negation borrows its operand.
Checksums use result bit lengths (text length for formatting), not O(n) hashes
that would obscure copy scaling. Every run, including warmups, must match the
Python checksum and produce no stderr.

For each measured child a separate zero-iteration child executes the same mode
and setup. Order alternates between baseline-first and batch-first by sample.
One warmup pair precedes five measured pairs. The estimate in the tables is:

`(median(batch wall ms) - median(zero-iteration wall ms)) * 1000 / iterations`

Both medians and all samples remain in the report. This estimate includes
loop/call/result-observation costs and assumes setup costs are approximately
additive. It is not an in-process cycle counter or a confidence interval;
negative/noisy differences must not be clamped away. Startup, file I/O, parsing
setup, allocation reuse by the OS, scheduling, and clock/power behavior can
interact. The machine was not CPU-pinned or frequency-locked. Baselines are
particularly material for large division and copy inputs, so use the batch
and baseline dispersions when interpreting differences. No timing threshold
is part of correctness tests or `make check`.

Compilation uses `--mir-optimization default --omit-runtime-trace`, default
x86-64 SysV target, and a `golden`-profile host compiler. Omitting panic traces
changes instrumentation overhead, not integer semantics. This is one target
and profile, not a cross-target performance claim.

Decimal inputs are `9*10^(digits-1)+1`, with 17 as the setup-only second input.
For N-limb arithmetic, `a = 2^(32*N)-19`, and the balanced multiplier/divisor
is `b = 2^(32*N-1)+17`. Balanced division uses `(a*b+7)/b`, exercising a 2N by N
shape; fixed small divisors are `2^63+17` (two limbs) and 10^9 (one limb).
The inputs deliberately avoid zero and unit fast paths. Copy/negation use
1/32/512-limb `a`. These are explicit representative shapes, not a random
performance survey. Iteration counts are chosen to amortize setup and are
recorded per row; the largest balanced cases have short batches and should not
be used for fine-grained comparisons.

## Retained observations

Host: AMD Ryzen 7 7800X3D 8-Core Processor; x86_64, WSL2 Linux.
Toolchain: `rustc 1.97.1 (8bab26f4f 2026-07-14)`, `cc (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0`,
`skac 0.0.0`. Runtime C flags:
`-O2 -std=c11 -Wall -Wextra -Werror -Iinclude`.

Baseline-adjusted microseconds per operation:

| Decimal digits | Parse | Format |
| --- | ---: | ---: |
| 100 | 4.978 | 4.653 |
| 1,000 | 159.861 | 112.270 |
| 10,000 | 12560.483 | 7326.204 |

| N limbs | Multiply N×N | Multiply N×2 | Divide 2N/N | Divide N/2 | Divide N/1 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 32 | 32.770 | 3.151 | 17.296 | 4.527 | 1.102 |
| 128 | 509.216 | 11.864 | 191.620 | 17.275 | 3.278 |
| 512 | 8036.804 | 45.966 | 2695.322 | 67.675 | 12.577 |

| Limbs | Copy | Negation |
| --- | ---: | ---: |
| 1 | 0.147 | 0.147 |
| 32 | 0.141 | 0.148 |
| 512 | 0.143 | 0.146 |

Copy/negation observations are flat across these sizes, consistent with shared
immutable backing and O(1) descriptor operations. Balanced multiplication grows
roughly sixteenfold when limb count grows fourfold, consistent with schoolbook
multiplication; fixed-small-operand multiplication/division grows approximately
linearly. Conversion and balanced division trends are consistent with their
quadratic worst-case work. These are consistency observations, not proofs or
benchmarks against another bigint implementation. Large balanced multiplication
is already material at 512 limbs; profile representative applications before
choosing a more complex algorithm.

## Ownership and allocation inspection

The report records direct allocation-related call sites inside selected native
source bodies, using exact `.type`/`.size` function boundaries. Collector tests
check that helper bodies cannot leak into a neighboring function's counts and
that missing source bodies are reported as failures. These are static call-site
observations, not dynamic allocation totals or automatic loop proofs.

Source and emitted control flow were reviewed together:

- At capture time, BigInt used a three-field shared descriptor, with synthesized
  copying and no new custom lifecycle. The owning worker's copy/return code
  secures/releases shared owners; it never duplicates limb storage. Negation
  has no allocation-related call; its private constructor only retains backing.
  BigInt now also has a lazily populated hash cache; this later change is not
  included in the retained measurements.
- Addition, subtraction, and multiplication each obtain one checked result
  buffer before their digit loops. Their loops use scalar intermediates and
  writes into that buffer. Zero/unit fast paths retain existing values.
- Normalized division obtains its normalized dividend/divisor and quotient
  buffers before the quotient loop. Subtract-product and add-back allocate
  nothing; the dividend scratch is published as the remainder.
- Parsing has one initial buffer allocation and calls geometric growth only
  when full. Growth allocates once and copies the logical prefix in one slice
  assignment. There is no per-digit BigInt construction or backing allocation.
- Formatting obtains magnitude scratch and a pre-sized decimal-chunk array
  before extraction. The shared in-place scalar division kernel allocates
  nothing. Output bytes are sized after extraction; `Str.from_bytes` makes the
  documented final immutable copy. No per-chunk strings are constructed.

The measurements did not identify a failure of the library's allocation or
complexity requirements. The [archived discoveries record](../archive/BIGINT_STANDARD_LIBRARY_DISCOVERIES.md)
documents the compiler fixes found while delivering the library.

## Correctness evidence

The [test inventory](../../tests/golden/standard_bigint/README.md) defines the
versioned Python oracle schema, seed, regeneration/check commands, tested
integer ranges, and collection/lifecycle matrix. The committed corpus requires
no Python during normal goldens. Regeneration is a separate Makefile check;
Python helper unit tests run under `make measurement-support-test`. Neither
these benchmarks nor a finite reference corpus establish correctness for all
arbitrary-size inputs. The documented radix/carry/borrow proofs and existing
edge-case tests remain necessary alongside differential testing.
