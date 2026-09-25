# x86 Address-Mode Formation Roadmap

Status: complete; archived after AM08 closure on 2026-09-24.
Implementation baseline: `cffc9697` (`X86 address mode formation design
proposal`), the last commit before roadmap creation.
Accepted design:
[x86 address-mode formation](X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md).
Parent workstream:
[LA05R native baseline recovery](../roadmaps/LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md).

This roadmap removes the measured x86 frame-object address materialization
chain while preserving the checked low-level phase architecture. It introduces
the representation and verification contracts before activating production
formation, retains ordinary address values as the complete fallback, and ends
with the combined LA05R measurement decision that determines whether LA06
register allocation begins.

The user normally commits locally between these PR-sized tasks. Before each
task, inspect history as well as the working tree. AM08 reviews the cumulative
diff and task commits from `cffc9697`, including scaffolding already hidden by
intermediate commits.

## Scope and invariants

- Form ordinary x86 object-region loads/stores as symbolic selected object
  addresses with checked constant displacement.
- Keep common LIR target-independent. The shared selected descriptor and frame
  contracts may describe symbolic object accesses but must contain no x86
  register, scale, encoding, or displacement-class rules.
- Keep placement operand-based. A formed object address is neither a selected
  value operand nor a placement location.
- Retain value-address selection and realization for escaping, dynamic, static,
  TLS, trace, incoming, heap, unknown, and otherwise ineligible addresses.
- Remove only pure address-building cells whose selected uses have all
  disappeared. Preserve CFG, effects, lifetime markers, evaluation order,
  failure attribution, ABI behavior, and trace behavior.
- Preserve independent selected, placement, frame, and physical verification.
  No producer receipt or cached descriptor substitutes for a consumer check.
- Preserve deterministic selected, placement, frame, physical, and assembly
  inspection.
- Keep baseline placement as the production and recovery strategy. General
  residency, coalescing, liveness, spilling, stack-slot reuse, and broad
  forwarding remain LA06 work.
- Do not add general base/index/scale combining, RIP-relative static folding,
  arbitrary memory operands, or a generic selected peephole framework.
- Keep normal tests structural and deterministic. Native timing remains
  repeated retained measurement rather than a test assertion.

## Progress

- [x] AM01 — Establish ordered symbolic frame-access descriptors
- [x] AM02 — Add and independently verify selected x86 address modes
- [x] AM03 — Integrate object modes with placement and checked frame planning
- [x] AM04 — Realize and independently verify direct x86 memory operands
- [x] AM05 — Activate selection formation and prune dead address chains
- [x] AM06 — Harden complete native coverage and maintained observations
- [x] AM07 — Measure recovery and make the LA05R decision
- [x] AM08 — Review the cumulative change, clean artifacts, and close

## PR-sized implementation sequence

### AM01 — Establish ordered symbolic frame-access descriptors

**Purpose:** replace the current object-identity-only frame recipe coordinate
with a precise shared symbolic-access contract before the selected x86
vocabulary depends on it.

- [x] Add a small shared selected descriptor for an ordered symbolic frame
  access: selected object, nonnegative byte displacement, address-only or
  memory-extent kind, and required alignment where applicable.
- [x] Extend `Description` with borrowed ordered frame accesses while retaining
  ordinary object references as the effect/lifetime/reference authority.
- [x] Validate object ownership, coordinate uniqueness, checked arithmetic,
  extent bounds, alignment, and consistency with object references without
  adding target encoding rules to shared selected verification.
- [x] Change frame-plan recipe coordinates from `(Site, SelectedObjectId)` to
  `(Site, frame-access slot)` and retain the exact symbolic and resolved access
  in the checked plan.
- [x] Migrate existing `ObjectAddress` descriptions and realization queries to
  one address-only access at displacement zero with no generated-code change.
- [x] Update frame inspection to print each site/slot, symbolic access,
  resolved region, and recipe deterministically.
