# Checked Register Allocation Design Proposal

Status: accepted and frozen on 2026-09-25 after compatibility review; implemented
and adopted through RA13, with RA14 cumulative review remaining.
Source assessment `545b428d`; compatibility review endpoint `3e8c7113`.
The completed
[compatibility review](REGISTER_ALLOCATION_COMPATIBILITY_REVIEW.md)
qualifies the amended dependency and adapter contracts below.
Parent workstream: LA06 in the
[low-level compiler architecture](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md).
The frozen comparison boundary is the retained
[AM07 address-mode formation checkpoint](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md)
at committed compiler endpoint `a6caf3e6`. The completed
[x86 address-mode formation roadmap](../archive/X86_ADDRESS_MODE_FORMATION_ROADMAP.md)
closed LA05R and assigned the remaining material native-code cost to this
workstream.

## Purpose and completion boundary

Replace the bootstrap policy that gives every selected value a whole-callable
stack home with checked callable-local register allocation. Values should remain
in physical registers across uses when target constraints and pressure permit;
only real spills, addressable semantic objects, ABI stack areas, transfer
scratch, and required preservation state should consume frame storage.

The change must enter through the existing placement boundary. Selection still
publishes immutable verified target operations. An allocator produces an
untrusted `PlacementDraft`; Skald's independent placement checker reconstructs
value availability, constraints, transfers, clobbers, preservation, and CFG
agreement before frame planning or physical realization can consume it. The
allocator never becomes a new verification authority.

This design is complete when:

- x86-64 SysV production placement assigns transient selected values to
  registers across program points and introduces stack storage only for actual
  spills or existing non-value obligations;
- liveness, constraints, fixed and tied operands, calls, clobbers, CFG edges,
  scratch needs, splitting, spilling, coalescing, and preservation are all
  represented without querying MIR or source state;
- every allocator result is translated into the existing placement model and
  accepted by the existing independent checker before frame planning;
- forced-pressure tests exercise integer and floating spills, reloads,
  split ranges, calls, loops, joins, parallel copies, and transfer cycles;
- allocation output, dumps, errors, and native artifacts are deterministic;
- retained measurements demonstrate substantial recovery from AM07 without
  regressing simple code, semantic behavior, ABI behavior, runtime tracing, or
  compiler robustness; and
- baseline placement has an explicit final disposition after measured adoption.

Register allocation alone does not promote mutable MIR locals or addressable
semantic storage into virtual values. Scalar-storage promotion remains a later
focused design. Semantic SSA, general alias/effect analysis, instruction
scheduling, broad instruction combining, and an AArch64 backend are also outside
this delivery.

## Frozen evidence and acceptance baseline

AM07 is the immutable focused comparison. Reproduce it with its retained
manifest, preserved legacy compiler `2e7e3a42`, controlled host procedure, five
compile samples, nine native samples, reversed starting order, and exact
semantic and artifact checks. Do not replace this baseline with a later
uncommitted or selectively improved compiler.

| Observation | u64 legacy | AM07 compiler | scalar/calls legacy | AM07 compiler |
| --- | ---: | ---: | ---: | ---: |
| Instructions | 85 | 88 | 6,213 | 9,925 |
| Moves | 60 | 63 | 3,813 | 7,397 |
| Direct frame traffic | 49 | 51 | 2,346 | 6,304 |
| Maximum frame bytes | 184 | 184 | 952 | 3,752 |
| Native text bytes | 1,383 | 1,383 | 30,664 | 55,448 |
| Selected values / whole-callable homes | — | 19 / 19 | — | 2,406 / 2,406 |
| Native time relative to legacy | 1.0x | within AM07 limits | 1.0x | 1.819–1.821x |

The u64 witness is already at the legacy frame and text sizes and is the small
code non-regression guard. The scalar/calls witness is the allocation witness:
all exact object address chains are already formed, while every remaining
selected value still receives a home. Its residual must not be attributed to
another address-mode exception.

Before production cutover, record two reversed-order captures and require:

- exact semantic, ABI, trace, artifact, phase-observation, and deterministic
  hash agreement within each compiler role;
