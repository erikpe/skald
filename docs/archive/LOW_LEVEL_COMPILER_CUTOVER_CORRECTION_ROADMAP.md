# Low-Level Compiler Cutover Correction Roadmap

Status: complete; CC01–CC08 closed after cumulative review on 2026-09-21.
Implementation baseline: `0b1230af`.
Reviewed implementation endpoint: `173ee0868765ea590cc0fbac6ae20050e4ad0d87`;
CC08 documentation and archive changes await the user's local commit.
Design: [cutover correction proposal](LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_DESIGN_PROPOSAL.md).
Evidence: [first cutover no-go bundle](../../tests/measurements/low_level_compiler/adoption_ad07_cutover_no_go_0b1230af/README.md).

Close the complete-suite gaps discovered by the first checked-pipeline cutover,
then hand a proven boundary-only change back to AD07. This roadmap is the
focused implementation of parent task AD07C.

## Scope and invariants

- Production remains on direct lowering until AD07; correction work uses
  private checked or phase-owned test paths.
- Structured failures are fixed by their owning phase without fallback,
  eligibility, retries, or weaker verification.
- Durable behavior is retained through checked or public tests. Direct symbol,
  register, offset, instruction, frame, and helper shape is isolated for AD08.
- Native assertions hidden behind shape failures are rerun before final
  disposition.
- The final proof uses the same unconditional cutover boundary as the failed
  attempt and is rolled back after evidence is recorded.
- Register allocation, new optimization, performance recovery, and unrelated
  backend cleanup remain out of scope.

## Progress

- [x] CC01 — Freeze reproducer and witness ownership
- [x] CC02 — Correct planning-domain coverage
- [x] CC03 — Correct selected-reference publication
- [x] CC04 — Correct optional-box and trace lowering coverage
- [x] CC05 — Isolate direct x86 emitter witnesses
- [x] CC06 — Migrate public and cross-phase contracts
- [x] CC07 — Prove the complete suite under isolated cutover
- [x] CC08 — Cumulative review, cleanup, and closure

## PR-sized implementation sequence

### CC01 — Freeze reproducer and witness ownership

**Purpose:** make the 146-test result reproducible and assign every witness
before corrections change the failure surface.

- [x] Reproduce the minimal cutover from `0b1230af` and verify the retained raw
  log and 146-row manifest against a fresh complete compiler-library run.
- [x] Add final-intent columns that identify the phase regression, durable
  checked/public test, or direct-only AD08 owner for every row.
- [x] Identify tests containing native assertions after a shape barrier so no
  behavior witness is discarded or mistakenly declared covered.
- [x] Record the exact cutover patch and toolchain with the evidence bundle.

**Tests:** manifest count/hash checks, focused facade/candidate tests, fresh
`cargo test -p skald-compiler --lib` under the isolated cutover, and
`git diff --check`.

**Exit criteria:** all 146 witnesses reproduce or have an explained stable
replacement, and each has one correction or deletion owner.

Completed on 2026-09-20 from committed roadmap boundary `412b8813`. The exact
[minimal cutover patch and build record](../../tests/measurements/low_level_compiler/adoption_ad07_cutover_no_go_0b1230af/README.md)
reproduced all 146 original witnesses and the same 3 planning, 11 lowering, and
6 selection errors. Five focused candidate tests and the request-seam
equivalence test passed. The smaller reproducer also exposed 14 stale tests
that the first attempt had already adapted; the supplemental manifest assigns
them to CC05/CC06. All original rows now have source, correction task, final
owner and intent. Fifty-five direct-shape rows identify a later native check.
The isolated patch was reversed after capture, leaving production unchanged;
the restored compiler-library suite passes all 3,547 tests.

### CC02 — Correct planning-domain coverage

**Purpose:** make planning accept all supported program-domain shapes exposed by
module imports and polymorphic static closure.

- [x] Minimize the three `InvalidDomain` failures into planning-owned fixtures.
- [x] Correct canonical domain construction without querying later phases or
  weakening plan verification.
- [x] Prove qualified imports, selective imports, and polymorphic box statics
  retain their required declarations and artifacts.

**Tests:** focused planning publication/verification tests and the three
originating repository witnesses through the checked path.

**Exit criteria:** all three planning failures compile through verified plans;
malformed-domain negatives still fail at planning.

Completed on 2026-09-21. Planning now treats class IDs as canonical identities
rather than an inheritance topological order: forward-ID imported bases are
accepted, while unknown and cyclic bases remain rejected by domain and layout
verification. Canonical type collection now includes static-field types, so a
polymorphic optional-box type used only by static storage receives the layout
needed by storage and generated-artifact planning. Phase-owned fixtures cover
qualified and selective imported bases plus the static-only type closure. The
three original witnesses run through the private checked pipeline; the
polymorphic static witness also executes natively with the expected result.
Planning, plan-verification, resolver-module, shared-optional-box, and the full
3,550-test compiler library suites pass with production still on direct
lowering.