- [x] Keep lifecycle and effect-only object references free of frame accesses;
  prove multiple accesses to the same object at one site remain unambiguous.
- [x] Update selected/frame living documentation for the new neutral contract.

**Tests:** focused shared selected descriptor, malformed-object, frame-policy,
address-recipe, access-coordinate, multi-access, inspection, and stale-product
tests; existing x86 selected/frame/physical suites; `make compiler-test`,
`make docs-check`, and `git diff --check`.

**Exit criteria:** existing value-address code produces byte-for-byte compatible
assembly, frame recipes are keyed by stable access slots, malformed symbolic
accesses reject before frame consumption, and no x86 fact has entered the
shared descriptor or placement model.

**Checkpoint:** if a precise access cannot be expressed without making shared
placement understand x86 address modes, stop and revise the accepted design
before AM02.

**Implementation record:** completed on 2026-09-24. Shared selected
verification now owns the target-neutral frame-access descriptor, exact bounds,
alignment, effect, reference, and duplicate checks. Frame planning resolves each
access by `(site, slot)` and retains its symbolic access, resolved region, and
recipe. Production `ObjectAddress` publishes one address-only slot-zero access;
its assembly recipe is unchanged. Focused shared/frame/x86/physical tests and
the full compiler test gate pass.

### AM02 — Add and independently verify selected x86 address modes

**Purpose:** establish the final target-owned memory vocabulary and selected
legality rules while production selection still emits only the existing value
form.

- [x] Add the closed x86 `AddressMode::Value(ValueRef)` and
  `AddressMode::Object { object, displacement }` representation and make
  ordinary selected `Load`/`Store` carry it.
- [x] Migrate every production load/store to `Value` with unchanged operand
  ordering, constraints, effects, object references, recipes, and dumps.
- [x] Derive value operands, object references, and frame accesses exhaustively
  from the concrete mode. Keep `Object` absent from `Description::operands`.
- [x] Extend target payload verification to check pointer representation,
  object identity, displacement/extent overflow, bounds, alignment, width,
  memory region, effects, and exact descriptor correspondence.
- [x] Update callable address-flow verification so `Value` retains existing
  provenance checks and `Object` is validated directly against the selected
  object layout.
- [x] Make editing/remapping exhaustive: value mode remaps its selected value;
  object mode remaps its selected object; malformed payload description stays
  total.
- [x] Give selected inspection stable explicit spellings for both modes.
- [x] Add hand-built accepted object-mode selected fixtures without making
  production selection construct them.
- [x] Document the dual form and fallback boundary in the x86 native contract.

**Tests:** focused selected construction, graph, descriptor, editing,
inspection, accepted object-mode, and malformed payload/callable tests covering
foreign objects, wrong effects/regions, overflow, bounds, alignment, width,
hidden operands, and stale remaps; existing selection/native tests;
`make compiler-test`, `make docs-check`, and `git diff --check`.

**Exit criteria:** all production output still uses value mode and remains
unchanged; independently verified hand-built object modes carry no address
operand; invalid modes fail structurally; downstream phases reject unsupported
object realization explicitly rather than panicking or silently using the
value recipe.

**Implementation record:** completed on 2026-09-24. Ordinary x86 loads and
stores now carry a closed target-owned address mode. Production selection emits
only the compatibility-preserving value form; the object form removes its
address operand and derives exact object and memory-extent frame descriptors.
Independent payload/callable checks cover representation, identity, effects,
region, width, alignment, checked extent and layout bounds. Consuming edits
remap either the selected value or selected object exhaustively. Stable dumps
retain the prior value spelling and expose object/displacement explicitly.
Hand-built object-mode fixtures cover acceptance, oracle behavior, descriptors,
foreign and mismatched objects, malformed caches and accesses, object remapping,
and structured rejection by physical realization. The focused selected and
physical suites, `make compiler-test`, `make static-check`, `make docs-check`, and
diff hygiene pass.

