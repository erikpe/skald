# Scripts

Repository workflow scripts belong here when repeated build, golden-test, or
release tasks justify them. Core compiler behavior must remain available
through `skac`, and validation must remain available through the Makefile
rather than existing only in shell scripts. See the
[development workflow](../docs/development/README.md).

`golden.sh` builds `skac` and `skald-golden` with the repository's optimized
assertion-enabled `golden` profile, changes to the repository root, and
forwards every argument unchanged to the Rust golden runner. It is useful for
inspection and combinations of filters that do not need a dedicated Make
target:

```text
scripts/golden.sh --list --filter 'syntax/**'
scripts/golden.sh --exact 'primitive_strings/values::values::default::bytes_slices_and_concatenation' --show-output
scripts/golden.sh --filter 'declarations/**' --determinism compile
```

The Makefile remains authoritative for complete ordinary and full-determinism
validation through `make golden-test` and `make golden-determinism-test`.

`measure_panic_runtime_trace.py` performs the reproducible, non-gating
enabled-versus-omitted measurement documented in
[Panic Runtime Trace Performance](../docs/development/PANIC_RUNTIME_TRACE_PERFORMANCE.md).
The standard invocation builds its prerequisites and runs all four workload
profiles:

```text
make runtime-trace-benchmark
```

Call the script directly to change repeat counts, select workloads, or emit
JSON after building `skac` and the runtime. Generated measurement artifacts
remain in a unique run directory under the ignored
`build/measurements/panic-runtime-trace/` directory.
The checked backend reports text TLS references and instruction totals; exact
push/pop sequence counts are available only for the former direct emitter.

`measure_cleanup_baseline.py` is the cross-cutting measurement entry point for
cleanup work. It captures deterministic compiler and artifact facts separately
from compiler resource use and native timing across the reviewed compile and
native workload matrix:

```text
make cleanup-baseline
```

The report contract and comparison procedure are documented in
[Cleanup Measurement Baseline](../docs/development/CLEANUP_MEASUREMENTS.md).
The same entry point's `foundation` and `compare-foundation` modes implement
the [frozen architecture protocol](../docs/development/LOW_LEVEL_COMPILER_MEASUREMENTS.md).
`cleanup_measurements/` separates the shared workload/observation owners from
the manifest, paired collector, target metrics, provenance and comparison.
`measurement_support.py` owns the small shared subprocess, watchdog, unique
directory, alternating-order, timing-summary, hashing, and repository-identity
helpers. Every native benchmark report also records the selected runtime
archive and configuration-record paths, the archive SHA-256, and the
configuration format, compiler, archiver, and effective C flags. A runtime
selected with `SKALD_RUNTIME_ARCHIVE` must have its `build-config.txt` sibling;
this prevents measurements from silently using an artifact of unknown origin.
The helper's focused tests run through `make measurement-support-test`.

The retired placement-checking profiler's protocol and results remain documented
as historical evidence in
[Placement Checking Performance](../docs/development/PLACEMENT_CHECKING_PERFORMANCE.md).
Production allocation and checking now use the compiler's typed observation
interface rather than a test-only phase observer.

`verify_low_level_baseline.py` verifies the retained foundation evidence hashes,
build/manifest identities, full raw execution order and counts, untimed
observations/native output, deterministic artifacts, and replayed comparison.
It runs no timed processes. Its zero exit status establishes record integrity;
the printed comparison can still be inconclusive. Retention and exact invocation
are defined in the foundation measurement guide.

`measure_generic_vec.py` compiles the representative generic-vector growth,
copy, pop, and clear workload under `tests/benchmarks/generic_vec/`, then
reports assembly/executable size, compile time, and median native run time:

```sh
make generic-vec-benchmark
python3 scripts/measure_generic_vec.py --compiler target/golden/skac --json
```

It is a reproducible measurement procedure, not a timing correctness gate.
Artifacts remain in unique run directories under the ignored
`build/measurements/generic-vec/` directory. Child processes have watchdogs,
and timing output includes median absolute deviation.

`measure_range_loops.py` compiles matched `u8`, `u64`, and `i64` fused-range
and handwritten-`while` workloads, validates their checksums, records assembly
profiles and artifact sizes, and reports interleaved repeated median timings:

```sh
make range-loop-benchmark
python3 scripts/measure_range_loops.py --compiler target/golden/skac --json
```

The Make target enforces the documented maximum 10% range overhead. Timing is
deliberately outside `make check`; deterministic MIR and assembly-shape tests
are the correctness gates. Artifacts remain in unique run directories under
the ignored `build/measurements/range-loop/` directory. Paired variants
alternate order, child processes have watchdogs, and timing output includes
median absolute deviation.

`verify_register_allocation_pilot.py` verifies the retained RA09 register-
allocation pilot without executing timed work. It checks bundle hashes, build
and source attestations, reversed-order capture provenance, semantic and phase
parity, deterministic artifacts, allocation accounting, comparison replay,
and the immutable RA11 thresholds. The retained bundle and invocation are
owned by the low-level compiler measurement guide.

`verify_register_allocation_adoption.py` verifies the retained RA11 full-corpus
adoption decision without executing timed work. It replays raw event ordering
and comparison, requires exact policy/semantic/artifact/observation parity,
applies the immutable RA09 gates, classifies every allocator-path stack slot,
and reproduces the recorded go decision. The retained bundle and invocation
are owned by the same guide.

`generate_bigint_references.py` regenerates the versioned Python-integer oracle
consumed by the [bigint goldens](../tests/golden/standard_bigint/README.md).
`make bigint-reference-check` compares committed bytes without rewriting them;
ordinary goldens require no Python process.

`measure_bigint.py` measures batched conversion, multiplication/division, and
copy/negation with matched zero-iteration setup baselines, checked checksums,
artifact identities, and native allocation-call observations. Run
`make bigint-benchmark`; see [BigInt measurements](../docs/development/BIGINT_MEASUREMENTS.md)
for the exact protocol, retained data, and limitations. These scripts use the
existing measurement-support helpers and have no timing gates.

`measure_standard_math.py` owns opt-in strict C/Skald scalar math measurements
through `make math-benchmark`. Assembly inspection and offline replay live in
`standard_math_measurements/`; unit tests and retained-record replay run through
`make math-benchmark-check` (included in `make check`). See the
[owned benchmark procedure](../tests/benchmarks/standard_math/README.md) for
inputs, flags, the benchmark-only integer ABI bridge and measurement limits.