### CC03 — Correct selected-reference publication

**Purpose:** preserve values referenced by failure-only logical branches while
keeping selected publication independently checked.

- [x] Minimize the six logical-boundary failures into selection-owned fixtures.
- [x] Repair selection/reference publication at the responsible identity or
  operand projection boundary.
- [x] Retain control-flow and unreachable-edge checks, including left-failure
  short-circuit behavior.

**Tests:** selection publication negatives and the six logical-boundary
witnesses through the checked path.

**Exit criteria:** all six fixtures publish verified selected programs without
accepting dangling or cross-snapshot references.

The six failures shared one selected-verification mismatch: complete-artifact
plans retain zero-initialized inactive static storage for selected bodies, but
the verifier required static effects to reference active storage. Its
selection-owned fixture now checks active and retained storage publication and
rejects an undeclared static. The six original logical-boundary witnesses run
through the private checked path, including skipped operands, selected failure
paths, and left-failure short-circuiting. Existing selected snapshot-boundary
checks remain in place.

### CC04 — Correct optional-box and trace lowering coverage

**Purpose:** make checked lowering accept the eleven supported MIR shapes that
the cutover exposed.

- [x] Group and minimize the failures by missing optional-box, ownership,
  initializer, and runtime-trace lowering rule.
- [x] Add lowering-owned regressions before extending the relevant lowering
  owner; preserve consuming-edit and snapshot checks.
- [x] Rerun the originating compiler, driver, and backend witnesses through the
  checked pipeline without relying on direct assembly names.

**Tests:** focused lowering verification/publication tests plus all eleven
originating witnesses.

**Exit criteria:** all eleven supported inputs lower and verify, while adjacent
invalid MIR continues to fail with typed lowering context.

The eleven witnesses reduce to four ownership boundaries: generated release
must recognize an optional-box finalizer signature; aggregate optionals with
nested shared owners need retain/release helpers; scalar-only optional cleanup
must not claim a generated-call attribution dependency; and complete plans
must retire default constructors for inactive arrays after MIR removes their
bodies. Focused planning and lowering regressions cover those rules. All eleven
originating witnesses now exercise the private checked path; their native
ownership, failure, and trace assertions remain intact. Direct assembly-shape
assertions retained by two mixed witnesses are explicit CC05/CC06 migration
input.

### CC05 — Isolate direct x86 emitter witnesses

**Purpose:** prevent legacy implementation tests from following the public
facade across the cutover while preserving useful behavior for migration.

- [x] Route direct backend unit suites through one narrow test-only direct
  emitter helper with no production visibility or selection effect.
- [x] Split mixed tests so direct symbol/register/offset/instruction assertions
  remain explicit AD08 deletion input and native/ABI/ownership/trace behavior
  has a checked-path witness.
- [x] Update the transition ledger with exact direct-only modules/helpers and
  their AD08 removal owner.

**Tests:** affected x86 backend suites against both explicit direct shape and
checked behavior paths; symbol and visibility searches.

**Exit criteria:** a production facade change cannot silently retarget a direct
emitter unit test, and every hidden native assertion has run on checked output.

The x86 test-only direct emitter is independent of the production facade.
Raw-MIR, source, source-backed trace, retained-artifact, and static-shutdown
adapters now route through it. For the 53 direct-shape witnesses with a later
native assertion, checked execution runs before any direct shape assertion;
AD08 retains these checked assertions while deleting the direct-specific
assertions and adapters. Direct instruction rewriting that fabricates saturated
owner or optional guard state remains an implementation-only AD08 deletion
input: its checked run covers the unmodified program, not the fabricated
state. The original source and final ownership for all 91 direct-shape rows
remain enumerated in the CC01 witness-disposition manifest. This work also
exposed and fixed a nested optional-array lowering error: the inner tagged
optional must be copied and cleaned through its presence-aware lifecycle,
rather than treating its presence word as an array handle.

### CC06 — Migrate public and cross-phase contracts

**Purpose:** remove direct assembly details from driver, MIR, pass, resolver,
and type-checker tests while retaining their actual contracts.

- [x] Replace private symbol/instruction assertions with owning-product,
  public-compilation, checked-phase, or native behavior assertions.
- [x] Update reporting expectations for checked phase events and retain
  request-local ordering, quiet mode, failure, repetition, and concurrency.
- [x] Specify reachable artifact publication for cyclic module selection and
  keep deterministic output coverage without whole-assembly equality.