### AM03 — Integrate object modes with placement and checked frame planning

**Purpose:** prove that formed addresses cross the generic placement boundary
without assignments or homes and receive an exact checked symbolic frame
recipe.

- [x] Exercise baseline placement over verified object-mode fixtures and prove
  it assigns only load definitions or store values, never a removed address
  slot.
- [x] Confirm independent placement checking rejects invented/unknown operand
  assignments and still proves all real operand transfers and availability.
- [x] Resolve object-mode displacement plus object region using checked
  arithmetic and record the exact access interval and target-approved recipe.
- [x] Validate frame/stack bases, extent bounds, alignment, signed displacement
  limits, and stale selected/placement identities at frame publication.
- [x] Keep large-displacement materialization dependent on predeclared bundle
  scratch. Do not add hidden x86 scratch or a late fallback.
- [x] Demonstrate that removing a selected address value removes its baseline
  home naturally without object/storage aliasing or special placement policy.
- [x] Add deterministic placement and frame dumps for object mode and retain
  value-mode dump compatibility.
- [x] Update placement and frame-planning living documentation.

**Tests:** focused baseline-placement, assignment rejection, transfer,
frame-access slot, object offset, frame/stack base, bounds/alignment, direct
limit, undeclared scratch, stale receipt, and dump tests; existing placement
checker and frame suites; `make compiler-test`, `make static-check`,
`make docs-check`, and `git diff --check`.

**Exit criteria:** a hand-built verified object-mode access produces a checked
placement with no address assignment/home and a checked exact frame recipe;
value mode behaves unchanged; common placement contains no object or x86
location kind.

**Implementation record:** completed on 2026-09-24. Focused native fixtures now
prove baseline placement assigns and transfers only the object-mode load/store
value operands, allocates homes exactly for selected values, and rejects an
invented address operand through the independent checker. Checked frame planning
retains displaced object extents and direct recipes exactly, rejects stale
products and out-of-range direct access, and requires predeclared selected
scratch before materialization. Object- and value-mode placement/frame dumps are
deterministic, while existing shared frame tests retain stack-base, bounds,
alignment, and checked-arithmetic coverage.

### AM04 — Realize and independently verify direct x86 memory operands

**Purpose:** make the new selected form executable and independently checked
before production selection can emit it.

- [x] Teach physical realization to emit value mode through the existing
  checked address-register recipe and object mode through the exact frame-access
  receipt.
- [x] Emit a typed direct memory operand with resolved RBP/RSP base and signed
  displacement; do not emit `lea`, an address spill/reload, or undeclared
  scratch for object mode.
- [x] Preserve register-only load destinations and store sources so baseline
  realization never creates memory-to-memory instructions.
- [x] Extend independent physical derivation and recipe verification to require
  the exact mode-specific instruction sequence, width, base, displacement,
  move kind, origin, and frame receipt.
- [x] Reject wrong bases/displacements, stale or missing access slots,
  unsupported materialization, extra/missing instructions, and attempts to
  substitute the value and object recipes.
- [x] Cover integer, floating, byte/boolean, frame-based, stack-based, positive,
  negative, zero, and boundary displacements accepted by the target policy.
- [x] Update physical inspection/formatting and living realization
  documentation.
- [x] Remove the temporary explicit unsupported-object realization path from
  AM02.

**Tests:** focused physical realization, independent verification, formatting,
assembler, and native fixture tests; corruption cases for every concrete field
and receipt; existing physical and x86 ABI tests; `make compiler-test`,
`make golden-test`, `make static-check`, `make docs-check`, and
`git diff --check`.

**Exit criteria:** hand-built object modes execute through the complete checked
pipeline with one direct memory operand, all malformed concrete forms reject,
value mode remains behaviorally compatible, and no production selector emits
object mode yet.

