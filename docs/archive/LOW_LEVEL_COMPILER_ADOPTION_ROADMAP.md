# Low-Level Compiler Consolidation and Adoption Roadmap

Status: complete; AD01–AD10 accepted, 2026-09-21. The checked pipeline is the
sole production and test backend; LA06 register allocation is next.
Accepted design:
[frozen consolidation and adoption design](LOW_LEVEL_COMPILER_ADOPTION_DESIGN_PROPOSAL.md).
Planning baseline: `b7c838fa`, the committed reviewed proposal.
Implementation baseline: `2e7e3a42`, the committed roadmap immediately before
AD01 implementation. Program baseline: `495debd3`. Complete private
pipeline endpoint: `0c56a9f9` after the placement-checking scalability closure.

Adopt the checked low-level pipeline as the only production native compiler,
make its verified phases observable through the existing request-local driver
services, accept its foundation costs, and retire the direct MIR-to-assembly
backend. The roadmap preserves a clean rollback boundary until the new default
has passed public and repository validation. It then removes the legacy path and
reviews LA01-LA05 cumulatively before handing a stable baseline-placement
architecture to LA06 register allocation.

## Scope and invariants

- `backend::emit_assembly` remains the target-dispatch facade. The final x86-64
  target implementation always runs checked planning, lowering, selection,
  baseline placement, frame planning, physical realization and verification,
  exact closure, and deterministic emission.
- Final MIR remains the only semantic backend input. Reporting, inspection,
  placement, physical realization, and emission cannot regain AST, HIR,
  resolver, type-checker, pass-internal, or mutable-certificate authority.
- Baseline stack placement remains the production placement strategy and always
  crosses the independent checker. Register allocation, scalar promotion, SSA,
  new low-level optimization, and a complete AArch64 backend are out of scope.
- No public mode, CLI flag, environment switch, persistent feature gate,
  per-callable fallback, or error-triggered retry chooses the direct backend.
- Temporary test or measurement selection is private, recorded in the artifact
  ledger, and removed with the direct path.
- Public observations use existing request-local reporting and inspection
  services. They read verified immutable products, stream requested dumps,
  produce no quiet-mode renderer work, and cannot affect compilation.
- Semantic behavior, diagnostic categories, ABI and runtime contracts, trace
  policy, artifact retention, sparse bodies, and configuration-local
  determinism remain stable. Assembly text may change.
- Two compatible full paired captures resolve every foundation workload before
  cutover. Incompatible, invalid, or inconclusive evidence blocks adoption;
  repeated review triggers require correction or an explicit accepted tradeoff.
- Cutover and legacy deletion are separate tasks. A failed cutover restores the
  still-present direct entry in that task; no deletion begins first.
- Shared phase products remain target-neutral. Synthetic second-target tests
  protect resource, overlap, preservation, ABI-role, placement, and link-role
  contracts without registering an AArch64 backend.
- Discoveries outside this accepted scope go in
  `LOW_LEVEL_COMPILER_ADOPTION_DISCOVERIES.md` if needed. Small fixes directly
  supporting a task may land with it.

## Progress

- [x] AD01 — Freeze adoption inventory and comparison authority
- [x] AD02 — Productionize native orchestration and errors
- [x] AD03 — Integrate phase reporting and metrics
- [x] AD04 — Integrate streaming low-level inspection
- [x] AD05 — Prove public parity and target portability
- [x] AD06 — Measure and decide foundation adoption cost (no-go)
- [x] AD06C — Correct checked-backend emission scalability
- [x] AD06R — Repeat and decide foundation adoption cost
- [x] AD07C — Close full-suite cutover gaps
- [x] AD07 — Adopt the checked production default
- [x] AD08 — Retire direct lowering and transition scaffolding
- [x] AD09 — Publish living contracts and reconcile migration records
- [x] AD10 — Cumulative foundation review, cleanup, and closure

## PR-sized implementation sequence

Each task has one primary review boundary. Mark detail checkboxes only when the
result exists and the named tests pass; mark the progress checkbox after its
exit criteria pass. The user normally commits between tasks, so each task must
inspect both current source and committed history for artifacts introduced or
scheduled for removal by an earlier task.

### AD01 — Freeze adoption inventory and comparison authority

**Purpose:** establish exact owners, rollback inputs, and compatible legacy
evidence before code changes make the direct backend harder to reproduce.

- [x] Record the committed implementation baseline immediately before the first
  code change. Record the accepted design commit, program baseline, private
  pipeline endpoint, current toolchain, and clean/dirty state.
- [x] Inventory every direct-backend module, public/private entry, test,
  planning observer, semantic projection, runtime-trace component, artifact
  closer, emitter, and lint allowance. Classify each as superseded, canonical
  shared input projection, durable behavioral witness, or retained contract.
- [x] Reconcile the inherited migration-coverage allowance inventory against
  current symbols. Give each surviving allowance and facade re-export an AD02,
  AD03, AD04, AD08, or AD10 disposition rather than widening visibility.
- [x] Freeze the private candidate injection used by public-path tests. It may
  select the checked pipeline only inside compiler tests and must not appear in
  `CompilationRequest`, CLI parsing, environment handling, or target lookup.
- [x] Preserve a clean legacy `golden` compiler build from the implementation
  baseline in ignored storage, and record its revision, binary hash, exact
  rustc version, profile, build command, flags, runtime archive, and harness
  fingerprint. Prefer two preserved builds over a production selection switch.
- [x] Verify that the current foundation collector can compare this preserved
  binary with a future candidate using one unchanged manifest and harness.
  Extend only provenance/build-record support needed for reproducible capture.
- [x] Create the roadmap transition ledger below with current exact symbols,
  introducing commits recovered from history where relevant, intended removal
  tasks, and explicit retention criteria.

**Tests:** focused target-facade and private-injection tests, phase-boundary and
CLI option guards, `make measurement-support-test`, one nonqualifying foundation
smoke using equivalent legacy roles, `make docs-check`, and `git diff --check`.

**Exit criteria:** the direct and checked implementations have complete owner
inventories; the checked path can be selected only by a narrow private test
seam; a reproducible legacy build and compatible future measurement procedure
exist; every transition artifact has a removal or retention owner.

