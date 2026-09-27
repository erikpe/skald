# Bounded Backend Optimization Investigation

Status: investigation complete. The [x86 integer-immediate experiment](../archive/X86_INTEGER_IMMEDIATE_FORMATION_ROADMAP.md)
passed its structural gate but the [paired adoption measurement](../../tests/measurements/low_level_compiler/integer_immediate_xi06_49738332/README.md)
rejected production formation because of allocator and frame compensation.
The backend was restored. The independent [true-successor fallthrough change](../../tests/measurements/low_level_compiler/true_successor_fallthrough_62ee8ba8/README.md)
now removes verified adjacent branch pairs during rendering. Original
opportunity counts below were measured at `b6585526` on x86-64 SysV after
register allocation and compact trace emission.

The adopted backend has several concrete local inefficiencies that can be
addressed without another compiler IR. The most frequent observed pattern is
an integer constant loaded into a register immediately before an operation
that might accept an immediate operand. Branch layout and compare-to-branch
materialization are also measurable. These are **static opportunity counts**,
not predicted speedups: selected-value uses, encodings, and dynamic hotness
must be checked before changing the compiler.

## Method and scope

The original investigation compiled the maintained corpus below with the
pre-experiment compiler. A temporary
probe called `compile_request_to_assembly_observed` with a `RecordingObserver`
and collected typed per-callable metrics from instruction selection, register
allocation, frame planning, and physical realization. I then counted exact
adjacent instruction patterns in the newly emitted assembly. The probe used the
repository's default standard library except for `representative_pilot`, and
did not inspect local untracked assembly files. The trace policy is shown
explicitly because it changes code and frame size.

| Case (maintained source) | Trace | Physical instructions | Allocator moves | Spill slots | Largest frame | Immediate pair¹ | Compare–set–retest–branch² | Invertible branch pair³ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| [`u64_while`](../../tests/benchmarks/range_loop/u64_while.ska) | Omitted | 52 | 0 | 0 | 32 B | 2 | 2 | 2 |
| [`u8_range`](../../tests/benchmarks/range_loop/u8_range.ska) | Omitted | 68 | 0 | 0 | 32 B | 3 | 3 | 2 |
| [`scalar_calls`](../../tests/benchmarks/low_level_compiler/scalar_calls.ska) | Omitted | 5,028 | 230 | 3 | 640 B | 297 | 152 | 94 |
| `scalar_calls` | Enabled | 5,604 | 231 | 3 | 656 B | 296 | 152 | 94 |
| [`representative_pilot`](../../tests/benchmarks/register_allocation/representative_pilot.ska) | Omitted | 1,445 | 7 | 0 | 256 B | 14 | 6 | 8 |
| [`growth`](../../tests/benchmarks/generic_vec/growth.ska) | Enabled | 2,186 | 120 | 1 | 256 B | 122 | 66 | 44 |
| [`primitive_operator_profile`](../../tests/golden/operators/primitive_operator_profile.ska) | Omitted | 26,405 | 304 | 9 | 912 B | 4,573 | 227 | 241 |
| [`vm_benchmark/cases/modules`](../../tests/golden/vm_benchmark/cases/modules/app.ska) | Enabled | 144,109 | 6,409 | 95 | 4,768 B | 14,853 | 2,421 | 2,054 |

¹ Adjacent `mov register, integer` followed by `add`, `sub`, `and`, `or`,
`xor`, `cmp`, or `imul` reading that register. This includes values outside
x86's sign-extended 32-bit immediate range and possible later uses of the
register. In the VM case, 14,288 pairs have a signed-32-bit constant; 8,523
are `add`, 3,582 are `imul`, and 2,105 are `cmp`. All are upper bounds until
selected-value use and exact encoding checks are applied.

² Adjacent `cmp`/`test`, `setcc`, `cmp bool, 0`, `jcc`. The VM also has one
`setcc`–retest–branch sequence whose preceding instruction is not an adjacent
compare. The count does not prove the boolean is otherwise dead.

