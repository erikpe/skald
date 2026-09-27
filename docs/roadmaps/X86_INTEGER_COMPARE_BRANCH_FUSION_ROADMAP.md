# x86 Integer Compare-to-Branch Fusion Roadmap

Status: in progress; CB05 accepted, CB06 is next. Frozen design:
[x86 integer compare-to-branch fusion](X86_INTEGER_COMPARE_BRANCH_FUSION_DESIGN_PROPOSAL.md).
Implementation baseline: `e5c80b7d`, the last committed state before CB01
code work. CB02 starts from committed CB01 endpoint `ce334e28`; CB03 starts from
committed CB02 endpoint `85611fa9`; CB04 starts from committed CB03
endpoint `f4467bd8`; CB05 measures committed CB04 endpoint `058bd48c`
against `f4467bd8`. Use the implementation baseline for the final cumulative
diff. The [eligibility audit](X86_INTEGER_COMPARE_BRANCH_FUSION_INVESTIGATION.md) remains anchored to `1df286a1` as historical measurement evidence.

Replace only a proved, one-use final integer comparison and its ordinary branch
with one checked x86 selected terminal. The lower graph, ordered edges and
semantics stay unchanged. Production adoption depends on matched native
measurements, not the 1,298 static numeric VM candidates alone.

## Scope and invariants

- Form only same-block final `Compare` operations on `i64`, `u64`, or `u8`
  whose sole result use is that block's ordinary `Branch` condition. Count
  every lower use, including evidence, inputs and edge arguments. Retain the
  ordinary value path for address, boolean, floating, nonterminal, cross-block,
  multi-use, and `CheckBranch` cases.
- Keep the terminal and condition mapping x86-owned. Shared LIR, generic
  selected descriptors, allocator APIs, ABI, and future targets gain no x86
  flags value or machine-specific compare type.
- Preserve lower comparison and branch provenance, source span, ordered edges,
  forwarding transfers, trace/failure order, deterministic dumps and labels.
  Generated numeric correction guard proofs keep their existing authority.
- Derive operand uses, late flag clobber and atomic branch bundle from the
  concrete selected opcode. Check lower derivation while the verified lower
  body is resident, and check selected fields plus physical recipe independently.
  No printed-assembly rewrite may establish correctness.
- Extend only verified terminal-pair inversion needed to retain true-successor
  fallthrough for the new integer conditions. Do not reorder blocks or add
  float/parity condition fusion.
- Keep the full eight-case trace-enabled/omitted corpus. Measure verified
  instructions, allocator moves/spills/preservation, frame size, ELF `.text`,
  native behavior/runtime, compile time and RSS before a go/no-go decision.
  A static `setcc` reduction is not an adoption result.

## Progress

- [x] CB01 — Freeze exact eligibility and committed baseline capture
- [x] CB02 — Add independently checked selected terminal vocabulary
- [x] CB03 — Add checked physical recipe and condition-aware fallthrough
- [x] CB04 — Select the fused form with lower derivation proof
- [x] CB05 — Measure and apply the frozen adoption decision
- [ ] CB06 — Cumulative review, cleanup, and closure

## PR-sized implementation sequence

### CB01 — Freeze exact eligibility and committed baseline capture

**Purpose:** make the strict one-use claim reproducible and preserve the
pre-formation comparator before introducing a new opcode.

- [x] Record the actual last committed implementation baseline, toolchain,
  runtime archive, source/configuration manifest, and pre-change callable and
  binary measurements for the eight [audit cases](X86_INTEGER_COMPARE_BRANCH_FUSION_INVESTIGATION.md).
  Distinguish shared standard-library callables across cases.
- [x] Add a private target-owned, reporting-only eligibility analysis over
  verified lower values and complete uses. Classify eligible numeric sites and
  retained reasons (other type, nonterminal, cross-block, extra use, branch
  kind, or formation conflict). Reconcile counts with the audit rather than
  embedding its numbers as program behavior.
- [x] Define a separate lower-derivation inspection interface that later
  validates exact compare site/result, ordered branch edges, predicate,
  representation, and omitted boolean. It must not simply trust the formation
  plan's candidate set.
- [x] Record the baseline artifact and metric definitions in a reproducible
  measurement location; keep capture outputs out of source and the roadmap.

