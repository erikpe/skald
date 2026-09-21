# Low-Level Compiler Public-Adapter Readiness

Status: public-adapter and cost readiness accepted; full-suite correction and
AD07 validation of the checked production default passed.

This record captured readiness before the production cutover. AD07 now validates
the checked native pipeline as the default target entry. The only remaining
private request policy is complete artifact retention for test coverage; there
is no CLI, request, environment, feature, or failure-triggered backend selector.

## Public-shaped matrix

The maintained `production_adoption` driver suite loads a normal module request,
runs the ordinary frontend and final-MIR pipeline, and crosses the default
target facade, reports,
low-level inspection, host assembly, native execution, toolchain invocation,
and atomic artifact publication.

| Dimension | Maintained evidence | Result |
| --- | --- | --- |
| MIR schedule | Default and `None` profiles in `production_crosses_schedule_trace_and_artifact_policies` | Both pass |
| Runtime trace | Enabled and omitted policies in the same matrix; trace TLS presence is policy-exact and enabled execution uses the trace-chain probe | Both pass |
| Artifact closure | Complete and reachable candidate policies in the same matrix; the unoptimized dead source callable appears only in complete inspection | Exact |
| Reporting and inspection | Details plus every low-level checkpoint across all eight schedule/trace/artifact combinations | Requested products are present; compilation remains successful |
| Host acceptance and execution | System assembler plus real runtime link/execution for every matrix cell | Accepted; every executable returns 42 |
| Driver toolchain/publication | `production_artifact_crosses_driver_toolchain_and_atomic_publication` sends the exact emitted bytes through `Toolchain` and publishes the pending executable atomically | Accepted |
| Determinism | `production_products_and_metrics_are_deterministic_across_processes` compares assembly, all requested checkpoints, and deterministic event/metric payloads from two processes | Byte-identical |

The public request has reachable retention as its production policy. Complete
retention remains `cfg(test)` only, with the same checked compiler and frontend;
AD08 owns removal of that test-only policy after replacement-witness
reconciliation.

## Language, ABI, and failure reconciliation

The E22 private-pipeline suite remains the exhaustive checked-backend behavior
owner. Its source programs already use the final candidate pipeline, real
assembler/linker boundary, runtime sources, C probes, and trace probe. The new
driver matrix proves that request loading, schedule selection, reports,
inspection, and artifact services do not alter that pipeline.

| Required surface | Candidate-path witnesses retained after AD05 |
| --- | --- |
| Scalar, branch, loop, call, aggregate result, receiver, indirect target, and pressure | E22 source/policy matrix, primitive/numeric suite, object dispatch suite, and scalar C ABI pressure probe; public-shaped matrix adds the driver route |
| Exact callable/data/link closure and sparse bodies | Both E22 policy matrices, selected/program closure negatives, sparse planning/emission witnesses, and the new complete/reachable driver matrix |
| Static initialization/shutdown and entry coordination | E22 static lifecycle success and failure tests under both trace and artifact policies |
| Generated helpers and recursive container lifecycle | E22 class copy/finalizer, shared ownership, optionals/boxes, indexed/inline arrays, slices, and generated array-helper tests |
| Strings, standard I/O, runtime ABI, and C ABI | E22 literal/I/O/error tests, panic byte/trace test, scalar C probe, runtime contract suite, and all golden native witnesses |
| Diagnostics and hard failures | E22 checked numeric/optional/ownership/static failures preserve source attribution; AD02 typed backend failures and AD04 sink failure preserve category, phase, and context; frontend categories remain before backend selection |
| Deterministic publication | E22 private artifact/checkpoint process witness plus the AD05 public-shaped assembly/checkpoint/report process witness |

No E22 witness was removed or replaced by an implementation-detail assertion.
The ordinary golden corpus remains the public behavioral oracle. At AD05 it
exercised direct production lowering and E22 kept checked equivalents; AD07
now runs the golden compiler through the checked default.

## Target-portability audit

The audit reviewed checked planning, LIR, selected LIR, placement checking,
frame planning, physical realization, and typed closure. Shared owners contain
target profiles, abstract representations/resources, symbolic ABI areas,
constraints, and typed artifacts. Concrete x86 registers, instruction syntax,
frame policy, realization recipes, and assembly formatting remain below
`backend::x86_64_sysv`.