- no material regression from AM07 on either witness in instructions, moves,
  frame traffic, maximum frame, text, compile time, peak RSS, or native time;
- zero `Home` storage for the general every-value policy; retained stack value
  storage must be classified as an actual spill or a separately named existing
  obligation;
- scalar/calls direct frame traffic, frame size, text, and native time each
  recover at least half of the remaining AM07-to-legacy gap in the first
  allocator adoption; and
- a final review against the wider retained adoption corpus, with every
  material regression explained and an explicit decision about whether the
  remaining gap belongs to allocation quality, scalar-storage promotion, or a
  separate measured target transform.

Half-gap recovery is an adoption floor, not the intended endpoint. The roadmap
must set a stronger go/no-go target after its first representative checked
pilot, before tuning begins and without changing the frozen inputs. If the
allocator cannot meet the floor, keep baseline placement as production,
remove rejected rollout scaffolding, and retain only independently useful
analysis, checker, tests, and findings.

## Present architecture and required seam

The existing selected representation already provides:

- single-definition selected values, block parameters, edge arguments, complete
  CFGs, and immutable target payloads;
- target-derived operand representations, early/late use and definition timing,
  fixed/resource/ABI constraints, input-output ties, unit clobbers, bounded
  bundle scratch, and call metadata;
- resource banks, views, overlapping units, reserved resources, caller
  clobbers, and preserved resources; and
- stable instruction, terminal, operand, scratch, parameter, input, and edge
  coordinates.

The existing placement model already supports a location per operand point,
explicit transfers before/after instructions and on edges, symbolic storage
with lifetimes and purposes, ABI slots, transfer scratch, and independent
checking. Baseline placement and an allocator can therefore share
`PlacementDraft`, `check_placement`, frame planning, physical realization, and
all downstream verification.

Do not add allocation choices to selected LIR, bake a permanent value-to-register
map into a value, or teach physical realization to recover liveness. The new
owner is a sibling placement producer behind the placement facade.

## Allocator selection

Use `regalloc2` behind a private Skald adapter rather than implementing a new
production allocator in this workstream. The maintained project provides SSA
block parameters and branch arguments, early/late operands, fixed and reuse
constraints, clobbers, live-range splitting, spills, a fast and backtracking algorithm,
and a supplemental symbolic checker.
Its Apache-2.0 license with LLVM exception is compatible with repository use.
The dependency must remain an implementation detail; no regalloc2 identity or
type enters shared LIR, selected LIR, placement, frame, physical, inspection, or
public compiler APIs.

Pin published `regalloc2 = "=0.15.2"` initially with the `checker` feature and
raise the workspace MSRV from Rust 1.82.0 to Rust 1.85.0 as an explicit part of
the foundational dependency task. A dependency probe passes on Rust 1.85.0;
Cargo 1.84.1 and 1.82.0 cannot parse the resolved `hashbrown` 0.17.1
edition-2024 manifest. The existing locked Skald workspace also passes
`cargo +1.85.0 check --locked --workspace --all-targets`, so the proposed floor
supports both the current repository and the allocator dependency.

Update the workspace manifest, contributor and toolchain documentation,
MSRV-dependent pins or comments, and lockfile together. Keep the exact
allocator pin so an unrelated dependency update cannot change allocation
behavior or the compiler's toolchain floor. Future allocator or MSRV changes
remain explicit dependency decisions with their own validation.

Use the backtracking `Ion` algorithm for the production-quality pilot because
it owns splitting and spill decisions. Keep `Fastalloc` available only as an
explicit measurement experiment until it independently passes all Skald
correctness and quality gates. Do not expose an ordinary user-facing allocator
selector.

The alternatives are rejected for this delivery:

- the predecessor `regalloc.rs` repository is archived and deprecated;
- an in-house linear-scan or coloring allocator would duplicate complex
  splitting, constraint, move-resolution, spill, and testing work before Skald
  has evidence that its contracts require a custom algorithm; and
- retaining baseline placement with local forwarding would reproduce a partial
  allocator without a coherent liveness or spill model.