Completed on 2026-09-20 from implementation baseline `2e7e3a42`. The frozen
[inventory and build record](LOW_LEVEL_COMPILER_ADOPTION_INVENTORY.md) classifies
the direct modules/tests, all 337 staged backend allowances, and recovered
transition history. A `cfg(test)` request-pipeline injection reaches the checked
candidate without adding a request field, target name, CLI option, environment
switch, feature, or non-test entry. The isolated clean legacy `golden` binary
and runtime are preserved under ignored `build/preserved/low-level-adoption/`;
their hashes and rebuild inputs are recorded. Equivalent-role smoke
`pair-4jq9zc58` passed compile and native workloads using the unchanged current
harness. Focused seam, target-registry, CLI, measurement-support, and
documentation tests passed, followed by `make check` and `make msrv-check`.
This smoke is compatibility evidence only and grants no cost clearance.

### AD02 — Productionize native orchestration and errors

**Purpose:** turn the complete private pilot into normal target-owned pipeline
code before any public default or observation behavior changes.

- [x] Move `native::pilot` orchestration into the cohesive production native
  pipeline owner and remove experimental names from modules, functions, errors,
  fixtures, comments, and diagnostic text. Preserve private candidate access
  for AD03-AD07 and keep the public target facade on direct lowering.
- [x] Replace `NativePilotError` with a typed production pipeline error covering
  planning, discovery, ABI construction, lowering, selection, selected closure,
  placement, frame, realization, physical verification, program closure, and
  observation. Keep phase payloads typed until facade mapping.
- [x] Extend the backend error boundary as needed to preserve target, phase,
  callable/generated-artifact identity, and invariant/source context without
  matching display strings or exposing module layout.
- [x] Separate compilation failure from observation-sink failure. Both are
  terminal for candidate publication, and neither may invoke the direct path.
- [x] Remove allowances and facade re-exports now made live by production
  orchestration. Trim unused APIs instead of retaining private model surface
  solely because earlier tests referenced it.
- [x] Keep profiling/test seams subordinate to the production orchestrator;
  there must be one phase order and one assembly publication implementation.

**Tests:** native pipeline success and phase-specific failure tests, malformed
plan/lowered/selected/placement/frame/physical products, observation writer
failure, error-context assertions, no-fallback tests, phase-boundary/privacy
tests, `make compiler-test`, `make static-check`, and `make msrv-check`.

**Exit criteria:** ordinary-named native orchestration and typed error mapping
are production-quality, candidate compilation has no pilot gate or fallback,
and the public target entry still deliberately calls the direct backend.

Completed on 2026-09-20 from task baseline `e2461ca0`. Native orchestration now
lives under `x86_64_sysv::native::pipeline` with one compilation and publication
order shared by quiet, inspected, and profiled calls. `NativePipelineError`
keeps typed compilation payloads through target-facade mapping and separates
observation rejection from compilation failure. `BackendError` now exposes
stable failure kind, phase, optional callable/generated-artifact context, and
source span without exposing target module paths. The candidate remains
test-only, has no fallback, and public `emit_assembly` still selects direct
lowering. Seven obsolete allowance/re-export annotations were removed; focused
pipeline/error/privacy tests, `make compiler-test`, `make static-check`, and
`make msrv-check` passed.

### AD03 — Integrate phase reporting and metrics

**Purpose:** expose honest operational phase events through the existing
request-local observer without coupling reporting to internal builders.

- [x] Add stable report phases for low-level planning; lowering/publication;
  selection/selected closure; placement/checking; frame planning; physical
  realization/verification; and program closure/emission. Keep
  `BackendEmission` as the enclosing total.
- [x] Thread a borrowed request-local observer from driver orchestration through
  target dispatch into the candidate pipeline. Do not store it in compiler or
  target global state.
- [x] Emit exactly one finish event for every started event. Close the owning
  nested and enclosing phases on failure without inventing events for phases
  that did not execute.
- [x] Derive requested detail metrics from immutable products or receipts while
  resident: callable/data counts, lowered/selected structure, placement/check
  totals, frame sizes, physical instructions, and assembly bytes. Do not perform
  metric traversal in quiet or phase-only modes when details are not requested.
- [x] Keep elapsed durations out of deterministic product dumps and keep report
  selection from changing assembly, diagnostics, retention, or phase behavior.
- [x] Update CLI/report renderers and report tests for the nested phase order,
  outcome, metric ownership, and stable labels.

**Tests:** driver report phase/metric/failure tests at every candidate failure
boundary; Off/Phases/Details/Trace equivalence; repeated and parallel request
isolation; no fabricated events; assembly equality across detail levels; focused
CLI reporting expectations; `make compiler-test`, `make cli-test`, and
`make static-check`.

**Exit criteria:** candidate compilation reports accurate nested phases and
requested metrics through the normal driver observer, while quiet compilation
does no reporting-only traversal and the production default remains legacy.

Completed on 2026-09-20 from task baseline `c67cc403`. The checked candidate
now emits seven stable low-level phases through a borrowed, request-local
observer while `BackendEmission` remains the enclosing driver phase. A neutral
backend event contract preserves the backend/reporting boundary; a private
driver adapter maps those events to public reports until AD07 makes the checked
pipeline the default. Detail metrics come from resident verified products and
placement-check receipts, and their traversal is absent in Off and Phases
modes. Failure tests prove every started native phase closes exactly once;
detail-level and parallel-request tests prove assembly equivalence and observer
isolation. The allowance inventory remains 330 annotations across 69 files.
Focused reporting tests, `make compiler-test`, `make cli-test`,
`make static-check`, `make docs-check`, and `make msrv-check` passed.

### AD04 — Integrate streaming low-level inspection

**Purpose:** make verified low-level products inspectable through the existing
borrowed inspection service without retaining or exposing phase internals.

- [x] Define borrowed checkpoint labels and inspector interfaces for lowered,
  selected, placement, frame, and physical products. Checkpoint products cannot
  escape their callback or provide edit/builder authority.
- [x] Extend `CompilationInspectors` and driver/backend request plumbing with an
  optional low-level inspector. Empty services must construct no renderer and
  execute no dump traversal.
- [x] Adapt phase-owned renderers to stream verified immutable products in
  stable program/callable/block order while each product is resident. Do not
  buffer the complete rendered program.