- [x] Preserve artifact-mode and runtime-trace behavior without direct symbol
  vocabulary.

**Tests:** affected driver, MIR, pass, resolver, and type-checker suites through
the private checked seam; reporting and inspection determinism.

**Exit criteria:** all six durable contracts and all non-backend shape-coupled
witnesses pass for semantic reasons on the checked path.

The six durable contracts and the CC06 non-backend witness inventory now use
phase-owned MIR/HIR assertions, the private checked driver or backend seam,
and native results where execution is the contract. Reporting tests validate
request-local top-level ordering and balanced nested checked phases, including
quiet, repeated, and parallel observations. For cyclic selection, resolved,
typed, and MIR products remain deterministic after entry normalization; each
selected entry has deterministic checked output and executes correctly.
Reachable artifact selection may legitimately produce different assembly for
the two entries, so whole-assembly equality is not a cross-entry contract.
CLI assembly-mode tests retain artifact publication, output-path, and trace
omission checks without relying on private trace symbols; process-level trace
determinism compares the observable status and diagnostic text. A test-only
singleton checked-driver adapter was added alongside the existing request
candidate seam; AD07 must retire both when production adopts the checked path.
The two type-checker floating-point witnesses were renamed from their
assembly-determinism names to checked-native-execution names; the CC01 manifest
keeps their original test identities as historical evidence.
The 3,556-test compiler library suite passes with production still on direct
lowering.

### CC07 — Prove the complete suite under isolated cutover

**Purpose:** establish that AD07 can return to a boundary-only production
change.

- [x] Reapply the minimal unconditional cutover with no selector or fallback.
- [x] Run the complete compiler library suite and reconcile every result with
  the original 146-row manifest.
- [x] Record exact pass/fail counts, remaining direct-only witnesses, patch,
  toolchain, and hashes in an appended evidence bundle.
- [x] Roll back only the isolated facade/test-selection diff after the proof run,
  retaining accepted corrections and evidence.

**Tests:** focused default-selection tests,
`cargo test -p skald-compiler --lib`, `make check`, and `git diff --check`.

**Exit criteria:** the isolated unconditional cutover passes the complete
compiler suite and repository check; every original failure has a verified
disposition; production remains unchanged for the AD07 review boundary.

The initial isolated compiler-library run passed 3,556 tests with zero failures. All
146 original and 14 supplemental failure witnesses passed; three historical
names have explicit replacements. One hundred manifest rows remain direct-only
shape witnesses owned by AD08, with their checked-native behavior split out.
Five additional compiler tests and two CLI tests were corrected when the full
proof exposed residual direct-shape assertions. The exact patch, reconciliation,
toolchain, hashes, logs, and rollback are in the [CC07 evidence bundle](../../tests/measurements/low_level_compiler/cutover_correction_cc07_c5b201df/README.md).

The first cutover `make check` was interrupted after the checked deep indexed
array determinism test ran for at least 15 minutes. The isolated patch was
reversed; the accepted test corrections remained. The compile-cost finding is
recorded in the [adoption discoveries](../roadmaps/LOW_LEVEL_COMPILER_ADOPTION_DISCOVERIES.md).

The [focused deep-array profile](../../tests/measurements/low_level_compiler/deep_array_compile_cost_cc07_c5b201df/README.md)
now identifies repeated owner-prefix lowering as the source of superlinear LIR
growth and full active-state scans during placement checking as a second cost.
The investigation changed no production or gate code.

The [prefix-lowering correction checkpoint](../../tests/measurements/low_level_compiler/deep_array_prefix_fix_c8ffdbd2/README.md)
reduces the checked depth-8 compile from 6.98 to 0.57 seconds; depth 16 now
finishes in 2.40 seconds. All 3,558 compiler-library tests and the six-test
generative robustness suite pass under the isolated cutover. The subsequent
cross-process determinism suite has 50 passes and three failures: two
`AbsentBody` fixture errors and one direct-emitter assembly-shape assertion.
The isolated patch was reversed after that checkpoint. The subsequent
[complete CC07 proof](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md)
records the correction of those three contracts and further checked planning,
reachability, and lowering gaps exposed by the full golden corpus. With the
same unconditional cutover reapplied, `make check` passes: 3,562
compiler-library tests, 53 cross-process determinism tests, and 650 golden
cases, with no failures or cancellations. `make msrv-check` also passes. The
isolated patch was then reversed while retaining the accepted corrections;
the restored production gate passes as well. CC07's exit criteria are met.

### CC08 — Cumulative review, cleanup, and closure

**Purpose:** review the correction as one change and return a clean cutover
handoff to the parent roadmap.