**Tests:** focused analysis fixtures for both eligible widths/signedness and
each rejection reason; `cargo fmt`, targeted compiler tests, `make check`, and
`make msrv-check` for Rust changes. A capture must leave no production opcode
or assembly change.

**Exit criteria:** exact typed counts and per-callable baseline are recorded;
all ordinary native output remains unchanged; the derivation contract is
reviewable before selection can omit a value.

**CB01 record:** [baseline capture](../../tests/measurements/low_level_compiler/compare_branch_baseline_e5c80b7d/README.md)
contains the committed source manifest, toolchain/runtime hashes, raw per-callable
metrics, binary measurements, assembly hashes and typed eligibility summary.
Eligible totals match the earlier audit across all eight cases. All eight
assembly files are byte-identical to `e5c80b7d`; the new reporting metrics do
not alter production selection. The lower inspector is active for reported
candidates and will be connected to selected-result absence in CB04.

### CB02 — Add independently checked selected terminal vocabulary

**Purpose:** settle the selected shape and allocator-visible obligations before
physical expansion or production formation.

- [x] Add `IntegerCompareBranch` with two numeric integer uses, ordered two-edge
  branch flow, atomic bundle, late flags clobber, and explicit lower compare
  site alongside the terminator origin/span. Reuse canonical predicate and
  signedness mapping; reject mismatched condition, width, origin, or fields.
- [x] Update target operand visitation, edit/remap, descriptors, selected dumps,
  and target verification. Synthetic selected drafts must exercise valid form,
  wrong fields, malformed edge topology, lost clobber, malformed origin, and
  illegal operand assignment without relying on the producer. Lower-edge
  identity and order are checked against the lower body in CB04.
- [x] Keep production selection on ordinary `IntegerCompare` plus `Branch`;
  document the temporary inactive form in the artifact ledger below.

**Tests:** owner-local selected and placement fixtures, malformed-draft tests,
`make check`, and `make msrv-check`. Existing numeric-correction proof tests
must still pass unchanged.

**Exit criteria:** a standalone selected draft can be checked and allocated,
including negative cases; no normal source compilation emits the new opcode.

**CB02 record:** The inactive terminal has an explicit `i64`/`u64`/`u8`
scalar type so an 8-bit boolean cannot masquerade as `u8`. It exposes two
integer register uses, ordered branch successors, an atomic bundle, and one
late flags clobber. Independent selected checking validates fields,
representation, condition, signedness, terminal and comparison sites, and
cached events. A synthetic selected draft verifies, allocates, survives
operand editing/remapping, and rejects malformed fields, topology, clobber,
and reserved-register placement. Physical realization and independent physical
checking explicitly reject the form until CB03; source selection still emits
ordinary materialized comparisons and branches. The narrow dead-code allowance
on the inactive opcode is due for removal when CB04 activates it.

### CB03 — Add checked physical recipe and condition-aware fallthrough

**Purpose:** make the selected terminal physically executable and independently
checkable before enabling formation.

- [x] Emit one width-correct integer `Compare`, condition-specific `JumpIf`
  to the true successor, and `Jump` to the false successor as one atomic
  recipe. Keep physical CFG/receipt edge identities explicit.
- [x] Extend independent recipe and encoding checks for the new selected form,
  including predicate mapping, width, register assignment, flags, and ordered
  targets. Reject altered instruction sequences and injected flag clobbers.
- [x] Extend the verified terminal-pair renderer with integer condition
  complements, preserving same-target/nonterminal guards and the old `jne`
  behavior. Test both next-successor orders and assembler acceptance.
- [x] Update living x86/physical documentation for the new checked recipe and
  renderer rule. Production source selection still uses the old pair.

**Tests:** focused physical recipe/verifier and renderer tests, assembler smoke,
`make check`, and `make msrv-check`.

**Exit criteria:** synthetic selected forms can pass placement, physical
realization and independent checking; malformed forms fail; production source
output is unchanged except independently valid renderer inversion cases.

