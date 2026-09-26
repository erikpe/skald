# Checked Register Allocation Roadmap

Status: complete and archived on 2026-09-26. RA01–RA14 are complete; checked
register allocation is adopted and the superseded baseline producer is removed.
Implementation baseline: `8d92648b` (`Register allocation design proposal`),
the committed compatibility-reviewed design and last commit before roadmap
creation.
Accepted design:
[checked register allocation](REGISTER_ALLOCATION_DESIGN_PROPOSAL.md).
Compatibility authority:
[register-allocation compatibility review](REGISTER_ALLOCATION_COMPATIBILITY_REVIEW.md).
Parent workstream:
[LA06 in the low-level compiler architecture](../roadmaps/LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md).
Frozen performance boundary:
[AM07 address-mode formation evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md).

This roadmap replaces whole-callable homes for transient selected values with
independently checked callable-local register allocation. It integrates a
pinned allocator behind a private adapter, extends placement only where shared
spill-slot ownership requires it, proves every allocator edit has exact Skald
value identity, qualifies all current x86 selected forms, and adopts the new
producer only after retained correctness and generated-code gates pass.

The user normally commits locally between these PR-sized tasks. Before each
task, inspect history as well as the working tree. RA14 reviews the cumulative
diff and task commits from `8d92648b`, including scaffolding or compatibility
code already hidden by intermediate commits.

## Scope and invariants

- Pin `regalloc2` 0.15.2 with the `checker` feature and use Ion for the
  production-quality path. Raise the workspace MSRV to Rust 1.85.0 in the same
  foundational change, with lockfile, contributor documentation, dependency
  inventory, and supported-toolchain validation.
- Keep allocator types and IDs private to a callable-local adapter. Selected
  LIR remains immutable; shared LIR, placement, frame, physical, inspection,
  and public compiler APIs do not expose dependency types.
- Preserve `PlacementDraft` as the producer boundary and `check_placement` as
  the sole authority that constructs checked placement. The upstream checker
  is supplemental.
- Preserve selected CFG, semantics, effects, evaluation order, source/failure
  attribution, ABI obligations, traces, artifact policy, and deterministic
  output. Synthetic entry, routing, and edge blocks exist only in the private
  allocation view.
- Map physical register interference by target resource unit. Width-specific
  views, register classes, fixed and tied operands, timing projection,
  clobbers, preservation, and scratch policy remain target-owned.
- Add one placement-owned physical spill-slot identity with independently
  checked typed views and one frame region. Existing home, callee-save, and
  transfer-scratch storage retain their exact representation rules.
- Attribute every allocator edit to one exact live Skald token before creating
  a transfer. Ambiguous edit identity is a stop condition, not a reason to
  weaken checking or infer from unordered allocation contents.
- Keep the baseline producer as the sole production path until the full
  correctness, determinism, policy, and measurement decision. Never fall back
  per callable or after an allocation error.
- Require at least half-gap recovery from AM07 on the scalar/calls witness while
  preserving the already-good u64 witness. RA09 freezes stronger thresholds
  before tuning; RA11 applies them without moving the baseline.
- Keep scalar-storage promotion, semantic SSA, general alias/effect analysis,
  scheduling, broad instruction combining, a custom allocator, and AArch64
  implementation outside this roadmap. Scalar AArch64 compatibility remains a
  protected design constraint; wider SIMD preservation remains future work.
- Record additional independent opportunities in
  `REGISTER_ALLOCATION_DISCOVERIES.md` when the first one is found. Do not
  expand a reviewed task to absorb it.

## Progress

- [x] RA01 — Pin the allocator and raise the supported toolchain floor
- [x] RA02 — Build the deterministic private allocation view
- [x] RA03 — Map x86 resources, constraints, events, and clobbers
- [x] RA04 — Add checked typed physical spill-slot ownership
- [x] RA05 — Publish a checked no-pressure allocation pilot
- [x] RA06 — Reconstruct allocator edit identity and decide pilot viability
- [x] RA07 — Complete ABI, scratch, call, and preservation handling
- [x] RA08 — Integrate allocation errors, inspection, and observations
- [x] RA09 — Qualify the representative pilot and freeze quality thresholds
- [x] RA10 — Complete private language and policy coverage
- [x] RA11 — Measure and decide production adoption
- [x] RA12 — Apply the measured adoption decision
- [x] RA13 — Resolve baseline placement and transition artifacts
- [x] RA14 — Review the cumulative change, clean artifacts, and close

## PR-sized implementation sequence

### RA01 — Pin the allocator and raise the supported toolchain floor

**Purpose:** establish the exact dependency and supported compiler baseline
without changing native placement behavior.

- [x] Raise workspace `rust-version` from 1.82.0 to 1.85.0 and update all
  maintained setup, MSRV, and dependency guidance atomically. Preserve
  historical documents that intentionally record earlier toolchains.
- [x] Add exact `regalloc2 = "=0.15.2"` with `checker` only to
  `skald-compiler`, update the lockfile, and record its source, purpose, exact
  version, and `Apache-2.0 WITH LLVM-exception` license in a compiler-local
  third-party record.
- [x] Add a private facade-oriented allocation module with no production
  caller. Keep dependency imports inside its adapter implementation rather than
  re-exporting them through backend or target facades.
- [x] Encode checked conversions for packed dependency limits: register class
  and encoding, virtual register, block, instruction/program point, operand,
  reuse index, and spill slot. Return structured adapter errors before any
  truncating constructor is called.
- [x] Add a panic boundary suitable for dependency invocation without treating
  allocator success as checked placement success.
- [x] Update phase-boundary/source-scan guards so dependency names and types
  cannot escape the private allocation owner.

**Tests:** exact dependency/version/license assertions; every numeric boundary
at maximum, overflow, and synthetic-count expansion; facade/privacy guards;
`cargo +1.85.0 check --locked --workspace --all-targets`; `make msrv-check`,
`make compiler-test`, `make static-check`, `make docs-check`, and
`git diff --check`.

**Exit criteria:** Rust 1.85.0 is the documented and enforced floor, the exact
allocator builds with its checker, all adapter ID construction is checked, no
production placement call changed, and no dependency type crosses a Skald
phase boundary.

