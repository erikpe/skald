# x86 Integer-Immediate Formation Roadmap

Status: in progress; XI01 passed its structural gate, XI02–XI05 are complete,
and XI06 is next. Accepted design:
[x86 integer-immediate formation](X86_INTEGER_IMMEDIATE_FORMATION_DESIGN_PROPOSAL.md).
Implementation baseline: `b658552606fa429b8ce498749c18ed72c021b827`,
the last committed compiler state before this roadmap was created. At
creation, the [investigation](BOUNDED_BACKEND_OPTIMIZATION_INVESTIGATION.md)
and design were uncommitted documentation. The user will commit locally
between most PR-sized tasks; inspect history as well as the working tree
before each task.

Form one-use right-hand integer constants into checked x86 selected arithmetic
and comparison immediates, removing their pure constant producers without
changing semantics or weakening placement and physical verification. The first
measurement task can stop the roadmap before any opcode is added. Later work
must earn adoption with measured native results, not the emitted-text upper
bounds in the investigation.

## Scope and invariants

- Form only an integer `Add`, `Subtract`, or integer comparison whose right
  operand is a pure, same-block, exactly one-use constant with an exact
  width/type and x86-encodable bit pattern. Keep the ordinary value path for
  every other use, including multiply, left-hand constants, cross-block values,
  pointer/boolean/binary64 forms, and values retained by evidence or metadata.
- Keep x86 immediate forms target-owned. Shared LIR, target-independent selected
  descriptors, allocator interfaces, placement and frame policy do not gain
  x86 encoding types or a general immediate operand alternative.
- Derive operand slots, ties, flags, bundles and dumps from concrete opcode
  fields. Preserve lower origin, source/failure attribution, effect/trace order,
  checked arithmetic behavior, predicate signedness, and deterministic output.
- Independently check selected fields and physical recipes. A separate
  derivation check must compare formed literals and omitted producers with the
  verified lower callable while that body is still resident. Malformed drafts
  fail structurally, including synthetic drafts with no lower body.
- An apparent saving is not sufficient if it adds allocator edits, scratch,
  frame bytes, or another physical transfer. Count those alongside verified
  physical instructions, assembled `.text`, runtime, compile time, and peak RSS.
- Do not implement multiply-immediate, branch inversion/fusion, broad constant
  propagation, strength reduction, copy elimination, or frame coloring in this
  roadmap. Record independent findings in
  `X86_INTEGER_IMMEDIATE_FORMATION_DISCOVERIES.md` if any arise.

## Progress

- [x] XI01 — Capture exact eligibility and decide the structural gate
- [x] XI02 — Add and verify selected immediate forms without production use
- [x] XI03 — Realize and independently check physical immediate recipes
- [x] XI04 — Form one-use add/subtract immediates and verify derivation
- [x] XI05 — Extend formation to integer comparisons
- [ ] XI06 — Measure, decide, and apply the adoption decision
- [ ] XI07 — Review the cumulative change, clean artifacts, and close

## PR-sized implementation sequence

### XI01 — Capture exact eligibility and decide the structural gate

**Purpose:** replace assembly-pattern upper bounds with a reproducible count of
legal source-to-selected opportunities before adding a new opcode.

- [x] Capture the current committed compiler and corpus/toolchain provenance.
  Use the eight configurations and trace policies in the investigation;
  preserve per-callable selected and physical baseline counts and the current
  binary/runtime observations needed for a later matched comparison.
- [x] Analyze verified lower producers and *all* uses, including input, edge,
  block-parameter, evidence, and metadata uses. Classify right-hand add,
  subtract, and integer compare sites by exact width, bit-pattern encoding,
  same-block origin, and reason for retention. Do not infer eligibility from
  adjacent assembly alone or count shared standard-library callables as
  independent workload families.
- [x] Retain a compact, repeatable measurement method and result under
  `tests/measurements/low_level_compiler/`; avoid a production-only profiling
  hook or permanent unused probe code.
- [x] Apply the accepted structural gate: at least 1% of baseline verified
  physical instructions potentially removable in two distinct maintained
  workload families, or a smaller set with a measured hot runtime witness.
  Record an explicit go/no-go and the actual eligible counts.