**CB03 record:** The fused terminal now expands to one typed integer compare,
condition-specific true jump and ordered false jump. The independent physical
cursor checks every step against selected fields, checked placement and ordered
physical successors. Synthetic `i64`, `u64` and `u8` drafts pass allocation,
realization, physical verification and system assembly; altered widths,
conditions, registers, targets, omitted steps and inserted flag-changing steps
reject. Rendering can complement every integer condition for a verified terminal
pair whose true successor is next; parity, nonterminal and same-target cases
retain their explicit jumps. Production source selection remains on the ordinary
compare-result and branch path until CB04.

### CB04 — Select the fused form with lower derivation proof

**Purpose:** activate the optimization only where its omitted boolean and
compare/branch association are proved against verified lower input.

- [x] Use CB01 analysis in x86 selection to omit the exact one-use compare
  result and ordinary compare instruction, and emit the checked terminal with
  its compare origin/span and ordered successors. Preserve edge forwarding
  and fallback for every excluded case.
- [x] Run the separate derivation check before selected publication. Reject
  wrong compare site, result, operand type/identity, predicate, signedness,
  use count, edge order, or retained value; target verification must not infer
  these facts from a planner annotation alone.
- [x] Ensure generated numeric correction/`CheckBranch` guards and trace or
  failure paths remain on their existing proof route. Update selected/physical
  dumps and living documentation to describe actual production behavior.
- [x] Resolve CB02/CB03 temporary inactivity in the artifact ledger. Add
  source-to-assembly and negative-use witnesses spanning integer widths,
  signed/unsigned predicates, edge arguments, and both trace policies.

**Tests:** owner-local formation and derivation tests, malformed selected and
physical drafts, relevant golden tests, `make check`, and `make msrv-check`.

**Exit criteria:** every formed site has no selected boolean definition or
retest, all excluded cases retain old semantics, and all independent checks
pass. This is a correctness checkpoint, not an adoption decision.

**CB04 record:** Selection consumes CB01's strict witnesses, omits each
one-use comparison result and comparison instruction, and emits the fused
terminal with its comparison site/span and ordered edges. The separate
prepublication check scans the finished selected graph and the resident verified
lower body, not the candidate set: it checks the exact compare/result, complete
lower use count, types, operand origin maps, predicate, condition, signedness,
span, absent materialization, and direct or occurrence-specific forwarded
edges. Forged selected fields, edge order and retained results reject. The
inactive-opcode allowance is removed. Signed `i64`, unsigned `u64`, and `u8`
source programs execute through native assembly with enabled and omitted trace;
extra-use and floating comparisons retain the ordinary path. Existing numeric
correction guards and full native owner tests pass. This is a correctness
checkpoint; measured adoption remains CB05.

### CB05 — Measure and apply the frozen adoption decision

**Purpose:** decide whether a correct fused form is beneficial enough to keep,
using matched native evidence instead of static opportunity counts.

- [x] Capture baseline and candidate from exact commits with the same sources,
  toolchain/profile, runtime and machine. Compare per-callable formed/retained
  counts, selected/physical instructions, allocator edits/spills/preservation,
  frames, ELF `.text`, compile time/RSS, and repeated runtime where stable.
- [x] Prove output, status, diagnostics, trace-enabled/omitted, failure-path,
  and golden parity. Attribute unexpected allocation/frame growth or lost
  fallthrough to concrete callable witnesses.
- [x] Apply the design's acceptance rule: actual materialization/retest removal,
  machine-text improvement in two maintained families without a material case
  regression, no credible runtime slowdown, and an explained net benefit if
  allocation/frame costs grow. Record limits where timings are too noisy.
- [x] Apply the chosen outcome: retain the checked form on go, or on no-go
  selectively restore rejected form/recipe/formation work from its last
  accepted boundary. Reconcile the ledger and catalog without resetting
  unrelated local commits. The measured outcome is go; no restoration applies.

**Tests:** matched capture plus `make check` and `make msrv-check` on the
chosen production result. Document the exact commands, provenance, raw metrics,
and go/no-go reasoning in the measurement record.

**Exit criteria:** the accepted or restored compiler state is explicit,
reproducible and fully checked; no experimental production gate remains.