- [x] Put shared program/catalog context in a presentation adapter so it prints
  once per requested stream rather than once per callable/checkpoint. Earlier
  checkpoints cannot read later-phase products.
- [x] Make sink failure terminal before assembly publication and preserve its
  distinct error classification through AD02's boundary.
- [x] Remove the private `NativePipelineInspection` adapter and its allowances
  once all candidate tests use the maintained driver inspection service.

**Tests:** borrowed-lifetime compile-fail examples, each checkpoint alone and in
combination, stable ordering, cross-process output, bounded streaming behavior,
quiet no-renderer behavior, writer failure, repeated/parallel isolation, and
assembly/report equivalence with and without inspection. Run `make compiler-test`,
`make docs-test`, and `make static-check`.

**Exit criteria:** every accepted low-level checkpoint is available through one
request-local streaming inspection contract, the private pilot adapter is gone,
and inspection cannot affect or outlive compilation.

Completed on 2026-09-20 from task baseline `baad9c2d`. The driver now composes
an optional borrowed `LowLevelInspector` with the existing inspection services.
Opaque checkpoints expose stable labels and fallible rendering only, and their
compile-fail witness proves that phase products cannot escape the callback.
Phase-owned lowered, selected, checked-placement, frame-plan, and verified-
physical renderers stream while their immutable products are resident; a
request-local presentation session emits shared context once per selected
stage without buffering a whole program. Empty selection performs no callback
or rendering, while sink rejection terminates the owning phase and remains an
observation failure through the backend boundary. The private
`NativePipelineInspection` path was deleted, candidate tests now use
`CompilationInspectors`, and the staged allowance inventory fell to 329
annotations across 69 files. Checkpoint selection/order, cross-process output,
bounded failure, quiet behavior, report/assembly equivalence, parallel
isolation, renderer ownership, and public API tests passed, followed by
`make compiler-test`, `make docs-test`, `make static-check`, and
`make msrv-check`.

### AD05 — Prove public parity and target portability

**Purpose:** establish adapter readiness through the public compiler shape and
audit the target boundary while the direct backend remains the recoverable
default.

- [x] Run the checked candidate through the same driver request, backend target
  facade, reporting, inspection, artifact publication, assembler, linker, and
  executable boundaries as production using only AD01's private injection.
- [x] Cover the full configuration matrix: default/minimal MIR, enabled/omitted
  runtime tracing, and complete/reachable artifacts. Reconcile every E22 witness
  and relevant public golden/ABI/failure witness in the migration coverage
  record with maintained candidate-path evidence.
- [x] Prove exact retained callable/data/link closure, sparse body behavior,
  static initialization/shutdown, generated helpers, object dispatch,
  ownership, optionals, arrays, strings, I/O, failures, and entry behavior.
- [x] Prove assembler/linker acceptance, C and runtime ABI behavior, native
  outputs, diagnostic category/context, and independent-process determinism for
  assembly, requested checkpoints, and specified report metrics.
- [x] Review shared planning, LIR, selection interfaces, placement checking,
  frame contracts, and typed closure for x86 register/ABI/layout/syntax leakage.
  Extend synthetic-target witnesses for scalar, branch, call, aggregate, and
  lifecycle shapes, overlaps, partial preservation, fixed/tied resources,
  stack components, and separate link roles.
- [x] Resolve every adapter defect without weakening a phase verifier or adding
  fallback. If a target requirement is missing, amend the owning frozen design
  and add a second-target contract witness before continuing.
- [x] Record the public-adapter go/no-go decision. On no-go, leave production
  legacy, keep independently sound pipeline/test work, and add explicit
  corrective tasks before AD06.

**Tests:** complete native candidate matrix, public driver/report/inspection
tests, target synthetic-contract suites, phase-boundary guards, C ABI probes,
all golden tests, `make check`, `make golden-determinism-test`, and
`make msrv-check`.

**Exit criteria:** the readiness checkpoint records a go decision with complete
public-shaped parity and portability evidence. Production still uses direct
lowering, and no unsupported configuration depends on fallback.

Completed on 2026-09-20 from task baseline `fa3b61a8`. The private candidate
seam now drives ordinary driver requests through reporting, all low-level
inspection checkpoints, complete and reachable artifact policies, toolchain
publication, the system assembler and linker, and native execution. Its eight
configuration cells cover default/minimal MIR, enabled/omitted runtime tracing,
and complete/reachable artifacts. Cross-process tests compare assembly,
checkpoint streams, deterministic report events, and specified metrics. The
[readiness review](LOW_LEVEL_COMPILER_ADOPTION_READINESS.md) reconciles E22 and
the public golden, ABI, failure, closure, sparse-body, lifecycle, generated-
helper, and semantic witnesses; it also audits the shared target contracts
against the synthetic second-target suites. No target leak, verifier weakening,
fallback, or frozen-design amendment was required, so AD05 records a go decision
for AD06 measurement. Production still selects direct lowering. The focused
candidate suite, `make check`, `make golden-determinism-test`, and
`make msrv-check` passed.

### AD06 — Measure and decide foundation adoption cost

**Purpose:** replace historical inconclusive timing classifications with
compatible candidate evidence before changing production behavior.

- [x] Build and preserve the final candidate from committed source using the
  same optimized assertion-enabled profile, rustc, flags, runtime, standard
  library, manifest, harness, and host controls as AD01's legacy build. Record
  both build records and binary hashes.
- [x] Run semantic smoke and begin the first full capture. Correct the shared
  array header corruption and expanded scalar-guard evidence defects exposed by
  those attempts, and retain focused regressions for both.
- [x] Bound the corrected candidate with one full-corpus preflight before
  committing hours to repeated captures. Record the exact command, phase,
  timeout, wall-time lower bound, peak RSS, and equivalent legacy result.
- [x] Stop before two qualifying captures when the corrected candidate fails
  the bound. Do not turn a timeout into a timing sample or manufacture a
  comparison from an incomplete capture.
- [x] Retain the manifest, build and patch records, compressed smoke/failure
  records, preflight, hashes, and review decision durably; keep executables and
  repeated assemblies out of Git.
