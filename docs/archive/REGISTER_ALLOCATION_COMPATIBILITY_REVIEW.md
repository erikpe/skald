# Register Allocation Compatibility Review

Status: complete on 2026-09-25 at committed endpoint `3e8c7113`.
Reviewed design: [checked register allocation](REGISTER_ALLOCATION_DESIGN_PROPOSAL.md).
Dependency examined: exactly pinned `regalloc2` 0.15.2 with its `checker`
feature. This review qualifies the design for freezing after the amendments
listed below; it does not change production behavior or the workspace manifest.

## Verdict

The selected LIR, target-resource catalog, placement checker, frame planner, and
`regalloc2` 0.15.2 can support LA06 without exposing dependency types or moving
allocation authority into selection. No architectural blocker requires a custom
allocator or a different compiler phase boundary.

The original proposal did contain four adapter assumptions that must be
corrected before freeze:

1. selected entry inputs cannot be allocator live-ins because `regalloc2`
   forbids live values at entry;
2. selected early/late events and clobbers cannot always be copied literally
   into the dependency because Skald describes ordered macro-instruction events
   while `regalloc2` uses two interference points;
3. a bounded scratch reservation is one fixed early definition, whose live
   range already spans the allocator instruction, rather than a same-instruction
   definition and use that would violate allocator SSA; and
4. one dependency spill slot may be reused by different Skald representations,
   so placement needs a shared physical spill-slot identity with checked typed
   views instead of one `Storage` carrying one permanent representation.

These are private adapter and general placement-model refinements. They do not
change selected LIR, source semantics, physical recipes, or the independent
checking boundary.

## Reviewed surfaces

The production x86 selected payload has one descriptor owner and the following
complete allocation-relevant vocabulary:

| Surface | Current production forms | Compatibility result |
| --- | --- | --- |
| Register banks | Integer GPR and floating XMM | Directly maps to `RegClass::Int` and `RegClass::Float` |
| Register identity | One unit for all width views of a GPR or XMM | One `PReg` per unit is the correct interference model |
| General constraints | Register-only `Resources`; production has no `memory: true` form | Maps to `Reg`, after validating the advertised view set |
| Fixed constraints | ABI registers, secured indirect target, division registers, shift count | Maps to `FixedReg` after timing normalization |
| Resource subset | Division divisor excludes `rax`, `rdx`, `rsp`, and `rbp` | Maps to `Reg`: stack/frame pointers are absent from the machine environment and simultaneous fixed operands reserve `rax`/`rdx` |
| Ties | ALU, byte offset, unary integer, and shift two-address results | Maps to a late definition with `Reuse(input_slot)` |
| ABI stack operands | Incoming, outgoing, and result areas | Uses adapter-only import/export instructions; never becomes an allocator spill slot |
| Clobbers | Calls/failures clobber caller-save GPRs, XMM units, and flags; flag-writing operations clobber flags | Allocatable units map to `PRegSet`; nonallocatable flags are omitted; units explicitly defined after a call clobber are removed from the allocator clobber set |
| Bundles | Atomic and bounded expansions with zero, one, or two integer scratch registers | One allocator instruction preserves atomicity; bounded scratch maps to fixed early definitions |
| CFG values | Single definitions, block parameters, and edge arguments | Direct SSA mapping after entry imports and deterministic critical-edge splitting |

Constants, loads/stores, address operations, comparisons, branches, lifetime
markers, trace operations, calls/failures, returns, and every numeric cell use
only those forms. Numeric boundary records and lifetime markers have no register
operands and remain ordinary opaque allocator instructions.

## Adapter normalization

### Entry, reachability, and block order

`regalloc2` rejects entry block parameters and any virtual register live on
entry. Build a private synthetic adapter entry block. It imports each selected
callable input in stable ABI order:

- a register input is defined by a fixed-register adapter operand;
- a stack input is defined by an adapter register operand and translated to an
  exact `Entry` transfer from the selected ABI location to the chosen
  allocation; and
- the original `Assignment::Input` remains the exact ABI location required by
  Skald's checker.

Use one import instruction per input so a large stack signature does not require
all inputs to occupy registers at one point. Allocation may spill an imported
value immediately afterward.

Order ordinary adapter blocks by deterministic reverse postorder, with selected
block identity retained in the mapping. Although production lowering normally
publishes reachable graphs, the selected verifier deliberately understands
unreachable blocks. Make every adapter component reachable from the synthetic
entry through deterministic synthetic routing edges. Choose unreachable
component roots by stable selected block order and split any resulting critical
edge. These edges exist only in the allocation view and never become selected
control flow or diagnostics.

Split every ordinary critical edge in the private view by source block,
successor slot, then target block. A synthetic edge block contains only its
terminating branch. Allocation movement maps back to the original selected
`TransferPoint::Edge`.