**CB05 record:** [Matched adoption evidence](../../tests/measurements/low_level_compiler/compare_branch_cb05_058bd48c/README.md)
compares committed CB03 `f4467bd8` with committed CB04 `058bd48c` under one
corpus, profile, toolchain and runtime archive. All 811 matched callables lose
exactly one selected instruction per eligible site, and all eight assemblies
lose matching `setcc`/boolean retests. All eight ELF `.text` sections shrink;
source-named physical counts shrink in every case. Twenty-one paired native
runs per case preserve status and output hashes, including trace and failure
paths; paired malformed-source CLI diagnostics also match byte for byte. The
two stable loops improve; shorter runs are too noisy for a speedup claim.
Local allocator growth, especially two map-insertion spills and 16 frame
bytes, is outweighed by the VM's 2,608 fewer physical instructions, 7,440 fewer
text bytes, and lower overall preservation/transfer counts. CPU-timed capture
shows no sustained material compiler growth. `make check` (650 golden cases)
and `make msrv-check` pass. The frozen rule accepts the form. CB06 will perform
the cumulative review and artifact cleanup.

### CB06 — Cumulative review, cleanup, and closure

**Purpose:** review the complete roadmap result as one change and remove
intermediate scaffolding before archiving it.

- [ ] Review `git diff <implementation-baseline>..HEAD` with stat and
  name-status, then staged, unstaged and untracked work. Inspect locally
  committed intermediate tasks, `git log -S` where needed, and every artifact
  ledger entry for retained bridges, probes, inactive variants, duplicate
  logic, stale comments, and unnecessary exports.
- [ ] Make small ownership, naming, test and documentation fixes; move
  substantial gaps into an explicit task rather than declaring closure.
  Reconcile this design, catalog, investigation, current x86/physical docs,
  measurement record and roadmap index with the final go/no-go result.
- [ ] Run `make check-long`, `make msrv-check`, documentation validation,
  `git diff --check`, and a final status review from an artifact-free snapshot
  or clean checkout. Confirm tests exercise the retained interfaces.
- [ ] Record the reviewed baseline and committed endpoint plus uncommitted
  closing work; mark all applicable boxes, archive the roadmap and frozen
  design, update both indexes and relative links. Leave committing to the user.

**Tests:** full gates above and review of the cumulative source, generated
artifact evidence, docs links and final tree status.

**Exit criteria:** no temporary code remains without an explicit retention
criterion; the accepted result is documented and the roadmap is archived.

## Temporary artifact ledger

| Artifact | Introduced | Planned disposition | Retain only if |
| --- | --- | --- | --- |
| Reporting-only eligibility metrics and baseline capture | CB01 | CB05 uses the metrics; review the reporting owner for retention in CB06 | It remains useful for a documented follow-up and has bounded cost |
| Selected terminal and narrow dead-code allowance | CB02 | Selection activated and allowance removed in CB04; CB05 go retains the terminal; review remaining selected surface in CB06 | The fused form passed the measured adoption gate |
| Explicit physical rejection of inactive terminal | CB02 | Removed in CB03 after checked recipe and independent verification | — |
| Physical recipe and generalized renderer inversion | CB03 | Recipe active in CB04; CB05 go retains the recipe; review renderer separately in CB06 | Renderer has independent verified use and measured/reviewed value |
| Selection formation gate, aliases, or fallback switch, if introduced | CB04 | None introduced; strict eligibility analysis chooses the fused form and ordinary opcode remains the fallback | — |
| Temporary benchmark binaries and assembly | CB01/CB05 | CB05 stored raw typed measurements and reproduction method; assembly/binaries stay outside source | A canonical, bounded test corpus requires an artifact |

Add concrete file/symbol names and introducing commits to this ledger as tasks
land. Record the actual removal commit or retention reason before closure.

## Ordering and dependencies

CB01 freezes proof and baseline before code can change the candidate count.
CB02 fixes selected representation before allocation/physical consumers are
implemented. CB03 makes that representation executable and independently
checked while production still uses the old path. CB04 alone activates
formation, so each earlier PR leaves production behavior valid. CB05 may stop
or revert the experiment without losing the proof/measurement record. CB06
reviews the cumulative diff across the user's local intermediate commits and
closes only the accepted result.

The [roadmap skill](../../.codex/skills/manage-skald-roadmaps/SKILL.md)
governs progress marks, discoveries, artifact disposition and archival. Put
independent maintainability findings in
`X86_INTEGER_COMPARE_BRANCH_FUSION_DISCOVERIES.md` if they arise; do not widen
this experiment to address equality, floating predicates or general flags
optimization.