**Implementation record (2026-09-25):** pinned `regalloc2` 0.15.2 with its
checker, raised and validated the workspace Rust floor, and recorded the
compiler-local license inventory. The private `backend::allocation` owner now
contains checked constructors for every packed dependency coordinate plus a
callable-local panic boundary; phase-source guards reject dependency use
outside that owner. Focused boundary tests, the compiler suite, static checks,
documentation checks, and the Rust 1.85 MSRV gate pass. Native placement has no
new production caller, so generated-code behavior remains unchanged.

### RA02 — Build the deterministic private allocation view

**Purpose:** qualify selected SSA and CFG structure against allocator
preconditions before target constraints or allocation results enter placement.

- [x] Build immutable dense maps from one exact `VerifiedSelectedCallable` to
  adapter blocks, instructions, values, parameters, edges, and stable reverse
  maps. Retain the selected receipt and reject stale or foreign inputs.
- [x] Validate single definitions, parameter/edge arity, supported value class,
  complete terminators, and all dependency limits before exposing a dependency
  `Function` view.
- [x] Add a synthetic entry block and one ordered import instruction per
  callable input so no virtual value is live at allocator entry.
- [x] Order selected blocks by deterministic reverse postorder. Connect
  unreachable components through stable adapter-only routing without changing
  selected reachability, inspection, diagnostics, or edge identity.
- [x] Split ordinary and synthetic critical edges deterministically by selected
  source, successor slot, and target. Map every synthetic coordinate back to an
  original entry or edge transfer point.
- [x] Exercise the upstream checker on synthetic target-independent CFG
  fixtures while producing no `PlacementDraft` and making no production path
  selectable.

**Tests:** straight-line, diamond, critical-edge, loop, join, multiple-return,
unreachable-component, large signature, malformed SSA, stale receipt, stable
RPO/ID, and dependency-limit fixtures; cross-process and reordered-construction
mapping determinism; focused selected/graph tests; `make compiler-test`,
`make static-check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** every currently valid selected CFG shape has one stable
private allocation view accepted by adapter validation and the upstream
checker, malformed input fails structurally, and selected products and dumps
remain byte-for-byte unchanged.

**Checkpoint:** if valid selected CFGs require semantic selected rewriting or
cannot retain exact original edge coordinates, stop and revise the frozen
design before RA03.

**Implementation record (2026-09-25):** the private adapter now independently
validates the selected graph and projects it into dense callable-local blocks,
instructions, values, operands, parameters, and edges with stable reverse
maps tied to the exact selected receipt. Ordered input imports, deterministic
reverse postorder, private unreachable-component routing, and deterministic
critical-edge blocks satisfy Ion's SSA validator and upstream checker across
straight-line, diamond, loop, join, multiple-return, unreachable, and large
signature fixtures. Malformed graphs, stale receipts, and dependency-limit
overflow reject structurally; reordered construction and cross-process tests
produce identical mappings. The checkpoint is a go: no selected product was
rewritten, original edge coordinates remain exact, selected dumps are
unchanged, and neither placement nor the production pipeline gained a caller.


### RA03 — Map x86 resources, constraints, events, and clobbers

**Purpose:** make every current x86 selected descriptor representable with the
reviewed target-owned allocator semantics before running production-shaped
allocation.

- [x] Build the x86 machine environment from `NativeResources`: one allocator
  register per allocatable resource unit, separate integer and floating
  classes, stable preferred/nonpreferred ordering, and no reserved stack/frame
  resources or dedicated move-scratch register.
- [x] Map width-specific views through their shared unit while preserving the
  exact selected view set on translation. Reject unsupported banks, widths,
  resource subsets, or alias shapes rather than widening them.
- [x] Map ordinary register uses/definitions, fixed operands, two-address ties,
  shift-count reuse, division inputs/results/divisor, and register-only
  production constraints with the frozen early/late projection.
- [x] Map allocatable clobber units, omit nonallocatable flags, and subtract
  explicit late result units for calls and failures. Keep Skald's original
  ordered event stream unchanged for independent checking.
- [x] Represent block parameters and branch arguments with exact selected value
  maps. Prove tied and fixed allocations translate back to legal Skald views.
- [x] Complete an exhaustive selected-opcode/terminal inventory test so adding
  a new production descriptor shape requires an explicit adapter decision.

**Tests:** all integer/float widths, overlapping views, reserved resources,
resource subsets, fixed division, tied ALU/shift, indirect targets, calls,
failures, caller clobbers, flags, loops, and edge parameters; malformed and
future-unmapped descriptor rejection; upstream checker; focused x86 selected
and placement-resource tests; `make compiler-test`, `make static-check`,
`make docs-check`, and `git diff --check`.

**Exit criteria:** every production x86 opcode family has an explicit tested
adapter mapping, all unsupported forms reject before allocation, and neither
shared placement nor selected LIR contains x86 allocator conventions.

**Implementation record (2026-09-25):** the private allocation owner now builds
an x86-64 machine environment directly from `NativeResources`, maps every
allocatable unit once, aliases all integer width views through that unit, keeps
callee-preserved registers nonpreferred, and reserves no physical ABI slots or
dedicated move scratch. The exhaustive opcode mapping translates fixed,
register-only, ABI-proxy, tied, division, shift, and bounded-scratch operands
with the frozen timing projection. It maps allocatable late clobbers, omits only
flags, and removes explicit fixed result units. Unexplained resource subsets,
unsupported banks or widths, invalid ties, early clobbers, reserved views, and
unknown nonallocatable units reject before allocator invocation. Production-
shaped fixtures for integer and float views, large signatures, calls, failures,
indirect targets, loops, duplicate edges, and block parameters pass Ion's SSA
validator and upstream checker. The adapter is production-compiled private
infrastructure; placement and the production pipeline still have no allocator
caller.


### RA04 — Add checked typed physical spill-slot ownership

**Purpose:** establish the dependency-neutral placement and frame contract
needed when one allocator spill slot is reused by nonoverlapping values with
different representations.

- [x] Replace the provisional value-owned spill purpose with a physical
  spill-slot identity, maximum byte/alignment footprint, and finite admitted
  representation views. Keep assignments and transfers explicit about the
  representation they use.
- [x] Extend placement structure and legality checks to reject unknown views,
  incompatible size/alignment, conflicting simultaneous tokens, invalid
  lifetime/reuse, and attempts to use spill identity as ABI or semantic-object
  storage.
- [x] Extend placement state replay to prove exact token flow through each
  typed view without trusting allocator liveness or a permanent selected-value
  owner.
- [x] Make frame planning allocate one region per physical spill identity and
  verify every admitted view fits it. Keep home, callee-save, ABI, object, and
  transfer-scratch ownership unchanged.
- [x] Update placement/frame inspection and typed measurements with stable
  physical slot IDs, admitted views, footprint, reuse, and contributing-value
  information.
- [x] Add producer-independent corruption fixtures before any allocator result
  depends on the new model.

**Tests:** compatible nonoverlapping reuse across 8/16/32/64-bit integer and
float/bitwise-compatible views; overlapping-token, footprint, alignment,
unknown-view, wrong-transfer, stale-product, and cross-purpose rejection;
frame-region uniqueness and deterministic dumps; existing placement oracle,
frame, physical, and address-mode suites; `make compiler-test`,
`make static-check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** hand-built drafts can safely reuse one physical spill slot
through typed views, independent checking catches every modeled corruption,
frame planning emits one correctly sized region, and baseline placement remains
behaviorally unchanged.