### Timing, ties, and clobbers

Do not copy `Timing` mechanically. Preserve the selected event ordering with
this target-owned projection:

| Selected shape | Allocator shape | Reason |
| --- | --- | --- |
| Ordinary early use | Early use | Direct match |
| Ordinary late definition | Late definition | Direct match |
| Two-address input/result tie | Early register use plus late reuse definition | Ion extends other inputs across the instruction and owns the required copy |
| Shift input/count and result | Early uses plus late reuse definition; count remains fixed to `rcx` | Represents the macro-instruction without a late-use/reuse ambiguity |
| Division `rax`/`rdx` inputs and outputs | Early fixed uses plus late fixed definitions | Allows the old values to be consumed before the fixed results overwrite them |
| Division divisor | Late register use | Prevents aliasing with the fixed results |
| Call/failure register inputs | Early fixed uses | The call consumes inputs before caller clobbers |
| Call register results | Late fixed definitions | Results exist after caller clobbers |

For calls and failures, construct the allocator clobber set from allocatable
selected clobbers and subtract physical units explicitly defined by late result
operands. This expresses Skald's `LateUses -> LateClobbers -> LateDefinitions`
order in `regalloc2`, which otherwise forbids a late definition colliding with a
clobber. Skald's unchanged placement checker still replays the complete original
event sequence.

### ABI stack bridge instructions

Do not consume scarce `PReg` encodings as arbitrary ABI stack-slot identities
and do not confuse ABI storage with spills. Expand stack-bound operands in the
private allocation view:

- an outgoing stack argument gets a register-constrained proxy use immediately
  before the call; translate it to a transfer from that allocation into the
  exact `Location::Abi`, while the original selected operand assignment remains
  the ABI location;
- a stack result is imported immediately after the call by a synthetic
  register definition; translate it to an `After` transfer from the exact ABI
  result location into the definition allocation; and
- callable stack inputs use the analogous synthetic-entry import.

This ordering agrees with the placement checker: outgoing slots contain the
argument at the call use, call slots are invalidated by the call, result
definitions repopulate result slots, and `After` transfers may then publish the
result to its allocated range.

### Bounded and move scratch

For every selected bounded scratch coordinate, choose a target-approved view by
stable bounded search. Add one fresh synthetic virtual register with a fixed
early-definition operand. `regalloc2` defines an early definition's dead range
through the complete instruction, so no matching late use is required. Map its
allocation only to the original `Assignment::Scratch` coordinate.

Start with `scratch_by_class = [None; 3]`. This retains all ordinary machine
registers for allocation; `regalloc2` can borrow a free register or allocate a
temporary spill slot while resolving its own parallel moves. Its public output
contains no stack-to-stack `Edit::Move`, so each ordered edit can be represented
by a Skald transfer without borrowing an unrelated live register. Selected
bundle scratch remains separate from allocator move resolution.

### Spill slots and typed placement

Use eight-byte allocator spill units for the current integer and float classes.
Ion may reuse one physical spill slot for nonoverlapping integer values of
widths 8, 16, 32, and 64, or for distinct same-class semantic representations.
The current `Storage` model accepts exactly one `Representation`, so it cannot
faithfully express this result as one ordinary storage object.

Add a placement-owned spill-slot identity and typed views of that identity. The
physical slot owns maximum bytes/alignment and one frame region; each assignment
or transfer names a representation admitted by the slot. The independent
checker proves that:

- every typed view matches the selected value and transfer representation;
- simultaneously live tokens never share the physical slot;
- every admitted view fits its bytes and alignment; and
- reuse follows allocator movement rather than a permanent selected-value
  owner.

Home, callee-save, and point-local transfer-scratch storage retain their existing
exact representation rules. Frame planning assigns one region per physical
spill slot, not one region per typed view. This is the only required shared
placement-model extension found by the review.

### Allocator edits and selected identity

`Edit::Move` exposes only source and destination allocations. Enable one stable
debug label for every adapter virtual register over its complete possible
range. Combine the resulting half-open `debug_locations` with operand
allocations, block-parameter maps, and an ordered replay of edits:

1. determine the unique live adapter token in the source allocation immediately
   before the edit;
2. propagate that token through temporary edit allocations;
3. map original-value tokens to `TransferValue::Selected`;
4. map a block-parameter destination explicitly to its original edge argument
   until Skald's edge checker performs the parameter rebinding; and
5. reject an edit if its source identity is absent or ambiguous.

A same-allocation edit used only to rename a block parameter or coalesced value
requires no physical transfer; the original selected definition or edge
rebinding establishes the new token. The implementation pilot must prove this
reconstruction on spills, reloads, split ranges, reuse copies, edge copies, and
cycle temporaries before complete-path work begins. If public output plus debug
locations cannot establish unique identity, stop and reassess the dependency;
do not infer identity from an unordered allocation-content set.

