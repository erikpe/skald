# Checked Frame Planning

The private `backend/frame` owner plans storage from an exact immutable
`CheckedPlacement`. A plan borrows that placement and rejects a different checked
placement, even when both borrow the same selected callable. It treats baseline
homes and allocator spill slots through their checked, distinct storage
contracts; it does not know which placement producer selected them. Frame
publication does not certify physical instructions; realization and independent
physical verification remain separate consumers.

## Storage and ABI authority

Semantic and trace objects retain their selected identities. Homes, callee
saves and parallel-copy scratch retain ordinary placement storage identities,
purposes, exact representation widths and declared lifetimes. Physical spill
slots retain their separate stable identities, maximum byte/alignment footprint,
finite admitted views and contributing values. Objects precede ordinary storage,
which precedes physical spill slots, in deterministic identity order. Every
ordinary local requirement receives a separate region, including transfer-local
scratch. Each physical spill identity receives exactly one region regardless of
its number of typed views; the planner independently confirms every view fits
that region. No other lifetime-based region reuse occurs.

Logical signature-local ABI slot shapes specify component representations.
Explicit target area layouts independently specify slot offsets, footprints,
alignment, total extent and padding. Shared validation checks shape agreement,
power-of-two alignment, sufficient footprints, nonoverlap and checked bounds.
An ABI-area object must have exactly the area's extent and alignment. Native
verification independently reclassifies signatures and checks canonical layouts.
Representation byte width cannot determine an ABI slot's stride.

ABI objects overlay their protocol areas rather than allocate private locals.
Incoming slots are independent of frame size. Calls and explicit ABI locations
determine the maximum outgoing area; unused catalog signatures do not enlarge
the frame. Outgoing signatures share that fixed area. A target with memory result
slots receives a separate shared maximum result area. Callee-save storage uses
the target's promised view width, including partial SIMD preservation, rather
than the largest overlapping resource view. Both baseline and manual placements
use the same planner.

## Native stack policy and bounds

The SysV entry SP has remainder eight modulo sixteen. Pushing the old frame
pointer establishes an aligned FP; the return address is at FP+8. Incoming
argument slots begin at FP+16, with eight-byte stride even for byte and boolean
components. Incoming extent is the exact slot count times eight. Outgoing
extent rounds that count times eight to sixteen bytes.

Locals use negative FP offsets. The body size rounds locals plus the maximum
outgoing/result areas to sixteen bytes. Outgoing slots use body-SP offsets
starting at zero; SP stays fixed throughout the body. The frame uses neither the
red zone nor dynamic stack realignment. Alignment above sixteen is rejected.
Checked arithmetic rejects overflow, frames above signed-32-bit size, and memory
access extents outside signed-32-bit displacement range. Alignment rounding can
reject a size that would fit before rounding. Incoming offsets also obey the
displacement bound.

## Address recipes

Planning checks actual placement transfers, memory operands and ordered symbolic
frame accesses before returning a plan. Each selected access has a stable
`(site, access slot)` coordinate independent of object identity. Planning resolves
its object plus checked byte displacement, validates the address point or complete
memory extent and alignment, and records the original symbolic access, resolved
base/region and chosen recipe at that coordinate. Object-mode x86 loads and
stores use this path directly: the semantic object remains a frame-owned region,
the address does not acquire a placement home, and the load destination or store
source retains its ordinary placement assignment. Locals resolve from the frame
base; ABI areas retain their independently checked frame- or stack-base policy.
Two accesses to the same object at one site therefore remain distinct. Plain
object references used only for effects or lifetimes create no address recipe.

Direct recipes require the complete resolved access extent to fit the target
displacement range. Native supported frames use direct recipes; an unsupported
extent produces a structured frame error. Frame inspection prints site, access
slot, symbolic access, resolved region and recipe in deterministic order.
Frame inspection reports each physical spill identity, footprint, admitted
views, contributors, and its single resolved region. Detailed native observation
reports checked `frame size`, outgoing argument area, spill bytes, slot/view
counts, reused slots, and contributors directly from checked products. These
stable counters complement
deterministic frame inspection; neither is reconstructed from assembly text.

A target may opt into a bounded frame-access materialization recipe. Its policy
identifies the dedicated declared address-scratch group, supported range and
total address-plus-access step count. The selected bounded bundle must already
declare pointer-width integer scratch in that group, and checked placement must
assign it. The plan records the exact assigned view and recipe bound. Multiple
materialized accesses count against the bundle's total bound. The target must
reserve that group for this recipe; planning cannot repurpose arbitrary bundle
temporaries. Transfers and memory operands currently require direct addressing
and cannot borrow a nearby bundle's scratch. A new target requiring far transfers
needs a reviewed explicit transfer recipe before adoption.

Synthetic tests use narrower displacement bounds, a sixteen-byte header with a
saved link-register role, separate memory-result slots, and partial-width saves.
They exercise successful materialization and bounded rejection without claiming
an executable AArch64 implementation.

## Physical-state checkpoint

Private native [realization](PHYSICAL_REALIZATION.md) consumes the exact
selected, checked-placement and frame products. It may emit only declared transfers, selected recipes and frame
protocol actions. It cannot add homes, saves, address scratch, calls, traps or
semantic control-flow edges. Object addresses and location offsets come from frame
queries; generated prologue and epilogue actions retain typed frame provenance.

Independent native [physical verification](PHYSICAL_REALIZATION.md) establishes
the following rules for the supported SysV policy. Other target policies must
provide their corresponding checker:

- Entry establishes the declared header, FP and fixed body SP before local
  accesses. Native caller SP alignment and FP+8 return-address provenance remain
  distinguishable from local storage.
- Every reachable CFG join has identical SP/FP and header state. Returning calls
  preserve that state and use the aligned fixed outgoing area. Nonreturning calls
  have no invented epilogue or successor.
- Original promised resource bits are saved at their promised widths before
  destructive use. Returning paths restore them before dismantling the frame.
  Result resources are not accidentally destroyed by restores or address scratch.
- Epilogues restore SP from FP, restore the incoming FP and return using the
  declared return-address role. Native return leaves caller SP advanced past its
  return address. Link-register targets instead restore their saved link role.
- Each concrete access matches its declared region and recipe. Address
  materialization uses only its recorded scratch and bounded steps.
- Administrative forwarding blocks preserve frame state and retain the original
  selected edge/transfer provenance; they cannot invent an ABI transition.

The independent native checker enforces these acceptance rules. The frame
planner establishes layout and addressing requirements, not physical execution
or CFG-state correctness.