**Tests:** focused counting tests for one-use, multi-use, edge/evidence,
8/64-bit encodability, and unrelated operations; replay the retained capture;
`make compiler-test`, `make docs-check`, and `git diff --check`.

**Exit criteria:** the exact eligibility report is reviewable and replayable.
On no-go, leave XI02–XI06 unimplemented, record why, and perform XI07 as a
measurement-only closure; do not introduce an immediate opcode.

**Result:** [exact eligibility capture](../../tests/measurements/low_level_compiler/integer_immediate_xi01_880ad06e/README.md) passed the structural gate. Source-only eligible/physical ratios are 1.90% for scalar calls, 1.74% for the primitive operator profile, and 1.32% for VM modules; shared standard-library callables are excluded from these family ratios. No opcode was added.

### XI02 — Add and verify selected immediate forms without production use

**Purpose:** establish a closed, target-owned selected vocabulary before
selection emits it.

- [x] Add checked exact-width integer-immediate construction for 8-bit `u8`
  and 64-bit `i64`/`u64`, including the sign-extended-32-bit rule and boundary
  patterns. Reject boolean, address, null, binary64, and malformed widths.
- [x] Add explicit x86 selected add/subtract-immediate and
  integer-compare-immediate variants. Keep ordinary variants unchanged and
  production selection on the old path.
- [x] Derive operands, output ties, flags, atomic compare bundle, editable use
  remapping, and deterministic dump text from the concrete variants. The
  immediate must not become a selected value or allocator operand.
- [x] Make native target verification independently reject mismatched
  representation, predicate/condition, width, immediate encoding, cached
  description, and malformed draft without panics.
- [x] Document the selected form and fallback in the x86 native contract.

**Tests:** accepted hand-built selected forms, malformed payload/description,
editing and remapping, dump stability, integer boundary and signedness tests;
`make compiler-test`, `make check`, and `git diff --check`.

**Exit criteria:** verified synthetic selected graphs can express both forms;
production output remains unchanged; no x86 type enters common LIR or shared
selected/placement contracts. Downstream unsupported realization must reject
explicitly until XI03.

**Result:** Target-owned selected add/subtract and integer-comparison immediate
forms verify in a hand-built selected callable, including operand editing and
remapping. Construction and independent verification enforce exact 8/64-bit
payloads and x86 sign-extended-32-bit encoding. Production selection still
uses ordinary value operands; physical realization explicitly rejects the new
forms until XI03. `make compiler-test`, `make check`, `make docs-check`, and
`make msrv-check` passed.

### XI03 — Realize and independently check physical immediate recipes

**Purpose:** let the new verified selected forms cross placement and frame
planning into checked x86 instructions before production formation is enabled.

- [x] Exercise allocation and independent placement checking over synthetic
  immediate forms; prove that only the remaining left/output values receive
  assignments and ties.
- [x] Emit the existing typed physical `Alu` or `Compare` immediate operand and
  preserve the existing `Set` condition. Do not introduce an assembler-text
  transformation or hidden scratch.
- [x] Extend physical recipe checking independently of expansion. Prove the
  immediate's exact bit pattern, 8/64-bit encoding legality, operand order,
  tied destination, flags, and atomic compare sequence.
- [x] Keep formatter and encoding verification total on accepted and malformed
  typed instructions; retain ordinary register-source recipes unchanged.

**Tests:** accepted selected-to-physical fixtures, placement/oracle tests, and
mutated literal/width/order/condition/recipe/encoding rejection; `make
compiler-test`, `make check`, and `git diff --check`.

**Exit criteria:** synthetic immediate forms pass every checked phase through
physical emission, malformed forms reject at the expected boundary, and normal
compiled programs still use the previous path.

**Result:** Hand-built 8-bit unsigned and 64-bit signed/unsigned immediate
forms pass allocation, independent placement checking, frame planning, typed
realization, physical verification, formatting, and assembly. The allocation
fixture proves no immediate operand or scratch assignment, checks the arithmetic
tie, and rejects an invented third operand. Recipe mutations reject wrong
literals, widths, operand order, destinations, conditions, sequence, and
unencodable bits. Ordinary selection remains unchanged; `make check` passed
with all 650 golden cases.

### XI04 — Form one-use add/subtract immediates and verify derivation

