# Native Physical Realization

The private x86-64 SysV physical owner expands an exact verified selected
callable, immutable checked placement and checked frame plan into a typed draft.
The frame plan borrows its placement, which borrows its selected publication.
Realization checks both identities, including replacement products with equal
contents. The draft retains that borrow chain; it cannot outlive its authorities.
Production emission consumes only this checked physical product.

## Concrete representation

Instructions have closed target opcodes, full GPR or XMM register identities,
explicit widths, immediate bits, concrete signed displacements and callable-local
physical block identities. RIP-relative code/data addresses, local-exec TLS
offsets and direct calls retain typed catalog artifact identities. Indirect calls
use the assigned physical register. There is no virtual value operand, symbolic
frame offset, generic semantic operation or assembly-string instruction.

Each instruction group records its selected site, ordered transfer occurrence,
frame protocol action or original selected edge. Metadata dependencies survive
in groups even when a selected boundary emits no instructions. Actual relocation
and call operands also retain their typed references. This separation gives the
independent checker both declared obligations and concrete instructions to
reconcile; the producer's dependency list is not a closure certificate.

## Expansion authority

All locations and scratch come from checked placement; all object and storage
coordinates come from the frame plan. Memory-to-memory transfers use the
transfer's declared working register. Transfers preserve the supplied order,
including parallel-copy cycle resolution. Selected numeric correction CFG is
already explicit: realization expands finite native cells, without adding a
semantic correction, helper, temporary storage or dependency family. Bounded
recipes reject expansion beyond their declared step counts.

Byte multiplication uses its declared widened integer scratch. Native scalar
memory accesses retain the selected scalar width; wider narrow-scalar carriers
are outside the current native selection contract. A selected value address
continues to use its assigned GPR and `[gpr+0]`. A selected object address instead
consumes its exact checked frame-access slot and becomes one typed move through a
signed-32-bit `[rbp+disp]` or `[rsp+disp]` operand. Object loads keep their
destination in a register, object stores keep their source in a register, and
neither recipe materializes or spills an address. Floating constants and sign
changes use declared integer scratch and bit transfers. Integer and floating predicates preserve their
selected signedness and parity rules. The checked x86 integer compare-branch
terminal has two assigned integer register inputs and expands as one width-correct
compare followed by condition-specific true and unconditional false jumps. Its
ordered physical targets preserve the selected edge identities; the separate
physical checker reconstructs the condition, width, operands, and targets.
Other comparisons still materialize their result and use the ordinary branch
recipe. Division and shifts use their fixed register contracts. TLS expands to the explicit local-exec address sequence.

The entry block pushes the incoming FP, establishes FP, reserves the fixed
aligned body, performs entry transfers and jumps to the selected entry. Saves
and restores are ordinary declared placement transfers at their promised widths.
Returning terminals perform their supplied transfers before restoring SP/FP and
returning. Nonreturning calls retain their declared defensive trap. Edge copies
use administrative forwarding blocks tied to the original successor occurrence;
they add no semantic branch or ABI transition.

Native realization rejects unsupported frame policies and sizes before expansion.
Supported native frames use direct signed-32-bit coordinates; synthetic shared
frame materialization and link-register policies are not native recipes. See
[frame planning](FRAME_PLANNING.md) and [placement checking](PLACEMENT_CHECKING.md)
for the authorities that precede realization.

## Verification and publication boundary

A physical draft is not executable publication authority. The independent target
checker consumes it into an immutable `VerifiedPhysicalCallable` only after all
of the following checks succeed:

- Encoding rules cover every closed opcode, register bank, width, immediate,
  memory form and local branch destination. GPR identities represent low-byte
  views only, so conflicting high-byte/REX combinations cannot be constructed.
  Typed displacement fields and checked frame access bounds remain mandatory.
- Exact selected, placement and frame identities must match the draft's borrow
  chain. Selected sites and successor occurrences account for every ordered
  group, forwarding block, entry action and returning epilogue, exactly once.
- A separate finite acceptance cursor checks each concrete recipe and transfer
  against immutable selected facts, assigned operands/scratch and frame regions.
  It does not call the realizer, its operand decoder or the formatter as an
  oracle. Changes in valid recipes require corresponding independent acceptance
  rules and adversarial tests; general instruction equivalence is not proved.
- Actual relocation/call references must belong to their group's declared
  dependencies, resolve in the frozen typed catalog and agree with the selected
  site's metadata. Administrative groups cannot acquire new dependencies.
- Reachable CFG state establishes FP and fixed body SP, protects the saved FP and
  incoming return address, checks call alignment and restores the incoming
  state at returns. Joins and loops require identical frame state. Original
  callee-saved register bits propagate through full-width integer/SIMD copies
  and frame storage; partial writes invalidate evidence. Calls discard evidence
  in caller-clobbered registers, including all SysV XMM registers. A finite intersection analysis
  converges before strict preservation replay, with checked work bounds.

The verified product retains the exact authority borrow chain. Its cloneable
receipt carries the exact selected parent, a distinct physical publication
identity and typed reference inventory, without retaining instruction bodies.
Equal-content re-verification creates a different publication. Whole-program
closure must still reconcile executable-pass parents and frozen data inventory
before assembly publication.

