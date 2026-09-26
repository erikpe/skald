# Low-Level Compiler Foundation Measurements

Status: authoritative for the foundation collection/comparison protocol, the
durably retained pre-migration baseline at `9e3cebb1`, and the reviewed AD06R
adoption decision. The equivalent-build timing comparison remains
**inconclusive**; the later compatible AD06R pairs accept explicit transitional
costs for the now-adopted production pipeline. For a new comparison, preserve
the current production `skac` as the candidate binary and use its exact build
record; the legacy binary is only a historical baseline. Phase timing and
placement metrics are requested observations, not correctness thresholds. The
[completed preparation roadmap](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_ROADMAP.md) records
baseline qualification and durable evidence; the
[frozen phase design](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_DESIGN_PROPOSAL.md#foundation-measurement-and-adoption-policy)
owns adoption policy. The [generic cleanup harness](CLEANUP_MEASUREMENTS.md)
remains available for exploratory measurements.

## Frozen inputs

The [foundation manifest](../../tests/benchmarks/low_level_compiler/manifest.json)
has format/schema 1 and workload version 1. Its exact bytes are hashed and
copied into each capture. It defines 21 workloads, compiler/native arguments,
input roots, trace modes and independent expected native observations.

| Workloads | Purpose / fixed inputs |
| --- | --- |
| Four `compile/*` families | Small source, many modules/large CFG, many generic applications, nested ownership; unchanged from the cleanup corpus |
| `native/generic-vector-growth` | Existing 4096-element vector growth/copy/pop/clear kernel |
| Six `native/range-*` variants | Existing matched range/while loops for u8, u64 and i64, with tracing omitted |
| Eight `native/runtime-trace-*` variants | Existing recursion, tight-loop, allocation and representative golden, each with tracing enabled/omitted |
| Two `native/scalar-calls-*` variants | Runtime arguments `17 1000000`; scalar arithmetic, call, checked signed division/remainder and join; enabled/omitted tracing |

The scalar kernel prints `-993156\n`, independently computed with integer
floor division and `remainder = dividend - quotient * divisor`. The representative
operator golden uses its checked-in expected stdout file. All other native
workloads exit successfully with empty stdout; every native workload has empty
stderr. Every warmup and measured execution checks exact status/stdout/stderr
hashes against the manifest, so two compilers agreeing on a wrong result cannot
qualify evidence.

Both compiler builds use the optimized, assertion-enabled `golden` profile,
explicit `x86_64-sysv` target and default MIR optimization with no exclusions.
The manifest selects the trace mode for each workload. Minimum optimization and
broader ABI/correctness parity remain regression-suite obligations, documented
in the [migration coverage record](../archive/LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md).
This measurement manifest does not replace those suites.

## Prepare builds and host

Build both compilers and the shared runtime outside timing. Preserve each
binary and its build record: source commit, dirty state, Cargo profile, exact
rustc version, build command and binary hash. Normally use committed source and
the same Rust toolchain for both builds. For example, `make golden-tools runtime`
builds the ordinary golden tools/runtime before the current compiler is copied
to a preserved path. Use an isolated checkout to build a historical compiler;
do not overwrite a binary while a capture is running.

Compiler revisions are explicit caller attestations: the harness resolves the
provided Git commit and hashes the executable, but cannot recover its source
revision or build toolchain from binary bytes. `--build-toolchain` attests the
exact rustc version used for **both** builds, not the currently installed version
for an old binary. Mark dirty builds with `--compiler-dirty`/`--candidate-dirty`.
`--build-flags` records any shared extra Cargo/Rust flags; its empty default
attests that neither build used extra flags. Keep build commands/flags identical
apart from the implementation revision.
The collecting checkout revision/dirty state is recorded separately and is
never substituted for a preserved binary's revision. Retain the build records
with reviewed evidence.

Use the same controlled Linux host and CPU affinity for both paired runs.
Record governor/turbo policy, competing load and relevant conditions in
`--host-notes`. Pin an allowed CPU with `taskset -c CPU` if appropriate. The
harness records CPU model/affinity, governors, OS/kernel, Python version,
resolved C driver/assembler/linker, GNU size/time versions and binary hashes;
start/end load averages remain operational observations. Notes do not enforce
turbo or load control; the operator must keep those conditions stable.

Set `CC`, `SKALD_RUNTIME_ARCHIVE` and `SKALD_STDLIB_ROOT` explicitly if using
nondefault tools or input roots. The collector forces their resolved shared
values into both child environments, avoiding a historical binary's embedded
standard-library/runtime path. Runtime archive/configuration identity and all
selected source roots, expected-output files and standard-library `.ska` bytes
are recorded. Inputs, runtime, manifest, compilers and host/tool identities are
checked again before publishing a successful report.
Measurement-script hashes are also compatibility inputs; changing the collector
requires collecting both pairs with the same updated implementation.

## Collect and compare

From the repository root, replace the capitalized build/provenance values:

```text
python3 scripts/measure_cleanup_baseline.py foundation \
  --compiler build/preserved/skac-baseline --compiler-revision BASELINE_COMMIT \
  --candidate-compiler build/preserved/skac-candidate --candidate-revision CANDIDATE_COMMIT \
  --build-toolchain 'EXACT_RECORDED_RUSTC_VERSION' \
  --host-notes 'RECORDED_CPU_POLICY_AND_LOAD_CONTROL' --order-start 0
```

Run that command again with the same binary/input/host settings and
`--order-start 1`. Each invocation creates a distinct `pair-*` directory under
`build/measurements/low-level-compiler/`. For each workload, baseline/candidate
order alternates in both compile and native rounds. Default counts are one
compile/native warmup, five measured compile samples and nine measured native
samples **per compiler/workload**. Counts may increase, never decrease in a
qualifying capture. The 30-second process-group watchdog is configurable with
`--timeout`; keep the same value for both captures.

The existing Make target also accepts protocol arguments. For a current-build
smoke after substituting its provenance, for example:

```text
make cleanup-baseline CLEANUP_BASELINE_ARGS="foundation --compiler-revision BUILD_COMMIT --build-toolchain 'EXACT_RECORDED_RUSTC_VERSION' --host-notes 'SMOKE_UNQUALIFIED' --smoke --compile-repeats 2 --native-repeats 1 --workload compile/small-source"
```

Use the same variable for full paired options; select a preserved baseline with
`GOLDEN_COMPILER=PATH`. Make prerequisites finish before collection begins.
Leaving `CLEANUP_BASELINE_ARGS` empty preserves the exploratory cleanup mode.

Assembly emission is timed without reporting. All warmup/measured assemblies
must agree within a compiler configuration. Separate untimed trace compilations
must emit the same assembly, and retain pass/analysis observations and raw trace
stderr. Native linking is untimed and uses the compiler's maintained driver.
Build/link time is excluded from the compile-emission/native timing samples.
Old/new assembly is allowed to differ.

Compare the two independent paired reports:

```text
python3 scripts/measure_cleanup_baseline.py compare-foundation \
  build/measurements/low-level-compiler/pair-FIRST/report.json \
  build/measurements/low-level-compiler/pair-SECOND/report.json \
  --output build/measurements/low-level-compiler/comparison.json
```

The comparison recomputes median, MAD and range from raw samples; summary fields
are conveniences, not comparison authority. Compiler revisions/hashes must
match their corresponding role across captures; baseline and candidate may
differ. Manifest/input/runtime/host/toolchain/mode/repetition settings must
match. Quiet/trace artifact equivalence and native observations are mandatory.
Reusing the same capture twice is rejected.

| Outcome | Required action |
| --- | --- |
| `incompatible` | Correct input/build/host/provenance settings and collect compatible independent pairs |
| `invalid` | Repair semantic, reporting or determinism divergence before collecting acceptance evidence |
| `inconclusive` | Supply missing metrics, increase duration/repetitions or improve host control; rerun both pairs |
| `review-required` | Correct the repeatable cost regression or record an explicit architectural tradeoff with workload, evidence, cause and owner before adoption |
| `within-review-limits` | Proceed to architectural review and unconditional correctness/ABI/trace gates; this is not automatic adoption approval |

An increase **above** 10% in compiler/native median time or 15% in compiler
peak-RSS/native text size triggers review only when reproduced in both paired
captures. Timing median differences must also exceed twice the larger MAD in
each capture. A one-pair regression or uncertainty that could hide a threshold
crossing remains inconclusive. Workloads are classified individually; no
aggregate average can erase a regression. Frame growth is recorded separately
without an invented automatic budget. New frame-limit failures require review.
The comparison exits zero only for `within-review-limits`; other outcomes still
write the comparison JSON and exit nonzero.

## Metric definitions and retention

Compiler wall time is assembly-emission process time, including process startup
and GNU time wrapper overhead; peak RSS is GNU time's maximum resident set in
KiB. Native wall time includes process startup. Summaries retain sample count,
median, MAD and min/max; ordered raw events include warmups, compiler role,
iteration and measured values. They distinguish static code observations from
dynamic runtime traffic.

Assembly byte size/hash describes the emitted text file. Native text bytes
sum ELF `.text`/`.text.*` sections using GNU `size -A`, including linked runtime
code but excluding ELF headers, writable data and unrelated sections; total
executable size is not used as a substitute.

Per-callable x86 frame bytes are the fixed local reservation plus the saved
eight-byte frame pointer, excluding return addresses and transient outgoing-call
reservations. Lifecycle helpers may compute addresses before their one fixed
frame, or conditionally skip setup. Helpers without a fixed frame can still
reserve nested `rsp` scratch areas. A separate per-callable `max_stack_bytes`
records peak explicit reservations, including outgoing-call areas, by checking
constant depth through physical branches/joins/loops. Return addresses are
excluded. Unrecognized writes, inconsistent joins, accumulating loops and
unbalanced returns are unsupported. Stack-neutral leaves have a proven zero;
these measurements do not independently verify ABI call alignment.
Static frame accesses count explicit memory operands based directly
on `rbp`/`rsp`, including outgoing stack argument accesses; `lea`, implicit
push/pop traffic and accesses through computed pointer aliases are excluded.
These counts are static direct-operand counts, not execution counts or a full
alias analysis. Compact and spaced GNU function type directives and canonical
split `mov rsp, rbp; pop rbp` epilogues are supported. New
save/frame/address recipes need extraction fixtures before
they qualify; unknown shapes/missing sections produce **unsupported** metrics,
and comparison stays inconclusive rather than guessing zero. The target-specific
metric owner is separate from compiler semantic/artifact-retention logic.

Each foundation entry also records target-specific `emission` counts for
explicit instructions and moves, frame-address `lea`, preserved-GPR
references/saves/restores/slots, physical entry/prologue trampolines, and
private-data definitions/reachability. These are structural observations over
assembly, not correctness or timing gates. Their maintained parser tests must
grow with any new save, label, or private-data recipe rather than silently
classifying an unfamiliar representation as recovered.

Each directory retains manifest, full report with raw samples/events, repeated
assemblies, untimed observation stderr, executable hashes and native output.
Failures after collection starts preserve `failure.json` and available artifacts and cannot
be compared as successful captures. Failed process groups are terminated by the
existing watchdog. Outputs may use an external `--output-root`.

Ignored build directories are scratch storage. Before accepting the baseline,
retain the manifests, build records, two reports and comparison durably through
foundation adoption: small checked-in machine-readable evidence or an explicitly
documented durable store with hashes/access/rebuild instructions. Keep large
executables out of Git. The baseline-qualification step owns that retention.

A quick smoke uses `--smoke --compile-repeats 2 --native-repeats 1 --workload
compile/small-source --workload native/scalar-calls-omitted`, with the same
required provenance flags. Exact subsets without `--smoke` also remain
nonqualifying for full adoption. Neither smoke nor subset captures claim
performance acceptance. Deterministic support tests run with `make
measurement-support-test`; timing runs are outside `make check`.

## Reviewed pre-migration baseline

The [retained evidence](../../tests/measurements/low_level_compiler/pre_migration_9e3cebb1/README.md)
was captured on 2026-09-17 from committed compiler source
`9e3cebb172db1c5b0f7813ce7c34a87b019c9e9d`. This measurement revision includes
the boundary/behavior witnesses and generated-retain exhaustion-call ABI fix.
It is distinct from program/phase implementation baseline `495debd3`.
Both roles use one preserved, clean `golden` binary built with
`rustc 1.97.1 (8bab26f4f 2026-07-14)`, no extra flags, and the shared runtime
built by `make golden-tools runtime`. This equivalent-build comparison qualifies
collection/replay, not an architectural improvement.

| Artifact | SHA-256 |
| --- | --- |
| Compiler | `a1daa5eb6574963a53685c36bdb84f149db7da7306aa2e08f9324483efa18061` |
| Runtime archive | `4b321ca197cf0d672ea0ffaf60529619725346e1c46612b2c52d490a540969a8` |
| Frozen manifest | `b1e779bd317354f61450b65c874d78b8986727cf2e3fe3be32b1bb32c9634d57` |

The [evidence index](../../tests/measurements/low_level_compiler/pre_migration_9e3cebb1/index.json)
hashes the two gzip-compressed full reports, manifest, build record, comparison
and raw untimed diagnostics/native output. These six records total about
355 KB. The reports retain every raw sample/event, all 45 input hashes,
harness/host/tool identities, assembly/executable hashes, summaries, MIR
observations and per-callable metrics. Compression preserves the original report
bytes. Large repeated assemblies and native executables remain scratch artifacts;
they are not required to verify the retained records.

Both independent full captures used 15 compile and 31 native samples per
role/workload, one warmup each and reversed starting orders. They retain 1,260
measured compile events and 2,108 measured native events in total, plus 152
warmups. The first capture is `pair-azv57129` (16:44 UTC); the second is
`pair-uk5oz741` (16:49 UTC). Both collecting checkout identities were clean
at `9e3cebb1`; documentation/evidence work is separate from that build identity.

The host was an AMD Ryzen 7 7800X3D under Linux WSL2
`5.15.167.4-microsoft-standard-WSL2`, Python 3.12.3, Ubuntu GCC 13.3.0 and
GNU binutils 2.42. All timed processes and descendants were pinned to logical
CPU 14. No intentional builds/tests/other benchmarks ran concurrently.
Governor/turbo controls were unavailable in the guest; Windows background load
and scheduling were uncontrolled. Start/end Linux one-minute load averages were
0.59/1.00 and 1.00/1.02. Exact tools/hashes, notes and command arguments are
retained in the reports and
[build record](../../tests/measurements/low_level_compiler/pre_migration_9e3cebb1/build-record.json).

**Readiness:** complete, reproducible baseline inputs are available for later
comparison. All 21 configurations agree on assembly and static metrics across
both roles/captures; linked executable hashes also agree. Every native execution
matches independent expected status/stdout/stderr, every untimed trace emission
matches quiet assembly, and every required frame/text metric is supported.
There are 1,099 per-configuration callable observations, reproduced in all four
role/capture combinations. No metric, sample-count or semantic evidence is missing.

**Cost qualification:** the unchanged comparator reports **inconclusive** with
no compatibility/validity issues. All RSS/text gates and all 17 native timing
gates are within review limits. Ten compile timing gates are within limits;
eleven are inconclusive: small-source, range u8/u64/i64 while, range i64,
both call-recursion modes, both tight-loop modes, and both allocation modes.
These approximately 2–4 ms compile processes include startup/wrapper costs;
noise can hide a 10% crossing. The frozen policy remains unchanged, with no
cost exception granted. More samples alone do not remove within-sample MAD.
Improve host control or measurement support and explicitly requalify affected
evidence before clearing these future adoption gates. Preserve these noisy runs
when collecting replacements. Native durations of roughly 2–170 ms meet the
noise rule in both pairs, including the shortest workloads; no native-duration
repair was needed. This readiness permits downstream architecture design and
implementation, while cost clearance remains an adoption obligation.

### Address-formation structural evidence

Native detail reports provide maintained structural counters for selected
object/value address modes, eligible/formed accesses, every retained-reason
category, object-address homes, checked frame bytes, and typed object-address
`lea` instructions. Capture these events without timing when comparing address
formation: repeated runs must agree on the ordered metrics, requested
checkpoints, assembly, and executable behavior. The counters replace ad hoc dump
or assembly parsing for formation decisions; assembly analysis remains the
separate authority for text size and broader instruction/frame traffic.

### Full private-parity handoff

The complete private low-level pipeline now has structural and native parity
evidence across both MIR schedules, both trace policies, both artifact policies,
all callable/value families, success, reported failure, hard-defect negatives,
recursive cleanup and ABI pressure. The exact witness matrix is maintained in
the [migration coverage record](../archive/LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md#full-private-parity-checkpoint).
Its requested checkpoints expose lowered, selected, allocation, placement, frame and
physical structure; tests assert aggregate destination/receiver roles, nonzero
outgoing areas, trace-policy resources, recursive helper closure and exact
callable/data reconciliation.

At this historical checkpoint the checked path was unavailable through
production `skac`; production now uses it exclusively.
At that checkpoint, running the paired timing collector against the then-current
compiler would have measured direct emission and could not qualify the checked
architecture. The
retained 21-configuration baseline and comparator were reverified at the private
parity checkpoint with `verify_low_level_baseline.py` and
`make measurement-support-test`. Its eleven short compile timing classifications
remain inconclusive without a cost exception. The later compatible adoption
captures below supply the reviewed production-selection decision; private
parity alone granted no cost clearance.

### Adoption cost no-go

The first adoption checkpoint is retained under
[`adoption_ad06_no_go_ab1b6f41`](../../tests/measurements/low_level_compiler/adoption_ad06_no_go_ab1b6f41/README.md).
It is diagnostic evidence rather than a full paired comparison. Semantic smoke
and the first full-capture attempt found shared-array header corruption and a
stale scalar-check block reference after array-length lowering expanded the
guard block. Both defects were corrected and received focused checked-pipeline
and public runtime witnesses.

The corrected candidate then failed the bounded
`compile/many-modules-large-cfg` preflight during backend emission. The legacy
compiler completed in 1.75 seconds with 74,236 KiB peak RSS; the candidate did
not finish within the configured ten-minute bound and had consumed 2,438,568
KiB peak RSS when terminated. Those observations give lower bounds of 325.05
times the wall time and 32.85 times the peak memory. Running repeated captures
would not have produced practical, compatible full reports, so the then-current
production compiler stayed on direct lowering until the scalability correction
and renewed cost review below.

The exact candidate patch, binaries' hashes, runtime/toolchain identities,
manifest, compressed smoke/failure records and indexed preflight are retained.
The completed adoption roadmap records the backend-emission scalability
correction and subsequent two-pair checkpoint. The no-go evidence must not be
pooled with or substituted for that qualifying comparison.

AD06C subsequently identified independent placement checking as the owner. It
replaced full Jacobi rounds and dense materialized top states with deterministic
worklist propagation over sparse present facts, and indexed immutable mutation
relations once per callable. The corrected optimized candidate completed the
same workload in 15.21 seconds with 204,568 KiB peak RSS; a temporary isolated
probe attributed 10.40 seconds to placement. The exact corrective preflight is
appended to the retained no-go bundle. It clears the practical collection
blocker for AD06R without revising the historical no-go or granting cost
acceptance.

### Reviewed AD06R adoption decision

The indexed
[AD06R evidence bundle](../../tests/measurements/low_level_compiler/adoption_ad06r_go_7c837d6e/README.md)
contains two compatible full pairs, `pair-z8t2qwyh` and `pair-eu7e3bsn`, with
reversed starting order. Each uses one warmup, 15 compile samples and 31 native
samples per role for all 21 configurations, pinned to CPU 14 with the same
legacy/candidate binaries, runtime, manifest, toolchain and host notes. Every
semantic, ABI, trace, artifact and compatibility check passed.

The full comparison has no compatibility or validity issues and reports
`review-required`. One native timing was noisy in those pairs; independent
101-sample subset pairs `pair-nfdxn3pf` and `pair-xhjtnova` resolve it within
review limits. The subset does not replace either qualifying full capture.

AD06R records **go with explicit transitional tradeoffs**. Compile wall time
and peak RSS reflect the cost of constructing and independently checking the
new phase products. Native wall time and text size reflect baseline stack
placement and explicit transfers. Those costs are accepted as the measured
foundation needed for the AD07 cutover, with phase-local compile work tracked
separately and stack/native costs assigned to LA06 register allocation and copy
coalescing. This decision does not describe optimized generated code.

Capture-time frame extraction rejected candidate syntax it did not yet model.
The corrected extractor recognizes compact GNU function directives, an entry
jump before the one canonical prologue, and the split canonical epilogue.
Reanalysis of the exact hashed assemblies supports every function and finds no
frame-limit failure. Maximum fixed frames are 167,160 candidate bytes and
10,472 legacy bytes; the growth is accepted under the same LA06 owner.

The following compact summary uses the **first capture's baseline role only**;
it does not pool pairs or compiler roles. Full raw ranges/MADs and the second
capture are authoritative in the retained reports; comparison remains per
workload.

| Workload | Compile median ± MAD (ms) | Peak RSS median (KiB) | Native median ± MAD (ms) | Native text (bytes) |
| --- | ---: | ---: | ---: | ---: |
| `compile/small-source` | 1.983 ± 0.045 | 8792 | — | — |
| `compile/many-modules-large-cfg` | 1534.245 ± 14.558 | 74072 | — | — |
| `compile/many-generic-applications` | 5.188 ± 0.095 | 10272 | — | — |
| `compile/nested-ownership` | 845.289 ± 10.972 | 59504 | — | — |
| `native/generic-vector-growth` | 367.870 ± 4.084 | 28868 | 2.188 ± 0.037 | 10535 |
| `native/range-u8-range` | 4.074 ± 0.102 | 9608 | 143.583 ± 0.351 | 1623 |
| `native/range-u8-while` | 2.854 ± 0.145 | 9220 | 143.204 ± 0.360 | 1623 |
| `native/range-u64-range` | 3.589 ± 0.119 | 9500 | 98.299 ± 0.238 | 1383 |
| `native/range-u64-while` | 2.408 ± 0.072 | 9208 | 98.491 ± 0.196 | 1383 |
| `native/range-i64-range` | 4.034 ± 0.157 | 9568 | 98.514 ± 0.366 | 1383 |
| `native/range-i64-while` | 2.670 ± 0.111 | 9152 | 98.726 ± 0.217 | 1383 |
| `native/runtime-trace-call-recursion-enabled` | 2.885 ± 0.105 | 9424 | 112.361 ± 0.296 | 1687 |
| `native/runtime-trace-call-recursion-omitted` | 2.592 ± 0.036 | 9404 | 103.716 ± 0.459 | 1527 |
| `native/runtime-trace-tight-loop-enabled` | 3.490 ± 0.263 | 9280 | 170.210 ± 0.757 | 1911 |
| `native/runtime-trace-tight-loop-omitted` | 3.391 ± 0.115 | 9316 | 170.666 ± 0.944 | 1815 |
| `native/runtime-trace-allocation-enabled` | 2.840 ± 0.145 | 9460 | 82.357 ± 0.680 | 1799 |
| `native/runtime-trace-allocation-omitted` | 2.930 ± 0.053 | 9392 | 83.083 ± 0.451 | 1639 |
| `native/runtime-trace-representative-golden-enabled` | 734.067 ± 7.550 | 32936 | 2.363 ± 0.037 | 148456 |
| `native/runtime-trace-representative-golden-omitted` | 728.863 ± 3.587 | 32744 | 2.338 ± 0.023 | 140760 |
| `native/scalar-calls-enabled` | 450.608 ± 2.683 | 28680 | 33.429 ± 0.439 | 34584 |
| `native/scalar-calls-omitted` | 450.136 ± 3.881 | 28764 | 32.210 ± 0.239 | 30664 |

The largest fixed/peak explicit stack observation is 10,472 bytes in the
large-module configuration's `_EiselPowers` static initializer. All individual
frames, peak reservations and direct operand counts are retained under each
workload's `frames.functions`. Identical static observations across both pairs
are verified independently of noisy time; they do not measure dynamic traffic.

## Verify or rebuild retained evidence

Verify hashes, build/manifest identity, full counts/order, raw event/row agreement,
untimed observation/native output agreement and comparison replay without running
timed processes:

```text
python3 scripts/verify_low_level_baseline.py tests/measurements/low_level_compiler/pre_migration_9e3cebb1
make measurement-support-test
```

The verifier exits zero for valid complete records with supported metrics, even
when a timing comparison is inconclusive. It prints that comparison outcome;
zero is evidence integrity, not cost clearance. Missing/corrupt files, altered
comparison results, missing warmups/metrics and mismatched attestations fail.
The ordinary comparison CLI can replay decompressed reports:

```text
mkdir -p build/measurements/retained-replay
gzip -dc tests/measurements/low_level_compiler/pre_migration_9e3cebb1/first.json.gz > build/measurements/retained-replay/first.json
gzip -dc tests/measurements/low_level_compiler/pre_migration_9e3cebb1/second.json.gz > build/measurements/retained-replay/second.json
python3 scripts/measure_cleanup_baseline.py compare-foundation \
  build/measurements/retained-replay/first.json \
  build/measurements/retained-replay/second.json \
  --output build/measurements/retained-replay/comparison.json
```

That replay exits nonzero because the recorded overall result is inconclusive.
Absolute/relative capture-path metadata may differ; comparison content must agree.

To reconstruct the compiler/runtime, create an isolated checkout at
`9e3cebb172db1c5b0f7813ce7c34a87b019c9e9d`, select recorded Rust 1.97.1
and the recorded C tools/flags, and run `make golden-tools runtime` there.
For example, from the current repository:

```text
git worktree add --detach /tmp/skald-foundation-baseline 9e3cebb172db1c5b0f7813ce7c34a87b019c9e9d
cd /tmp/skald-foundation-baseline
RUSTUP_TOOLCHAIN=1.97.1 make golden-tools runtime
```

Preserve the rebuilt binary/build record and run both recorded collection commands
with that path, explicit revision and shared runtime/stdlib roots. Build path,
host/tool changes or collector changes can change hashes or compatibility;
such a rebuild produces explicitly requalified evidence, not a replacement
claim for the original bytes. Do not edit the original retained samples.
Closing review tightened unsupported stack recipe detection for second-operand
stack/base writes in `xchg`/`xadd` and `loop` control flow. Untimed re-extraction
matched all 4,396 retained role/capture callable observations; the historical
records and harness identity remain unchanged. This guard changes the current
harness fingerprint, so use the recapture rule below for future comparisons.

Future architecture comparisons need independent old/new pairs collected with
one compatible harness/input/host configuration. Recapture the preserved baseline
as well when those compatibility inputs change, and record the reason.
Retain this record through foundation acceptance; later archival must preserve
its evidence and links.

## AM07 address-mode recovery evidence

The [retained AM07 bundle](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md)
uses this collector on the exact BE04 u64-while and scalar/call subset. It adds
phase-owned backend metrics to each untimed observation while keeping legacy
reports compatible. The bundle retains both reversed-order reports, raw trace
stderr and native output, commands, build/tool/input provenance, comparison,
structural checkpoint, and file hashes. Verify hashes, event ordering, parsed
MIR/backend observations, semantic outputs, candidate accounting, and comparison
replay with:

```text
python3 scripts/verify_address_mode_formation.py \
  tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6
```

AM07 is intentionally a two-workload decision subset, so it does not claim a
full foundation adoption result. Its structural target passes and its remaining
material scalar/call cost is assigned to LA06 register allocation.

## RA09 register-allocation pilot evidence

The [retained RA09 bundle](../../tests/measurements/low_level_compiler/register_allocation_ra09_192d768d/README.md)
qualifies the private checked register allocator on the AM07 u64 and
scalar/calls witnesses plus a maintained representative program. The program
covers straight-line arithmetic, branches, loops and joins, calls and function
values, integer and floating pressure, and preservation. Focused allocator
oracles own forced physical spills and transfer cycles because ordinary source
lowering keeps semantic locals in separate storage and does not naturally
force either shape before scalar-storage promotion.

The candidate is built only with the private Cargo feature
`skald-compiler/register-allocation-pilot`; the default compiler and public CLI
remain on baseline placement. The measurement collector records distinct,
explicitly attested baseline and candidate build flags while still requiring
the same profile and Rust toolchain. The bundle fixes both binary hashes, the
base revision and exact candidate patch, manifest, representative source,
runtime inputs, host policy, sample counts, and reversed starting order.

Both captures preserve exact native semantics and deterministic assembly,
executable, phase, and allocation observations. On the scalar/calls witness,
the candidate reduces instructions from 9,925 to 4,883, moves from 7,397 to
2,563, direct frame accesses from 6,304 to 1,207, maximum frame size from 3,752
to 648 bytes, and text from 55,448 to 22,216 bytes. Native time is about 0.32
times baseline. The u64 witness improves every structural metric; the broader
representative program reduces instructions from 2,563 to 1,319 and its maximum
frame from 1,288 to 264 bytes without a material native-time regression.
Compile-time and RSS ratios remain inside 1.15 in both captures.

The evidence therefore records `proceed-to-ra10`. No allocator-native tuning is
justified before language and policy coverage. `thresholds.json` freezes the
RA11 requirements: preserved legacy ceilings for the mandatory witnesses,
stronger-than-half-gap scalar limits, zero general value homes, full selected-
value register residency, and explicit representative and operational limits.
Replay the record without running benchmarks:

```text
python3 scripts/verify_register_allocation_pilot.py \
  tests/measurements/low_level_compiler/register_allocation_ra09_192d768d
```

## RA11 complete allocator adoption evidence

The [retained RA11 bundle](../../tests/measurements/low_level_compiler/register_allocation_ra11_87351860/README.md)
measures the complete 21-configuration adoption corpus plus the representative
allocator pilot at committed compiler endpoint `87351860`. Baseline and
allocator binaries have separate build directories and identical source,
profile, toolchain, runtime and inputs; only the candidate enables the private
allocator feature. Two CPU-pinned full captures use reversed starting orders,
five compile samples and nine native samples after one warmup.

Both captures pass the immutable RA09 gates. The u64 witness emits 49
instructions with a 40-byte maximum frame; scalar/calls emits 4,850 instructions
with a 648-byte maximum frame and runs at 0.322–0.325 times baseline. The
representative pilot emits 1,318 instructions with a 264-byte maximum frame and
remains within its compile/native limits. Across the full corpus, allocation
improves every applicable structural measure; maximum observed ratios are 1.108
for compile time, 1.042 for peak RSS and 1.010 for native time.

Every selected value has register residency. General value homes and
unclassified storage are zero. Remaining value storage is represented by typed
physical spill slots, while ordinary storage is exclusively named
callee-save/fixed-copy preservation. Six short compile comparisons remain
generically inconclusive because of timing noise, but both independent captures
satisfy the stronger fixed acceptance limits and have no compatibility or
validity issue. RA11 therefore records **go** and authorizes RA12 to make checked
allocation the sole production producer.

The retained measurement-harness patch replaces quadratic private-symbol
accounting with one prefix-safe counting pass. It changes collection cost only
and is covered by a focused regression. Replay the complete decision without
timed work:

```text
python3 scripts/verify_register_allocation_adoption.py \
  tests/measurements/low_level_compiler/register_allocation_ra11_87351860
```