| Contract shape | Durable synthetic witness | Disposition |
| --- | --- | --- |
| Two-address and three-address scalar flow | `destructive_and_three_address_targets_preserve_live_input_flow` | Shared selected model supports both without x86 opcode matching |
| Branches, joins, loops, and simultaneous edge transfers | Selected division CFG witness and placement control-flow/fixed-point suites | Target-neutral CFG and transfer semantics retained |
| Direct/indirect calls, hidden aggregate result, receiver components, and stack ABI areas | Selected ABI tests, secured-indirect-target placement test, call save/reload tests, and E22 C/aggregate pressure probes | Symbolic components remain separate from physical offsets |
| Fixed/tied operands, early/late timing, and scratch | Placement register tests, especially `live_tied_input_requires_an_actual_copy_and_exact_tie` | Independently checked; no implicit x86 home |
| Overlap, narrow/wide views, and partial preservation | Resource-catalog test, `second_target_preserves_only_promised_width_and_restores_link_register`, and partial-preservation oracle | Unit-based semantics cover x86 overlap and AArch64-style preservation |
| Stack components and displacement materialization | Frame layout tests and portable ABI-object/frame tests | Policy-owned offsets and scratch; no shared x86 displacement assumption |
| Separate link-register and reserved-stack roles | Synthetic AArch64 machine and second-target transfer test | Roles remain distinct and cannot be inferred from bank identity |
| Typed callable/data/link closure | Plan/LIR/selected program inventories and malformed category/link-role tests | Closure never infers dependencies from assembly text |

No shared-interface x86 register, ABI-position, layout, or syntax leak was found.
No verifier was weakened, no fallback was added, and no frozen design amendment
is required. This is portability evidence for a future second backend, not a
claim that AArch64 selection or emission exists.

## Decision

**Go for AD06 foundation cost measurement.** Public-shaped parity, retained
language/ABI/failure evidence, deterministic observations, host acceptance, and
the synthetic target review are complete. Production remains on the recoverable
direct backend until the later cost decision and cutover tasks. Any defect found
during measurement still blocks adoption and must be corrected without fallback.

## AD06 follow-up

The measurement checkpoint exercised two combinations absent from the AD05
matrix: process arguments flowing through shared string storage, and checked
division after array-length lowering expands the guard block. Both exposed
candidate defects. AD06 corrected them and added focused native and public
runtime witnesses. The readiness decision remains valid for the corrected
candidate, but the cost checkpoint recorded a separate no-go because the
large-CFG backend preflight did not complete within its ten-minute bound and
consumed more than 2.3 GiB. The active roadmap therefore requires scalability
correction and a fresh cost checkpoint before production adoption.

AD06C corrected independent placement checking without weakening the must
lattice or strict replay. AD06R then completed two compatible full 21-workload
pairs and resolved the sole noisy native timing with an independent 101-sample
supplement. Its indexed decision is a go with explicit transitional tradeoffs:
checked phase work owns the compile-time/RSS follow-up, and LA06 register
allocation owns baseline-placement native, text and frame costs. Qualification
also added focused optional-box payload and transitive nested-array/literal
artifact-closure regressions. The first AD07 attempt from `0b1230af` restored
direct lowering after the complete compiler suite reported 146 failures,
including 20 structured checked planning/lowering/selection errors.
Public-adapter and cost evidence remains valid within its measured scope, but
it did not cover the repository-wide transition surface. The
[archived cutover correction](../archive/LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_ROADMAP.md)
closed that gap: the same unconditional isolated cutover passes the complete
repository gate, including 3,562 compiler-library tests and 650 golden cases.
Its patch was reversed after proof. AD07 then applied the same unconditional
cutover from committed base `ccbb5e95` and passed `make check` and
`make check-long` on the actual default, including public reports/checkpoints,
native/ABI/trace tests, 650 full-determinism goldens, 650 release goldens,
MSRV, and the extended robustness and benchmark gates. The direct emitter is
now test-only AD08 deletion material. The user's adoption commit is pending.
The private candidate seam remains temporary until AD07/AD08 retires it.
