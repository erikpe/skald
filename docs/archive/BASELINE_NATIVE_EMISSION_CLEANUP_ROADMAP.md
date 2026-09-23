# Baseline Native Emission Cleanup Roadmap

Status: complete and archived on 2026-09-22. Accepted design:
[Baseline Native Emission Cleanup Design Proposal](BASELINE_NATIVE_EMISSION_CLEANUP_DESIGN_PROPOSAL.md).
Parent workstream:
[LA05R native baseline recovery](../roadmaps/LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md).
Planning baseline: `69b70a02`, the committed accepted design immediately before
this roadmap. Implementation baseline: `e012fd5b`, the committed roadmap
immediately before BE01 changed code; all cumulative reviews use this commit.

Remove three measured fixed costs from the adopted checked backend: preserve
only callee-saved resources that a placement overwrites, emit only the data
closure required by reachable artifact policy, and encode the verified
entry-to-body edge as fallthrough. The roadmap keeps each correction separately
reviewable, then records structural evidence before the distinct x86
address-mode design begins.

## Scope and invariants

- The accepted design is frozen. A task stops and amends the design if it needs
  liveness, register residency, spilling, selected-instruction changes, general
  block scheduling, conditional inversion, or local value forwarding.
- Placement drafts remain untrusted. Shared preservation finalization produces
  a draft; the independent checker remains the only publication boundary and
  must still reject missing, stale, partial, or incorrectly ordered saves.
- Preservation follows actual overlapping writes, scratches, definitions,
  transfer destinations, and clobbers. Reads alone never create save slots.
- Complete artifacts remain definition-complete. Reachable artifacts retain
  physical receipt references, explicit data roots, and the transitive closure
  of initializer references, with structured missing/duplicate errors.
- Physical products retain explicit jumps and checked CFG edges. Only assembly
  rendering may omit a verified unconditional terminal jump to the next emitted
  block.
- The SysV ABI, frame contracts, runtime-trace policy, diagnostics, public
  compiler API, final MIR, LIR, selected opcodes, physical verifier, and
  deterministic output remain unchanged in meaning.
- Runtime improvement is observational in this roadmap. Structural reductions,
  semantic/native correctness, deterministic output, and absence of regressions
  gate acceptance.
- Address-mode formation and the combined LA05R legacy comparison follow this
  roadmap. General value-home traffic belongs to LA06 allocation.
- Discoveries outside this accepted scope remain in the active indexed
  architecture and optimization records. Small fixes required to preserve an
  existing contract may land in their owning task.

## Progress

- [x] BE01 — Finalize exact callee preservation from placement writes
- [x] BE02 — Close physical data according to artifact policy
- [x] BE03 — Publish entry-first physical order and fallthrough encoding
- [x] BE04 — Record the structural recovery checkpoint
- [x] BE05 — Review the cumulative change, clean artifacts, and close

## PR-sized implementation sequence

Mark detail checkboxes only after the implementation and named validation
exist. The user normally commits between tasks, so every task inspects current
source and committed history for bridges or instrumentation introduced earlier.

### BE01 — Finalize exact callee preservation from placement writes

**Purpose:** replace unconditional baseline preservation with one shared,
target-neutral finalizer that derives the exact conservative preservation set
from a completed ordinary placement.

- [x] Record the final implementation baseline and current working-tree state
  before the first code change. Do not include unrelated user files in the task.
- [x] Separate ordinary baseline transfers, operand assignments, scratches, and
  clobbers from callee-preservation insertion.
- [x] Add a cohesive shared finalizer that derives canonical preserved views
  from all overlapping transfer destinations/scratch, definition/scratch
  operands, and instruction clobbers.
- [x] Allocate exactly one whole-callable `CalleeSave` storage per derived view
  in deterministic target-view order.
- [x] Prepend saves before ordinary entry transfers and append restores after
  ordinary return transfers at every return site, while retaining verifier and
  frame-planner authority.
- [x] Route baseline placement through ordinary production, finalization, and
  the unchanged independent checker. Keep the finalizer reusable by LA06.
- [x] Remove unconditional preservation construction and any API or test helper
  that exists only for it.