- [x] Record the cost go/no-go decision. On no-go, keep production legacy,
  retain valid evidence and the private checked path, remove any rejected
  measurement bridge, and amend the roadmap with corrective tasks before AD07.

**Tests:** focused shared-array/native and expanded-guard/native regressions,
the public process-argument runtime witness, `make measurement-support-test`,
retained index/hash checks, `make docs-check`, `make check`, and `make
msrv-check`. Timing collection is intentionally outside `make check`.

**Exit criteria:** a go requires compatible resolved evidence for every
configuration. A no-go preserves the legacy default, useful correctness fixes
and exact diagnostic evidence, removes the private measurement bridge, and
schedules correction plus a fresh checkpoint before AD07.

Completed as a no-go on 2026-09-20. The retained
[diagnostic evidence](../../tests/measurements/low_level_compiler/adoption_ad06_no_go_ab1b6f41/README.md)
records the frozen baseline, exact candidate patch and three candidate hashes.
The attempts found and fixed two candidate defects: shared-array initialization
used the inline element offset and overwrote the shared length header, while a
checked scalar operation referenced the MIR block entry instead of the actual
expanded block containing its guard. Focused checked-pipeline and public
process-argument witnesses now cover both cases.

After those corrections, `compile/many-modules-large-cfg` completed with the
preserved legacy compiler in 1.75 seconds and 74,236 KiB peak RSS. The candidate
reached backend emission but did not complete within the bounded ten-minute
preflight; GNU `time` observed 568.85 seconds and 2,438,568 KiB before status
124. This lower bound exceeds legacy wall time by 325 times and peak RSS by 32
times, so repeated qualifying captures would be impractical and could not yield
compatible complete reports. Production remains on direct lowering. AD06C owns
the blocking scalability correction; AD06R repeats the unchanged two-pair
checkpoint after that correction.

### AD06C — Correct checked-backend emission scalability

**Purpose:** make the checked backend capable of completing the maintained
large-CFG workload before another qualifying cost capture.

- [x] Profile request-local native phase durations and peak retained products on
  `compile/many-modules-large-cfg`; identify the concrete superlinear or
  duplicate-work owner rather than weakening verification.
- [x] Add deterministic scale/work counters or a bounded structural regression
  for the cause. Keep long wall-time observation outside ordinary `make check`.
- [x] Correct the owner while preserving all phase receipts, independent
  checking, observation output, exact closure, and target-neutral contracts.
- [x] Demonstrate that one optimized candidate preflight completes within a
  practical bound and no longer approaches the recorded memory amplification.
  Record comparable legacy/candidate phase evidence and update the retained
  no-go record with the corrective handoff.

**Tests:** focused owner and scale regressions, candidate parity tests, `make
check`, `make check-long`, `make msrv-check`, and one bounded full-corpus
candidate preflight outside the ordinary gate.

**Exit criteria:** the corrected candidate completes the maintained large-CFG
preflight with owned phase-cost evidence, no checker or contract is weakened,
and AD06R can run two complete pairs in a practical collection window.

Completed on 2026-09-20 from task baseline `a4272c77`. Temporary streaming
instrumentation in an isolated build assigned the timeout to independent
placement checking: dense location-by-token states, full Jacobi rounds and
whole-catalog mutation scans amplified callables with as many as 20,889 storage
locations/tokens and 586 reachable blocks. The checker now uses sparse
present-fact states, lazy top inputs and a deduplicated deterministic FIFO
worklist. Requirement collection precomputes alias, resource-unit, expiration
and call-slot relations. Static legality, the must lattice, strict replay,
receipts and all target-neutral boundaries remain unchanged.

The optimized candidate completed `compile/many-modules-large-cfg` in 15.21
seconds with 204,568 KiB peak RSS, versus 1.74 seconds and 71,076 KiB for the
preserved legacy compiler. A temporary probe measured 10.40 seconds of placement
work across 530 callables and was excluded from repository source. The retained
[AD06C corrective handoff](../../tests/measurements/low_level_compiler/adoption_ad06_no_go_ab1b6f41/ad06c-corrective-handoff.json)
records exact commands, structural counters and hashes without reinterpreting
the AD06 no-go. The focused checker/profile/evidence tests, candidate parity
suite, `make check`, `make check-long`, and `make msrv-check` passed. AD06R may
now perform the unchanged qualifying two-pair checkpoint.

### AD06R — Repeat and decide foundation adoption cost

**Purpose:** rerun the accepted cost checkpoint after the scalability blocker is
removed; the AD06 no-go evidence remains historical and is not reinterpreted.

- [x] Rebuild and preserve the final committed candidate with the exact AD01
  profile, toolchain, flags, runtime, standard library, manifest and harness.
- [x] Run two independent full paired captures with reversed starting order and
  qualifying warmups/repetitions; retain raw samples, observations, artifacts,
  native output and failure records.
- [x] Replay `compare-foundation`; resolve all 21 configurations and every
  incompatible, invalid or inconclusive classification by correction or
  recapture.
- [x] Correct repeated review regressions or explicitly accept each tradeoff
  with both captures, magnitude, variability, cause, architectural effect and
  owner. Review frame growth independently.
- [x] Retain the qualifying build records, compressed reports, comparison,
  observations, hashes and decision. A second no-go repeats the AD06 control
  flow and still blocks AD07.

**Tests:** `make measurement-support-test`, report/index replay and hash checks,
two qualifying captures, comparator result, focused deterministic artifact and
native replay, and `make docs-check`.

**Exit criteria:** every configuration has compatible resolved evidence and the
foundation cost checkpoint records a go decision or explicitly accepted
reviewed tradeoffs. Only that go permits AD07.

Completed on 2026-09-20 against committed candidate baseline `7c837d6e` plus
the exact retained correction/selection patch. Full pairs `pair-z8t2qwyh` and
`pair-eu7e3bsn` used reversed start order, one warmup, 15 compile samples and
31 native samples per role for all 21 configurations. Every semantic, ABI,
trace, artifact, input and compatibility check passed. A 101-sample independent
supplement resolved the sole noisy native timing within review limits.