**Implementation record:** completed on 2026-09-24. Physical realization now
consumes each object-mode access's exact checked frame receipt and emits one
typed register-to-memory or memory-to-register move through its resolved RBP/RSP
base and signed displacement. The independent physical checker derives the
mode-specific sequence, width, move kind, operands, origin, and receipt without
calling realization. Focused fixtures cover integer, floating, byte/boolean,
frame and outgoing-stack objects, zero/positive/negative and near-boundary
displacements, assembly formatting, stale products, recipe substitution, and
all concrete-field corruptions. Existing policy tests retain unsupported
materialization rejection. Production selection remains value-only for AM05.
The focused address-mode suite and required repository gates pass.

### AM05 — Activate selection formation and prune dead address chains

**Purpose:** make verified LIR provenance select the executable object mode and
remove only address-building values made dead by that formation.

- [x] Add a cohesive x86 selection analysis that classifies each ordinary
  load/store address from verified `AddressProvenance`, memory representation,
  and target form limits.
- [x] Form object mode for exact object provenance with a checked constant
  displacement. Retain value mode for static, unknown, dynamic, unsupported
  graph, trace, TLS, incoming, heap, or otherwise ineligible addresses.
- [x] Count all remaining uses across instructions, terminals, block
  parameters, edge arguments, inputs, evidence, and metadata after formed
  address uses are removed.
- [x] Iteratively omit only unused pure cells in the eligible address slice:
  object addresses, exact integer constants, identity conversions, and constant
  byte offsets.
- [x] Retain an address definition when any escaping or unformed use remains;
  allow formed and retained uses of the same lower address without duplicating
  semantics.
- [x] Construct only retained selected values and origin mappings. Avoid
  temporary selected publication or a general-purpose selected DCE/peephole.
- [x] Preserve deterministic IDs, recipe origins, source spans, block/edge
  structure, object identity, and dump order.
- [x] Add retained-reason classification suitable for tests and later
  measurement without coupling correctness to diagnostics.
- [x] Activate object-mode production only after AM01–AM04 exit criteria pass.

**Tests:** focused direct root, shared root, zero/nonzero constant offset,
identity chain, shared constant, mixed formed/unformed use, escaping use,
parameter/edge/join, dynamic byte offset, scaled index, static, trace, TLS,
unknown provenance, out-of-range, deterministic ID/dump, stale input, and
effect/lifetime regressions; native selection/oracle tests; `make compiler-test`,
`make golden-test`, `make static-check`, `make docs-check`, and
`git diff --check`.

**Exit criteria:** the 13 exact u64 witness candidates form in a local
structural run; each eliminated address slice has no selected value, origin
mapping, home, transfer, or physical address instruction; every excluded shape
uses the unchanged fallback; all checked phase boundaries remain mandatory.

**Checkpoint:** if the exact u64 candidates do not all form, or formation
requires CFG surgery, general liveness, or a verifier bypass, stop before AM06.
Fix the bounded implementation or revise the design; do not compensate with a
broader combiner.

**Implementation record:** completed on 2026-09-24. A private x86
formation analysis now classifies every ordinary LIR load/store from verified
provenance, object layout, representation, target displacement limits, and one
bounded producer grammar. It removes formed address uses before exhaustively
counting instruction, call, evidence, terminal, edge, and input uses, then
prunes unused `ObjectAddress`, exact integer constant, identity conversion, and
constant `ByteOffset` results to a fixed point. Shared, escaping, static,
unknown, dynamic, scaled, trace, TLS, and unrepresentable paths retain the
existing value form. Selection publishes no values or origin mappings for
omitted cells and otherwise preserves lower IDs, CFG, spans, objects, effects,
and ordering. The retained-reason vocabulary is kept beside the producer and
covered directly.

The measured u64-while witness forms all 13 exact accesses and reaches checked
physical realization with no selected `ObjectAddress` or address `lea`.
Focused formation, fallback, editing, malformed-cache, selection, placement,
frame, physical, trace, and pipeline regressions pass, including shared and
escaping roots, identity and constant-offset chains, edge arguments, evidence
uses, static memory, unknown/dynamic/scaled shapes, and target-range rejection.
The full compiler, golden, static, documentation, formatting, and diff-hygiene
gates pass.