- [x] Add focused accepted and rejected cases for no use, reads only, narrow
  overlap, definitions, scratches, transfer destinations, clobbers, aliases,
  multiple returns, ordering, missing restores, and cross-bank preservation.
- [x] Confirm the u64-while and scalar/call witnesses no longer contain saves,
  restores, or `CalleeSave` slots for untouched preserved GPRs.

**Tests:** focused placement producer/finalizer/checker and frame-planning tests;
native ABI and assembler witnesses; `make compiler-test`, `make static-check`,
`make docs-check`, and `git diff --check`.

**Exit criteria:** ordinary placements preserve precisely the canonical views
they may overwrite, independent checking still catches malformed preservation,
the current baseline witnesses preserve no untouched GPR, and no target-specific
bypass or dormant unconditional path remains.

**Completed:** baseline production now constructs only ordinary homes,
assignments and transfers, then calls the shared target-neutral preservation
finalizer before independent checking. The finalizer derives canonical views
from overlapping definitions, bundle and transfer scratch, transfer
destinations, and clobber units; rejects pre-populated preservation; inserts
deterministically ordered saves before entry movement; and restores after
ordinary movement at every return. New regressions cover read-only use, narrow
and cross-width overlap, every write source, double finalization, ordering,
multiple returns, and the no-use path. Existing checker cases retain missing,
malformed, cross-bank, and partial-width rejection authority.

Both retained omitted-trace witnesses compiled, assembled, and executed with
the production x86 backend. Their generated assembly contains no RBX or
R12–R15 references: u64-while fell from 6,882 to 6,167 assembly bytes and
scalar/calls from 551,739 to 535,774 bytes at this nonqualifying task check.
Focused placement and physical tests, all 3,111 compiler unit tests plus
integration/doc tests, `make static-check`, native execution, documentation
validation, formatting, and diff hygiene passed.

### BE02 — Close physical data according to artifact policy

**Purpose:** make physical whole-program completion publish the exact data set
required by complete or reachable artifact policy without weakening the
validated catalog used by earlier phases.

- [x] Build one deterministic key-indexed definition catalog across lowered and
  target data while retaining the existing symbol authority and section order.
- [x] For complete policy, publish every validated definition with byte-for-byte
  compatible naming, ordering, and section selection.
- [x] For reachable policy, seed closure from data references in completed
  physical receipts and explicit reachable plan data roots, including active
  static storage.
- [x] Follow initializer artifact references transitively; validate non-data
  dependencies without treating them as data definitions.
- [x] Report missing and duplicate reached definitions through structured
  physical-program errors with stable artifact context.
- [x] Filter only at physical completion. Do not delete definitions from
  planning, lowering, selection, or inspection products.
- [x] Add tests for complete/reachable behavior, explicit roots, receipt roots,
  transitive initializers, target data, missing/duplicate definitions, stable
  private symbols, deterministic sections, and runtime-trace variants.
- [x] Prove an unused failure message is absent and a referenced message retains
  its exact bytes; confirm the u64-while witness loses all thirteen unused
  failure strings and the scalar/call witness loses its eight unused definitions.

**Tests:** focused physical-program closure and rendering tests; artifact-policy,
static-storage, trace-policy, native assembler, and golden witnesses;
`make compiler-test`, `make golden-test`, `make docs-check`, and
`git diff --check`.

**Exit criteria:** complete mode remains definition-complete, reachable mode
emits the exact deterministic transitive data closure, malformed catalogs fail
structurally, and no declaration-family special case or parallel symbol catalog
has been introduced.

**Completed:** physical completion now builds one typed, key-indexed view over
lowered and target definitions. Complete policy walks the whole view. Reachable
policy starts from verified physical references and explicit plan roots, then
follows initializer relocations while validating callable, runtime, external,
and TLS dependencies without materializing them as data. Missing and duplicate
reached definitions retain their `ArtifactId`; unreachable duplicate inventory
does not poison a reachable publication. Rendering still uses the pre-existing
catalog-derived symbol table, section classifier, and canonical
lowered-then-target order.