³ A conditional jump followed by an unconditional jump, with the conditional
target as the immediately following block. The renderer already omits a
terminal unconditional jump to the next block; no false-successor-next jump
remained in these outputs. The listed pairs were a pre-change opportunity
count; the narrow verified renderer now handles this exact terminal form.

The physical instruction metric counts verified physical instructions before
assembly rendering, so it can include jumps later omitted as fallthrough. The
assembly pattern counts are from emitted text. Those two columns should not
be subtracted directly from each other. The corpus shares standard-library
functions across programs; totals across rows are not independent workload
frequencies. No native runtime or machine-code byte measurement was made here.

## Findings and bounded next steps

1. **Direct integer immediates were the strongest static candidate, but the
   all-site experiment was rejected.** Separate constant selection often
   materializes a register before an operation that accepts an immediate.
   The [paired experiment](../../tests/measurements/low_level_compiler/integer_immediate_xi06_49738332/README.md)
   reduced instructions and text, but increased allocator and frame costs.
   A narrower revisit needs [cost attribution](X86_INTEGER_IMMEDIATE_FORMATION_DISCOVERIES.md)
   and a new acceptance rule; the old assembly pair counts are upper bounds,
   not a recommendation to reapply all-site formation.
2. **True-successor fallthrough is implemented as a checked rendering choice.**
   The [renderer](../../crates/skald-compiler/src/backend/x86_64_sysv/native/physical/program/render.rs)
   suppresses a verified terminal `Jump` to the next block. For the exact
   terminal `JumpIf(NotEqual, true); Jump(false)` pair, it renders
   `JumpIf(Equal, false)` when `true` is next. Physical receipts and edge
   identities remain authoritative. The [paired capture](../../tests/measurements/low_level_compiler/true_successor_fallthrough_62ee8ba8/README.md)
   found 2,054 inverted pairs in VM modules and 4,064 fewer ELF `.text` bytes;
   verified physical instruction counts and native outputs remained unchanged.
   No runtime speedup is claimed.
3. **Integer compare-to-branch fusion merits a focused design.** A
   [typed eligibility audit](X86_INTEGER_COMPARE_BRANCH_FUSION_INVESTIGATION.md)
   found 1,298 strict numeric integer sites in VM modules: each comparison is
   the last lower operation in its block, its boolean has exactly one use, and
   that use is the block's ordinary branch. Another 1,068 sites compare
   addresses and are outside the proposed first boundary. A selected terminal
   form, lower-origin/use proof, atomic flags recipe, and independent physical
   check are needed; the assembly-pattern count alone cannot justify a text
   peephole. The audit recommends a focused design proposal followed by a
   short roadmap, with measured acceptance rather than a presumed speedup.
4. **Allocator edits and frame coloring need finer attribution.** The VM has
   6,409 allocator moves, 1,704 preservation transfers, and 95 spill slots,
   but this does not distinguish avoidable transfers from ABI and split-range
   necessities. Its largest 4,768-byte frame is in a guest-program builder
   with 559 selected objects and **zero** allocator spill slots; the
   corpus-wide spill bytes are only 760. A frame-coloring proposal
   would need per-region lifetime/size attribution and a hot-frame witness.
   Neither raw move totals nor frame maximum currently justify a broad edit or
   frame rewrite. All 29,355 eligible VM object accesses already form the
   implemented address mode; its 7,025 retained value accesses are mostly
   unknown-address cases, not proof of a missed x86 fold.

## Decision

The integer-immediate experiment passed its eligibility gate but failed the
measured adoption rule: allocator transfers, spills, and frame bytes grew
despite lower instruction counts and machine text. The production change was
restored. A new immediate proposal needs allocator-cost attribution and its own
acceptance rule. The independent branch-fallthrough change is implemented. A
focused [compare-branch audit](X86_INTEGER_COMPARE_BRANCH_FUSION_INVESTIGATION.md)
justifies designing a narrow integer form next. Defer broad copy elimination,
frame coloring, and scheduling until a witness identifies avoidable cost. Compare checked native behavior, physical instructions,
machine text, and runtime on matched maintained workloads before claiming a
performance gain.