### AM06 — Harden complete native coverage and maintained observations

**Purpose:** exercise the production transformation across the complete language
and make its structural behavior reproducible without timing assertions.

- [x] Extend maintained native metrics to count selected object/value address
  modes, eligible/formed/retained reason categories, address-only homes, and
  object-address `lea` instructions without parsing unstable debug output.
- [x] Add complete source-to-native coverage for scalar locals, fields,
  aggregates, arrays, aliases, generated helpers, ownership/lifecycle paths,
  internal/external calls, failure paths, and entry/static lifecycle.
- [x] Cover enabled/omitted runtime tracing, complete/reachable artifact policy,
  and minimal/default MIR schedules; verify trace cells retain value mode.
- [x] Exercise shared/escaping addresses and fallback shapes under native
  execution, not only selected fixtures.
- [x] Check selected, placement, frame, physical, and assembly observations for
  determinism across repeated processes and requested checkpoint combinations.
- [x] Confirm compiler errors retain stable callable/source attribution when
  malformed target facts are injected in focused tests.
- [x] Update living x86, placement, frame, physical, backend, observation, and
  measurement documentation to describe the production behavior without task
  codes.
- [x] Record every new durable counter, corpus fixture, or temporary capture
  seam in the artifact ledger with its AM08 disposition.

**Tests:** focused maintained-metric parser tests, compiler/golden/native/ABI
suites, both trace/artifact/schedule matrices, deterministic observation
witnesses, `make check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** production formation covers the complete native matrix,
fallbacks remain exercised, maintained structural counters are stable and
tested, observations are deterministic, and no wall-clock threshold or
temporary debug parser has entered ordinary tests.

**Implementation record:** completed on 2026-09-24. Detail-level native
reporting now derives typed address-formation, address-home, checked-frame, and
physical `lea` counters from verified phase products. The maintained native
matrices cover arrays and static lifecycle alongside the existing scalar,
aggregate, alias, helper, ownership, call, failure, trace, artifact, and MIR
schedule surfaces. Formation reasons have exact unit accounting; trace memory
cells remain value-addressed; checkpoint, metric, and assembly evidence is
stable across repeated processes; and selection failures retain source-callable
attribution. No debug-output parser, wall-clock assertion, or temporary capture
seam was added. Focused suites, `make check`, `make docs-check`, and
`git diff --check` pass.

### AM07 — Measure recovery and make the LA05R decision

**Purpose:** quantify the complete baseline-recovery tranche against the frozen
legacy compiler and decide the next owner using the accepted stop condition.

- [x] Reproduce the exact u64-while and scalar/call witnesses from the retained
  BE04 procedure using the current committed AM06 endpoint and preserved legacy
  compiler.
- [x] Run two independent current captures with reversed starting order and
  record repository/tool/runtime/host provenance, commands, input hashes, raw
  samples, compressed reports, and deterministic artifact hashes.
- [x] Record eligible, formed, and retained reason counts; selected values and
  homes; object-address `lea`; instructions/moves; direct frame traffic;
  maximum frame; native text; compile time/memory; and repeated native time.
- [x] Require all 13 exact u64 candidates to form and account for all 841
  previously exact scalar/call candidates with either formation or a named,
  reviewed legality reason.
- [x] Compare semantic output, assembly, executable, and requested phase
  observations across captures; investigate every correctness mismatch or
  unexplained material metric regression.
- [x] Attribute remaining frame-address materialization and general frame
  traffic. Do not infer allocation value solely from aggregate timing.
- [x] Apply the design decision:
  - proceed to LA06 when the material residual is general value-home traffic;
  - allow one further bounded proposal only for a dominant, independently legal
    target shape that needs no residency/liveness/spilling decision; or
  - revise address formation if its structural targets or correctness boundary
    fail.
- [x] Update the parent investigation, overarching architecture, discoveries,
  optimization catalog, evidence index, and roadmap status with the decision.
- [x] Add all retained and temporary measurement artifacts to the ledger for
  AM08 review.

**Implementation record:** completed on 2026-09-24 at committed AM06
endpoint `a6caf3e6`. Two reversed-order captures reproduce the exact BE04
u64-while and scalar/call witnesses against preserved legacy `2e7e3a42`. The
[retained evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md)
contains all samples, provenance, artifact hashes, raw observations, replay, and
the decision. U64 forms 13/13 eligible accesses. Scalar/calls forms 1,072/1,072,
covering every one of the previous 841 exact candidates; its 179 value fallbacks
are named static/unknown categories. Scalar address `lea` falls from 1,011 at
BE04 to 44, but 2,406 selected values still receive 2,406 baseline homes. The
remaining frame traffic, 3,752-byte maximum frame, 1.808x text, and
1.819–1.821x native time are consequently assigned to LA06 allocation. No
further local address shape is promoted. Maintained measurement tests, replay,
`make check`, documentation checks, and diff hygiene pass.

**Tests:** maintained measurement-support tests; two current captures and the
preserved-legacy comparison; replay/integrity/hash checks; native semantic
checks; `make check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** indexed reproducible evidence proves or rejects the bounded
formation target, every retained candidate and material regression has an
owner, and the next workstream is selected without growing local forwarding
into a partial allocator.