Focused closure tests cover both policies, combined receipt/explicit roots,
transitive target data, non-data validation, reached and unreachable duplicate
behavior, missing definitions, ordering, exact initializer bytes, stable private
symbols, both trace policies, and deterministic output. The existing static
lifecycle matrix continues to execute in complete/reachable and enabled/omitted
trace combinations. On the retained omitted-trace witnesses, u64-while fell
from 6,167 to 4,282 assembly bytes and emits no private data; scalar/calls fell
from 535,774 to 534,754 bytes and emits 23 private definitions, all referenced.
Thus the measured 13 and 8 unreferenced definitions are gone. Both witnesses
linked and executed successfully. All 3,118 compiler unit tests plus integration
and doc tests, all 650 golden cases, static checks, documentation validation,
formatting, and diff hygiene passed.

### BE03 — Publish entry-first physical order and fallthrough encoding

**Purpose:** remove the two measured callable-entry trampolines while keeping
explicit verified control flow in the physical product.

- [x] Construct the entry/prologue block before selected and forward-transfer
  blocks; keep physical IDs equal to vector positions and remap all edges
  deterministically.
- [x] Place the callable symbol immediately before the physical entry label so
  both names denote the same address without a symbol-to-entry jump.
- [x] Teach rendering to omit only a verified unconditional terminal `Jump`
  whose target is exactly the next emitted physical block.
- [x] Keep explicit jumps in physical inspection, CFG verification, receipts,
  and any semantic digest. Assembly inspection alone observes fallthrough.
- [x] Retain explicit jumps for non-next targets and preserve labels required by
  other edges, forward-transfer blocks, multiple returns, and diagnostics.
- [x] Update ordinal-sensitive fixtures only where entry-first order is part of
  the accepted public inspection contract; prefer semantic target assertions.
- [x] Add focused entry identity, symbol alias, next/non-next jump,
  forward-transfer, multi-return, deterministic dump, assembler, and native
  behavior tests.
- [x] Confirm the u64-while witness loses all four entry/prologue jump
  instructions and the scalar/call witness shows the corresponding reduction.

**Tests:** focused physical realization, verification, inspection, and renderer
tests; native assembler/ABI/golden witnesses; `make compiler-test`,
`make golden-test`, `make docs-check`, and `git diff --check`.

**Exit criteria:** entry is physical block zero, callable and entry labels alias,
only verified next-block jumps render as fallthrough, non-next control flow is
unchanged, and the measured entry trampolines are absent.

**Completed:** physical realization now creates entry block zero before selected
and forward-transfer blocks, assigns every later block its vector-position ID,
and remaps edges through the same deterministic table. Independent derivation
verification requires the entry-first prefix and selected-source entry mapping.
The physical product retains every explicit jump. Assembly rendering places the
callable symbol directly before block zero and omits only the final
unconditional jump whose target is the next emitted block.

Focused regressions cover canonical entry identity, verifier rejection of a
semantically remapped noncanonical layout, symbol aliasing, terminal and
nonterminal next edges, non-next and conditional edges, forward-transfer
blocks, multiple returns, deterministic assembly, and assembler/native
behavior. The omitted-trace u64 witness fell from 4,282 to 3,996 assembly bytes
and from eight to three unconditional jumps: all four entry/prologue jumps and
one other verified next-block edge disappeared. The 50-callable scalar witness
fell from 534,754 to 513,608 bytes and from 823 to 657 unconditional jumps: all
100 entry/prologue jumps and 66 other verified next-block edges disappeared.
Both witnesses linked and executed successfully. All 3,120 compiler unit tests
plus integration and doc tests, all 650 golden cases, static checks,
documentation validation, formatting, and diff hygiene passed.

### BE04 — Record the structural recovery checkpoint

**Purpose:** prove the three corrections removed their attributed costs and did
not displace them into another representation before promoting address-mode
formation.

- [x] Extend the maintained native-baseline recovery procedure only as needed
  to reproduce the exact u64-while and scalar/call sources against the preserved
  legacy compiler and the current compiler.
- [x] Record repository commit, compiler/runtime hashes, target/profile/trace
  configuration, source hashes, toolchain, commands, host context, and raw
  artifacts following existing measurement conventions.