**Purpose:** introduce production formation for the simplest arithmetic forms
while preserving complete lower-to-selected provenance.

- [x] Build one deterministic target-local formation plan over the verified
  lower callable. Count all uses and compose omission decisions with existing
  object-address formation; omit only the pure, now-unused constant result.
- [x] Select add/subtract-immediate only for same-block, right-hand, one-use
  integer constants meeting exact encoding rules. Retain the old operation and
  producer for every rejected case without a fallback flag or duplicate path.
- [x] Add an independently implemented local derivation check that compares
  each formed opcode and omitted constant with the actual lower consumer,
  producer, site, width, bit pattern, and complete use inventory while the
  lower callable is resident. Preserve source-origin mapping and checked
  selected publication.
- [x] Report eligible/formed/retained reasons as deterministic typed metrics
  and show the immediate in selected/physical dumps.
- [x] Update living x86/inspection documentation for production behavior.

**Tests:** same-block and cross-block producers, one/multiple consumers,
edge/evidence uses, trace and checked-failure boundaries, 8-bit wrapping,
negative and large 64-bit constants, malformed derivation, snapshot/edit
checks, focused goldens; `make compiler-test`, `make check`, and `git diff
--check`.

**Exit criteria:** every formed add/subtract site has a disappearing producer,
independent derivation proof, and legal verified physical instruction; every
ineligible site retains the prior path and semantics.

**Result:** Production selection now forms only exact one-use right-hand add/subtract
constants through the shared target-local formation plan. An independent check
compares each formed opcode and omitted producer with the live lower graph,
including all lower uses and source origins. Structured metrics report formed
add/subtract sites and plan conflicts; the existing selected and physical dumps
show the immediate payload. Focused tests cover production formation, retained
operations, and a forged literal; selected test verification and execution now
handle the production form. `make check` passed, including 650 golden cases.

### XI05 — Extend formation to integer comparisons

**Purpose:** use the same bounded analysis and checked representation for
integer comparison without changing predicate behavior or branch selection.

- [x] Form only same-block, right-hand, one-use integer constants. Preserve
  signed/unsigned predicate mapping and left/right order; do not commute a
  comparison or fuse it with a branch.
- [x] Extend the independent derivation check, retained-reason metrics, and
  selected/physical dumps to comparison forms.
- [x] Prove `cmp` plus the existing `setcc` has unchanged flags, boolean
  result, atomicity, and downstream placement behavior.
- [x] Update living x86 documentation and source-level expectations where
  emitted assembly intentionally changes.

**Tests:** signed and unsigned ordered/equality predicates, `u8` width,
64-bit sign-extension boundaries, left-hand/multi-use/edge/evidence fallbacks,
malformed condition and recipe cases, trace-enabled/omitted goldens;
`make compiler-test`, `make check`, and `git diff --check`.

**Exit criteria:** all accepted comparison sites have exact lower derivation
and verified physical encoding; ordinary comparisons, floating predicates,
checked guards, and branch behavior are unchanged.

**Result:** The same target-local plan now forms eligible integer comparisons
and omits their one-use constant producers. Selection preserves operand order,
predicate, signedness, and condition; an independent live-lower derivation check
proves these fields and permits only recipe-created continuations of the same
lower block. Typed metrics report formed comparison sites. Source-level tests
cover signed/unsigned and byte predicates, retained cases, and malformed
predicate/condition/literal drafts. The selected oracle handles both comparison
forms. `make check` passed, including all 650 golden cases; `make msrv-check`
passed with Rust 1.85.0.

### XI06 — Measure, decide, and apply the adoption decision

**Purpose:** test the actual generated-code outcome against the accepted design
and remove the experiment if it fails.

- [ ] Build baseline and candidate from controlled snapshots with the same
  compiler/toolchain, runtime, profile, corpus, trace policies, and machine
  conditions; retain provenance and repeat paired measurements.
- [ ] Compare exact formed and retained sites, selected/physical instructions,
  removed materializations, allocator moves/spills/preservation, frame bytes,
  assembled `.text`, native behavior/runtime, compile time, and peak RSS.
  Distinguish static reduction from a measured runtime gain.