### AM08 — Review the cumulative change, clean artifacts, and close

**Purpose:** assess the implementation as one architectural change, remove
residual scaffolding, and hand a clean measured backend to the decision selected
by AM07.

- [x] Review `git diff --stat`, `git diff --name-status`, and the complete diff
  from baseline `cffc9697` through the committed AM07 endpoint, then review
  staged, unstaged, and untracked residual work.
- [x] Inspect each task commit and use symbol/history searches for dormant
  address variants, old object-keyed recipes, duplicate use analysis,
  provisional unsupported branches, stale descriptor fields, dead helpers,
  allowances, task-coded production names, temporary parsers, and generated
  artifacts.
- [x] Reconcile every artifact-ledger entry. Remove temporary bridges and raw
  outputs; retain only production contracts, durable regressions, maintained
  counters, and reproducible indexed evidence with continuing owners.
- [x] Read selected, placement, frame, and physical code as one change and
  confirm that ordinary fallback, verification authority, object lifetime,
  effects, trace behavior, ABI behavior, and deterministic inspection match the
  accepted design.
- [x] Re-run the AM07 structural checkpoint from an artifact-free source
  snapshot and confirm hashes/counts or explain any intentional deterministic
  change.
- [x] Run all focused suites plus `make check`, `make check-long`,
  `make docs-check`, supported-toolchain gates included by them, and final diff
  hygiene.
- [x] Reconcile the design, parent LA05R investigation, architecture proposal,
  discovery records, optimization catalog, living compiler documentation, and
  active/archive indexes.
- [x] Mark all satisfied checkboxes, record baseline/endpoint/validation and
  residual user-owned files, freeze the decision, and archive the accepted
  design and completed roadmap.

**Implementation record:** completed on 2026-09-24. The cumulative review
covers baseline `cffc9697` through committed AM07 endpoint `92d5194b`; this
AM08 closing change remains for the user's final commit. The review found no
dormant object-keyed recipe, unsupported-object bridge, duplicate use analysis,
stale descriptor field, task-coded production name, or generated repository
artifact. It extracted formation-analysis tests from the production module and
removed two obsolete transition allowances.

An artifact-free repeated replay used the exact AM07 manifest, preserved legacy
compiler, five compile samples, nine native samples, reversed starting order,
and CPU 14 affinity. Both captures reproduced the retained assembly hashes,
executable hashes, backend observations, emission counts, frame observations,
text sizes, and native semantics exactly. The generic subset result remains the
expected `review-required`. Raw AM07/AM08 capture directories were removed; the
compressed evidence, maintained metrics, native policy matrix, and focused
regressions remain owned by the LA06 comparison boundary.