The comparator result is `review-required`, with no compatibility or validity
issues. AD06R records a **go with explicit transitional tradeoffs**: checked
phase construction and verification increase compile time/RSS, while baseline
stack placement increases native time, text size, frame size and frame traffic.
The former remains a measured phase-work obligation; LA06 register allocation
and copy coalescing own the latter. Independent re-extraction recognizes every
captured function, finds no frame-limit failure, and records maxima of 167,160
candidate bytes versus 10,472 legacy bytes. The extractor itself was corrected
for compact GNU function directives and the candidate's canonical split
epilogue.

Qualification also exposed and fixed planned optional-box payload projection
and transitive nested-array/literal-backing artifact closure. Focused lowering,
planning and native regressions retain both corrections. The indexed
[AD06R evidence bundle](../../tests/measurements/low_level_compiler/adoption_ad06r_go_7c837d6e/README.md)
contains the build record and patch, full and supplemental pairs, comparison,
frame review, earlier failure records and the explicit decision. Measurement
support, evidence replay/hash checks, focused compiler tests, repository gates
and documentation checks passed. This go permits AD07 without claiming
optimized native code or weakening any check.

### AD07 — Adopt the checked production default

**Purpose:** make one reversible production-boundary change and validate it
before the direct implementation is removed.

- [x] Change the x86-64 target facade so ordinary `backend::emit_assembly`
  always invokes the checked pipeline with request-local reporting/inspection.
  Add no runtime selector or fallback.
- [x] Route all compiler, CLI, golden runner, measurement, and library callers
  through that ordinary facade. Remove AD01's private candidate injection when
  it no longer has a parity role, or ledger it for mandatory AD08 removal if
  legacy differential tests still require it.
- [x] Update production-facing error, report, metric, and checkpoint tests to
  assert the checked path without naming rollout tasks or pilot concepts.
- [x] Run the complete supported configuration matrix through the actual default,
  including assembler/linker/native/ABI/trace/artifact/determinism behavior.
- [x] Record the exact adoption base and validation results. If any exit gate
  fails, restore only the facade selection to the still-present direct entry in
  this task, retain useful diagnostics/tests, and schedule correction before
  retrying. Do not add automatic fallback.

**Tests:** focused target-facade/default-selection tests, `make check`,
`make check-long`, `make msrv-check`, public report/inspection determinism, C ABI
and runtime probes, and a nonqualifying current-default foundation smoke.

**Exit criteria:** the checked LIR pipeline is the unconditional production
default and all adoption gates pass. The direct source remains temporarily
available only as AD08 deletion material and is unreachable from production.

The first cutover attempt on 2026-09-20 started from committed AD06R baseline
`0b1230af`. The facade, ordinary driver reporting and inspection were switched
without a selector or fallback; focused public-shaped backend, inspection and
request tests passed after replacing direct-emitter symbol assertions with
observable behavior. The complete `skald-compiler` library suite then reported
3,401 passes and 146 failures. At least 20 failures were checked-pipeline
compilation errors: 11 in lowering, six in selection and three in planning.
The remaining failures include direct-backend assembly-shape assertions, but
also native behavioral witnesses, so they cannot all be dismissed as AD08 test
migration.