- [ ] Apply the frozen acceptance rule: formed sites must remove
  materialization without compensating transfers; at least two workload
  families must improve physical count and machine text; paired native
  results must show no material regression. Record a clear go/no-go.
- [ ] On go, remove exploratory instrumentation and update the design,
  investigation, catalog, and living x86 contract with the measured result.
  On no-go, identify the last accepted commit, selectively restore XI02–XI05
  production and scaffold code across the user's intermediate commits, and
  retain independently useful tests and measurements with their disposition.

**Tests:** replayable measurement comparison, complete goldens including
trace-enabled and omitted modes, `make check-long`, `make msrv-check`, and
`git diff --check`.

**Exit criteria:** the repository contains either the measured accepted
implementation or a clean pre-experiment backend plus retained no-go evidence;
no hidden fallback or provisional verifier bypass remains.

### XI07 — Review the cumulative change, clean artifacts, and close

**Purpose:** inspect the entire roadmap against its pre-implementation commit,
including code now hidden by the user's intermediate commits.

- [ ] Review `git diff b658552606fa429b8ce498749c18ed72c021b827..HEAD`
  (stat, name-status, and full diff) plus staged, unstaged, and untracked work;
  separate unrelated work from roadmap artifacts.
- [ ] Reconcile the artifact ledger and search for redundant selected forms,
  duplicate eligibility walkers, stale aliases, unused metrics, test-only
  hooks, TODOs, temporary gates, verifier allowances, and outdated dump/docs
  wording. Resolve small fixups here; assign substantial independent findings
  to indexed discoveries.
- [ ] Confirm the final behavior and exclusions against the accepted design,
  retained measurements, test coverage, living contracts, catalog, and index.
- [ ] Run `make check-long` and `make docs-check` on an artifact-free snapshot,
  then archive the completed design, roadmap, and any resolved discovery record
  with links updated. Record baseline, committed endpoint, and any changes
  awaiting the user's final local commit.

**Tests:** focused result and fallback tests, full `make check-long`,
`make docs-check`, supported `make msrv-check`, and `git diff --check` after
cleanup.

**Exit criteria:** all accepted implementation work is verified, retained
artifacts have a durable purpose, the cumulative diff is coherent, and archive
and living documentation agree with the measured go/no-go outcome.

## Artifact ledger

| Artifact | Introduced | Review/disposition |
|---|---|---|
| Target-local `immediate_eligibility` classifier and detailed report metrics | XI01, `366aa649` | Reuse for XI04 formation and XI06 attribution; remove measurement-only fields at XI06/07 if they have no continuing reporting value. |
| Corpus example and `integer_immediate_xi01_880ad06e` capture/replay scripts | XI01, `366aa649` | Reuse for XI06 paired comparison; retain only the method and evidence needed to reproduce the final decision at XI07. |
| Shared target-local lower-use traversal | XI01, `366aa649` | Durable owner for address and immediate formation; keep if both consumers still use it after XI07. |
| Target-local `EncodableInteger` and synthetic selected-form tests | XI02, `5e0aa859` | Retain the checked target vocabulary and verification tests; XI03 added physical recipes, and XI04/05 enable production formation. |
| Checked immediate physical recipes and production variants | XI02, `5e0aa859`; XI03, `6cc71c96` | Independent recipe checks replaced the unsupported guard in XI03; both variants are now used by production selection and their temporary dead-code allowances are removed. |

## Ordering and dependencies

XI01 is a mandatory gate and can end the implementation path. XI02 establishes
the selected contract without changing production. XI03 qualifies that form
through allocation, placement, and physical verification before XI04 enables
arithmetic formation. XI05 extends the same proven analysis to comparisons.
XI06 decides whether to keep the experiment. XI07 reviews the full history and
cleans transitions. A no-go after XI01 skips XI02–XI06; a later no-go restores
only this roadmap's implementation while preserving unrelated user commits.

## Transitional artifact ledger

| Artifact or exception | Introduced in task / commit | Due task | Final disposition |
| --- | --- | --- | --- |
| Immediate variants are not constructed by production selection | XI02, `5e0aa859`; physical guard removed in XI03, `6cc71c96` | XI04–XI05 | Checked physical recipes now accept synthetic forms. Resolved in XI04 (`85436eec`) and XI05: both forms are selected in production and the temporary allowances are removed. |