**Implementation record (2026-09-25):** placement now owns a distinct
physical spill-slot namespace with stable slot and typed-view identities,
canonical admitted representations, maximum byte/alignment footprints, and
exact contributing selected values. Structural and legality checking rejects
unknown or incompatible views, forged contributors, preservation/ABI misuse,
and aliased simultaneous definitions; strict state replay proves sequential
reuse and rejects stale reloads after replacement without trusting allocator
liveness. Frame planning independently checks every admitted view and allocates
one region per physical slot, while placement/frame dumps and profiling schema
3 expose deterministic slot, footprint, reuse, view, and contributor facts.
Producer-independent fixtures cover integer widths 8/16/32/64, float reuse,
corrupt footprints/alignment/views/transfers, overlap, invalid reuse, purpose
separation, frame uniqueness, and stale checked products. The full compiler,
static, documentation, placement, frame, address-mode, and physical gates pass;
baseline placement still constructs no physical spill slot and remains the sole
production producer.

### RA05 — Publish a checked no-pressure allocation pilot

**Purpose:** run Ion and translate simple allocation results through ordinary
`PlacementDraft` and independent checking before edit reconstruction or broad
coverage adds ambiguity.

- [x] Add a private whole-callable allocation producer that invokes Ion over the
  qualified adapter and maps original operand allocations back to exact
  resource views.
- [x] Translate entry register imports, parameters, operands, and edge
  assignments for fixtures that require no allocator moves or spills.
- [x] Finalize preservation through the existing shared owner, then pass the
  untrusted draft through `check_placement`; never construct checked placement
  directly from allocator output.
- [x] Enable the producer only through a narrow test policy. Unsupported
  callables fail the request and never retry baseline placement.
- [x] Run the upstream checker as an additional oracle in focused tests and add
  post-allocation corruption cases that only Skald's checker is authoritative
  to reject.
- [x] Prove checked placement, frame planning, physical realization, and native
  execution for no-pressure straight-line, branch, loop, and simple-call
  fixtures.

