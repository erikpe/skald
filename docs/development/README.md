# Development Workflow

Status: authoritative for contributor prerequisites, Makefile entry points,
supported Rust toolchains, and local/external validation. See
[Testing](TESTING.md) for test ownership and selection and
[Debugging the Compiler](DEBUGGING.md) for inspection workflows.
The reproducible enabled-versus-omitted trace measurement is documented in
[Panic Runtime Trace Performance](PANIC_RUNTIME_TRACE_PERFORMANCE.md).
The fused-range acceptance measurement is documented in
[Tight Range-Loop Performance](RANGE_LOOP_PERFORMANCE.md).
The opt-in structural opportunity census is documented in
[Local final-MIR redundancy measurement](MIR_REDUNDANCY_MEASUREMENT.md).
The cross-cutting compiler and native baseline is documented in
[Cleanup Measurement Baseline](CLEANUP_MEASUREMENTS.md).
The frozen paired low-level architecture protocol is documented in
[Low-Level Compiler Foundation Measurements](LOW_LEVEL_COMPILER_MEASUREMENTS.md).
The evidence and decision record for proof-snapshot local constant reuse is
documented in
[MIR Analysis Reuse Measurements](MIR_ANALYSIS_REUSE_MEASUREMENTS.md).
The native-pipeline phase baseline and placement scalability protocol are
documented in
[Placement Checking Performance](PLACEMENT_CHECKING_PERFORMANCE.md).

## Prerequisites

Skald development currently requires:

- Linux;
- rustup and the repository-selected stable Rust toolchain;
- the rustfmt and Clippy components selected by `rust-toolchain.toml`;
- GNU Make;
- a C11 compiler driver; and
- a static archiver.

The optional performance benchmarks additionally require Python 3; neither
normal builds nor repository validation use Python.

`skac` and the documentation checker have no direct third-party crate
dependencies. `skald-compiler` uses the exactly pinned `regalloc2` allocator
behind a private low-level adapter and depends on the internal `skald-binary64`
support crate, which isolates one exactly pinned `rustc_apfloat` dependency
behind a Skald-owned raw-bit facade. Each owning crate has a local
`THIRD_PARTY.md` recording the selected release and license. Neither dependency
is linked into generated Skald programs or their runtime. Repository tools are
the other narrow exception:
`skald-golden` uses maintained TOML and Serde crates to decode the versioned
golden-test schema and report precise field paths, Serde JSON for the machine
report, plus the narrowly scoped `nix` process/signal API to terminate complete
Linux child process groups without repository-owned unsafe code. The
`skald-mir-measure` tool reuses those already locked TOML, Serde, and JSON
dependencies. JUnit and human reports are rendered without another production
dependency.
Those dependencies and their complete transitive graph are recorded in
`Cargo.lock`. Tooling dependencies do not flow into `skac`, `skald-compiler`,
generated programs, or the runtime. The `skald-binary64` dependency flows into
the host compiler for source-literal evaluation, but never into generated
programs or the runtime. Native compilation and runtime tests require the host
C tools even when a change touches only Rust code.

## Planning and acceptance

A narrow demonstrated fix can use one bounded task with an owner, preserved
invariants, focused tests and the required repository gates. Cross-phase,
representation and substantial algorithm changes need a short written design
first: current behavior, desired endpoint, exclusions, alternatives, contract
changes and observable acceptance criteria. Resolve decisions before scheduling
implementation that depends on them.

Keep implementation tasks PR-sized and give each explicit exit criteria.
Record extra candidates in an indexed discoveries document instead of expanding
the active task. Passing tests establishes observed behavior; architectural
acceptance also requires checking ownership and extension obligations. Record
any deliberately narrowed outcome and the owner of deferred work. Current
plans and dependencies belong in the [roadmap index](../roadmaps/README.md).

## Makefile interface

The repository-root Makefile is the shared interface for contributor and
automated validation. Run:

```text
make help
```

for the current detailed command inventory. Focused targets are useful while
iterating; `make check` is the complete ordinary gate for the selected stable
toolchain. Its dependency graph is explicit: `static-check` combines
formatting, workspace checks, Clippy, and documentation validation, while
`test` combines every Rust workspace member's tests, end-to-end goldens, and
direct C runtime tests. Cargo discovers the Rust members from the workspace
manifest, while named package targets such as `make compiler-test` and
`make binary64-test` remain available for focused development. The bounded
robustness cases are part of the compiler suite; only the larger scheduled
robustness run and the minimum-supported-Rust check remain outside the ordinary
gate for less frequent external validation.

Commands should remain independently runnable through the Makefile. A helper
script may implement a repeated workflow, but it must not become the only way
to invoke a compiler or validation responsibility.