Immutable text inspection uses canonical identities, concrete instructions and
group provenance. Physical code, placement assignments/transfers and frame
regions are three independently selectable borrowed driver checkpoints; an
unrequested section is not rendered. Shared target context prints once for each
selected stream while callable bodies remain resident. Sink failure stops
publication, and quiet checking does not collect dumps or access source
services. An immutable visitor exposes entry, blocks and instructions.

Physical realization publishes a canonical block order: the entry/prologue is
block zero, selected blocks retain their deterministic selected order, and edge
transfer blocks follow them. IDs equal vector positions, and every branch target
is remapped to those physical IDs. Independent verification checks the entry and
selected prefix rather than trusting realization history. The physical product
and its inspection retain every explicit control-flow instruction.

The target-owned formatter accepts one typed instruction and callbacks for
artifact symbols and scoped block labels. A physical-program builder is its only
callable/program owner. It renders independently verified callables into private
temporary fragments, then releases their bodies while retaining exact physical
and selected receipts plus typed dependencies. Fragment text is never parsed or
used as verification evidence.

Assembly rendering places each callable symbol immediately before its block-zero
entry label, so both labels name the same address. It omits an unconditional
terminal jump when its verified target is the immediately following emitted
block. For a verified terminal `JumpIf(integer_condition, true); Jump(false)` pair,
when `true` is the next block and the targets differ, it instead renders the
complementary integer condition targeting `false` and lets the true edge fall
through. The existing `jne`/`je` case follows the same rule. Parity conditions,
nonterminal pairs, same-target pairs and all block labels remain explicit. These encoding choices do not change the
verified physical instructions, CFG edges, or block order.

The x86-64 assembly renderer keeps labels and section directives at the left
margin, indents instructions and data initializers, and separates callable and
data definitions with blank lines. Intel memory-size keywords are lowercase;
address expressions use spaced signed displacements and omit a zero
displacement where legal. These are output-presentation rules over verified
physical instructions and do not change their encoding or typed references.

Before fragment streaming, target orchestration projects bounded, escaped
display descriptions from verified final MIR, typed trace facts, and the
closed typed catalog. The physical renderer receives only inert text: it
prints source callable IDs and semantic names, generated callable families,
and data categories as comments where available. Trace context and location
comments preview the callable, source path, and optional line and column; the
record values remain the runtime authority. Missing source descriptions use a
compact fallback; trace policy does not affect source descriptions. Private callable and data
symbols combine an assembler-safe bounded semantic or category stem with a
tagged suffix from the typed artifact identity. Physical block labels append
the block ID to their unique callable symbol; the exported `main` wrapper uses
a target-local entry block label. A single formatter supplies definitions and
branch references. Comments and stems are never symbol, relocation, or verifier
authority.

Data initializers use `.ascii` for runs of at least four printable ASCII bytes,
split at 64 source bytes per directive. Quote and backslash are escaped inside
those runs; controls, NUL, high bytes, and short printable spans stay in
numeric `.byte` directives. The renderer never appends a terminator or uses
numeric string escapes, so adjacent digits cannot change a byte's meaning.
Typed 64-bit unsigned fields, including literal lengths and trace line/column
numbers, render as `.quad` decimal values in x86-64's little-endian byte order.
An arbitrary eight-byte payload remains `.ascii`/`.byte`; its width alone does
not make it an integer. Relocatable addresses also use `.quad`. Consecutive
zero-fill initializers within one data record render as a single `.zero` run;
other initializer kinds and record boundaries interrupt the run. Object order,
section choice, and relocation semantics retain their checked meaning.

Finalization requires every retained callable exactly once, reconciles every
physical receipt with the finalized selected program, and checks typed references
against the frozen catalog. Only then are fragments read in canonical callable
order and combined with checked data definitions into an immutable assembly
product. Complete artifact policy publishes every definition. Reachable policy
starts from physical-receipt references and explicit plan roots, including active
static storage, then follows typed initializer references transitively. The full
catalog remains available to planning, lowering, selection, and inspection;
filtering occurs only at physical completion. Private symbols retain their
catalog-derived identities, and emitted definitions retain the catalog's canonical
lowered-then-target order. Missing or duplicate reached definitions reject with
their artifact identity.
Trace code refers to the runtime-owned versioned TLS symbol. Missing, duplicate,
stale or foreign bodies reject; read, write
and cleanup failures produce errors and the temporary store removes residual
files on drop. External linker spellings are explicit projected inputs keyed by
typed external identities; absent or surplus entries reject before construction.

The production whole-program pipeline consumes this closed product after mandatory
selection, placement, frame and physical checks. Its native execution matrix
covers default/minimal MIR schedules, both trace policies and complete/reachable
artifact policies; scalar C probes exercise both call directions and integer/SIMD
bank pressure. Hardening probes cover unordered floating predicates, upper-half
unsigned conversions, signed minimum/floor division, complete-width shift checks,
destructive live ties and values surviving caller clobbers. Requested checkpoints
are deterministic across processes and observation failure cannot publish an
artifact. Detailed native observation also counts typed physical `lea`
instructions. The current physical vocabulary emits `lea` only for selected
`ObjectAddress`, so this is the maintained object-address materialization count;
direct formed object-mode loads and stores contribute none. Target-level receiver, hidden-result and alias-origin fixtures
supplement complete source-to-native evidence with direct ABI corruption probes.
The ordinary backend remains unchanged until the separate adoption workstream.