**Tests:** allocation success, unsupported-shape failure, no-fallback behavior,
wrong register/view/fixed/tie/edge assignments, stale snapshot, checker
corruption, frame/physical/native execution, and repeat-process determinism;
focused placement and pipeline tests; `make compiler-test`, `make golden-test`,
`make static-check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** a private no-pressure callable executes through the complete
checked pipeline with register-resident selected values and no general homes;
baseline remains the production producer; allocator output alone grants no
checked authority.

**Implementation record (2026-09-25):** the private x86 allocation producer
now invokes Ion over the qualified immutable adapter, runs the upstream checker,
rejects every edit, spill, non-register allocation, or split residence, and
maps original operands and bounded scratch back to exact width-specific target
views. It assigns ABI inputs, block parameters, and edge arguments in an
ordinary untrusted `PlacementDraft`, adds explicit entry imports where ABI
storage differs from the allocated residence, and delegates preservation and
publication to the existing shared finalizer and independent placement checker.
A native-internal whole-program policy exposes the pilot only to focused tests;
ordinary compilation still selects baseline placement, and unsupported pilot
requests fail without fallback. Focused tests cover checked register residency
without general homes, fixed/view/tie/edge corruption, stale snapshots, frame
planning, physical verification, straight-line/branch/loop/call execution,
pressure rejection with baseline comparison, and deterministic output across
independent processes. The temporary allocation-facade dead-code allowance was
removed. The full compiler, golden, static, and documentation gates pass.

### RA06 — Reconstruct allocator edit identity and decide pilot viability

**Purpose:** resolve the highest-risk compatibility question by proving that
every allocator move, split, reload, spill, edge copy, and cycle temporary can
be translated with one exact Skald token.

- [x] Label every adapter virtual register over its full possible range and
  normalize returned half-open debug-location ranges into stable adapter
  coordinates.
- [x] Combine debug locations, operand allocations, parameter/edge maps, and an
  ordered replay of preceding edits to identify the unique live token at each
  edit source. Propagate identity through allocator temporary locations.
- [x] Translate edits to ordered `Entry`, `Before`, `After`, and `Edge`
  transfers. Keep an edge argument's original token until the existing checker
  performs parameter rebinding; omit same-allocation renames.
- [x] Materialize dependency spill allocations through RA04 physical slots and
  typed views. Do not infer identity from an unordered location-content set or
  create stack-to-stack exceptions.
- [x] Exercise free-register and temporary-spill parallel-copy resolution,
  including cycles, without reserving an unrelated global scratch register.
- [x] Add deliberate missing, ambiguous, reordered, wrong-token, wrong-view,
  and overlapping-slot corruption tests against Skald's independent checker.
- [x] Record a go/no-go decision in the roadmap. On no-go, stop broad migration,
  retain independently useful RA01–RA04 contracts/tests, and revise or reject
  the dependency integration before continuing.

**Tests:** forced integer and floating pressure, split live ranges, spills,
reloads, tied copies, critical-edge and loop-edge copies, parallel-copy cycles,
temporary spills, same-allocation renames, every edit-identity corruption, and
stable edit ordering; upstream and Skald checkers; `make compiler-test`,
`make golden-test`, `make static-check`, `make docs-check`, and
`git diff --check`.

**Exit criteria:** every allocator edit in the focused pressure corpus has one
stable exact token and representation, typed spill reuse passes independent
checking, deterministic checked native execution succeeds, and the recorded
decision explicitly authorizes or blocks RA07.

**Implementation record and decision (2026-09-26):** every adapter virtual
register is now labeled across its complete possible instruction range. The
private translator normalizes the allocator's half-open location ranges, uses
range endpoints plus entry/parameter/edge facts to seed exact identities, and
replays same-point edits in their stable returned order. Temporary registers
and temporary spill locations acquire identity only from a preceding resolved
move; missing and ambiguous sources are typed hard failures. Same-allocation
renames are omitted while edge arguments retain their original selected token
until the placement checker performs parameter rebinding.

Dependency spill allocations now become RA04 physical spill slots with exact
contributors and typed representation views before assignments or transfers
are published. Register/spill moves map to `Entry`, `Before`, `After`, or
`Edge` transfers, synthetic-entry imports retain adapter order, and the
existing finalizer plus independent placement checker remain the only route to
a checked result. Focused integer and floating pressure, split/reload, tied,
branch, loop-edge, spill, and deterministic native-execution witnesses pass.
Missing and ambiguous metadata, removed moves, wrong tokens, wrong-width views,
overlapping spill ownership, and reordered cycle moves are rejected by the
adapter boundary or independent checker.

**Decision: GO.** Exact edit identity is viable and RA07 is authorized. The
focused corpus resolves every returned edit without unordered location-content
inference, including allocator temporary locations and typed spills. A
high-arity call can still exceed allocatable registers because complete ABI,
call, and scratch handling intentionally belongs to RA07; this is a bounded
next-task obligation rather than evidence against the identity contract.

### RA07 — Complete ABI, scratch, call, and preservation handling

**Purpose:** cover the remaining allocation-boundary cases that cross ABI or
physical resource obligations before claiming a representative pilot.

- [x] Implement one synthetic entry import per callable input. Register inputs
  use fixed definitions; stack inputs use register-constrained definitions and
  exact checked `Entry` transfers from ABI locations.
- [x] Implement outgoing stack-argument proxies immediately before calls and
  stack-result imports immediately after calls, retaining original selected ABI
  assignments and call-slot invalidation semantics.
- [x] Reserve each selected bounded-scratch coordinate with one fixed early
  definition chosen by deterministic target-approved search. Keep allocator
  move resolution separate and start with no dedicated machine scratch.
- [x] Complete fixed results, caller-clobber splitting, live-across-call
  placement, indirect targets, failure paths, multiple returns, and generated
  callable behavior.
- [x] Save and restore only actually used callee-preserved units through the
  existing preservation finalizer and verify promised widths at every return.
- [x] Prove trace and late-expansion bundles retain atomicity, ordering, origin,
  and declared scratch without hidden physical temporaries.

**Tests:** register/stack input, argument, and result pressure; variadic-shaped
stack areas where supported; nested/direct/indirect calls; live-across-call
ranges; caller/callee preservation; division, shifts, secured calls, failures,
multiple scratch coordinates, trace bundles, multiple returns, and generated
helpers; ABI/native and corruption suites; `make compiler-test`,
`make golden-test`, `make static-check`, `make docs-check`, and
`git diff --check`.

**Exit criteria:** all reviewed ABI, call, clobber, scratch, and preservation
walkthroughs execute through the checked allocator path, no hidden scratch or
ABI-as-spill representation exists, and every corruption is independently
rejected.

**Implementation record (2026-09-26):** selected ABI-slot operands now gain
private ordered export/import proxy instructions while their published
placement assignments remain the exact signature-local ABI locations. Entry
stack inputs and call stack arguments/results use explicit checked transfers;
register inputs/results, fixed operands, caller clobbers, indirect targets, and
live-across-call splits remain allocator constraints. Translation collects
selected operand, signature, and scratch facts once, merges ABI bridges and
allocator edits in adapter program-point order, and derives preservation only
for written promised units through the existing finalizer. Boundary edit
identity now also recognizes exact debug ranges beginning at a move destination,
and edge arguments use the resolved pre-move residence while successor
parameters use the post-move residence.

Focused execution covers mixed register/stack pressure, direct and indirect
calls, aggregate results and generated helpers, checked failure reporting,
trace-enabled late expansion, division, shifts, byte multiplication, multiple
returns, and live-across-call values. Placement tests prove exact ABI
assignments and bridges, distinct physical resources for every declared bounded
scratch coordinate, selective callee preservation, edge identity, and
independent rejection when a required ABI transfer or identity record is
removed. The allocation-pilot suite, compiler tests, golden tests, formatting,
workspace checks, Clippy with warnings denied, documentation checks, and diff
whitespace checks pass.

### RA08 — Integrate allocation errors, inspection, and observations

**Purpose:** make allocation diagnosable and measurable through maintained
phase services before using it for a performance decision.

- [x] Add typed errors for adapter preconditions, unsupported constraints,
  dependency limits/failure/panic, scratch selection, edit attribution, and
  independent placement rejection, preserving callable and available origin
  context through the native pipeline boundary.
- [x] Add a stable allocation inspection checkpoint between selected LIR and
  checked placement. Render Skald IDs, ranges/splits, resource or spill views,
  synthetic coordinates, ordered edits, and metrics without exposing unstable
  dependency indices.
- [x] Publish typed per-callable and whole-program observations for register
  residency, splits, spills/reloads, reused spill slots/bytes, allocator moves,
  coalescing, preservation, allocation/checking cost, and peak structures.
- [x] Keep detailed dependency tracing disabled by default. Off/phase-only
  modes perform no inspection- or detail-only traversal.
- [x] Add profiling ownership for adapter construction, allocation, edit
  translation, and independent checking without parsing dumps or changing
  assembly.
- [x] Prove errors, observations, and inspection are deterministic and isolated
  across repeated, parallel, and reversed callable-discovery runs.

**Tests:** each error boundary, sink failure, quiet/phase/details/inspection
modes, no-extra-work assertions, stable rendering, observation accounting,
parallel request isolation, and assembly equality across observation modes;
`make compiler-test`, `make cli-test`, `make docs-test`, `make static-check`,
`make docs-check`, and `git diff --check`.

**Exit criteria:** the private allocator path has actionable structured failure
and stable typed evidence, observation cannot affect compilation, and RA09 can
set thresholds from products rather than debug text.

**Implementation record (2026-09-26):** the private allocator path now
publishes dependency-neutral typed failure categories for adapter validation,
unsupported constraints, dependency limits and failures, isolated dependency
panics, scratch selection, edit attribution, translation, and independent
placement rejection. Native pipeline errors retain the exact callable and any
placement-origin span; edit diagnostics use stable selected or synthetic
coordinates rather than dependency program points.

Allocation is a separately observed native phase. Optional evidence records
stable selected values, split ranges, exact target views, physical spill IDs,
ordered movements, synthetic coordinates, preservation, coalescing, spill
reuse, peak live ranges, and adapter/allocation/translation/checking costs.
`LowLevelInspectionSelection::with_allocation` streams this report after
selection and before independent checking. Detailed dependency tracing is
explicitly disabled. Quiet and phase-only requests do not traverse evidence;
details and inspection remain request-local, deterministic under repetition
and parallel compilation, terminate on sink failure, and produce byte-identical
assembly. Repeated phase events provide per-callable metrics and deterministic
whole-program aggregation without parsing dumps.

### RA09 — Qualify the representative pilot and freeze quality thresholds

**Purpose:** measure a correctness-complete representative allocator pilot and
set the stronger acceptance policy before tuning or broad migration can move
the goalposts.

- [x] Define a retained pilot manifest spanning the u64 non-regression witness,
  scalar/calls allocation witness, straight-line arithmetic, branches, loops,
  joins, calls, integer/float pressure, spills, preservation, and transfer
  cycles.
- [x] Capture the private allocator and baseline producers from one artifact-
  free committed endpoint with identical final MIR, selected LIR, policy,
  tracing, runtime, host controls, sample counts, and reversed starting order.
- [x] Verify exact semantics, ABI, trace, artifact set, phase observations,
  deterministic dumps/hashes, and allocation accounting before interpreting
  performance.
- [x] Attribute instructions, moves, frame traffic/bytes, text, native time,
  compile time, RSS, residency, spills, reloads, coalescing, and preservation.
- [x] Freeze stronger fixed go/no-go thresholds for RA11. They may exceed but
  never weaken the design's half-gap floor or u64 non-regression requirement.
- [x] Decide whether allocator-native tuning is justified by named residuals.
  Do not add generic coalescing, promotion, scheduling, or combining work to
  this roadmap from speculation.

**Tests:** measurement-support validation, manifest and provenance checks,
semantic/hash reproducibility, two reversed-order pilot captures, focused
native replay, `make check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** retained compatible pilot evidence demonstrates a viable
allocator path, the roadmap records immutable RA11 thresholds and attributed
residuals, and any required bounded correction is scheduled explicitly before
RA10. Incompatible or ineffective evidence blocks broad coverage and triggers
an explicit design/roadmap revision.