Primary upstream references are the
[regalloc2 repository](https://github.com/bytecodealliance/regalloc2), its
[published API](https://docs.rs/regalloc2/0.15.2/regalloc2/), and its
[allocator design](https://docs.rs/crate/regalloc2/0.15.2/source/doc/ION.md).
Skald's checked placement remains authoritative even when the upstream checker
is also enabled.

## Allocation input adapter

### Build a private, immutable allocation view

Construct a callable-local adapter from one exact
`VerifiedSelectedCallable`. Dense adapter IDs map selected values, blocks,
instructions, operands, units, and register classes to regalloc2 IDs. The
adapter owns only derived tables; it cannot mutate selected payloads or retain
MIR, source, planning, or driver services.

Validate before invoking the dependency:

- every selected value has one definition or is a valid entry/block parameter;
- representations map to a supported register class and width;
- every target view maps to exactly one allocatable physical unit for the first
  implementation;
- fixed, tied, resource-subset, clobber, ABI, and scratch requirements are
  representable by the adapter;
- every block terminates and all predecessor/successor and edge-argument lists
  agree; and
- all dependency limits are checked with structured allocation errors rather
  than unchecked casts, panics, or silently truncated IDs.

Selected verification already proves many of these facts, but the adapter must
reject a mismatch at its own boundary because dependency preconditions are not
Skald invariants by implication.

### Preserve Skald CFG and edge semantics

Selected values are SSA-shaped, so each selected value maps to one allocator
virtual register. Selected block parameters map to allocator block parameters;
edge arguments map to branch block arguments.

The dependency forbids entry live-ins. Add a private synthetic adapter entry and
one stable import instruction per callable input. Register inputs use their
fixed ABI resource; stack inputs use a register-constrained definition plus an
exact Skald `Entry` transfer from `Location::Abi`. The original
`Assignment::Input` remains the ABI location required by the placement
checker.

Order ordinary adapter blocks in deterministic reverse postorder. Make any
selected unreachable component reachable only in the private view through
stable synthetic routing from the adapter entry. This lets allocator SSA cover
the verifier's deliberately retained unreachable-block vocabulary without
changing selected reachability or diagnostics.

regalloc2 requires critical-edge handling and rejects some unsplit branch-argument
forms. Build synthetic adapter-only edge blocks where required. They carry no
selected instruction, effect, span, or externally visible identity. Allocation
edits in such a block translate to the original edge's
`TransferPoint::Edge`; they never rewrite or republish selected LIR. This keeps
allocation topology private while the existing placement checker validates the
original CFG and exact edge value flow.

Synthetic blocks are deterministic: order routing edges and split edges by
source block, successor slot, and target block. Dumps may show their allocation
coordinate, but ordinary selected dumps remain unchanged.

### Map resources by physical unit

One allocator physical register represents one allocatable Skald register unit,
not one width-specific view. Operand representation selects the correct Skald
view of that unit when translating the result. This makes 8/16/32/64-bit x86
GPR views interfere correctly and provides the natural model for future
AArch64 `wN`/`xN` overlap.

Integer and floating banks map to separate allocator classes. Reserved units
such as stack/frame pointers are excluded from the machine environment. Flags
remain clobber-only units and are never allocator virtual registers. A target
adapter owns preferred/non-preferred ordering; shared placement code does not
encode x86 register names.

For every `Constraint::Resources`, prove that the advertised view set is either
the complete allocatable set for its bank/width or that exclusions are already
enforced by simultaneous fixed operands, clobbers, ties, or explicit reserved
units. The current x86 divisor subset is expected to satisfy the latter rule
because `rax` and `rdx` are fixed at the division site. Reject a future arbitrary
subset until the target description or adapter has an exact representation;
never widen it silently to the whole class.

### Translate timing, ties, calls, and ABI obligations

Project Skald's ordered macro-instruction events into the dependency's two
interference points; do not copy every `Timing` mechanically. Ordinary early
uses and late definitions map directly. Tied ALU and shift inputs become early
register uses with late reuse definitions. Fixed division inputs in `rax` and
`rdx` become early uses, fixed results remain late definitions, and the
divisor remains a late register use. Call and failure inputs become early fixed
uses, while results remain late fixed definitions.

Fixed views map through their physical unit. Build allocator clobbers from
allocatable selected units, omit clobber-only flags, and subtract a call's
explicitly defined result units. This represents Skald's ordered
`LateUses -> LateClobbers -> LateDefinitions` behavior without creating a
dependency-level late-use or late-definition collision. Calls still prevent a
live range from crossing a caller-clobbered register without a split or spill,
and Skald's checker replays the unchanged original event sequence.

Incoming fixed ABI inputs and fixed results are ordinary fixed operands in the
allocation view. ABI stack inputs, outgoing arguments, and stack results remain
Skald `Location::Abi` obligations. Represent them with adapter-only import or
export instructions immediately at entry or around the call: the proxy operand
is register-constrained for allocation, while the original selected assignment
remains the exact ABI location and a checked transfer bridges the two. Do not
consume dependency physical-register encodings for arbitrary ABI slots or
present ABI stack slots as allocator spills. Call-slot lifetime and clobber
behavior remain independently checked by Skald.

Memory-capable selected operands may use an allocator spill allocation only
when the exact Skald constraint permits storage at that program point. A
register-only operand must receive a register or an inserted reload. The adapter
must not turn arbitrary semantic object memory into allocator spill storage.

### Bound scratch and late expansions

regalloc2's move scratch is only for allocator-generated movement. It does
not satisfy a selected `Bundle::Bounded` scratch group automatically.

Before allocation, choose each bundle scratch coordinate by a deterministic
bounded search over the target-approved views. Represent the chosen unit with
one fresh synthetic virtual register and one fixed early-definition operand.
The dependency defines a dead early definition's range through the complete
instruction; adding a same-instruction late use would instead violate its SSA
contract. This reservation lets the allocator split or spill an interfering
range normally. The synthetic value has no selected identity and never enters
`PlacementDraft`; its fixed allocation translates only to
`Assignment::Scratch` for the original site. Downstream transfer and physical
recipe checking remain unchanged.

Do not reserve one global scratch register from all ordinary code merely to
satisfy selected bundles. Begin with no dedicated dependency move-scratch
register, preserving the complete allocatable set. regalloc2 can borrow a free
register or allocate a temporary spill while resolving its parallel moves, and
its public output contains no stack-to-stack edit. Translate the resulting
ordered edits through target-checked Skald transfers. If no target-approved
bundle scratch combination can be represented without violating fixed operands,
ties, or clobbers, reject the adapter input rather than repair allocation with a
second liveness algorithm.

The first implementation must exercise multiple scratch coordinates,
overlapping views, calls, division, shifts, secured indirect calls, frame-address
materialization, and transfer cycles. Any selected expansion whose scratch
lifetime cannot be represented must block adoption rather than acquire hidden
physical temporaries.

## Allocation result and placement publication

Translate dependency output into one ordinary `PlacementDraft`:

- each original operand allocation becomes its exact
  `Assignment::Operand` location;
- entry inputs, parameters, and edge arguments receive locations consistent
  with their allocated ranges and ABI/edge obligations;
- dependency moves, reloads, and spills become ordered Skald transfers at
  `Entry`, `Before`, `After`, or `Edge` points, with their selected token
  identity reconstructed exactly as described below;
- each dependency spill slot becomes one placement-owned physical spill
  identity with checked representation-specific views and one frame region;
- coalesced edges and tied operands emit no redundant transfer;
- transfer cycles continue through the existing deterministic parallel-copy
  resolver and target-checked scratch rules; and
- only actually used callee-preserved units receive save/restore storage and
  transfers through `finalize_preservation`.

A dependency spill slot is not accepted as a byte offset or an opaque frame
index. Ion may reuse one integer-class slot across nonoverlapping 8/16/32/64-bit
or semantically distinct values, while the current Skald `Storage` carries one
exact representation. Extend placement with one physical spill-slot identity,
a finite set of checked typed views, and one maximum byte/alignment footprint.
Assignments and transfers name an admitted view; the checker proves token
nonoverlap and representation compatibility; frame planning assigns the
physical identity exactly one region. Other storage purposes keep their exact
representation rules.

A raw regalloc2 `Edit::Move` names source and destination allocations but not
the virtual value being moved. Label every adapter virtual register across its
full possible range and combine the returned half-open value-location ranges
with operand allocations, selected definition/use tables, edge renaming, and an
ordered replay of preceding edits. Attribute each edit source to one exact live
adapter token and propagate that token through temporary edit allocations before
creating a Skald `Transfer`. Block-parameter movement carries the original edge
argument token until the existing edge checker performs parameter rebinding. A
same-allocation rename requires no physical transfer.

If an edit cannot be attributed uniquely at its exact program point, reject the
allocator result. Never copy an undifferentiated allocation-content set into
`TransferValue` or weaken the independent checker to accommodate missing
identity. The private pilot must prove spills, reloads, split ranges, reuse
copies, edge copies, and cycle temporaries before broad opcode migration begins.

Preserve transfer order relative to early/late events, calls, trace publication,
ownership effects, guards, hard traps, and failure attribution. Allocation may
move values; it may not move semantic operations.

## Independent verification

Every production result crosses `check_placement`. Extend that checker only for
new general concepts that the placement model genuinely lacks, such as a
shared typed spill-slot purpose. Do not add an allocator-success exception or trust dependency
liveness, spill reuse, edit order, or coalescing decisions.

The checker must independently establish:

- every selected use reads the correct value from its assigned location;
- every definition invalidates the prior token and creates the correct token;
- aliases and overlapping register views kill one another by physical unit;
- fixed, resource, memory, ABI, tie, timing, scratch, and clobber constraints
  hold at each event;
- live values survive calls only in preserved resources or valid storage;
- edge transfers implement block-parameter semantics on every predecessor;
- spill storage contains the required token before reload, and slot reuse never
  aliases simultaneous live values or incompatible footprints;
- preserved input bits are restored at every return; and
- the result belongs to the exact selected snapshot.

Run the upstream symbolic checker in allocator-focused tests as a second,
different oracle. Its success is supplemental: only Skald's checked product can
advance to frame planning. Add corruption tests that alter allocations,
transfers, spill identities/footprints, scratch, fixed resources, clobbers,
edge edits, and preservation after allocator output and prove independent
rejection.

## Coalescing and quality policy

Use allocator-native coalescing and splitting first. Add no separate generic
copy-coalescing pass until maintained observations identify moves that remain
after correct allocation and cannot be removed by adapter translation or the
existing parallel-copy resolver.

Collect stable per-callable and whole-program observations:

- selected values and operand events;
- values with any register residency;
- values split across multiple allocations;
- spill and reload counts, spill bytes, and reused spill slots;
- allocation-generated moves and coalesced moves;
- used caller/callee-preserved registers and preservation traffic;
- direct frame traffic and maximum frame size;
- allocator analysis/allocation/checking time and peak callable sizes; and
- final instructions, moves, text, native time, and semantic digest.

Metrics must come from typed allocation, checked placement, frame, and physical
products. Do not parse debug dumps or assert noisy wall-clock thresholds in
ordinary unit tests. Keep detailed dependency trace logging off by default and
outside production observations.

## Errors, dumps, and determinism

Expose allocation failures as structured backend phase errors with callable and,
where available, selected-site/source attribution. Distinguish adapter
precondition failure, unsupported constraint shape, dependency limit/error,
scratch selection/reservation failure, and independent placement rejection. Never panic on a
valid checked selected callable; dependency panics count as allocator defects
and block adoption.

Add a deterministic allocation dump between selected LIR and checked placement.
It shows stable selected IDs, live-range/split summaries, physical resource or
spill identities, synthetic edge coordinates, inserted movement, and allocation
metrics. It does not expose dependency-internal unstable indices without a
stable Skald mapping.

All inputs are traversed in stable graph/operand order. Resource preference,
synthetic edge creation, spill storage, and transfer emission use explicit
stable ordering. Compile the same input in independent processes and under
reversed callable discovery order; allocation dumps, checked placement,
assembly, and executable hashes must agree.

## Adoption and baseline-placement disposition

Introduce allocation behind a private compile/test policy while it is
incomplete. Tests that request allocation must fail on any unsupported callable;
they never fall back per callable or per instruction. The normal production
compiler remains on baseline placement until complete language, policy, trace,
ABI, robustness, and measurement gates pass.

Adoption proceeds in four bounded stages:

1. **Contract and adapter qualification.** Validate all current x86 selected
   forms, resource subsets, CFG shapes, bundles, and dependency/MSRV limits.
   Produce no production behavior change.
2. **Checked scalar pilot.** Allocate representative straight-line, branch,
   loop, call, pressure, and spill fixtures through `PlacementDraft` and the
   independent checker. Set the stronger measurement go/no-go thresholds.
3. **Complete private allocation path.** Cover the complete golden/native
   surface, enabled/omitted tracing, artifact policies, MIR schedules, generated
   helpers, lifecycle, failure, arrays, aliases, ownership, and entry/statics.
4. **Measured production adoption.** Reproduce AM07 and wider retained
   baselines, switch the sole production placement producer only after the
   acceptance gates pass, then perform a cumulative review.

After successful adoption, retain baseline placement only as a small
implementation-private oracle for focused placement/checker differential tests
if it continues to catch distinct defects. It must not remain a user-selectable
backend, runtime fallback, duplicate production pipeline, or excuse to preserve
whole-program homes. If its remaining tests merely duplicate allocator and
checker coverage, remove it in the closing task.

## Portability boundary

The allocation model is shared; the machine environment and adapter resource
mapping are target-owned. Review the contract against AArch64/AAPCS64 before
freezing it:

- integer and floating/vector banks remain distinct;
- `wN` and `xN` are width-specific views of one physical unit;
- reserved stack, zero, platform, and link-register roles are target facts;
- fixed/tied operands, call clobbers, preserved widths, ABI stack areas, and
  scratch policies come from the target; and
- target instruction encodings and addressing modes remain outside allocation.

The compatibility review confirms that the scalar AAPCS64 shape fits: up to 31
integer and 32 floating/vector units remain below the dependency's per-class
limit, and overlapping `wN`/`xN` views share one allocator register. Future
128-bit SIMD still needs an explicit preservation refinement because AAPCS64
partially preserves some vector registers at 64-bit width; the current scalar
`f64` contract does not claim to solve that later problem.

This review does not implement an AArch64 backend or constrain AArch64 to x86
register names, preservation widths, scratch choices, or instruction recipes.

## Validation plan

### Contract and focused tests

- adapter ID/limit checks, SSA validation, critical edges and synthetic edge
  blocks, unreachable blocks, loops, joins, multiple returns, and edge cycles;
- integer/float banks, overlapping width views, reserved resources, fixed and
  tied operands, early/late timing, clobbers, calls, ABI register/stack
  pressure, and indirect targets;
- no-pressure allocation, forced pressure, split ranges, spill/reload,
  compatible spill-slot reuse, incompatible footprint separation, bundle
  scratch reservation, and callee preservation;
- allocator-output corruption rejected independently by placement checking;
- deterministic dumps and allocation output across processes and discovery
  orders; and
- dependency pin, license record, Rust 1.85 MSRV, limit, and panic-boundary
  tests.

### Complete behavior

Run source-to-native coverage for arithmetic and comparisons, control flow,
functions/function values, classes/interfaces, arrays/views, optionals,
aliases, ownership and destruction, failures and hard traps, static lifecycle,
generated helpers, entry, external ABI, enabled/omitted runtime traces,
complete/reachable artifact policy, and minimal/default MIR schedules.

Reuse existing golden, ABI, runtime, observation, robustness, and measurement
owners. Add allocator-specific source fixtures only where existing suites cannot
force the required pressure or failure shape.

### Repository and measurements

Every adoption task runs focused tests plus `make check`, applicable
`make check-long` gates, `make docs-check`, `make msrv-check`, formatting,
Clippy with warnings denied, and diff hygiene. The final measurement uses an
artifact-free committed endpoint and retains manifests, provenance, raw samples,
hashes, typed observations, semantic digests, comparison policy, and replay
instructions under the existing evidence index.

## Risks and stop conditions

| Risk | Required response |
| --- | --- |
| Dependency cannot represent a current selected constraint or scratch lifetime | Stop the pilot; make one explicit Skald contract/adapter decision or reject the dependency. Never widen a constraint silently. |
| Dependency requires selected-LIR mutation or exposes its types through phase contracts | Reject that integration shape; keep a private allocation view and existing checked placement boundary. |
| Critical-edge adaptation changes semantic CFG or diagnostics | Keep synthetic blocks adapter-only and map edits to original edge transfer points. |
| Independent checker cannot express shared spill-slot reuse or verify output | Extend the placement model/checker before production use; do not bypass it. |
| Allocator edits cannot be attributed to one exact live token | Stop after the private edit-identity pilot; revise or reject the dependency rather than infer identity from unordered allocation contents. |
| Compiler time/RSS becomes excessive | Profile adapter, allocation, and checking separately; bound or optimize the responsible stage without weakening checks. |
| Correct allocator misses the half-gap recovery floor | Do not cut over. Attribute residuals, remove rollout scaffolding, and decide whether allocator tuning or scalar-storage promotion owns them. |
| Simple u64 code regresses materially | Treat it as a no-go until register preference, preservation, moves, or spill policy explains and fixes it. |
| A future target needs architecture-specific shared fields | Move the fact into a target adapter or generalize around banks/units/views; do not encode x86 conventions in shared placement. |

## Frozen decisions

| Question | Frozen decision |
| --- | --- |
| Production allocator | Pinned `regalloc2` 0.15.2, private adapter, Ion algorithm initially |
| Workspace MSRV | Raise from Rust 1.82.0 to 1.85.0 with dependency integration; validate all targets and update documentation and pins atomically |
| Authority | Skald `check_placement` remains the sole constructor of checked placement; upstream checker is supplemental |
| Input form | Exact verified selected callable projected to an immutable SSA view with synthetic entry imports and ABI bridges |
| Event projection | Target-owned normalization preserves selected event order across two allocator interference points |
| CFG incompatibilities | Deterministic adapter-only entry routing and critical-edge blocks; selected LIR is not rewritten |
| Physical register identity | One allocator register per target resource unit; width-specific Skald views selected at translation |
| Spills | One physical spill-slot identity with checked typed views and one frame region; checker proves token flow and nonoverlap |
| Scratch | One fixed early-definition virtual per selected scratch coordinate; no dedicated allocator move-scratch register initially |
| Coalescing | Allocator-native first; add another pass only from measured residual evidence |
| Rollout | Whole-callable private policy, then complete measured cutover; no silent fallback |
| Baseline placement | Retain through adoption as recovery/reference; remove or reduce to a focused private oracle at closure |
| Performance baseline | Frozen AM07 evidence plus wider retained adoption corpus; half-gap focused recovery is the minimum cutover floor |
| Portability | Shared banks/units/views and placement contract; x86 mapping now; scalar AArch64 reviewed, wider SIMD preservation deferred explicitly |
| Non-goals | Scalar-storage promotion, semantic SSA, general alias/effect analysis, scheduling, broad combining, AArch64 implementation |

## Implementation handoff

The linked compatibility review completed the pre-freeze opcode inventory,
difficult-case walkthroughs, dependency/license/MSRV audit, limit inventory, and
scalar AArch64 review. It found no dependency or phase-boundary blocker and
produced the entry, event, ABI, scratch, spill, and edit-identity amendments now
incorporated above.

The [implementation roadmap](REGISTER_ALLOCATION_ROADMAP.md) preserves the
half-gap adoption floor and sets a stronger threshold after its first
representative checked pilot and before tuning. Its ordered tasks expose
uncertainty early:

1. dependency/MSRV integration and private adapter/limit skeleton;
2. CFG, entry imports, event/clobber normalization, and focused allocator
   checker fixtures;
3. shared typed spill-slot placement and frame ownership;
4. deterministic edit-identity reconstruction, followed by an explicit stop
   checkpoint;
5. scratch, ABI bridges, preservation, and complete private coverage; and
6. measured thresholds, production adoption, baseline disposition, and
   cumulative closure.

Do not begin broad opcode migration or production cutover until edit identity
and typed spill-slot reuse pass independent Skald corruption tests. If either
cannot be expressed without weakening the checker, stop and revise the design
rather than hiding the decision inside a broad allocator task.