Validation passed: five focused formation tests, 68 maintained measurement
support tests, the retained AM07 evidence verifier, `make check`, and the full
`make check-long` gate (including both golden modes, supported-toolchain,
10,000-case robustness, runtime-trace, generic-vector, and range-loop checks).
Final documentation, link, formatting, and diff-hygiene checks also pass.

**Tests:** every focused suite above; repeated AM07 evidence reproduction;
`make check`; `make check-long`; `make docs-check`; cumulative and residual
`git diff --check`; final link/status review from an artifact-free snapshot.

**Exit criteria:** the accepted design is fully implemented; cumulative history
contains no residual bridge, duplicate path, or hidden temporary code; full
repository gates and retained evidence pass; LA05R is closed with an explicit
next owner; and the final change is ready for the user's closing commit.

## Artifact ledger

No roadmap-specific implementation artifact exists at closure. The five
untracked `test_solver*.s` files and untracked `a.out` remain user-owned,
outside this ledger and untouched. Update this table in the task that introduces
an artifact; include the introducing commit after the user commits that task.

| Artifact | Introduced | Intended removal or final disposition | Retention criterion |
| --- | --- | --- | --- |
| Ordered shared frame-access descriptor and slot-keyed frame receipt | AM01 | Retain | Sole neutral symbolic-access contract consumed by checked frame planning |
| Dual x86 `AddressMode` vocabulary and value fallback | AM02 | Retain | Sole selected load/store address representation; fallback remains required for ineligible/escaping addresses |
| Explicit unsupported object-realization branch | AM02 | Removed in AM04 | Replaced by the exact direct-memory recipe and independent verifier |
| Object-mode placement/frame fixtures | AM03 | Retain as focused regressions | Prove absence of address assignments/homes and exact checked resolution independently of production selection |
| Object-mode physical fixtures | AM04 | Retain as focused regressions | Prove exact realization and independent corruption rejection |
| Selection formation plan and retained-reason classification | AM05 | Retain only while used by production selection and maintained structural observation | One cohesive deterministic producer rule; no parallel generic use analysis |
| Maintained address-formation metrics and typed metric-schema tests | AM06 | Retained for LA06 baseline/allocation comparison | Stable structural observation without compiler debug hooks or timing assertions |
| Expanded native policy matrix and repeated-process observation witness | AM06 | Retained while it guards the production checked pipeline | Complete arrays/statics plus existing language families; deterministic checkpoints, typed metrics, assembly, and native behavior |
| [AM07 compressed evidence bundle and index entry](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md) | AM07 | Retain through LA06 adoption decision; archive/index per evidence policy | Reproducible combined LA05R decision with complete provenance and integrity checks |
| Raw assemblies, executables, reports, profiler output, and temporary capture directories | Any task | Removed in AM08 after exact artifact-free replay | Never retained as unexplained working-tree artifacts |

## Ordering and dependencies

AM01 settles the shared symbolic-access coordinate without changing emitted
code. AM02 introduces the target vocabulary and verifies it while production
still selects value mode. AM03 proves the unchanged placement boundary and
exact frame resolution. AM04 makes hand-built object mode executable and
independently verified. Only then may AM05 activate production formation.

AM06 broadens coverage after the producer is live. AM07 measures the committed,
hardened implementation and makes the bounded LA05R decision. AM08 reviews the
whole history from `cffc9697`, including temporary code no longer visible in a
clean working tree, before archiving or handing off to LA06.

Do not reorder AM05 ahead of AM03/AM04. Do not begin allocation, general
forwarding, base/index/scale combining, or static-address folding inside this
roadmap. A failure at either checkpoint changes the plan explicitly; it is not
papered over by weakening selected, frame, placement, physical, or measurement
verification.