**Implementation record and decision (2026-09-26):** the retained
[RA09 evidence](../../tests/measurements/low_level_compiler/register_allocation_ra09_192d768d/README.md)
contains an exact base-plus-patch source identity, attested baseline and private
allocator binaries, the reviewed three-workload manifest, two qualifying
reversed-order captures, raw samples, comparison replay, and fixed thresholds.
The private Cargo feature selects allocation only for the candidate build; no
CLI or default production policy changed. The collector now accepts separately
attested build flags while still requiring one profile and toolchain.

A fixed-register-boundary correction teaches edit attribution to use the sole
post-edit destination identity when regalloc2 exposes no source-side identity;
the missing/ambiguous corruption oracles remain strict. Exact native semantics,
final-MIR/selection observations, assembly and executable hashes, allocation
accounting, and artifact behavior repeat across captures. Scalar/calls falls
from 9,925 to 4,883 instructions, 6,304 to 1,207 direct frame accesses, a 3,752
to 648 byte maximum frame, and 55,448 to 22,216 text bytes, with native time at
about 0.32 times baseline. The u64 witness improves every structural measure;
the representative pilot drops from 2,563 to 1,319 instructions and from a
1,288 to 264 byte maximum frame. Compile time and RSS stay within the frozen
1.15 ratio in both captures.

The checkpoint is **proceed to RA10**. RA11 must use `thresholds.json`: legacy
ceilings for the mandatory witnesses, scalar ceilings stricter than the AM07
half-gap floor, zero general value homes, full selected-value register
residency, and explicit representative/operational limits. No allocator-native
tuning is justified before coverage; remaining scalar semantic storage and
ordinary timing variance are named residuals rather than speculative work.
The replay verifier and measurement-support tests enforce hashes, provenance,
semantic/phase parity, determinism, allocation accounting, threshold strength,
and the recorded decision. The user-managed commit after this task supplies the
normal PR boundary without changing the measured base-plus-patch content.

### RA10 — Complete private language and policy coverage

**Purpose:** extend the viable checked allocator path across every production
native callable and policy without changing the production producer.

- [x] Cover arithmetic/conversions/comparisons, control flow, functions and
  function values, classes/interfaces, arrays/views, optionals, aliases,
  ownership/destruction, failures/hard traps, static lifecycle, generated
  helpers, entry, external ABI, and sparse bodies.
- [x] Cover enabled/omitted runtime tracing, complete/reachable artifact policy,
  minimal/default MIR schedules, debug/inspection/report modes, and all
  supported CLI/library compilation routes.
- [x] Make new selected descriptor forms fail an exhaustive adapter guard until
  their mapping is deliberately implemented and tested.
- [x] Add allocator-specific source fixtures only for pressure or failure
  shapes absent from existing owners. Keep general language behavior in its
  existing golden, ABI, robustness, and runtime suites.
- [x] Verify every private request is whole-program: any unsupported callable,
  allocation error, or checker rejection fails without partial output or
  baseline retry.
- [x] Update living low-level phase, placement, frame, debugging, toolchain, and
  test documentation for the complete private path without describing it as
  production yet.

**Tests:** focused allocation suites; complete golden, ABI, runtime, lifecycle,
failure, determinism, inspection, reporting, robustness, minimal-schedule, and
artifact-policy coverage; `make check`, `make check-long`, `make msrv-check`,
`make docs-check`, and `git diff --check`.

**Exit criteria:** the private allocator compiles and executes the complete
supported native surface through independent checking with no fallback,
allowlist, unsupported production opcode, or hidden policy exception; baseline
remains production.

**Implementation checkpoint (2026-09-26):** the complete private inventory
exposed repeated uses of one selected value in different fixed registers.
The adapter now materializes exact private fixed-copy values; conflicting
callable inputs receive one checked physical preservation spill seeded at
entry, so each required register copy has a stable source. The existing
mixed-ABI witness passes Ion's checker and Skald's independent placement
checker, and the complete inventory improves from 511 to 522 passing leaves
while baseline remains production. RA10 is not complete: retained whole-program
coverage still has 71 compiler failures. The Ion merge-state failures and the
remaining independent placement failures are recorded as D01 and D02 in
[register-allocation discoveries](REGISTER_ALLOCATION_DISCOVERIES.md). The
roadmap's no-fallback and checker requirements remain enforced.