- [x] Count preservation storage/transfers, entry/prologue jumps, emitted private
  data, instructions, frame traffic, native text, maximum frame, compile cost,
  and repeated native time without adding timing assertions to normal tests.
- [x] Require the structural targets from BE01-BE03: zero untouched preserved
  GPR saves/restores, zero measured entry trampolines, and zero unreferenced
  private data definitions in the named witnesses.
- [x] Compare semantic outputs, assembly determinism, and physical inspection
  determinism; investigate any regression in runtime, text, frame traffic,
  maximum frame, or compile cost before accepting the checkpoint.
- [x] Update the parent investigation and architecture status with measured
  results and make the separate x86 address-mode design the next LA05R step.
- [x] Add every retained or temporary measurement seam, script, report, and raw
  artifact to the ledger with a BE05 disposition.

**Tests:** focused measurement-support tests; two repeated current captures and
one compatible preserved-legacy comparison; structural count checks; semantic
output/hash checks; `make check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** the three fixed costs meet their structural acceptance
targets, evidence is reproducible and indexed, no unexplained metric regression
remains, and the result points to address-mode formation without claiming the
combined LA05R go/no-go decision.

If a structural target is missed, stop and reopen its owning BE task. If an
unexplained regression is material, document and resolve its owner before BE05.
Do not compensate with allocation, broad forwarding, or a weaker witness.

**Completed:** the maintained foundation collector now records focused emission
metrics alongside frames, text, compile cost, and native timing. Two independent
CPU-14 paired captures with reversed starting order compare committed BE03
`3c3484e8` to preserved legacy `2e7e3a42` on the exact omitted-trace u64-while
and scalar/call witnesses. Their assembly, linked executables, and semantic
outputs are deterministic. The indexed
[evidence bundle](../../tests/measurements/low_level_compiler/baseline_emission_cleanup_be04_3c3484e8/README.md)
retains compressed reports, raw samples/events, comparison, manifest, complete
input/build/runtime/tool/host provenance, structural decision, and replay
instructions.

Both current witnesses have zero untouched-preserved-GPR references, transfers,
or slots; zero callable-entry/prologue trampolines; and zero unreferenced private
data. U64 fell from 157 pre-cleanup instructions to 127 and is now 1.025–1.038x
legacy native time with 1.16x native text. Scalar/calls fell from 14,637 to
13,921 instructions and is 1.853–1.856x native time with 2.57x text. Remaining
frame, traffic, text, and runtime differences match the previously identified
13/1,011 frame-address materializations and general whole-callable value homes. X86
address-mode formation is therefore the next LA05R design; LA06 retains the
general residual. `make check`, measurement replay/integrity checks,
documentation validation, and diff hygiene pass.

### BE05 — Review the cumulative change, clean artifacts, and close

**Purpose:** evaluate the roadmap as one implementation, remove residual
scaffolding, run full validation, and hand a clean backend to the address-mode
design.

- [x] Review `git diff --stat`, `git diff --name-status`, and the full cumulative
  diff from the recorded implementation baseline through the committed BE04
  endpoint, followed by the BE05 residual diff.
- [x] Inspect task commits and history for unconditional preservation remnants,
  duplicate data catalogs, transition adapters, alternate layout paths, stale
  allowances, ordinal-only tests, profilers, parsers, temporary fixtures, and
  generated artifacts that a clean working-tree diff could hide.
- [x] Reconcile the artifact ledger. Remove temporary observation code and raw
  build outputs; retain only production machinery, durable regressions, and
  reproducible indexed evidence with explicit owners.
- [x] Re-run the structural checkpoint from an artifact-free source snapshot
  and confirm its hashes/counts or explain any intentional deterministic change.
- [x] Run all focused suites plus `make check`, `make check-long`, documentation
  validation, whitespace checks, and working-tree hygiene.
- [x] Update the architecture proposal, parent investigation, discovery records,
  and indexes. Leave the overall LA05R checkpoint open for address-mode
  formation and do not mark LA06 ready yet.
- [x] Mark this roadmap complete, archive it with the frozen design, repair all
  relative links, and record the baseline, endpoint, validation, retained
  evidence, and next owner.

**Tests:** all focused tests named above; repeated structural measurement;
`make check`; `make check-long`; `make docs-check`; cumulative and residual
`git diff --check`; link and status review from an artifact-free snapshot.

**Exit criteria:** the accepted design is fully implemented, cumulative history
contains no residual bridge or hidden alternate behavior, full repository gates
pass, evidence is reproducible, and x86 address-mode formation receives one
maintained checked backend with the three fixed emission costs removed.

**Completed:** cumulative review covered implementation baseline `e012fd5b`
through committed endpoint `a46d1869`, then the BE05 closing diff. Commit and
symbol history found one production preservation finalizer, one policy-aware
physical data closure, and one explicit-CFG realization/rendering path. No
unconditional preservation path, parallel data catalog, layout adapter, stale
allowance, ordinal-only fixture, or temporary profiler remains. All ledger
artifacts have a continuing owner; compressed indexed evidence is retained,
while raw assemblies, executables, and measurement runs remain ignored and
reproducible.

A fresh compiler build under `/tmp` emitted each named witness twice. Both
assemblies reproduced the retained SHA-256 exactly (`1d942d95…` for u64-while
and `e2268650…` for scalar/calls), retained 127 and 13,921 instructions, and
again reported zero preservation artifacts, zero entry trampolines, and zero
unreferenced private data. Native outputs matched the retained semantic hashes.
The evidence index and comparison replay also reproduced exactly apart from the
documented temporary capture paths.

Focused compiler, golden, and measurement-support suites passed. `make check`
and `make check-long` passed, including 3,120 compiler tests, 650 ordinary and
650 fully deterministic golden cases, release golden execution, runtime tests,
Rust 1.82 checking, 10,000-case generative robustness, native benchmark gates,
documentation validation, formatting, Clippy, and diff hygiene. The residual
BE05 change archives the roadmap and frozen design, repairs status and links,
and makes one formatting-only cleanup in the retained metric parser; it awaits
the user's closing commit. X86 address-mode formation is the next LA05R owner.
The combined recovery checkpoint remains open, so LA06 is not yet ready.

## Artifact ledger

No roadmap-specific implementation or temporary measurement artifact exists at
roadmap creation; the parent investigation's retained evidence predates this
roadmap. Update this table in the task that introduces an artifact rather than
deferring reconstruction to BE05.

| Artifact | Introduced | Intended disposition | Retention criterion |
| --- | --- | --- | --- |
| `placement::preservation::finalize_preservation` and focused preservation regressions | BE01, `19f5f11d` | Retain | Sole shared producer rule used by baseline placement and future allocation; independent checking remains authoritative |
| `physical::program::data::close` and policy-aware publication regressions | BE02, `df1db240` | Retain | Sole physical publication rule for complete/reachable data with deterministic structured validation |
| Entry-first realization, `physical::program::render::is_fallthrough`, and focused layout regressions | BE03, `3c3484e8` | Retain | Sole physical ordering and equivalent assembly encoding path with explicit checked CFG |
| `cleanup_measurements.metrics::emission_metrics` and focused parser regressions | BE04, `a46d1869` | Retain | Maintained structural counter used by the foundation collector and later LA05R checkpoints |
| `baseline_emission_cleanup_be04_3c3484e8` compressed reports, comparison, checkpoint, provenance, manifest, README, and index | BE04, `a46d1869` | Retain through combined LA05R decision | Reproducible indexed proof for BE01-BE03 targets and residual ownership; raw repeated assemblies/executables remain ignored and reproducible |

## Ordering and dependencies

BE01, BE02, and BE03 correct separate owners, but execute sequentially so each
commit has isolated structural evidence and straightforward rollback. BE04 runs
only after all three focused exits pass and measures their combined effect.
BE05 reviews the cumulative history, including files no longer dirty because
the user committed between tasks.

The next design is x86 address-mode formation. Only after that roadmap does the
parent LA05R investigation repeat the complete foundation corpus and decide
whether the residual is general value-home traffic suitable for LA06. This
roadmap cannot promote another local cleanup merely because it improves one
witness.
