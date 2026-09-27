# Compact Native Trace Emission Roadmap

Status: complete; CT01–CT05 delivered and cumulatively reviewed.
Implementation baseline: `a8e7f42aa51a7cf19fa013f709573b71b1a66e5e`, the last commit before roadmap creation. The user normally commits between PR-sized tasks; inspect history as well as the working tree before each task and at closure.

Recover compact successful-path x86-64 trace maintenance while preserving the checked low-level pipeline. The historical six-instruction push, two-instruction pop, and two-instruction location update are targets, never reasons to hide memory effects or weaken verification. The [historical measurement](../development/PANIC_RUNTIME_TRACE_PERFORMANCE.md) records 6/2/2 and enabled-minus-omitted instruction deltas of 24, 12, and 24 for recursion, tight loop, and allocation. The [retained CT01 checked baseline](../../tests/measurements/panic_runtime_trace/compact_ct01_8a8f6dda/README.md) measures ten-instruction pushes, five-instruction pops and location updates, plus one adjacent allocator transfer per push in the focused fixtures. Enabled-minus-omitted instruction deltas are 52, 26, and 52. These are baseline observations, not accepted final budgets.

The [backend trace contract](../compiler/BACKEND.md#runtime-trace-target-boundary) and [phase boundary](../compiler/PHASES_AND_IR.md#runtime-trace-phase-boundary) own behavior. The [x86 native contract](../compiler/X86_NATIVE_CONTRACTS.md#concrete-call-and-trace-publication) owns selected and physical details.

## Scope and invariants

- Preserve one 16-byte record per eligible source activation: previous link at offset zero, location at offset eight. Save the previous TLS head and initial location before publishing the record; restore the previous head on every normal return; replace the location immediately before its attributed operation.
- Keep each trace read/write visible as a selected operation with exact memory region, `TraceState` effect, object/frame access where applicable, and typed artifact dependency. Selected verification independently reconstructs transitions and CFG balance; physical verification independently checks selected-to-machine recipes.
- Use direct checked frame-field accesses for record words and direct local-exec ELF TLS loads/stores for the hidden head. Preserve relocation, frame-layout, register-state, and encoding checks. Add no helper call, allocation, permanent register reservation, hidden scratch, or source-level failure.
- Preserve source-callable eligibility, generated-helper omission, panic order and stderr, call/return ABI, register preservation, deterministic dumps and assembly, and zero trace code, TLS references, frame homes, and metadata under `--omit-runtime-trace`.
- Aim for 6/2/2 physical instructions per event on no-pressure fixtures and historical 24/12/24 enabled-minus-omitted fixture deltas. Account for allocator transfers and prologue changes separately. If exact recovery requires opaque actions, unverified late rewriting, or general placement redesign, retain the best checked result and document the measured gap.
- Limit work to Linux x86-64 trace maintenance. Shared LIR semantics, general address formation, runtime ABI, frame eligibility, metadata format, broad register allocation, and AArch64 implementation remain unchanged.
- Gate deterministic instruction counts after establishing the accepted implementation; treat runtime timing and linked size as repeated, non-gating measurements.

## Progress

- [x] CT01 — Freeze checked trace cost and verification witnesses
- [x] CT02 — Select and realize direct trace-record cells
- [x] CT03 — Select and realize direct TLS-head cells
- [x] CT04 — Resolve measured allocator transfers and set the compactness decision
- [x] CT05 — Review the cumulative change, clean artifacts, and close

## PR-sized implementation sequence

### CT01 — Freeze checked trace cost and verification witnesses

**Purpose:** make current overhead and event counts reproducible before changing representation.

- [x] Retain enabled/omitted captures for recursion, tight loop, allocation, and the representative golden, identifying compiler commit, runtime archive, toolchain, environment, instruction deltas, executable size, and repeated runtime samples. Separate maintenance instructions from whole-program code and metadata.
- [x] Add deterministic compiler-owned observation of push, pop, and location-update physical instruction groups, including allocator transfers attributable to those sites. Derive event identity from checked origins/trace facts, not assembly labels or assumed 6/2/2 spelling; keep the benchmark script's old direct-emitter parser historical.
- [x] Cover entry push, normal-return pop, pre-call and taken-failure location replacement, nested source frames, generated helpers, and omitted policy with focused fixtures.
- [x] Correct living backend/debugging text that still presents historical 6/2/2 as current. Describe the checked recipe and link its measured baseline; leave frozen historical documents intact.

**Tests:** event-count support tests, selected/physical trace tests, focused native trace tests, `make compiler-test`, `make docs-check`, and `git diff --check`.

**Exit criteria:** a retained checked baseline distinguishes selected trace work, allocator edits, and ordinary code; trace behavior and omission are witnessed before codegen changes.

**Implementation record:** The [retained capture](../../tests/measurements/panic_runtime_trace/compact_ct01_8a8f6dda/README.md) identifies HEAD `8a8f6dda`, the uncommitted CT01 observation changes, exact compiler/runtime/harness hashes, Linux x86-64 host and toolchain, raw repeated timings, linked and assembly sizes, and all four enabled/omitted instruction counts. Checked lower origins, selected sites, and physical groups attribute each focused whole-program delta to recipes and adjacent allocator transfers without parsing assembly. Tests witness nested source frames, pre-call and failure updates, normal returns, generated helper omission, and omitted policy. Historical six/two/two claims in living backend/debugging text were corrected; historical captures remain unchanged. `make compiler-test`, Python measurement tests, `make docs-check`, and `git diff --check` passed.

### CT02 — Select and realize direct trace-record cells

**Purpose:** remove record-base and `+8` address arithmetic while keeping the existing TLS path working.

- [x] Introduce a closed x86 trace-address form for `Previous` and `Location` fields of a selected trace record alongside the temporary value-address form. Use fixed offsets, not an unchecked arbitrary displacement.
- [x] Derive exact object references, read/write and `TraceState` effects, ordered operands, and eight-byte symbolic frame accesses from concrete fields. Independently check the 16-byte trace layout, field extent/alignment, object role, and descriptor correspondence.
- [x] Select direct record-field operations for push, pop, and replacement. Prune dead address and offset values only after their last use disappears; leave TLS construction unchanged.
- [x] Realize each record-field access from the checked frame receipt as one typed memory operation. Update independent physical recipe, encoding, state, and provenance checks; reject wrong field, base, displacement, width, or invented access.
- [x] Keep editing/remapping, allocation view, dumps, and living x86 trace documentation exhaustive over the temporary dual form.

**Tests:** accepted/malformed selected cells, frame-access and placement fixtures, physical mutation tests, trace goldens and omission checks, `make compiler-test`, `make check`, and `git diff --check`.

**Exit criteria:** production record fields use checked direct frame operands; no trace-record `ByteOffset` remains; the existing TLS path and trace behavior remain valid. Unsupported direct frame recipes fail structurally.

**Implementation record:** The selected x86 vocabulary now has closed `Previous` and `Location` record fields at offsets zero and eight. Push, pop, and location replacement use checked eight-byte frame accesses; only push materializes the record address needed to publish the TLS head. No trace-record `ByteOffset` is selected. Shared placement receives exact object accesses and effects; independent selected verification reconstructs field order and checks fixed layout, offsets, references, and trace authority. Physical realization and its independent checker use the frame receipt for one move per field. The TLS value-address path remains for CT03. The CT01 focused fixtures now measure 8/4/2 recipe instructions per push/pop/location event with no adjacent transfers; the historical CT01 capture remains unchanged. Focused selected/physical mutation tests, `make check` (including 650 golden leaves), and `git diff --check` passed.

### CT03 — Select and realize direct TLS-head cells

**Purpose:** remove TLS-address construction and complete the direct trace-cell vocabulary.

- [x] Add direct `TlsHead` read/write cells with exact unknown-memory read/write, `TraceState`, and `TraceTls` dependency requirements. Remove the temporary trace value-address path and obsolete `TlsAddress` once no consumer needs them.
- [x] Add typed physical TLS load/store instructions using local-exec `fs:...@tpoff` relocation. Extend formatting, encoding, dependency, register-state, and independent recipe checks for one machine instruction per cell; add no general unverified TLS operand or hidden scratch.
- [x] Reconstruct push, pop, and replacement from direct cells and values in independent selected verification. Check publication order, allowed locations, record identity, call adjacency, CFG joins, and omission without trusting producer annotations.
- [x] Update allocation constraints/editing for new operands without reserving a register or moving x86 TLS details into shared placement. Update living x86/debugging documentation.

**Tests:** malformed selected sequences/effects, wrong TLS artifact/relocation, malformed physical instructions/recipes, register pressure around cells, native stderr and omission, `make compiler-test`, `make check`, and `git diff --check`.

**Exit criteria:** production trace maintenance has neither TLS-address materialization nor record-field address chains; independent verifiers reject incorrect memory/relocation behavior; native traces and omitted output are unchanged.

**Implementation record:** Trace TLS-head reads and writes are now closed selected cells with exact unknown-memory and trace-state effects and typed `TraceTls` authority. Each realizes as one checked local-exec `fs:...@tpoff` instruction with `R_X86_64_TPOFF32`; the old TLS-address and trace value-address operations are removed. Independent selected verification checks the shorter push/pop sequences and retains record, location, adjacency, CFG, and omission obligations. Independent physical verification checks artifact, GPR, dependency, encoding, and the single-instruction recipe. The focused fixtures now measure 6/2/2 recipe instructions per push/pop/location event, with no adjacent transfers in those fixtures. Selected/physical mutation and native behavior tests, `make compiler-test`, `make check`, and `git diff --check` passed. CT04 owns the repeated enabled/omitted and runtime measurements and final budget decision.

### CT04 — Resolve measured allocator transfers and set the compactness decision

**Purpose:** approach the historical budget where the checked allocator permits it without hiding a register policy.

- [x] Repeat CT01 event-level and enabled/omitted measurements at the same fixture boundary. Attribute each remaining instruction above 6/2/2 to a recipe, allocator transfer, frame/prologue difference, or unrelated codegen change.
- [x] If one repeated trace-local transfer family remains, make only a narrowly justified constraint/tie or recipe change and prove liveness, ABI arguments/results, caller clobbers, flags, and spills under pressure. Do not add unverified late peepholes or permanently fix `r11`.
- [x] Freeze deterministic no-pressure event counts and three enabled/omitted fixture thresholds from the accepted implementation. Explain any justified gap from 6/2/2 and 24/12/24 and why further compaction is outside this roadmap.
- [x] Compare repeated runtime, text/linked size, metadata, and omission with CT01. Keep timing non-gating and update the maintained [trace-performance procedure](../development/PANIC_RUNTIME_TRACE_PERFORMANCE.md) with the checked-emitter result.

**Tests:** event-count and allocation-pressure cases, enabled/omitted count assertions, `make runtime-trace-benchmark`, focused goldens, `make compiler-test`, `make check`, and `git diff --check`.

**Exit criteria:** every residual instruction has an owner; deterministic counts are regression-gated at the best checked result; any unmet historical target has a measured stop decision.

**Implementation record:** The [retained compact capture](../../tests/measurements/panic_runtime_trace/compact_ct04_b2fd506d/README.md) uses committed CT03 source `b2fd506d` and records the full Make-target run, a separate structured run with raw repeated samples, and exact compiler/runtime/harness provenance. Checked event groups are 6/2/2 instructions with zero adjacent allocator transfers in all three focused workloads. Their enabled-minus-omitted physical and emitted-text deltas are 24/12/24, exactly the event totals, so there is no remaining trace-local transfer or extra frame/prologue instruction to justify a constraint, tie, or recipe change. The accepted counts and deltas are now deterministic compiler tests, including omission. Compared with CT01, the representative golden's whole-program instruction delta falls from 2,626 to 1,134 and its linked-size increase from 36,864 to 28,672 bytes. Trace metadata layout and data emission are unchanged from CT01; their size contribution remains. Runtime timings remain non-gating because the two repeated runs differed substantially on this host. `make runtime-trace-benchmark`, `make compiler-test`, `make check`, `make docs-check`, and `git diff --check` passed. The compactness decision is to retain the current checked implementation and proceed to CT05 without allocator tuning; metadata/linker size and noisy runtime timing are not reasons to weaken the verified trace path.

### CT05 — Review the cumulative change, clean artifacts, and close

**Purpose:** leave one maintainable checked trace path rather than accumulated migration scaffolding.

- [x] Review `git diff a8e7f42aa51a7cf19fa013f709573b71b1a66e5e..HEAD`, staged/unstaged work, and intervening task commits as one change. Reconcile the ledger, trace-opcode searches, allocator edits, physical verifier, dumps, and living docs.
- [x] Remove obsolete value-address trace recipes, temporary aliases and bridges, unused TLS-address vocabulary, and stale count claims. Keep shared LIR and target-neutral placement free of x86 trace encoding details.
- [x] Re-run retained measurement from an artifact-free build, complete correctness/documentation gates, native omission and deterministic assembly. Record baseline, endpoint, measured result, residual discoveries, and validation here.
- [x] Mark completed results, archive this roadmap, repair links and indexes, and leave committing to the user.

**Tests:** `make check-long`, `make runtime-trace-benchmark`, `make docs-check`, `git diff --check`, and final status/diff review.

**Exit criteria:** no temporary trace path remains; current contracts match implementation and tests; accepted count and behavior gates pass; the archive records any justified gap from the old budget.

**Cumulative review (2026-09-27):** reviewed baseline `a8e7f42a` through committed CT04
endpoint `fcb77a45` (CT01 `3151cfbd`, CT02 `1e11587b`, CT03 `b2fd506d`, CT04
`fcb77a45`), including the 40-file cumulative diff and current working tree. The
untracked assembly comparison files belong to the user and were left untouched.
Production selected and physical trace maintenance has only direct checked record-field
and TLS-head cells; the obsolete value-address trace and TLS-address operations and
recipes are absent. The structured event observer remains as the deterministic budget
witness. The benchmark's direct-emitter assembly parser remains solely for historical
comparisons. No temporary bridge or x86 encoding detail in shared LIR/placement remains.
Closure corrected two living descriptions of pre-CT03 TLS access and counts and removed
whitespace from the retained CT04 benchmark output. The final long gate exposed a stale
private-symbol pattern in the unrelated range-loop benchmark parser; its entry-wrapper
recognition now accepts the current readable source symbol, with focused tests for
current and historical spellings.

A fresh isolated Cargo target at `/tmp/skald-ct05-target`, with the native runtime
archive forcibly rebuilt, reproduced the focused enabled-minus-omitted instruction
deltas of 24/12/24 for recursion, loop, and allocation; omission had zero TLS
references. The representative golden delta remains 1,134 instructions and 28,672 linked
bytes. Focused compiler gates retain the accepted 6/2/2 event recipe counts and zero
adjacent transfers. Runtime timing remains non-gating and noisy. The CT05 benchmark
output is `build/measurements/panic-runtime-trace/run-71pnsss2`; the retained CT04
capture remains the full structured comparison. `make check-long` (including full and
release goldens, MSRV, robustness, and the runtime trace benchmark), `make docs-check`,
and final diff checks passed. No new residual discovery was found. The roadmap is
archived without a commit; the user owns the closing commit.

## Ordering and dependencies

CT01 freezes cost and semantics. CT02 introduces direct record cells while retaining the TLS path; CT03 removes the temporary trace value-address form after direct TLS access is verified. CT04 tunes only demonstrated residual costs. CT05 reviews the cumulative diff, including work hidden by the user's intervening commits.

## Transition artifact ledger

| Artifact | Introduced | Removal or retention criterion |
| --- | --- | --- |
| Existing `TraceLoad`/`TraceStore` value-address form beside `TraceRecordLoad`/`TraceRecordStore` in `native/selected/model.rs` | Predates CT02; direct record cells added in CT02 (`1e11587b`) | Removed in CT03 (`b2fd506d`); ordinary non-trace value addressing remains. |
| Old `TlsAddress` selected/physical recipe | Predates roadmap | Removed in CT03 (`b2fd506d`); no non-trace consumer existed. |
| Event-count measurement and focused fixtures | CT01 | Retained: they gate the accepted checked budget without depending on assembly labels. |

Record any further bridge, exploratory gate, or retained workaround here when introduced, including its implementing commit and intended disposition.