**D01 correction checkpoint (2026-09-26):** minimizing an owning-optional
forwarder showed that synthetic critical-edge blocks were appended after their
successors, violating the reverse-postorder input expected by the dependency
checker. Restoring deterministic reverse postorder after edge splitting removes
all dependency-checker failures without changing Ion, adding homes, or weakening
checks. Preserving declared successor-slot order within that reverse postorder
also removes placement failures caused by the same malformed traversal. The
complete private inventory now passes 648 of 650 leaves; the two remaining
compiler failures are independent entry-transfer failures owned by D02.

**D02 correction checkpoint (2026-09-26):** the two remaining entry failures
were adapter-ordering defects. Fixed-register inputs are now imported before
stack-backed inputs so their physical ABI values are secured before reuse, and
fixed-copy homes are populated from the allocator-assigned register residence
rather than directly from incoming stack storage. Focused regressions preserve
both invariants. The complete private inventory passes all 650 leaves with zero
failures or cancellations and without fallback, general value homes, or checker
exceptions. D01 and D02 no longer block RA10; its remaining policy suites and
closure checks remain open.

**Completion checkpoint (2026-09-26):** RA10 retains the complete checked
allocator behind the private `register-allocation-pilot` build feature while
baseline placement remains the ordinary production policy. A feature-isolated
repository gate now runs the allocation-enabled compiler suite and all 650
golden leaves without replacing the ordinary golden compiler. Existing language,
ABI, lifecycle, failure, artifact-policy, schedule, inspection, reporting,
determinism, robustness and runtime owners cover the private path; no duplicate
language fixtures or hidden callable allowlist were required.

Production profiling now follows the selected build policy, and observation
tests distinguish deterministic structural metrics from elapsed allocator and
checker timings. Living placement, frame, LIR and driver documentation records
the whole-program failure boundary, spill ownership and private phase surface.
The cumulative diff from RA09 contains no residual RA10 scaffolding or fallback
path. `make register-allocation-pilot-check`, `make check`, `make check-long`
(including `make msrv-check`), `make docs-check`, and `git diff --check` pass.
RA11 is the next task.

### RA11 — Measure and decide production adoption

**Purpose:** apply the frozen AM07 boundary and RA09 thresholds to a complete
candidate before production ownership changes.

- [x] Build baseline and allocator candidates from one artifact-free committed
  endpoint and capture two compatible reversed-order runs over the frozen u64,
  scalar/calls, and wider retained adoption corpus.
- [x] Require exact semantic, ABI, trace, artifact, policy, phase-observation,
  deterministic dump, and executable/hash agreement appropriate to each role.
- [x] Require zero general every-value `Home` storage on the allocator path;
  classify every stack value as an actual spill or a separately named existing
  obligation.
- [x] Apply the frozen RA09 thresholds and the design's half-gap/u64 floors to
  instructions, moves, frame traffic, maximum frame, text, native time, compile
  time, RSS, and allocation observations.
- [x] Attribute every material regression to allocation preference, splitting,
  spill/reload, preservation, remaining semantic storage, or a separately
  scoped future transform. Do not relabel unexplained costs acceptable.
- [x] Record one decision: **go**, **bounded correction**, or **no-go**. A
  bounded correction adds reviewed PR-sized tasks before RA12 and repeats this
  exact evidence; no-go keeps baseline production and sends RA12 down its
  cleanup branch.

**Tests:** retained measurement harness and evidence validation; two compatible
captures; semantic/native replay; `make check`, `make check-long`,
`make msrv-check`, `make docs-check`, and `git diff --check` from the measured
endpoint.

**Exit criteria:** compatible retained evidence supports one explicit decision.
Only **go** authorizes allocator cutover; an inconclusive capture is not a go.

**Implementation record and decision (2026-09-26):** the retained
[RA11 evidence](../../tests/measurements/low_level_compiler/register_allocation_ra11_87351860/README.md)
contains baseline and private-allocator compilers built from committed endpoint
`87351860`, the immutable RA09 thresholds, the full 21-configuration adoption
corpus plus the representative pilot, and two qualifying CPU-pinned captures
with reversed starting orders. Raw reports, exact compiler/runtime/source/harness
provenance, comparison replay, stack classification, attribution and corruption
tests are retained.

All semantic, trace-policy, schedule, low-level input, assembly, executable,
phase-observation and allocation observations agree where their roles require
agreement. All 22 configurations improve instructions, moves, direct frame
traffic and maximum frame size; every native workload also has smaller text.
The maximum observed ratios are 1.108 for compile time, 1.042 for peak RSS and
1.010 for native time. The u64, scalar/calls and representative workloads pass
every immutable RA09 structural and operational ceiling in both captures.

Selected-value register residency is complete and general value homes are zero.
Each capture records 139 typed physical spill slots (1,112 bytes) and 1,532
callee-save/fixed-copy preservation slots, with no transfer scratch or
unclassified storage. Residual moves are attributable to splitting, fixed
constraints and preservation; no material structural, runtime, compile-time or
RSS regression remains unexplained.

The generic comparator labels six short compile-time comparisons inconclusive
because one of the paired noise checks crosses its general review boundary.
Both captures independently satisfy the stronger fixed RA11 ceilings, and the
comparator reports no compatibility or validity issue; this is therefore
resolved evidence rather than an inconclusive adoption result. The RA11
decision is **go**. RA12 is authorized to make checked allocation the sole
production placement producer and remove the private rollout selection.

### RA12 — Apply the measured adoption decision

**Purpose:** leave one honest production placement policy after the measured
decision, without silent fallback or a permanent user-visible allocator mode.

- [x] On **go**, switch the native pipeline's sole placement producer from
  baseline to checked allocation, including quiet, observed, inspected, and
  profiled routes. Remove the private selection policy in the same task.
- [x] On **go**, prove any allocation or independent-check failure is a typed
  terminal compiler error and never invokes baseline placement.
- [x] The measured decision was **go**, so the no-go branch was inapplicable;
  no rejected allocator configuration or fallback branch was retained.
- [x] For either outcome, remove dual-path public/test plumbing, feature/env/CLI
  possibilities, task-coded names, and obsolete allowances. Keep comparison
  utilities only where they have a named RA13 purpose.
