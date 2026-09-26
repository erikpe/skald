# Placement representation and checking contract

Placement is private backend data over a verified selected callable. The shared
`backend/placement` owner implements drafts, structural validation and independent
finite availability checking. The checker consumes a draft and publishes an
immutable `CheckedPlacement` only after static legality, CFG convergence and
strict replay succeed. Checked register allocation and [checked frame planning](FRAME_PLANNING.md)
feed typed physical realization and independent verification in the production
native pipeline. Every retained callable is allocated and then accepted by the
independent placement checker before any downstream phase can observe it.
Allocation and checker failures are terminal typed compiler errors; there is no
per-callable policy or baseline retry. Baseline placement is compiled only for
focused tests while RA13 decides whether it remains useful as a differential
oracle. Drafts never authorize code generation.

The test-only specification oracle remains separate from the production checker.
Neither relies on a producer's availability map or success flag. Focused
checker tests cover bounded generated control-flow shapes, canonical block-entry
fixed points and complete strict failure data; the comparison exposes no mutable
state or checked authority.

## Coordinates and storage

`PlacementDraft` borrows the exact `VerifiedSelectedCallable`. A consuming selected
edit cannot coexist with a usable draft. Snapshot comparison uses the selected
receipt's private publication identity, context and callable; equal graph IDs,
equal instructions or equal callable keys cannot certify a replacement.

Assignments use stable selected coordinates:

| Coordinate | Meaning |
| --- | --- |
| Input index | Location of the incoming ABI value before entry transfers |
| Block and parameter index | Destination location after simultaneous parameter rebinding |
| Instruction/terminal and operand index | Location at that specific descriptor operand event |
| Block, outgoing edge occurrence and argument index | Source location at edge entry, before edge transfers |
| Instruction/terminal, scratch group and index | Resource reserved for the entire declared bundle |

One operand index has exactly one event, reconstructed from its role and timing.
There is no permanent value-to-register mapping. Scratch groups are expanded by
their declared counts. Every assignment is required, including those in
unreachable blocks; unknown coordinates and duplicates reject.

Transfers occur at entry, before/after whole nonterminal instructions, before
terminals, or on one outgoing edge occurrence. There is no after-terminal point
or transfer inside an atomic/bounded bundle. Two edges to the same successor are
different occurrences. Transfer vectors are ordered executable sequences; they
are not an implicit parallel-copy resolver. Selected CFG normalization precedes
placement and requires fresh selected publication.

Locations are resource views, signature-keyed ABI slots, placement-local
symbolic storage IDs, or typed views of placement-owned physical spill slots.
Semantic/trace objects have their own selected object IDs and cannot serve as
value homes. Ordinary placement storage records one representation, extent,
alignment, purpose (home, transfer scratch or callee save), and whole-callable
or single-transfer-point lifetime.

A physical spill slot has a stable placement-local identity, canonical finite
set of admitted representations, maximum byte/alignment footprint, and exact
selected contributors. Each assignment or transfer names one typed view; all
views of an identity alias. Structural validation rejects unknown views,
duplicate or incompatible declarations, noncontributing tokens, preservation
storage, and any representation that does not fit the slot. ABI locations and
semantic objects remain separate namespaces. There are no frame offsets in
placement. Structural validation checks IDs, coordinates, representations,
extents/alignment and transfer types. It does **not** check opcode location
constraints, reservations, lifetimes, aliasing, content availability, ABI roles,
scratch recipes or equivalence. Its `Result<(), PlacementError>` is not a seal.

A transfer names either a selected value or the distinct original incoming
contents of a preserved resource, source/destination representations and
locations, kind and explicit working views. Save/restore transfers cannot invent
a selected value ID for those incoming bits. `Copy` keeps the representation;
`Bitwise` may carry equal-width bits between integer and floating storage/banks.
Neither changes numeric value or widens/truncates it. Address/signature identity
cannot be manufactured by bit reinterpretation. Only selected instructions may
perform semantic conversions. A target move recipe must declare all scratch and
prove that the sequence preserves the named bits, including memory-to-memory
moves. Writing incoming ABI slots is forbidden. ABI slots are temporary protocol
locations, rather than general persistent homes.

## Checked authority and target facts

`CheckedPlacement` owns its accepted draft and retains the borrow of the exact
selected publication. Its fields and sole constructor are private to the checker;
consumers have immutable assignment, storage and transfer queries. There is no
mutable draft accessor, unchecked constructor or acceptance flag. Checked frame
planning and realization consume this checked product, rather than structural
validation results. Its snapshot comparison rejects a same-ID replacement.

