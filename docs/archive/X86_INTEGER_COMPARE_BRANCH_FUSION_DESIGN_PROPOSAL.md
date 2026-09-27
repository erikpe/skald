# x86 Integer Compare-to-Branch Fusion Design Proposal

Status: accepted and frozen on 2026-09-27; implemented and archived. Delivery:
[x86 integer compare-to-branch fusion roadmap](X86_INTEGER_COMPARE_BRANCH_FUSION_ROADMAP.md).
Assessment baseline: committed `1df286a1` and the [typed eligibility audit](X86_INTEGER_COMPARE_BRANCH_FUSION_INVESTIGATION.md).
Candidate: the numeric integer subset of TLI-04 in the [optimization catalog](../roadmaps/OPTIMIZATION_CANDIDATE_CATALOG.md#low-level-value-and-control-flow-graph).

## Purpose and boundary

A lower `Compare` produces a boolean even when the immediately following block
terminator only branches on it. Today x86 selection emits `IntegerCompare` and
`Branch` separately. Their physical recipes yield `cmp; setcc; cmp bool, 0;
jne; jmp`, plus any allocation transfers. A branch that consumes the first
comparison's flags can avoid the boolean definition and retest. This proposal
keeps lower LIR and its semantic CFG unchanged; it forms one target-owned
selected terminal for a proven compare/branch pair.

The first subset accepts only `i64`, `u64`, and `u8` operands. The comparison
must be the final operation of the same verified lower block, have one result,
and that result's **only** use must be the ordinary `Branch` condition. The
comparison may have either operand order and any supported integer predicate;
selection retains the exact signed or unsigned condition. Existing materialized
booleans remain the fallback for every other case. The audit found 1,298 such
numeric sites in the maintained VM modules build, 117 in the primitive-operator
profile, and 104 in scalar calls with either trace policy. These are static
eligibility counts, not expected runtime gains.

This is not a shared-LIR optimization, an unverified physical or assembly
peephole, or a general flags value. `CheckBranch`, boolean/address comparison,
floating comparison, nonterminal or cross-block comparison, and any comparison
with an additional consumer remain outside the first delivery. A future AArch64
backend can choose its own terminal representation and recipe.

## Formation and lower derivation

A target-local plan over the verified lower callable records a candidate by
lower block and comparison ordinal. Use the existing complete lower-value use
traversal, including inputs, operation operands, numeric evidence, terminators,
and edge arguments. Require the result to occur exactly once as the branch
condition; do not infer single-use from assembly adjacency. The final-operation
rule means no lower operation can intervene between the compare and branch.
Selection also excludes a result already omitted by another formation plan.

Allocate selected values for both compare operands, but not for the omitted
boolean. Skip the lower compare's ordinary selected instruction. Emit one
terminal with the original branch's ordered true/false edges and the same edge
forwarding blocks when arguments need transfers. Its normal `Origin.site`
remains `Site::Terminator(block)`; a separate `compare_site` names the exact
`Site::Instruction { block, ordinal }` being fused. Retain the comparison's
source span as attribution rather than silently moving it to another operation.
There is no synthetic selected boolean, parameter, or placement home.

Before publication, an independent target-local derivation check uses the
verified lower callable to validate each fused terminal: exact final compare
site, operand identities and scalar types, predicate and signedness, sole result
use, matching branch condition, and ordered edges. It also rejects a selected
comparison/value definition retained for the same omitted result. This check
must be separate from the formation planner; a planner decision is not proof.
The general selected verifier holds a lower completion witness, not the full
lower instruction body, so it checks the selected terminal's self-contained
fields, origin shape, resources, and CFG but cannot recreate the lower use
count. This follows the existing selection-time derivation boundary for formed
object addresses and immediate experiments; it does not claim that a selected
receipt alone proves the optimization choice.

## Selected and physical contracts

Add one x86 selected terminal, conceptually:

```text
IntegerCompareBranch {
    predicate, signed, condition,
    left: ValueRef, right: ValueRef,
    compare_site: Site::Instruction,
}
```

The terminal has two integer register **uses**, no boolean definition, no tie,
`Flow::Branch` with two ordered successors, and an atomic bundle. It declares
the same late flags clobber as the existing integer comparison. Selection
normalizes the condition from predicate and signedness; the target verifier
rederives that mapping and verifies equal operand representations (`i64`,
`u64`, or `u8`), origin sites in the same lower block, legal terminal position,
empty direct edge arguments, and exact descriptor fields. Operand visitation,
editing/remapping, placement, and selected dumps derive from this concrete
opcode rather than special-casing allocator behavior. Existing `IntegerCompare`
and `Branch` remain unchanged for fallback and numeric correction recipes.

The physical recipe for the new terminal emits one width-correct integer
`Compare`, one `JumpIf(condition, true)`, and one `Jump(false)` in the atomic
group. Compare and branch consume the same flags with no intervening placement
edit, call, or instruction. Independent physical recipe verification derives
these three instructions from the selected opcode, checked placement, and
successors without invoking the emission template. Encoding and physical
state checks continue to validate register widths, flags, edge targets, and
legal jumps. The physical CFG and receipt keep both edges; rendering may omit
or invert a jump only after verification.

The current renderer's true-successor fallthrough rule recognizes only
`JumpIf(NotEqual, true); Jump(false)`. Extend its *verified terminal-pair*
inversion to the condition complements needed by this integer form (`e/ne`,
`l/ge`, `le/g`, `b/ae`, `be/a`), leaving the same-target and nonterminal guards
intact. This preserves the existing fallthrough opportunity when a fused
branch's true successor is next. The renderer never consults source-level
predicate or unverified text. Test complements and both successor orders; do
not change block layout in this roadmap.

Selected numeric-correction verification currently follows materialized
comparison definitions for its own guards. The new terminal is reserved for
a direct final lower `Compare`/`Branch` pair and must not rewrite generated
numeric correction or `CheckBranch` guards. Extend any exhaustive opcode
inspection deliberately; do not weaken those guard proofs to make the new
form pass. Malformed selected and physical drafts must be rejected without
panics, including wrong predicate, compare site, width, edge order, clobber,
operand assignment, or recipe.

## Measurement and adoption

Keep the eight-case corpus and trace policies from the [audit](X86_INTEGER_COMPARE_BRANCH_FUSION_INVESTIGATION.md).
Capture the committed pre-change compiler and candidate with the same source,
toolchain, optimization profile, runtime, and machine. Record eligible, formed,
and retained sites by reason, verified selected/physical instruction counts,
allocator edits/spills/preservation, frame bytes, assembled ELF `.text`, compile
time/RSS, and repeated native runtime where the workload is stable enough.
Compare source outputs and diagnostics, trace-enabled/omitted behavior, failure
paths, and golden tests. A printed `setcc` count alone is not a successful
result: allocation or lost fallthrough can offset the apparent savings.

**Adopt** only if independent selected/placement/physical checks and the full
repository gate pass; formed sites actually remove boolean materialization and
retesting; machine text improves in at least two distinct maintained workload
families without a material case regression; and repeated runtime measurements
show no credible slowdown. Record any allocator or frame growth by callable and
require an explained, accepted net benefit before retaining it. Compile-time
and RSS deltas must be reported, with sustained material growth treated as a
reason to narrow or reject the form. A runtime speedup requires its own
measurement and is never inferred from static counts. If these checks fail,
restore the ordinary selected path and retain the investigation and test
witnesses; do not silently broaden eligibility or turn the change into a text
peephole.

## Delivery boundary

The [implementation roadmap](X86_INTEGER_COMPARE_BRANCH_FUSION_ROADMAP.md)
separates deterministic eligibility/derivation, checked selected and physical
contracts, production activation, paired adoption measurement, and cumulative
cleanup and closure. Keep the first task reporting-only until the provenance
and one-use contract has tests. The final review must compare the cumulative
diff against the implementation baseline recorded before the first code task,
including locally committed intermediate work and any temporary instrumentation
or bridges. The assessment commit `1df286a1` remains the historical evidence
anchor, not an assumed future roadmap baseline. The roadmap controls the
production change and its go/no-go decision.