- [x] Update living compiler and debugging documentation to describe the actual
  production producer and failure behavior.
- [x] Record the adopted endpoint or restored baseline endpoint and validate it
  independently from the measurement working tree.

**Tests:** public library/CLI/native compilation, report and inspection modes,
parallel requests, failures, no-fallback assertions, deterministic outputs,
complete golden/ABI/runtime/artifact coverage; `make check`, `make check-long`,
`make msrv-check`, `make docs-check`, and `git diff --check`.

**Exit criteria:** production has exactly one placement producer, no ordinary
configuration selects the other path, failures never retry, and the chosen
outcome passes the complete repository surface.

**Implementation record (2026-09-26):** RA12 applies the RA11 **go**
decision from committed measured endpoint `87351860` and the committed RA11
roadmap record at `ed39f257`. Quiet, observed, inspected and test-only profiled
native routes now invoke one whole-program checked-allocation producer. Both
allocator failures and independent placement-check failures retain typed
`RegisterAllocation` phase attribution and terminate before frame planning;
there is no baseline retry.

The private build feature, Make target, orchestration policy, feature-dependent
report expectations and pilot-only pipeline entry points are removed. Ordinary
pipeline execution, observation, inspection and determinism witnesses now test
the production path. A maintained source guard rejects any reintroduced
production baseline call, selector, rollout entry point, Cargo feature or Make
target. Baseline placement is test-only through RA13, which will decide whether
its focused differential oracle earns permanent retention; its `Home` storage
variant has the corresponding narrow temporary allowance.

The implementation endpoint is this reviewable RA12 working tree based on
`ed39f257`, awaiting the user's task-boundary commit. Focused native pipeline,
reporting, typed-error and architecture tests pass. Independent `make check` and
`make check-long` runs pass, including all 650 ordinary, deterministic and
release golden leaves, Rust 1.85 MSRV checking, long robustness, runtime tests,
documentation, formatting and Clippy with warnings denied. `git diff --check`
also passes.

### RA13 — Resolve baseline placement and transition artifacts

**Purpose:** settle the old producer and every rollout artifact after production
ownership is stable, without combining that deletion decision with cutover.

- [x] Because allocation was adopted, evaluate baseline placement only as a small
  implementation-private differential oracle. It was a complete second producer
  with its own assignment policy and broad producer fixtures, so remove it and
  its home-based production assumptions. Retain the independent checker oracle,
  hand-built corrupt drafts, bounded generated CFG tests, resource-event checks,
  and allocator-corruption tests that catch distinct failures.
- [x] Record the no-go cleanup branch as inapplicable because the measured
  allocator was adopted; retain its dependency, adapter, spill-slot model,
  inspection, metrics, and third-party record as production ownership.
- [x] Remove the test-only placement timing branch, baseline producer, `Home`
  storage purpose, duplicate baseline fixtures, compatibility names, and rollout
  terminology. Rename the adopted producer and errors around allocation drafts.
- [x] Keep durable allocation observations, inspection, retained measurement
  evidence, and third-party records under the adopted production path.
- [x] Reconcile the low-level architecture, optimization catalog/discoveries,
  baseline-recovery record, maintained compiler documentation, and active roadmap
  index with the actual outcome.
- [x] Leave independent future optimization opportunities in their indexed
  discovery records rather than extending transition cleanup.

**Tests:** phase-boundary and source-scan guards; no-selector/no-fallback searches;
focused placement/frame and dependency tests; `make check`, `make msrv-check`,
`make docs-check`, and `git diff --check`.

**Exit criteria:** satisfied. The baseline producer and its `Home` model are
removed. Production has one checked allocation producer, retained evidence keeps
its historical vocabulary, and living code/documentation contains no stale
rollout ownership.

#### RA13 implementation record

Completed on 2026-09-26 from the committed RA12 endpoint `9c414dc8`. The baseline
producer was rejected as a differential oracle because it duplicated complete
placement production rather than isolating checker semantics. The independent
specification oracle and focused corrupt-draft, resource-event, generated-CFG,
and allocator-corruption tests remain. Production allocation now uses
`AllocationDraft`, `AllocationError`, and `produce_x86_64*` names; physical spill
slots are the only persistent value storage created by allocation.

The obsolete test-only phase profiler, Make target, and script were removed after
typed production allocation/checking observations became authoritative. Its
published scalability results remain historical evidence. The complete 3,192-test
compiler unit suite and dependency-policy tests pass. `make check` passes
formatting, Clippy with warnings denied, documentation, workspace/runtime tests,
and all 650 golden leaves; explicit `make msrv-check`, `make docs-check`, and
`git diff --check` also pass.

### RA14 — Review the cumulative change, clean artifacts, and close

**Purpose:** review LA06 as one architectural change, remove residue hidden by
intermediate commits, and archive only after the final repository state proves
the frozen design or records its explicit no-go disposition.

- [x] Review `git diff 8d92648b..HEAD` in stat, name-status, and full forms,
  then include staged, unstaged, and untracked roadmap work. Separate unrelated
  user files from LA06 artifacts.
- [x] Read the resulting dependency, adapter, target mapping, placement, frame,
  physical, pipeline, observation, and test ownership as one change. Recheck
  phase boundaries, authority, deterministic order, ABI, errors, and
  AArch64-compatible shared contracts.
- [x] Reconcile the artifact ledger with source and history using symbol
  searches and `git log -S`; remove residual bridges, duplicate implementations,
  unnecessary exports, allowances, task codes, temporary metrics, and stale
  comments or diagnostics.
- [x] Re-run focused corruption and native witnesses against final interfaces.
  Confirm tests own lasting behavior rather than implementation shape and that
  retained evidence has complete provenance and replay instructions.
- [x] Run the full quality gate from an artifact-free snapshot or clean checkout
  at the supported toolchain floor and normal toolchain. Repair any cumulative
  issue before closure.
- [x] Record reviewed baseline/endpoint, artifact dispositions, decision,
  measurements, validation, and any residual user changes. Mark all satisfied
  checkboxes, update parent/audit/discovery/index records, archive the roadmap
  and frozen design, and repair every relative link.

**Tests:** final focused allocator/placement/frame/physical/pipeline suites;
`make check`, `make check-long`, `make msrv-check`, `make docs-check`, formatting,
Clippy with warnings denied, and `git diff --check` from an artifact-free
snapshot.