The private target contract supplies immutable profile facts, exact preservation
views, relative ABI slot footprints and validated transfer recipes with explicit
clobbered units. These are target-owned semantics, not placement-producer claims.
The native entry reconstructs canonical x86 facts from the selected profile.
Native moves support integer 8/16/32/64-bit and floating 64-bit representations;
memory-to-memory movement requires one nonreserved working view of the recipe's
bank and width. Bitwise movement between banks uses integer working scratch.
Resource moves require no working scratch. Every declared scratch aliases neither
endpoint nor another simultaneous scratch, and its kills participate in analysis.

Native preservation promises cover RBX and R12–R15 at 64 bits. Reserved stack and
frame pointers remain outside value placement and belong to physical-state/frame
checking. Native ABI slots have eight-byte relative stride and footprints;
concrete area extent, padding and frame alignment remain frame-planning duties.
The checker rejects callee-save storage with a representation other than its
promised original bits, or transfer scratch used outside its declared point.

## Test-only baseline placement and parallel transfers

The test-only shared baseline producer assigns one distinct whole-callable home
to every selected value, including inputs and block parameters. It does not
reuse slots, rematerialize values or keep a value in a register between instructions. A
target-selected symbolic object access is not a selected value: it contributes
no address assignment, home or transfer. Its remaining load/store value
operands follow the ordinary descriptor rules, while the selected object and
access slot pass independently to checked frame planning. Placement locations
therefore never encode semantic objects or target address modes.

Detailed native observation counts homes whose selected definition is an
`ObjectAddress`; formed object-mode accesses contribute no such home. This is an
observation over checked placement and does not alter placement authority.

Entry transfers capture incoming ABI values; each node loads its uses,
reserves bundle
scratch, obeys fixed views and destructive ties, and captures definitions into
homes. Calls marshal arguments and the secured target before caller clobbers,
then capture results. Edge occurrences transfer argument homes into successor
parameter homes before simultaneous rebinding. Original preserved bits have
separate save storage and explicit entry/return transfers. After ordinary
assignments and transfers are complete, shared preservation finalization scans
resource destinations, transfer and bundle scratch, definition operands, and
descriptor clobbers. It allocates a callee-save slot only for a canonical
preserved view overlapping one of those writes. Reads alone require no save.
Saves precede ordinary entry movement, and restores follow ordinary return
movement at every return site. The result remains an untrusted draft until the
independent checker proves the original bits are restored.

Descriptor-local resource search orders candidates by resource ID and prioritizes
restricted operand groups. Tied groups intersect their constraints. Early/late
uses, definitions and clobbers constrain sharing; bundle scratch is disjoint from
all operands. Baseline bundle/move scratch excludes preserved resource units.
Failure to find legal resources rejects with a selected coordinate;
there is no permissive placement or legacy fallback. The native producer uses
canonical target facts and passes its draft through the independent checker.

The shared parallel-transfer resolver orders requests by destination, source and
identity, then emits copies whose destination cannot destroy a pending source.
A cycle captures a source into fresh, typed, single-point transfer storage before
redirecting that request. Each request is captured at most once, so resolution
terminates even with overlapping resource views. Memory-to-memory moves declare
legal target working views; their kills preserve all pending sources and final
outputs, including identity copies requiring no emitted move. No hidden emitter
temporary, push/pop scratch or numeric conversion is permitted. Conflicting
output destinations and unavailable scratch reject deterministically.

These sequences remain untrusted until checked. Tests compare two- and
three-cycles against an independent simultaneous-bit-copy reference, permute
request order, check mixed-bank bitwise movement and exercise exhausted working
resources. Native source fixtures cover live inputs, guarded arithmetic, casts,
pressure slots, direct/indirect calls, tracing and generated entry. Hand-written
register placements still use the same checking boundary. These are phase-level
witnesses; physical execution and concrete frames remain separate obligations.

## Production register allocation

The production allocator adapts each verified selected callable to a dependency-local
SSA view, invokes the pinned allocator, translates its assignments and edits into
an ordinary `PlacementDraft`, and immediately submits that draft to independent
checking. Adapter identities, dependency register numbers and checker results do
not enter selected LIR, checked placement, frame planning or public APIs.

Every production compilation applies this policy to every retained callable in
the program. An unsupported descriptor, adapter error, allocator failure or
placement rejection terminates the whole request before assembly publication;
there is no allowlist, partial baseline retry or callable-level policy choice.
Fixed ABI inputs are imported before stack inputs. Stack imports first acquire
their allocator residence, and any required fixed-copy preservation home is then
seeded from that residence. Physical spill slots describe allocator-selected
storage and may admit compatible typed views; they are distinct from baseline
whole-callable homes and semantic objects.