## Difficult-case walkthroughs

| Case | Reviewed mapping | Result |
| --- | --- | --- |
| Critical diamond edge | Split in adapter, keep selected edge coordinate, translate block-parameter movement to that edge | Compatible |
| Fixed division | Early fixed `rax`/`rdx` uses, late fixed results, late unrestricted divisor; flags omitted as nonallocatable | Compatible after timing normalization |
| Tied shift/ALU | Early uses and late reuse definition; other inputs receive Ion's required interference extension | Compatible |
| Call-crossing live range | Caller clobbers force a split, spill, or preserved register; fixed results replace their clobbered units | Compatible after clobber normalization |
| Integer/float pressure | Separate classes, eight-byte spill units, checked typed slot views | Compatible after placement spill-slot extension |
| Parallel-copy cycle | Ion emits an ordered sequence using a free register or temporary spill; Skald translates and independently replays each move | Compatible without a permanently reserved register |
| Trace/late expansion bundle | Atomic bundle remains one adapter instruction; bounded integer scratch is reserved by fixed early defs | Compatible after scratch correction |
| Entry stack argument | Synthetic entry import followed by ordinary allocation | Compatible after entry normalization |
| AArch64 `wN`/`xN` | One unit and one allocator register with width-specific target views | Compatible for scalar integer allocation |

## AArch64 contract review

AAPCS64 fits the shared boundary for the intended scalar backend:

- up to 31 integer and 32 floating/vector resources fit the dependency's
  64-register-per-class limit;
- `wN` and `xN` map to one unit and one `PReg`;
- SP and the zero register are excluded, while platform and link-register policy
  remains target-owned;
- fixed arguments/results, ties, call clobbers, and scratch are target adapter
  facts; and
- no x86 register identity enters shared placement.

Future 128-bit SIMD needs an explicit preservation review because AAPCS64
preserves only the low 64 bits of some vector registers. The current scalar
`f64` scope is representable. LA06 must not claim that unit-only preservation
already solves wider SIMD; record that as a future target contract decision
when such values are introduced.

## Dependency, limits, and toolchain

The published crate declares `Apache-2.0 WITH LLVM-exception`. Follow the
existing isolated dependency-record pattern by adding
`crates/skald-compiler/THIRD_PARTY.md` with the exact version, source, purpose,
and license when the dependency enters the workspace. Do not copy its types into
Skald public or shared phase APIs.

The adapter must reject limits before constructing packed dependency IDs:

- fewer than 64 physical encodings in each register class;
- virtual-register indices no greater than `VReg::MAX`, including synthetic
  imports, scratch, and bridge values;
- instruction indices that remain valid after `ProgPoint`'s before/after bit is
  added;
- block and instruction counts representable without `u32` truncation;
- at most `u16::MAX` operands at one adapter instruction;
- spill-slot indices no greater than `SpillSlot::MAX`; and
- `Reuse` operand indices representable by the dependency's five-bit encoding.

The last limit is harmless for current selected ties because their input slots
are 0. Any future wider tied form must be rejected rather than truncated.

A minimal exact-version probe passes Rust 1.85.0. Cargo 1.84.1 and 1.82.0 cannot
parse the resolved `hashbrown` 0.17.1 edition-2024 manifest. The existing locked
Skald workspace passes `cargo +1.85.0 check --locked --workspace --all-targets`.
The foundational task must atomically update the workspace MSRV, lockfile,
`docs/development/README.md`, its dependency overview, and the new compiler
third-party record. Historical documents keep their historical Rust 1.82
results.

## Freeze disposition

The amended design is frozen with Ion as the only production-quality pilot.
The half-gap AM07 recovery requirement remains the minimum cutover floor: it
prevents adoption of a correct but ineffective allocator without pretending
that design review can predict final code quality. The first representative
checked pilot must set stronger fixed thresholds before tuning.

The completed [implementation roadmap](REGISTER_ALLOCATION_ROADMAP.md) puts the
newly exposed risks early:

1. dependency/MSRV and a private adapter skeleton with limit checks;
2. CFG, synthetic entry/imports, timing/clobber normalization, and focused
   allocator-checker fixtures;
3. shared typed spill-slot placement and frame ownership;
4. deterministic edit-identity reconstruction, with a stop checkpoint before
   broad opcode coverage;
5. scratch, ABI bridges, preservation, and complete private coverage;
6. measured pilot thresholds, production adoption, baseline disposition, and
   cumulative closure.

No production cutover task may begin until edit identity and typed spill-slot
reuse both pass Skald's independent corruption tests. This ordering contains the
highest uncertainty before the roadmap incurs broad migration cost.
