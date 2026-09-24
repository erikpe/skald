# x86 Address-Mode Formation Design Proposal

Status: accepted and frozen on 2026-09-24. Source assessment `85ba9157`;
implementation baseline `cffc9697`. Delivery is implemented and measured
through AM07 by the
[x86 address-mode formation roadmap](X86_ADDRESS_MODE_FORMATION_ROADMAP.md),
which now awaits cumulative AM08 closure. Parent workstream:
[LA05R native baseline recovery](LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md).
This is the bounded first delivery of
[TLI-04 target instruction combining](OPTIMIZATION_CANDIDATE_CATALOG.md#low-level-value-and-control-flow-graph).
Preceding delivery:
[archived baseline native emission cleanup](../archive/BASELINE_NATIVE_EMISSION_CLEANUP_ROADMAP.md).
Retained evidence:
[native baseline recovery](../../tests/measurements/low_level_compiler/native_baseline_recovery_af1d4288/README.md)
the
[baseline-emission checkpoint](../../tests/measurements/low_level_compiler/baseline_emission_cleanup_be04_3c3484e8/README.md),
and the passing
[AM07 formation checkpoint](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md).

## Purpose and completion boundary

Represent and verify the common x86-64 case where a selected load or store can
address a symbolic frame object directly. The current pipeline represents every
memory address as a selected value. Baseline placement therefore creates a
whole-callable home for the address, realizes the object address with `lea`,
stores it, reloads it, and finally performs the memory access through
`[register+0]`.

The proposed selected vocabulary distinguishes an ordinary address value from
a target-owned object address mode. Selection forms the object mode from
already verified LIR provenance and omits pure address-building cells once no
selected use remains. Placement assigns only the remaining value operands.
Frame planning resolves the symbolic object plus constant displacement, and
physical realization emits the corresponding x86 memory operand.

This design is complete when:

- every eligible object load/store uses a checked selected object address mode;
- no selected value, placement home, transfer, or physical instruction remains
  solely to materialize an eliminated address chain;
- escaping, dynamic, static, trace, and otherwise ineligible addresses retain
  the existing value-address path;
- selected, placement, frame, and physical verification independently reject
  malformed forms at their existing authority boundaries;
- dumps expose the formed address and its resolved frame recipe explicitly;
  and
- a retained structural checkpoint measures the effect before LA06 allocation
  is designed.

This is not a general instruction combiner. It does not add base/index/scale
selection, fold arbitrary arithmetic, allow memory alternatives for ordinary
value operands, keep mutable values in registers, reuse stack slots, or make
spill decisions. Those concerns need their own evidence and, for general value
residency, belong to LA06.

## Evidence and present ownership

The retained pre-cleanup investigation found 13 exact direct-object accesses in
the u64-while witness and 841 in the scalar/call witness. Each exact candidate
uses three instructions only to form, spill, and reload an address before its
load or store. The completed emission cleanup removed unrelated preservation,
layout, and data costs. At its checkpoint the current compiler still emits 13
and 1,011 frame-address `lea` instructions respectively. The scalar/call case
still has 13,921 instructions, 7,931 static frame accesses, a 5,816-byte maximum
frame, 2.57x legacy text, and about 1.85x legacy native time.

The difference between 841 exact candidates and 1,011 frame-address `lea`
instructions is intentional evidence for a bounded design. This proposal must
remove the proven direct-object class and attribute the remainder; it must not
claim that every `lea` is redundant.

| Concern | Present behavior | Proposed owner |
| --- | --- | --- |
| Memory address in selected LIR | `Load`/`Store` always consume a `DataAddress` value | x86 selected `AddressMode` distinguishes a value from an object plus displacement |
| Formability | Selection copies verified LIR operations one by one | A target-local selection analysis reads verified LIR provenance and remaining uses |
| Object access metadata | Selected descriptions list object identities without an address/access coordinate | Shared selected descriptions expose ordered symbolic frame accesses; x86 supplies them from concrete opcodes |
| Placement | Every descriptor operand receives an assignment; every selected value receives a baseline home | Formed object addresses are not value operands and need no assignment or home |
| Frame resolution | `ObjectAddress` obtains a per-site recipe for the object's current frame region | Each ordered symbolic frame access obtains a recipe for object offset plus access displacement |
| Physical load/store | Requires an address in a GPR and emits `[gpr+0]` | Value mode keeps that recipe; object mode emits the resolved `[rbp/rsp+disp32]` operand |
| Verification | Reconstructs object provenance through selected address values | Also validates formed object identity, bounds, alignment, effects, descriptor access, frame recipe, and concrete operand |

The lower LIR already stores verifier-reconstructed
`AddressProvenance::Object { object, offset }`. It is the semantic source for
formation. Selected LIR is target-owned, so the x86 address-mode shape does not
enter common LIR and does not constrain a future AArch64 selected vocabulary.

## Design decisions

### Add a target-owned address mode to selected memory operations

The x86 selected owner adds a closed address type with two initial forms:

```text
AddressMode::Value(ValueRef)
AddressMode::Object { object: SelectedObjectId, displacement: usize }
```

Ordinary `Load` and `Store` carry this type. `Value` preserves the current
path and remains a selected use with the existing data-address representation
and GPR constraint. `Object` is a symbolic target address, not a value, operand
location, immediate frame offset, or placement home. It records the exact
selected object and byte displacement certified by the lower address fact.

The initial object mode applies only to ordinary object-region loads and
stores. Trace memory cells retain value addresses because their explicit
instruction sequences and attribution verifier depend on those values. Static,
TLS, symbol, incoming pointer, heap, and unknown-region addresses also retain
the value form. RIP-relative static-memory folding can be proposed separately
if measurement justifies its relocation and artifact rules.

The vocabulary deliberately omits x86 base-plus-index-times-scale and arbitrary
base-plus-displacement forms. Adding those forms later requires a separate
legality and profitability extension; it must not reinterpret this object's
provenance or weaken the value-address fallback.

### Form from verified LIR facts during selection

Formation is part of x86 selection, before selected publication. A cohesive
target-local analysis derives a deterministic plan from the verified lower
callable:

1. Inspect each ordinary load/store address's verified provenance.
2. Select object mode only for an exact object fact whose displacement, access
   width, and alignment were accepted by LIR verification and can be represented
   by the selected form.
3. Mark the access's address-value use as consumed by formation.
4. Recompute remaining uses across instructions, block parameters, edge
   arguments, inputs, terminators, evidence, and metadata.
5. Omit only pure address-building instructions and their results that become
   unused. Repeat over the eligible local address slice so an unused
   `ObjectAddress`, constant offset, identity conversion, or constant
   `ByteOffset` chain can disappear together.

Formation may replace one memory use while retaining the same address value for
another unformed or escaping use. In that case selection emits the ordinary
address-building cells and value for the remaining use. Address values passed
to calls, stored as data, returned, merged through an unsupported graph shape,
used by trace recipes, or consumed by dynamic offset/index operations remain
ordinary values.

The omission rule is intentionally narrower than general dead-code
elimination. It recognizes only pure cells in the analyzed address slice and
never removes effects, calls, guards, lifetime markers, trace actions, or
unrelated unused values. If a block parameter or edge argument would require
structural CFG surgery, the first implementation retains that graph value; a
later extension needs separate evidence. Selection must remain correct when it
forms the access but cannot remove every producer.

Selection constructs only retained selected values and origin mappings. The
shared selected model already permits a target selection to map a subset of
lower values; selected graph verification remains authoritative for complete
definitions and uses in the produced graph. This avoids publishing a temporary
selected program and avoids growing a general selected optimizer framework for
one measured transform.

### Describe symbolic frame accesses separately from value operands

Shared selected `Description` gains an ordered, immutable symbolic frame-access
list. Each entry identifies a selected object, a checked nonnegative byte
displacement, and whether the site forms an address or accesses a byte extent
with a required alignment. Existing object references remain the authority for
effects, lifetimes, and object existence; a frame-access entry is the narrower
physical-address obligation.

The shared vocabulary describes facts common to symbolic frame planning. It
does not contain x86 registers, scale factors, encoding classes, or displacement
sizes. Concrete x86 opcodes derive both ordinary object references and frame
accesses from their fields. Descriptor validation checks IDs, duplicate or
ambiguous access coordinates, arithmetic overflow, object bounds for memory
accesses, and consistency with object effects. Target verification checks the
stronger opcode-specific relationship.

Frame-access entries have stable per-site slots. Frame plans key resolved
recipes by `(Site, frame-access slot)`, rather than assuming that one object can
appear only once at a site. This removes the current object-identity ambiguity
and supports future instructions with more than one symbolic access without
making them part of this proposal.

Existing selected `ObjectAddress` reports an address-formation access at
displacement zero. A formed load/store reports its object, displacement, byte
extent, and alignment. Lifetime and effect-only object references report no
frame access.

### Keep placement target-neutral and operand-based

A formed object address does not appear in `Description::operands`. Baseline
placement and independent checking therefore assign locations only to actual
selected values. A formed load has one definition operand; a formed store has
one value-use operand. Their value operand remains register-only, so this change
does not create an illegal memory-to-memory x86 move. Transfers between that
register operand and its baseline home continue through the existing checked
placement contract.

The shared placement model gains no x86 address location and no semantic-object
location. It must reject unknown assignments exactly as it does today, so a
producer cannot attach an operand assignment for the absent address slot.
Operand numbering follows the concrete selected descriptor and remains stable
within each address-mode variant. Placement dumps make the shorter operand list
visible.

Large-displacement scratch remains an explicit descriptor/frame obligation.
The current x86 policy restricts complete frames to signed 32-bit displacement
range and therefore expects direct recipes for this mode. No hidden scratch or
late `lea` fallback is introduced. If a future target or policy needs
materialization, its selected bundle must declare bounded steps and scratch
before placement, as required by the existing frame contract.

### Resolve the exact access in frame planning

Frame planning adds the selected displacement to the object's checked symbolic
region with checked arithmetic. For a memory access it validates the complete
byte interval and alignment; for address formation it validates the resulting
address. It then chooses the policy's direct or declared materialized recipe
for that exact interval and records the resolved region and recipe at the
frame-access slot.

The frame plan remains borrowed from the exact checked placement, even when an
access itself has no placement assignment. Object layout still precedes value
home layout, and this proposal does not reorder objects, reuse storage, or
change ABI areas. Removing selected address values naturally removes their
baseline homes from the later storage portion of the frame.

Frame inspection lists each site/slot, symbolic object/displacement, resolved
base and displacement, byte extent, and selected recipe. This evidence makes a
wrong object or offset reviewable without inferring it from final assembly.

### Realize and verify the concrete x86 memory operand

Physical realization dispatches by selected address mode:

- `Value` obtains the address operand's checked register assignment and keeps
  the current `[gpr+0]` recipe.
- `Object` obtains the exact frame-access receipt and emits one typed
  `Operand::Memory { base, displacement }` using the resolved frame or stack
  base. No address register, `lea`, address spill, or address reload is emitted.

Load destinations and store sources continue to use their checked register
operands. Instruction width, floating/integer move kind, REX requirements, and
memory encoding validation remain unchanged.

Independent physical verification reconstructs the expected memory operand
from the selected address mode and exact frame-access receipt. It rejects a
wrong base, wrong displacement, stale site/slot, absent recipe, unsupported
materialization, wrong width, or an extra/missing instruction. Verification
must distinguish value mode from object mode; accepting either physical shape
for both would hide realization defects.

### Make formation visible and measurable

Selected dumps spell the address mode explicitly, including symbolic object and
constant displacement. They do not print a concrete frame offset before frame
planning. Placement dumps show no address operand assignment for object mode.
Frame dumps show the resolved access coordinate and recipe. Physical dumps and
assembly continue to show the concrete memory operand.

The maintained measurement parser distinguishes:

- eligible formed object accesses;
- retained value-address accesses;
- object-address `lea` instructions;
- address-only selected values/homes when attributable; and
- total instruction, move, frame-access, frame-size, text, compile-time, and
  native-time metrics.

Structural counts are the primary acceptance evidence. Wall-clock results are
repeated observations, not ordinary test assertions.

## Verification obligations

Selected verification independently checks the concrete final payload rather
than trusting the formation plan:

- `Value` addresses name a defined pointer-width `DataAddress` value and retain
  the canonical GPR constraint.
- `Object` addresses name an object in the same selected callable and are not
  also described as a value operand.
- The displacement plus byte extent is in bounds without overflow, satisfies
  the memory representation's alignment, and agrees with the opcode width.
- The load/store memory region and read/write effect name the same object.
- The ordered object reference and frame-access descriptions match the
  concrete opcode exactly.
- A malformed opcode cannot hide a foreign object, a static/unknown region, a
  zero alignment, or inconsistent cached effects by changing only its
  descriptor.

Selection tests separately prove the producer rule over verified lower graphs:
direct roots, constant offsets, shared roots, mixed formed/unformed uses,
escaping addresses, joins, dynamic offsets, scaled indices, statics, trace
cells, and malformed or stale provenance. LIR verification remains the
authority that reconstructs provenance and memory safety from definitions; the
formation analysis consumes its published result rather than caller-supplied
annotations.

Placement checking continues to prove all described value events, transfers,
scratch, clobbers, and availability. Frame checking proves symbolic resolution
and encoding range. Physical checking proves exact realization. No single
receipt substitutes for another phase's proof.

## Preserved contracts

- Source semantics, evaluation order, memory effects, object lifetimes, failure
  attribution, runtime traces, ABI classification, and artifact reachability do
  not change.
- Common LIR and its verified address provenance remain target-independent.
- Selected LIR remains target-owned; no x86 address shape enters the shared
  executable operation vocabulary or constrains future AArch64 selection.
- Placement locations remain resource views, ABI slots, or placement storage.
  Semantic objects do not become locations or value homes.
- The frame pointer, fixed body stack pointer, stack alignment, signed
  displacement limits, and symbolic frame authority remain unchanged.
- Baseline placement remains the production and recovery strategy until LA06
  has separate correctness and adoption evidence.
- Complete and reachable artifact policies, deterministic output, observation
  failure behavior, and retained checkpoint schemas remain stable.

## Rejected approaches

- **Teach physical realization to look behind an address value.** This bypasses
  selected semantics and placement, leaves an unnecessary home in the checked
  placement, and makes physical verification depend on producer archaeology.
- **Model an object as a placement location.** Objects have semantic layout and
  lifetime, while locations carry value availability. Combining them weakens
  both contracts and complicates future allocation.
- **Allow ordinary operands to use any memory location.** This creates broad
  memory alternatives and memory-to-memory legality questions far beyond the
  measured object-address problem.
- **Run a generic selected peephole pass.** The current selected editor is a
  checked structural tool, not an optimization framework. A selection-local
  plan is sufficient for this exact formation and avoids temporary publication,
  stale receipts, and generalized deletion APIs.
- **Start with full x86 base/index/scale matching.** Dynamic indices, scaled
  offsets, alias provenance, overflow, register pressure, and profitability add
  risk without being necessary to remove the measured direct-object chain.
- **Fold RIP-relative statics at the same time.** Static relocations and artifact
  references have different ownership from frame objects and lack the retained
  measurement that motivates this work.
- **Require every address producer to have one use.** Shared object roots can be
  safely formed at some accesses while remaining materialized for an escaping
  use. Remaining-use analysis expresses the real deletion condition.
- **Add local forwarding to recover the remaining scalar/call gap.** General
  value residency, coalescing, spilling, and lifetime-aware home reuse are LA06
  responsibilities.

## Validation and measurement

Focused selected tests cover both address variants, zero and nonzero constant
displacements, all supported scalar widths/banks, load/store effects, shared and
escaping address values, mixed formed/unformed uses, and deterministic dumps.
Malformed tests cover foreign objects, wrong regions, overflow, out-of-bounds
extent, misalignment, inconsistent width/effects, hidden value operands, stale
descriptions, and unsupported trace/static/dynamic forms.

Placement and frame tests prove that formed addresses require no operand
assignment or home, that an invented assignment rejects, that value operands
and transfers remain checked, and that access-slot resolution handles frame and
stack bases, displacement boundaries, multiple references, and stale products.
Physical tests prove exact direct loads/stores, retained value-mode recipes,
integer/floating widths, negative/positive displacements, malformed recipes,
assembler acceptance, and independent rejection of wrong concrete operands.

Golden/native coverage includes scalar locals, aggregate fields, arrays,
generated helpers, calls, enabled/omitted tracing, complete/reachable artifacts,
and both ordinary optimization schedules. It preserves the full `make check`
and `make check-long` gates.

The implementation checkpoint repeats the frozen u64-while and scalar/call
witnesses against the preserved legacy compiler. It must record at least:

- formed candidate count and retained reason categories;
- selected value/home and object-address `lea` changes;
- instruction, move, direct frame-access, maximum-frame, and text changes;
- repeated native time and compiler time/memory; and
- deterministic assembly, executable, and semantic-output hashes.

The 13 exact u64 candidates should all form. The scalar/call checkpoint should
account for the 841 previously exact candidates; any miss must have a named
legality reason or a corrected measurement definition. These are structural
targets, not a promise that all 1,011 `lea` instructions disappear. No required
correctness contract may be weakened to meet a count.

## Stop condition and handoff

The accepted
[implementation roadmap](X86_ADDRESS_MODE_FORMATION_ROADMAP.md) separates
representation and verification, selection formation, placement/frame
integration, physical realization, measurement, and cumulative closure into
reviewable tasks. It records implementation baseline `cffc9697` and requires
temporary dual-form helpers or instrumentation to be tracked in its artifact
ledger.

At the checkpoint:

- **Proceed to LA06** when eligible object accesses form correctly and the
  material residual is general value-home traffic, even if complex workloads
  remain slower or larger than legacy.
- **Allow one further bounded proposal** only when retained evidence identifies
  another dominant, independently legal target shape with a clear owner and no
  liveness, residency, or spilling decisions.
- **Stop and revise this design** if formation requires x86 encoding knowledge
  in common LIR or placement, bypasses independent verification, changes memory
  effects/lifetimes, or cannot preserve the ordinary value-address fallback.

The cumulative implementation review compares the final tree and history with
the roadmap baseline, removes temporary bridges and instrumentation, updates
living native/frame/placement/physical documentation, archives the accepted
design and roadmap, and then performs the combined LA05R recovery checkpoint.
Only that combined evidence closes LA05R and starts the separate LA06 design.