Per the checkpoint rule below, the facade and all attempted source/test changes
were restored to `0b1230af`. No production selector, fallback, partial cutover,
or residual transition code remains. The restored tree passes the five-test
private candidate adoption suite, `make check`, `make docs-check`, and
`git diff --check`. Long and MSRV cutover gates were not run because the
complete compiler gate had already made the attempt a no-go. The failure
inventory is recorded as
[discovery D03](../roadmaps/LOW_LEVEL_COMPILER_ADOPTION_DISCOVERIES.md#d03--ad07-cutover-coverage-gaps);
At that checkpoint AD07 remained incomplete until AD07C resolved it and the
full gate could be rerun.

AD07 was retried from committed CC08 endpoint
`ccbb5e95a0f51317ec34c579d388e9b23dfe7ad8`; the adoption change is
still uncommitted for the user's PR-sized commit, so its final commit ID is
pending. Both quiet `backend::emit_assembly` and observed driver requests now
run the checked native pipeline unconditionally. The implementation selector
and duplicate candidate backend adapter are gone; only a `cfg(test)` complete
artifact-retention policy and candidate-named test compatibility helpers remain
for mandatory AD08 reconciliation. Direct lowering is test-only and has no
production caller. Public request tests and the maintained production adoption
matrix cover default/none MIR schedules, enabled/omitted tracing, reachable and
test-only complete retention, all low-level checkpoints, reports/metrics,
assembler/linker/native execution, process arguments, ownership, atomic
publication, and cross-process deterministic products.

`make check` passed with 3,562 compiler-library tests and 650 goldens.
`make check-long` passed with 650 full-determinism and 650 release goldens,
Rust 1.82 MSRV checking, runtime-trace and generic-Vec benchmarks, 10,000-case
robustness, and the range-loop target. The initial long-gate attempts exposed
two measurement scripts tied to direct-emitter assembly spelling; both now
recognize checked output and retain meaningful checks without inventing trace
event counts. All 61 measurement-support tests pass. The nonqualifying
current-default two-workload foundation smoke is retained under ignored
`build/measurements/low-level-compiler/adoption-ad07-smoke/pair-e4g005ho/`;
it is functional compatibility evidence, not a new cost decision. AD07 is a
go; AD08 may remove the direct implementation after the user commits this
validated cutover.

### AD07C — Close full-suite cutover gaps

**Purpose:** turn the failed cutover into explicit checked-pipeline coverage
before retrying the production-boundary change.

- [x] Capture a stable manifest of every failed full-suite witness and classify
  each as a checked planning/lowering/selection defect, native behavior defect,
  durable implementation-neutral contract, or direct-emitter shape assertion.
- [x] Repair checked-pipeline defects under their phase owners with focused
  regressions. Preserve independent verification and do not add fallback,
  eligibility, or production selection logic.
- [x] Move durable behavior witnesses onto public or phase-owned checked paths.
  Keep direct-emitter spelling/offset/register tests isolated as AD08 deletion
  input rather than weakening them or treating them as production contracts.
- [x] Reapply the minimal cutover in an isolated working diff and prove the
  complete compiler suite passes before retrying AD07. Record the exact test
  count and remaining direct-only witness disposition.
- [x] Decide whether the size of the classified work requires a focused design
  proposal and child roadmap; do so before implementation if failures cross
  several independent phase owners.

**Tests:** focused regressions for every corrected phase defect; checked native,
ABI, trace and ownership witnesses; the complete `skald-compiler` library suite
under the isolated cutover; `make check`; and `git diff --check`.

**Exit criteria:** the same unconditional cutover that failed from `0b1230af`
passes the complete compiler suite with every former failure either corrected
or deliberately reassigned as a direct-only AD08 deletion witness. AD07 may
then be retried without broadening its boundary-only scope.

The stable
[146-witness manifest](../../tests/measurements/low_level_compiler/adoption_ad07_cutover_no_go_0b1230af/README.md)
classifies the first observed barriers as three planning defects, eleven
lowering defects, six selection defects, six durable contracts, and 120
direct-emitter shape dependencies. Several shape-coupled tests contain later
native assertions, so their behavior remains an explicit migration obligation.
Because correction crosses independent phase and test owners, the work is
split by the accepted [focused design](LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_DESIGN_PROPOSAL.md)
and [archived child roadmap](LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_ROADMAP.md).
Its cumulative review closed from correction endpoint `173ee0868765ea590cc0fbac6ae20050e4ad0d87`.
The [complete isolated proof](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md)
passes `make check`: 3,562 compiler-library tests, 53 cross-process
determinism tests, and 650 golden cases. The temporary patch was reversed and
the restored production gate passed; there is no selector or fallback. All 146
original and 14 supplemental witnesses are reconciled, with 100 direct-only
shape witnesses assigned to AD08. AD07C is complete. AD07 may retry the
boundary-only production cutover, while AD08 retains ownership of direct-test
removal.

### AD08 — Retire direct lowering and transition scaffolding

**Purpose:** remove duplicate backend ownership once the checked default has a
validated rollback commit.

- [x] Delete the superseded direct legality/layout/planning, lowering, machine,
  frame, runtime-trace expansion, artifact closure, literal/static, symbol, and
  emission implementations identified by AD01. Preserve only canonical facts
  or projections consumed by the checked path under accurate owners and names.
- [x] Migrate durable semantic, ABI, runtime, and failure tests to public or
  phase-owned suites. Remove incidental assertions about legacy scratch
  registers, offsets, labels, instruction spellings, or assembly organization.
- [x] Delete differential-only fixtures, implementation selectors, comparison
  adapters, fallback/eligibility gates, old planning observers, and old/new
  aliases. Search committed history as well as the current diff for scaffolding
  introduced in AD01-AD07.
- [x] Remove remaining `pilot`, `legacy`, rollout, and task-code vocabulary from
  production code and current tests where it no longer describes a real concept.
- [x] Remove residual `cfg_attr(not(test), allow(dead_code))` and private facade
  `allow(unused_imports)` annotations carried for deferred native consumption.
  Retained annotations need a narrow current reason and owner in the ledger.
- [x] Prove there is one implementation of selection, ABI assignment, placement
  policy, frame planning, physical realization, artifact closure, trace
  expansion, and assembly emission.
- [x] Record the legacy-retirement go/no-go decision. Any hidden caller,
  unowned invariant, or missing replacement witness blocks deletion completion
  and LA05 closure; it does not justify a production fallback.

**Tests:** symbol/module searches, phase dependency guards, all migrated owner
tests, `make static-check`, `make compiler-test`, `make golden-test`,
`make golden-determinism-test`, `make msrv-check`, and `git diff --check`.

**Exit criteria:** direct MIR-to-assembly lowering and all temporary adoption
scaffolding are absent; every retained test and allowance has a continuing
owner; production contains one checked native pipeline.

AD08 retirement is a **go**. The [retirement record](LOW_LEVEL_COMPILER_ADOPTION_RETIREMENT.md)
names the retained canonical fact owners, replacement witness evidence, exact
annotation dispositions, and passed gates. AD09 still owns the broader living
documentation rewrite; AD10 reviews the cumulative architecture.

### AD09 — Publish living contracts and reconcile migration records

**Purpose:** make current documentation and maintained evidence describe the
adopted architecture before the cumulative closing audit.

- [x] Rewrite backend and phase documentation around checked planning, LIR,
  selection, baseline placement, frame planning, physical verification, typed
  closure, and deterministic target emission. Remove direct-backend and private
  pilot descriptions.
- [x] Update low-level IR, physical realization, placement checking, reporting,
  debugging, testing, runtime ABI, trace, profile, and measurement guidance for
  production ownership, public observation labels, streaming checkpoints,
  failure behavior, and accepted cost evidence.
- [x] Reconcile every operation/helper/configuration row and retained-artifact
  obligation in `LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md` with final source and
  durable tests. Move independent actionable findings to an indexed discoveries
  record rather than broadening this roadmap.
- [x] Update the overarching architecture, cleanup audit A22, optimization
  catalog/discoveries, and active index to mark LA05 implemented and LA06 as the
  next separate workstream. Do not claim register allocation or A22 complete.
- [x] Prepare the migration coverage record for archival after AD10 validation;
  preserve it as historical evidence rather than living architecture.
- [x] Reconcile the transition ledger and identify any substantial gap that
  requires an explicit corrective task before cumulative closure.

**Tests:** `make docs-check`, `make docs-test`, current-source symbol/link
searches, coverage-to-test spot checks across every feature family, and
`git diff --check`.

**Exit criteria:** living documents contain one coherent adopted architecture,
all historical rollout claims are confined to roadmap/archive records, and the
coverage/ledger audit has no unexplained artifact or missing owner.

AD09 reconciled living backend, driver, phase, inspection, reporting, runtime,
testing, debugging and measurement guidance with the checked production source.
The [coverage record](LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md#adopted-owner-and-witness-map)
preserves every migration-era operation, helper and configuration row while
mapping each family to its adopted owner and durable tests. The transition
ledger above has committed AD03/AD04/AD06/AD06R provenance; the AD08 retirement
record accounts for all 186 retained item-scoped allowances. No unexplained
transition artifact or substantial corrective gap was found. The 38 native
pipeline tests, including policy/schedule and feature-family witnesses, pass;
the renamed cross-process witness passes after its terminology cleanup.
`make docs-check`, `make docs-test`, `cargo fmt --all --check` and
`git diff --check` pass. The ordinary `make check` gate also passes, including
3,107 compiler-library tests and 650 golden cases. AD10 still owns the
cumulative baseline diff, final allowance review, artifact-free full repository
gate and archival decision;
allocation and A22 completion remain separate work.

### AD10 — Cumulative foundation review, cleanup, and closure

**Purpose:** review LA01-LA05 as one architecture, remove cross-task residue,
and leave an artifact-free, documented foundation ready for LA06 design.

- [x] Review `git diff 495debd3..HEAD` and the LA05 implementation-baseline diff
  using `--stat`, `--name-status`, and full patches. Include staged, unstaged,
  and untracked work; distinguish unrelated intervening commits.
- [x] Read phase and target boundaries as one design. Verify final-MIR authority,
  target neutrality, consuming edits, independent checks, exact snapshot/parent
  receipts, sparse bodies, trace omission, ABI ownership, baseline placement,
  typed closure, deterministic output, and request-local observation.
- [x] Reconcile every ledger entry with current source and `git log -S` where
  needed. Search beyond it for duplicate implementations, selectors, adapters,
  compatibility aliases, gates, allowances, dead exports, test-only production
  seams, stale comments, and experimental names.
- [x] Make small cleanup/consistency fixes directly. Add an explicit corrective
  task for any substantial correctness, architecture, portability, or evidence
  gap; do not close around it.
- [x] Verify retained measurements, synthetic-target tests, public parity tests,
  living documentation, and final interfaces. Run the full gates from an
  artifact-free snapshot or clean checkout.
- [x] Record the reviewed baseline and endpoint, residual uncommitted changes,
  final artifact dispositions, cost decision, adoption/deletion commits, and
  validation results.
- [x] Mark the roadmap complete, archive it and the reconciled migration coverage
  record, update both indexes and all links, and leave the closing change for the
  user to commit. Record LA06 register-allocation design as the next workstream.

**Tests:** focused backend/driver/phase/portability tests; `make check-long`;
`make msrv-check`; `make measurement-support-test`; retained measurement replay;
documentation/link checks; clean-tree or artifact-free snapshot confirmation;
and final cumulative diff review.

**Exit criteria:** one production checked low-level compiler remains; all LA05
and inherited transition artifacts are reconciled; foundation behavior, cost,
portability, observations, and documentation have accepted evidence; the
roadmap and coverage record are archived; LA06 has a clean handoff.

AD10 reviewed the program patch and file inventory from `495debd3` through
`4e18b517` (614 files, including the LA01–LA04 phase/model/target work), and
the adoption implementation patch from `2e7e3a42` through `4e18b517` (390
files). The intervening golden-artifact ownership commit `edff66b5` is
independent of this program. The working tree was clean at the endpoint; the
closing edits in this task await the user's commit. Historical stored patch
files and one older measurement script contain whitespace flagged by a
baseline-wide `git diff --check`; the closing diff has no whitespace errors.

The final source has one x86 entry, through `native::compile_native_pipeline*`.
Final MIR supplies planning; lowered and selected products carry exact
snapshot/parent receipts, consuming edits and independent checks. The native
pipeline retains sparse bodies, trace omission, target-owned ABI facts,
verified baseline placement, typed physical closure and deterministic output.
The driver remains the request-local report/inspection owner. Synthetic
AArch64-shaped tests protect shared contracts without registering a second
backend. The ledger rows above reconcile to their named owners and deletion
commits: production cutover `f7e9bb29`, direct retirement `cc16757a`, and
living-document reconciliation `4e18b517`. `git log -S` confirms removal of
candidate policy and direct planning observer. The remaining 186 item-scoped
allowances have the test and portability owners recorded in the retirement
record; the native phase profiler is test-only and does not select an emitter.
Two stale candidate names in negative tests were changed to neutral invalid
inputs. No corrective architecture gap was found.

AD06R's two-pair go decision accepts measured compile/RSS, native runtime,
text-size and frame costs as transitional baseline-placement tradeoffs; it
does not claim optimized native code. The retained evidence and phase tests
remain executable. Allocation and copy coalescing belong to LA06, while the
independent checked-pipeline cost and target-neutral diagnostic follow-ups
remain in the active discoveries record.

Validation: the current worktree passed `cargo fmt --all -- --check`,
`make docs-check`, and `git diff --check`. In an artifact-free snapshot of
`4e18b517` plus the pending closing edits, `make check-long` passed after the
snapshot was given Git metadata for benchmark provenance: workspace/runtime
tests, 650 full-determinism goldens, 650 release goldens, MSRV checking, six
extended robustness tests with 10,000 generated cases, the generic-vector
measurement and the range-loop target check. The first snapshot attempt passed
through robustness but stopped at the vector benchmark because its tar-only
copy lacked `.git`; the complete retry passed. `make measurement-support-test`
passed 61 tests, and the retained pre-migration evidence verifier passed with
its historically inconclusive timing outcome. The AD06R cost evidence is also
replayed by the measurement-support suite. The only residual changes are this
uncommitted closing diff, including archived records and two test-input edits;
the user owns the closing commit.

## Go/no-go control flow

AD05, AD06/AD06R, AD07, and AD08 are mandatory checkpoints, not informational tasks.

| Checkpoint | Required go evidence | No-go disposition |
| --- | --- | --- |
| AD05 public-adapter readiness | Complete public-shaped parity, observation correctness, determinism, and portability review | Keep legacy default; retain sound adapters/tests; insert corrective tasks before measurement |
| AD06/AD06R foundation cost | Two compatible full pairs; every workload resolved; repeated review triggers corrected or explicitly accepted | Keep legacy default; retain valid evidence; remove rejected bridges; complete AD06C and retry before cutover |
| AD07 production adoption | Unconditional checked default passes focused, complete, long, MSRV, native, ABI, trace, artifact, and observation gates | First attempt from `0b1230af` restored the direct facade after 146 compiler-suite failures; AD07C corrected the gaps; the retry from `ccbb5e95` passed all adoption gates without fallback |
| AD08 legacy retirement | No production caller or unique invariant remains; replacement witnesses and owner searches complete | Leave source temporarily unreachable but present; add corrective task; do not call LA05 complete |

A no-go does not discard independently accepted phase contracts, private
pipeline correctness, tests, measurement support, or evidence. It also does not
authorize skipping the checkpoint or carrying two selectable production paths.

## Transition artifact ledger

AD01 fills exact introducing commits and expands grouped rows before code work.
Every later task updates disposition as artifacts are added, removed, or
retained. A clean working tree never implies that a committed bridge is gone.

| Artifact | Present owner / purpose | Introduced | Removal or retention owner | Status |
| --- | --- | --- | --- | --- |
| `x86_64_sysv::native::pipeline`, `compile_native_pipeline*`, `NativePipelineError` | Production-owned no-fallback orchestration and typed compilation/observation failures | Renamed/reworked from `2d252cc3` in AD02 | Retain orchestration/error owner | Retained production owner |
| Direct `emit_direct_assembly_observed` and `planning::PlanningObserver` | Former direct x86 shape tests | `7e6557fd`; isolated in AD07 | AD08 deleted after CC07 witness reconciliation | Removed |
| Direct `abi`, `array_legality`, `artifacts`, `emit`, `frame`, `legality`, `literal_data`, `lower`, `machine`, `planning`, `runtime_trace`, `static_fields`, and `symbol` owners | Former MIR-to-assembly implementation | Exact per-owner history in [AD01 inventory](LOW_LEVEL_COMPILER_ADOPTION_INVENTORY.md#direct-backend-ownership) | AD08 deletion | Removed; only checked native implementation remains |
| `x86_64_sysv::{layout,dispatch,fact_projection,trace_projection}` | Canonical target layout, dispatch, semantic and trace facts for checked planning | `879bfb47`; semantic expansion `b0536e52`; trace projection in AD08 / `cc16757a` | Retain under checked target fact ownership | Retained production facts; no assembly emission |
| Shared phase item allowances and facade re-exports | 329 pre-AD08 `cfg_attr` annotations in backend; 143 redundant removed | LA01-LA04 history; AD08 [retention ledger](LOW_LEVEL_COMPILER_ADOPTION_RETIREMENT.md) | Phase-owned current test/portability surfaces; AD10 cumulative review | 186 item-scoped retained with explicit owners |
| `NativePipelineInspection` and private checkpoint writer path | Requested-only verified checkpoint adapter | `bcf4cb6d`; renamed in AD02 | Replaced in AD04 by the driver inspection contract | Removed; no residual symbol or private writer entry |
| `LowLevelCheckpoint`, `LowLevelInspectionSelection`, `LowLevelInspector`, and backend presentation session | Borrowed render-only low-level streams composed by `CompilationInspectors` | AD04 / `fa3b61a8` | Retain as the request-local inspection boundary; AD10 reviews residual surface | Retained production boundary; checked producer is the default |
| Native pipeline profiling seam and phase names | Test-only phase-cost support subordinate to the production orchestrator | `2d252cc3`; expanded through LA04; renamed in AD02 | AD03 retains only production-owned measurement support | Retained test seam |
| `backend::observation`, native pipeline phase reporting, and `driver::observation::BackendReportAdapter` | Target-neutral request-local backend events translated by the driver into public reports | AD03 / `baad9c2d` | Retain the neutral event boundary; AD10 reviews residual surface | Retained production boundary; private adapter |
| `CandidateArtifactPolicy` and candidate-named driver test helpers | Former test-only artifact policy and compatibility aliases | `e2461ca0`; expanded in AD05; selector removed in AD07 | AD08 migrated callers to ordinary entries | Removed |
| Singleton checked-source driver adapters and `test_support` checked source/MIR helpers | Former checked-only aliases | CC06, committed in `c5b201df`; switched in AD07 | AD08 migrated callers to ordinary facade | Removed |
| Whole-target `#[cfg_attr(not(test), allow(dead_code))]` | Kept direct implementation for old tests after cutover | AD07, committed in `f7e9bb29` | AD08 removed with direct modules | Removed |
| Preserved direct compiler/runtime and [build record](LOW_LEVEL_COMPILER_ADOPTION_INVENTORY.md#baselines-and-preserved-legacy-build) | Compatible historical baseline | AD01 from clean `2e7e3a42` archive | Retain small records/hashes; executable stays out of Git and may be discarded after accepted evidence | Historical evidence; local binary optional |
| AD06 no-go smoke, failure, build-patch and bounded-preflight records | Diagnostic foundation cost decision | AD06 / `a4272c77` | Retain through AD10 and future architecture review; never reinterpret as a qualifying pair | Retained in Git; production bridge absent |
| AD06R paired raw reports, comparison, frame review and decision | Foundation cost acceptance after scalability correction | AD06R / `0b1230af` | Durable evidence retained through AD10 and future architecture review | Retained go with explicit transitional tradeoffs |
| Direct differential tests and comparison fixtures | Temporary behavioral/cost oracle | AD01-AD06 as needed | AD08 after CC07 witness reconciliation | Removed; checked/public semantic witnesses retained |
| Synthetic target fixtures and malformed verifier inputs | Durable portability and independent-checking evidence | LA01-LA04 history | Retain while shared target contracts exist | Retained |
| Semantic goldens, native execution, C/runtime ABI probes and deterministic reporting tests | Durable observable-behavior evidence | Existing/history | Retain under public/compiler/golden owners | Retained |

## Ordering and dependencies

AD01 freezes evidence and ownership before source moves. AD02 establishes the
normal pipeline/error boundary that AD03 reporting and AD04 inspection adapt;
those two tasks may be split further but both must finish before AD05. AD05
proves correctness and portability while rollback is trivial. AD06 recorded a
cost no-go, so AD06C corrected emission scalability and AD06R repeated the
checkpoint using the final candidate. Its reviewed go permitted AD07's first
cutover attempt; full-suite failures caused the specified rollback. AD07C
corrected those gaps, and AD07 passed the actual default gates. AD08 removes
the direct path after the user commits the cutover. AD09 publishes the final contracts,
and AD10 reviews the complete committed history and archives the records.

Do not begin LA06 allocation design until AD10 closes this roadmap. Allocation
must consume the adopted checked placement boundary rather than influencing the
foundation cost decision or preserving an obsolete direct backend.