The ordinary compiler, golden, ABI, runtime, artifact, inspection and reporting
gates exercise this policy. The private rollout feature and feature-isolated Make
gate were removed at adoption; no ordinary configuration can select baseline
placement.

## Finite abstract state

For an exact selected snapshot, construct a finite location universe from all
resource views, declared storage and ABI slots used by its facts/draft. Resource
width/bank is in the view; storage/ABI representations are explicit. Each location
contains a set of identities whose complete bits are **definitely** present:

- `Value(v)` denotes the current dynamic definition of a selected value.
- `Preserved(view)` denotes original incoming bits the target requires restored
  on return, at the exact promised width. These are separate from selected values.
  Their raw bits can pass through either bank using declared bitwise transfers;
  the preservation identity retains its original view and width.

Multiple identities at a location express proven equal bits, for example two
parameters receiving the same argument. An empty set means unknown, not zero.
An uninitialized block input is the lattice top; its first predecessor installs
the complete outgoing state without materializing all possible facts. Later
predecessors intersect that state. Location/type legality is checked separately.
Semantic memory contents are not in this lattice.

The state representation stores only present facts behind location-indexed
membership, capture, clear, replace, insertion, forgetting and intersection
operations. Transfer semantics do not inspect its storage. Immutable alias,
resource-unit, transfer-lifetime and call-slot relations are indexed once while
requirements are collected, so a transfer visits only locations it can affect.
This boundary lets representation and scheduling changes retain the same writes,
kills, epochs, aliases and strict replay contract.

Writes conservatively clear every overlapping location before establishing the
new complete contents. Resource overlap comes from units, not bank membership or
register spelling. A narrow write cannot preserve or establish a wider token;
32-bit zero extension likewise does not restore a previous 64-bit identity.
A unit clobber clears every view touching it. A synthetic target can represent a
partly preserved wide resource with separate low/high units: killing only high
units preserves a low view and invalidates a wide view. The current x86 catalog
uses conservative whole-register units, including byte writes.

Ordinary symbolic storage IDs have distinct extents. Typed views of one physical
spill identity mutually alias; a write clears every other view before installing
its exact contributing token set. Multiple identities are retained only when
replay has proved that they name the same bits. Strict replay accepts sequential reuse
and rejects a reload after another live token has replaced the slot. Definitions
that occur simultaneously cannot target aliased views. ABI signatures describe
slot **types**, not disjoint physical storage: slots in
the same area at the same index alias across signature shapes. Placement checking
reconstructs relative slot footprints from target ABI facts, including width and
stride; frame checking later verifies that concrete offsets obey those footprints.
Call late-clobber processing invalidates all outgoing/results ABI contents and
the declared caller-clobbered resource units. Incoming stack slots are separate.
An outgoing slot cannot retain a value across a call by changing its signature.

Definitions implement epochs without unbounded iteration counters: immediately
before establishing `Value(v)`, remove that identity from **every** location.
Then kill the result location's aliases and establish its new bits there.
Consequently a home saved on an earlier loop iteration cannot masquerade as the
new definition. Unrelated identities remain. Original callee-preserved identities
are never regenerated by selected definitions.

A copy first requires the named current identity at its source, captures all
compatible proven equal identities there, kills destination aliases, and writes
those captured identities. Transfer scratch is unavailable to concurrent live
operands, secured indirect targets and bundle scratch. Target move effects kill
their declared working units; a recipe must establish its destination after those
kills. Scratch storage may be used only within its declared transfer point;
contents expire on leaving that point. Placement inspection and typed metrics
report physical spill IDs, admitted views, footprints, reuse, and contributors
without exposing allocator IDs. Callee-save storage preserves only the
width promised by target facts. Frame checking later enforces physical save and
restore sequences against these obligations.

## Instruction and edge transitions

Entry seeds only checked ABI inputs and required original preserved contents,
then interprets explicit entry transfers. The allocation adapter imports fixed
register inputs before stack-backed inputs, retaining relative order within each
group, so no earlier import can overwrite an unsecured ABI register. Fixed-copy
homes are populated from the imported register residence rather than directly
from incoming stack storage. Parameter assignments are not entry seeds. Before
each instruction, interpret its transfers, then reconstruct events in selected
descriptor order:

1. Early uses, early clobbers, early definitions.
2. Late uses, late clobbers, late definitions.
3. After-instruction transfers, if this is a nonterminal instruction.