**Exit criteria:** the cumulative implementation matches the frozen design or
its documented no-go branch, no temporary artifact remains, all repository and
toolchain gates pass, retained evidence is reproducible, and the completed
roadmap and design are archived with accurate indexes.


**Implementation record (2026-09-26):** reviewed the complete LA06 change from
baseline `8d92648b` through committed RA13 endpoint `4b4f967c`, plus the RA14
working tree, in stat, name-status, full-diff, source, and history forms. The
final path is one private `backend::allocation` owner: selected LIR is projected
into the dependency adapter, allocator output becomes an untrusted
`AllocationDraft`, and independent placement checking publishes the only
`CheckedPlacement` accepted by frame and physical realization. Dependency types
remain private, shared spill ownership remains target neutral, x86 resource
mapping remains target owned, and no runtime selector, per-callable fallback,
second placement producer, whole-callable `Home` policy, or rollout feature
remains.

The ledger and `git log -S` review confirmed that temporary policy, pilot,
feature, profiler, and baseline-production artifacts were removed by their named
owners. Durable adapter, typed spill, inspection, corruption coverage, and
immutable RA09/RA11 evidence remain because they express production contracts or
reproduce the adoption decision. Replay of both retained evidence bundles
passed with decisions `proceed-to-ra10` and `go`. Focused allocation, placement,
selected-allocation, pipeline, physical, dependency-policy, and phase-boundary
suites passed against the final interfaces. No new discovery was needed: broader
compiler time/RSS work and target-neutral diagnostic ownership remain explicitly
tracked in the adoption discoveries.

The only unrelated working-tree entries observed at closure were the user's
untracked `a.out`, `a.s`, and `test_solver*.s` files; they were not read, changed,
or included. The closing documentation removes residual task vocabulary from a
test-only environment name, reconciles current placement terminology, archives
the completed design/review/roadmap/discoveries and baseline-recovery
investigation, and repairs their inbound links.

Validation used an artifact-free snapshot of the final working tree with Git
provenance retained for measurement manifests. `make check` and the complete
`make check-long` pass, including 3,192 compiler unit tests, all 650 ordinary,
650 deterministic, and 650 release golden leaves, the 10,000-case generative
robustness suite, runtime-trace measurement, generic-vector measurement, and all
range-loop targets. Explicit `make msrv-check` at Rust 1.85.0, `make docs-check`,
formatting, Clippy with warnings denied, and `git diff --check` also pass. The
first snapshot attempt intentionally omitted `.git`; every preceding gate passed,
but the generic-vector provenance step correctly rejected that incomplete
snapshot. The complete gate was rerun from the corrected snapshot and passed
without interruption.

## Transition artifact ledger

| Artifact | Introduced | Intended disposition | Final disposition |
| --- | --- | --- | --- |
| Exact `regalloc2` dependency, checker feature, Rust 1.85 floor, and compiler third-party record | RA01 | Retain only if the accepted final implementation uses the dependency; remove allocator-only entries on no-go | Retained for the adopted production allocator, with exact version, checker feature, supported floor, and license record verified |
| Private allocation adapter and target mapping | RA01–RA03 | Retain as cohesive implementation-private production owner on go; remove rejected orchestration on no-go | Retained as the cohesive private production owner; dependency types do not escape it and x86 mapping remains target owned |
| Temporary dead-code allowance on the private allocation facade | RA01 | Remove when the allocation producer gains a production caller in RA05, or earlier if ordinary compilation starts using the facade | Removed in RA05 when the native-internal pilot policy gained its caller |
| Physical spill-slot identity and typed views | RA04 | Retain when independently useful and fully checked; never leave a dependency-shaped public abstraction | Retained as dependency-neutral checked placement/frame ownership after adoption |
| Private whole-program allocator selection policy | RA05 | Remove in RA12 for both go and no-go outcomes | Removed in RA12 when checked allocation became the sole production producer |
| Edit-label/debug-location reconstruction support | RA06 | Retain privately only when exact identity is proven and allocation is retained | Retained after the RA06 GO decision; exact ordered identity reconstruction is proven by pressure and corruption coverage |
| Allocation inspection, metrics, and profiling | RA08 | Retain as ordinary production observation on go; remove rollout-only detail and task vocabulary by RA13 | Stable typed production evidence and request-local inspection retained; obsolete test-only phase profiler removed in RA13 |
| Baseline placement production producer | Existing at `8d92648b` | Keep through RA11; switch or retain in RA12; remove or justify as a narrow private oracle in RA13 | Removed completely in RA13; focused independent checker oracles remain without a second producer or `Home` storage |
| Pilot and adoption measurement inputs/evidence | RA09/RA11 | Retain immutable evidence and replay instructions regardless of decision | RA09 pilot thresholds and RA11 full-corpus go evidence, raw captures, provenance, attribution, stack classification, and replay verifiers retained |
| Private `register-allocation-pilot` build feature | RA09 | Keep only through RA11 measurement; remove on both RA12 decision branches | Removed in RA12 together with its Make gate and feature-dependent test plumbing |
| Temporary lint allowances, aliases, gates, or comparison helpers not listed above | Any task that needs one | Add a row when introduced and remove in its named owner task, no later than RA14 | None introduced |

## Ordering and dependencies

RA01 establishes the supported dependency and private boundary. RA02 qualifies
CFG and SSA structure before RA03 adds target constraints. RA04 extends shared
placement and frame ownership independently, so RA05 can publish a minimal
checked result without hiding spill semantics inside the adapter.

RA06 is the first hard stop: broad migration cannot start until allocator edits
carry exact Skald identity and typed spill reuse survives independent
corruption. RA07 then covers ABI and resource-lifetime obligations. RA08 makes
the complete representative pilot observable, and RA09 freezes quality targets
before complete-surface work or tuning can bias them.

RA10 proves completeness while baseline remains production. RA11 makes the
measurement decision from a committed artifact-free endpoint. RA12 applies
that decision without fallback; RA13 separately settles baseline and transition
ownership. RA14 reviews the entire diff from `8d92648b` and closes only after
all temporary artifacts and cross-task residue have been reconciled.

A **bounded correction** at RA11 is not an invitation to edit RA12 implicitly.
Add explicit reviewed PR-sized tasks, update progress and the artifact ledger,
and repeat the same frozen measurement. Independent discoveries may proceed
separately only when they do not change allocator inputs, acceptance thresholds,
or production placement ownership.