- [x] Review `git diff 0b1230af..HEAD`, including committed history and local
  changes, for temporary adapters, duplicated fixtures, widened visibility,
  stale direct assumptions, and task vocabulary outside roadmap records.
- [x] Reconcile the manifest, parent transition ledger, discovery D03, design,
  readiness record, and migration coverage with final source and tests.
- [x] Run the final repository and documentation gates from an artifact-free
  snapshot, archive this design/roadmap, and mark parent AD07C complete.
- [x] Record the exact correction endpoint and make AD07 the next task without
  carrying any production selector or fallback.

**Tests:** all task-focused suites, `make check`, `make docs-check`, supported
toolchain checks required by changed Rust syntax/manifests, and
`git diff --check`.

**Exit criteria:** all correction artifacts have a final owner, the complete
suite proof is retained, this roadmap is archived, and AD07 is again a minimal
production-boundary task.

The cumulative review spans `0b1230af..173ee086` (ten commits, CC01–CC07 and
two compile-cost checkpoints) plus this closing documentation change. It found
no production selection, fallback, profiling instrumentation, duplicate
implementation, or widened correction-only export. The accepted planning,
lowering, selection, reachability, and contract-test corrections remain under
their phase owners. The 146 original and 14 supplemental manifest rows are
accounted for in the CC07 reconciliation; 100 direct-only shape witnesses are
explicit AD08 deletion input. The test-only direct emitter, private candidate
driver seam, and checked source/MIR helpers remain intentionally available
until AD07/AD08 as recorded below and in the parent ledger. The isolated patch
is evidence only and was reversed; production remains on direct lowering.
The pre-existing x86-specific error mapping in shared retained-resource
extraction is recorded as a deferred second-target concern in the
[adoption discoveries](../roadmaps/LOW_LEVEL_COMPILER_ADOPTION_DISCOVERIES.md).

The complete isolated cutover and restored-production gates passed in the
[CC07 proof](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md).
The final artifact-free source snapshot passed `make check`, `make docs-check`,
and `make msrv-check`; the closing worktree passed `git diff --check`. The
reviewed committed endpoint is
`173ee086`; this closure's document moves and reconciliations remain uncommitted
for the user's local commit. Parent AD07C is complete; AD07 can retry the
minimal unconditional production cutover.

The cumulative `git diff --check 0b1230af..HEAD` reports trailing spaces only
inside frozen embedded `.patch` evidence, where they are part of the captured
patch bytes and hashes. The same cumulative check excluding those evidence
patches passes; the closing worktree `git diff --check` also passes. The evidence
was left unchanged.

## Transition artifact ledger

| Artifact | Introduced | Removal or retention owner | Status |
| --- | --- | --- | --- |
| No-go raw log and 146-row manifest | AD07 first attempt / AD07C planning | Retain as immutable evidence through LA05 closure | Active |
| Private candidate seam | AD01 | CC02–CC06 use; AD07 or AD08 removes | Existing temporary seam |
| `driver::pipeline` singleton checked-source helpers and `test_support` checked source/MIR helpers | CC06 | AD07 replaces with ordinary facade where possible; AD08 removes residual comparison-only adapters | Active, test-only; no production selector |
| `x86_64_sysv::emit_direct_assembly` and `tests::{emit_assembly, lower_source_to_assembly}` | CC05 | AD08 deletes with direct emitter; checked assertions remain | Active, test-only |
| `FinalMirWithSources::emit_direct_assembly` in x86 tests and source/trace/static-shutdown adapters | CC05 | AD08 deletes direct adapters; retains checked behavior | Active, test-only |
| Direct-only x86 suites `tests/{assembler,calls,destruction,instruction_selection,legality,objects,static_planning}.rs` | Existing; isolated in CC05 | AD08 removes with direct emitter after retaining any independent phase assertions | Active, direct-only |
| Direct x86 shape assertions: 91 CC05 rows in the [witness-disposition manifest](../../tests/measurements/low_level_compiler/adoption_ad07_cutover_no_go_0b1230af/witness-dispositions.tsv), with exact module paths in `source` | Before CC05; isolated in CC05 | AD08 deletes direct-only assertions; retains pre-shape checked execution and phase regressions | Isolated |
| Isolated unconditional cutover patch | CC01/CC07 evidence | Retain patch as evidence; production change belongs to AD07 | Reapplied for complete CC07 proof, then reversed; absent from source |

## Ordering and dependencies

CC01 freezes the evidence and exact ownership before fixes alter symptoms.
Planning, selection, and lowering corrections then proceed under independent
phase owners. Their order is stable but CC02–CC04 may be separate review
branches. CC05 isolates legacy backend tests before CC06 changes public and
cross-phase expectations. CC07 is the mandatory integrated proof. CC08 reviews
the cumulative committed history and returns control to AD07.