All uses in a phase observe the state before its clobbers/definitions; simultaneous
definitions require nonoverlapping destinations unless target facts explicitly
prove compatibility. Check fixed views, allowed banks/widths, reserved overlaps,
ABI component roles, ties, indirect-target protection and bundle scratch
independently. Destructive ties require equality of input/output locations at
their respective events. A live input must still have a surviving current copy
when next used. Calls read arguments and the secured indirect target before
caller kills and establish results afterwards. Securing a target before argument
marshalling is insufficient if a move or scratch later overwrites it. No-return
cells have no after-point, result availability or returning successor obligation.

On each edge occurrence independently:

1. Check and capture every argument identity at its assigned edge source before
   any edge transfer or rebinding.
2. Interpret the explicit ordered transfers. Check every successor parameter
   destination contains its captured argument's identity. A resolved swap must
   use declared scratch; sequential destructive copies cannot certify a cycle.
3. Remove **all** successor parameter identities from every location at once.
   This invalidates saved copies from the previous loop epoch, including a
   self-edge. Rebind captured arguments simultaneously at assigned destinations.
   Equal arguments may establish multiple parameter identities at one compatible
   destination; incompatible or overlapping destinations reject. Do not rename
   sequentially or erase an argument before another parameter captures it.

The specification oracle's `Rebind` models the ideal simultaneous relation in
step 3 using captured sources. Its separate copy-cycle fixtures model step 2.
The production checker must compare actual transfers with the captured relation;
it must never treat ideal rebinding as a missing physical move.

## Joins, convergence and deterministic rejection

Compute reachability from selected entry, retaining every edge occurrence.
Validate structural/type/resource/ABI/transfer legality for **all** blocks first.
Unreachable blocks acquire no availability facts and cannot manufacture dominance
or authorize a reachable use. Content checking is required on every reachable
path; sampling paths or native runs is insufficient.

At a reachable block entry, intersect identity sets location by location across
**all** incoming edge occurrences. Missing contents on one path yield unknown.
Include the fixed entry seed as an extra predecessor at entry, even on a backedge.
Initialize entry from that seed and other reachable block states to top.
Evaluate monotone transfers with unknown reads propagating unknown; defer use
failures until convergence. A diagnostic from an intermediate top state is never
acceptance or rejection. Empty contents do not make a reachable block unreachable.

Use deterministic rounds in selected block order, reading the previous round's
states, with edges in occurrence order. States only lose facts. If `B` is the
reachable block count, `L` the location count and `T` the identity count, there
are at most `B * L * T` strict state-fact removals. At most that many changing
rounds plus one stable round are needed. Each round has a finite ordered sweep of
selected events, edge events and declared transfers. Compute counts/products
with checked arithmetic; an unrepresentable bound is a structured capacity
failure, never wraparound, arbitrary timeout or optimistic acceptance.

After convergence, replay all reachable transitions with strict use checks.
Report failures in stable block, instruction/event and edge-occurrence order,
with selected site/origin, operand or transfer index and a fixed reason enum.
The same malformed draft must select the same first diagnostic. Check missing
coordinates in assignment order, storage in declaration order and transfers in
point/index order. A failure to converge within the finite bound is a checker
invariant failure, not a fallback. There is no provisional `CheckedPlacement`.

## Counterexample checkpoint

The owner-local tests pair rejected and corrected cases for destructive live
ties, caller clobbers/results, secured indirect targets, mixed-bank copy cycles,
duplicate successor occurrences, loop parameter epochs, loop definition epochs,
simultaneous swaps and partial-width preservation. A native owner test supplies
the real x86 resource catalog, RDI/R11 roles, byte/full RAX views, XMM and caller
footprints to the independent oracle. The second synthetic profile gives its
secured target a separate link-like role and partially preserves a floating
resource's low lane; no x86 register numbering or bank-wide preservation rule
enters the state interpreter. Representation tests use genuine selected
publication to reject a same-ID replacement and check unreachable scratch,
edge completeness, storage types, ABI slots and explicit move kinds.

The production checker is additionally tested with genuine selected publication
and hand-written placements: register-only acceptance, live ties, secured call
targets, explicit caller saves, mixed-bank cycles, duplicate edges, cyclic swaps,
old epochs, ABI aliases, simultaneous scratch and unreachable defects. Corrected
placements pass the same interface as deliberately corrupted drafts. The second
synthetic target exercises different secured/link roles and partial floating
preservation without registering another production backend. A native call fixture
checks that real result definitions follow caller clobbers.

If a future rule exposes a mismatch, amend this contract and the frozen design
before producing authority; do not weaken acceptance or silently add a
producer-specific exception. Frame planning and realization consume checked
placement.
