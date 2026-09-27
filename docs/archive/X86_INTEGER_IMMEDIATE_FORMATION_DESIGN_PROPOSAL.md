# x86 Integer-Immediate Formation Design Proposal

Status: accepted and frozen on 2026-09-27. Source assessment: `b6585526`
plus the [bounded backend investigation](../roadmaps/BOUNDED_BACKEND_OPTIMIZATION_INVESTIGATION.md).
Implementation sequence: [x86 integer-immediate formation roadmap](X86_INTEGER_IMMEDIATE_FORMATION_ROADMAP.md).
Candidate: TLI-05 in the
[optimization catalog](../roadmaps/OPTIMIZATION_CANDIDATE_CATALOG.md#low-level-value-and-control-flow-graph).
The [paired adoption measurement](../../tests/measurements/low_level_compiler/integer_immediate_xi06_49738332/README.md) rejected the all-site
implementation under this frozen design's no-compensation rule; production was
restored to the last accepted reporting-only state. This proposal remains the
historical acceptance contract, not a description of current backend behavior.

## Purpose and boundary

The x86 selector currently emits a selected value for an integer constant and
passes that value to a separate arithmetic or comparison instruction. Allocation
then assigns a register to the constant, and physical realization often emits
`mov reg, constant` immediately before an operation that x86 can encode with an
immediate operand. The investigation counted 14,853 such adjacent pairs in the
VM benchmark build; 14,288 carry a bit pattern that fits a signed 32-bit
immediate. Those are emitted-text upper bounds, not verified formation sites or
predicted runtime gains.

This proposal forms a **right-hand integer immediate** during x86 selection when
its lower-LIR constant has exactly one use and the target operation can consume
its exact value. The selected operation carries a typed literal instead of a
selected use of that constant. Selection omits the now-unused pure constant
producer and its value. Allocation sees only the remaining value operands;
physical realization emits the existing x86 immediate form, and independent
checks validate it. The ordinary value path remains the fallback.

The first delivered subset is integer `Add`, `Subtract`, and integer comparison
with a constant **right** operand. The multiply pairs measured in the VM build
are a separate extension: x86 uses a distinct three-operand immediate multiply
form, whereas the current physical `Alu::Multiply` explicitly rejects an
immediate. Its frequency justifies studying it after the first subset, not
silently treating it as supported by this design.

This is target-owned selection, not MIR constant propagation, a shared-LIR
immediate, a physical text peephole, generalized strength reduction, or branch
fusion. It does not alter checked-failure or trace semantics, ABI bindings,
object addresses, placement authority, or a future AArch64 target's vocabulary.

## Current contracts and chosen representation

[Selected LIR](../compiler/LOW_LEVEL_IR.md#selected-construction-and-target-descriptions)
derives its operands, ties, clobbers, flags, and finite recipes from immutable
x86 opcode fields. The current `Alu` description ties the left input to the
output; integer comparison is atomic with respect to its flag-sensitive
`cmp`/`setcc` sequence. Physical
[`Alu` and `Compare` instructions](../../crates/skald-compiler/src/backend/x86_64_sysv/native/physical/model.rs)
already have an `Immediate(u64)` source. The
[encoding checker](../../crates/skald-compiler/src/backend/x86_64_sysv/native/physical/verify/encoding.rs)
accepts immediates for integer add/subtract and compare, but not for the
current two-operand multiply form.

Use two explicit x86 selected variants, conceptually:

```text
AluImmediate { operation: Add | Subtract, left: ValueRef,
               immediate: EncodableInteger, out: ValueRef }
IntegerCompareImmediate { predicate, signed, condition,
                          left: ValueRef, immediate: EncodableInteger,
                          out: ValueRef }
```

`EncodableInteger` contains the exact source scalar representation and low bits,
not a target-independent value ID or placement location. Its constructor checks
that the immediate has the same scalar representation as the removed right
operand and that the physical operand reconstructs precisely those bits at the
operation width. For a 64-bit operation, the `u64` pattern must equal the sign
extension of an `i32` pattern. In particular, `0xffff_ffff_ffff_ffff` is legal
as `-1`, while `0x0000_0000_8000_0000` is not legal as a 64-bit immediate.
For an 8-bit `u8` operation, the low byte must be exact. Boolean, pointer,
code-address, null, and binary64 constants are excluded from the first subset.

The immediate is an opcode field and appears in target-owned dumps, but is not
an allocator operand. The add/subtract description has a left use and output
definition tied together; the compare description has a left use and boolean
output definition, with its existing atomic flag bundle. Operand slot changes
must be derived from the new variants in both `operands()` and editable/remap
handling. The old variants, their descriptors, and physical recipes remain
unchanged as fallback. This keeps the target vocabulary closed and avoids
making every selected operand capable of holding an immediate.

## Formation and proof

A target-local, deterministic analysis of the verified lower callable counts
*all* uses of each lower value: instruction operands, block parameters, edge
arguments, incoming values, numeric evidence, and any other metadata that can
retain a value. It classifies a constant only if:

1. its producer is a pure integer `Constant` instruction with one result;
2. its sole use is the right operand of a direct lower `Binary(Add|Subtract)`
   or integer `Compare` in the same block after that producer;
3. the selected operation's width and type match the constant exactly, and the
   x86 immediate is encodable at that width;
4. no existing address-formation or numeric recipe still needs the value; and
5. the chosen selected operation can be constructed without moving an effect,
   guard, trace event, or source-attribution site.

The first subset does not commute operands to create a candidate. Subtraction
and ordered comparison retain their original operand order. It does not chase
constants through copies, joins, casts, block parameters, or inter-block uses.
For a multiply or a constant with a second consumer, selection retains the
ordinary constant and operation. The analysis composes with existing
object-address formation before values are allocated: both omission decisions
must agree on the final lower-use inventory, so neither plan can omit a value
still needed by the other.

Selection preserves the consumer's lower site and output origin. Omission of
the pure producer removes only its selected value and instruction; no synthetic
selected instruction or placement home replaces it. A target-local derivation
check, separate from the formation planner, should compare each immediate form
with its verified lower consumer and constant producer and reject a mismatched
literal, width, use count, site, or omitted value. Shared and target selected
verification still check the produced graph, representations, ties, flags, and
resources independently. Because selected callable receipts retain a lower
completion witness rather than the full lower body, this derivation check must
run while selection still holds the verified lower callable; it must not assume
the target selected verifier can reconstruct released lower instructions.
Malformed selected drafts must fail target verification without panicking even
when they lack a lower derivation input (as target thunks and synthetic tests
can).

## Physical realization and verification

The immediate arithmetic recipe emits the existing physical `Alu` with
`Operand::Immediate(bits)` and the tied destination register. The immediate
comparison recipe emits `Compare { left, right: Immediate(bits) }` followed by
the same condition-specific `Set` as today. Physical recipe verification
reconstructs these instructions from the selected opcode and checked placement,
without invoking the expansion template; encoding verification proves the width
and sign-extension rule independently of formatting. No unverified assembly
rewrite is allowed.

A formed site is only a success if its constant producer disappears and the
physical output loses its materialization or an equivalent transfer. Formation
must not increase allocator edits, scratch reservations, frame bytes, or
flag-clobber scope to achieve a nominal selected-opcode count reduction. Dumps
show the immediate and its width, and metrics distinguish eligible, formed,
and retained sites by reason (multiple use, wrong side/operation, unsupported
representation, unencodable value, or origin/evidence constraint).

## Measurement gate and acceptance

Before adding the new selected variants, capture exact eligible counts from
the verified lower corpus used in the
[investigation](../roadmaps/BOUNDED_BACKEND_OPTIMIZATION_INVESTIGATION.md). Keep its trace
policies and callable-level metrics, and classify why the emitted pair count
shrinks to the legal candidate count. The structural gate is met if eligible
sites could remove at least 1% of baseline verified physical instructions in
two distinct maintained workload families, or a smaller set has a measured hot
runtime witness. If neither holds, stop and record a no-go without carrying a
new opcode through the backend.

If the gate passes, compare before and after on the same checkout/toolchain and
maintained sources: checked native behavior, selected/physical instruction
counts, allocator edits and spill/preservation counts, frame bytes, assembled
machine-code `.text` bytes, native runtime, compile time, and peak RSS. Include
both trace-enabled and trace-omitted cases. Retain the implementation only if
formed sites demonstrably remove materialization instructions, at least two
workload families improve in physical count and machine-code text, and paired
runtime measurements show no material regression. A runtime improvement is a
separate measured claim, not inferred from static counts. If performance or
complexity disappoints, keep the measurement and focused tests and restore the
old selected path rather than broadening the optimization ad hoc.

## Verification examples and rollout boundary

Focused tests should cover `i64` positive/negative bounds, `u64` bit patterns
that do and do not equal a sign-extended `i32`, `u8` wrapping add/subtract,
signed and unsigned ordered comparisons, equality, a multiply fallback, a
left-hand constant fallback, multi-use and cross-block constants, and a value
retained by evidence or an edge. Negative selected/physical tests should
mutate immediate bits, width, condition, tie, and recipe to prove independent
rejection. Source-level golden tests should cover both trace policies and
checked failures, with selected and physical dumps demonstrating the retained
ordinary path where formation is illegal. The full `make check` and
`make check-long` gates apply when the implementation is complete.

A later proposal may add the three-operand multiply form or a wider selection
analysis if exact measurements show remaining value. Compare-to-branch fusion,
branch layout, allocator-transfer reduction, and frame coloring retain their
separate decisions in the
[bounded backend investigation](../roadmaps/BOUNDED_BACKEND_OPTIMIZATION_INVESTIGATION.md).