`make golden-test` builds `skac` and `skald-golden` with the optimized
assertion-enabled Cargo `golden` profile and runs the complete suite in the
default determinism-off mode. The profile retains debug assertions and
overflow checks while avoiding debug-codegen cost across hundreds of compiler
processes. Use `make golden-filter` or `make golden-exact` for common focused
runs; they use the same profile. `make golden-determinism-test` performs the
complete repeated-process audit with that profile. The extended
`make golden-release-test` target builds both tools with Cargo's unmodified
release profile and runs the complete suite once, covering the exact
release-profile configuration. It is part of `make check-long`. The long gate
uses the shared non-corpus portion of `make check`, then runs full determinism
and release compatibility; it does not first repeat the ordinary single-run
golden corpus. The
[`scripts/golden.sh`](../../scripts/README.md) convenience wrapper exposes the
runner's full filtering and reporting surface while preserving those Makefile
validation entry points.

`make runtime-trace-benchmark` builds the compiler and runtime, then compares
the default enabled trace policy with complete compile-time omission. It is a
measurement procedure, not a timing gate, and is intentionally excluded from
`make check`.

`make generic-vec-benchmark` similarly measures a representative generic
vector growth, structural-copy, pop, and clear workload. It reports compile,
native-runtime, and artifact-size observations without imposing a timing
threshold or joining `make check`.

`make range-loop-benchmark` compares immediate `u8`, `u64`, and `i64` ranges
with matched handwritten `while` loops and enforces the documented maximum
10% median range overhead. It remains outside `make check`; deterministic MIR,
assembly, and native-result tests are the ordinary correctness gates.

`make mir-redundancy-measure` validates and measures the reviewed versioned
corpus through the in-process compiler inspection boundary. It writes canonical
JSON below ignored `build/measurements/` and is intentionally excluded from
`make check`; it is evidence collection, not a correctness or timing gate.

`make cleanup-baseline` captures deterministic compiler/artifact facts and
separate operational compiler and native observations across the reviewed
cleanup workload matrix. It uses the `golden` compiler profile, unique run
directories, subprocess watchdogs, repeated artifact and semantic checks, and
paired native execution order. It remains outside both validation gates; see
[Cleanup Measurement Baseline](CLEANUP_MEASUREMENTS.md).

`make placement-checking-benchmark` measures the maintained recursive-optional,
array-lifecycle and small control witnesses in isolated compiler-test
processes. It separates placement production from independent checking,
records deterministic work dimensions and writes repeated timing/RSS reports
below ignored `build/measurements/placement-checking/`. It remains outside both
validation gates; see
[Placement Checking Performance](PLACEMENT_CHECKING_PERFORMANCE.md).

The [copy-capability materialization measurement record](COPY_CAPABILITY_MATERIALIZATION_MEASUREMENTS.md)
preserves structural reconstruction counts, exact lifecycle behavior, the
Gate 2 no-go decision, and the restored final state for completed cleanup
finding A17.

## Minimum supported Rust version

`Cargo.toml` is authoritative for `workspace.package.rust-version`, currently
Rust 1.85.0. The repository toolchain file intentionally selects stable for
ordinary work; minimum-version compilation is a separate local target:

```text
rustup toolchain install 1.85.0 --profile minimal
make msrv-check
```

`make msrv-check` reads the declared version from the workspace manifest and
checks every workspace target with the lockfile. It does not install a
toolchain or mutate contributor configuration. Run it whenever manifests,
the locked dependency graph, supported Rust syntax, or the toolchain contract
changes; it is also part of release or roadmap closeout when requested. In
particular, dependency updates must retain Rust-1.85-compatible transitive
releases in `Cargo.lock`.

## Change validation

During implementation, run the focused test or check that owns the changed
behavior. Before handing off a completed change, run `make check` and
`git diff --check`. Add `make msrv-check` under the conditions above. The
[driver guide](../compiler/DRIVER_AND_ARTIFACTS.md) documents compiler/toolchain
selection and artifact behavior; `make help` remains the command inventory.
For an interactive compiler run, `skac -v`, `-vv`, and `-vvv` add phase,
details, and trace reports on stderr without changing artifact or program
output. Use `--diagnostic-level error` independently when warnings would
obscure a focused failure.

Cargo writes under `target/`, and repository runtime, golden, and compiler
artifacts write under `build/`. Both directories are ignored and must not be
treated as source inputs or committed results.

## External automation

Existing external infrastructure runs `make check` regularly from clean
checkouts. The repository intentionally contains no CI job configuration: the
same Makefile targets are the reproducible local and external automation
boundary. New checks belong in an appropriate Makefile target and, when part
of the ordinary gate, in `make check`; they do not require a second
repository-only workflow.
