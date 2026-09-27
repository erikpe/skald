# x86 Integer Compare-to-Branch Fusion Investigation

Status: archived eligibility audit at `1df286a1`; the [frozen design](X86_INTEGER_COMPARE_BRANCH_FUSION_DESIGN_PROPOSAL.md) and [completed roadmap](X86_INTEGER_COMPARE_BRANCH_FUSION_ROADMAP.md) delivered the measured subset.
Baseline: committed `1df286a1`, Rust 1.97.1, x86-64 SysV, `golden` profile.

## Finding

At the assessment baseline, selected integer comparisons produced a boolean value. Its physical
recipe emits `cmp; setcc`; a later selected `Branch` emits `cmp bool, 0; jne;
jmp`. Directly branching on the first comparison could remove boolean
materialization and retesting. This is an x86 selection and verification change,
not an assembly-text substitution: the result may have other uses, and flags
cannot be carried across an arbitrary selected instruction or allocation edit.

A temporary analysis-only probe traversed verified lower-LIR values and all
uses (including inputs, operations, terminators, and edge arguments) while
running the maintained eight-case
[`immediate_eligibility` corpus](../../crates/skald-compiler/examples/immediate_eligibility.rs).
It counted a strict structural opportunity when a `Compare` is the final
lower operation in the same block as a `Branch` and its result has exactly one
use, then classified operand types. Only `i64`, `u64`, and `u8` form the proposed
first subset. The probe and its example marker were
restored after capture; no exploratory compiler code is retained. The cases
share standard-library callables, so row counts cannot be added as independent
program-wide opportunities.

| Case | All lower branches | Branches on non-float compare | Strict numeric integer candidates | Strict address-equality candidates | Same-block compare not last | Compare in another block |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `u64_while` | 2 | 2 | 2 | 0 | 0 | 0 |
| `u8_range` | 3 | 3 | 3 | 0 | 0 | 0 |
| `scalar_calls`, trace omitted | 218 | 186 | 104 | 44 | 38 | 0 |
| `scalar_calls`, trace enabled | 218 | 186 | 104 | 44 | 38 | 0 |
| `representative_pilot` | 6 | 6 | 5 | 0 | 1 | 0 |
| `growth` | 91 | 83 | 49 | 20 | 14 | 0 |
| `primitive_operator_profile` | 377 | 260 | 117 | 57 | 86 | 0 |
| `vm_benchmark/cases/modules` | 3,684 | 3,223 | 1,298 | 1,068 | 849 | 7 |

Every last-operation non-floating comparison in this corpus had exactly one
use. The VM also had one strict boolean comparison; five branches on floating
comparisons are outside this audit's first candidate. The earlier 2,421 VM
`cmp/test; setcc; retest; branch` assembly patterns were an upper-bound
observation, not an eligibility count. The strict numeric count is 1,298;
address equality accounts for another 1,068. None of these counts predicts
runtime benefit or proves that a transformed selected graph will pass all
independent checks.

## Ownership and safety boundary

The first candidate should cover only same-block, last-operation, one-use
`i64`/`u64`/`u8` comparisons feeding an ordinary `Branch`. Keep `CheckBranch`,
floating comparisons, address equality, nonterminal comparisons, cross-block
values, and booleans with any additional use on the existing path. In
particular, selected numeric correction verification recognizes materialized
comparison definitions in its guard proofs; that proof machinery must not be
silently bypassed by a blanket replacement of `Branch` or `IntegerCompare`.

A selected terminal compare-branch form would consume the two integer operands
and retain the predicate, signedness, lower origin, and two ordered successors.
Its atomic recipe can compare and jump while flags are live. Selected
verification must derive the legal condition and prove the exact lower
compare/branch association and omitted boolean; allocation must see the two
inputs and flag clobber; independent physical verification must check the
concrete compare and both edges. Forwarding blocks for edge arguments,
trace/failure ordering, and the ordinary materialized-boolean path remain
intact. A physical or rendered-text peephole would lose the needed one-use and
provenance proof.

## Outcome

The [completed roadmap](X86_INTEGER_COMPARE_BRANCH_FUSION_ROADMAP.md) retains
the checked numeric subset after [paired adoption evidence](../../tests/measurements/low_level_compiler/compare_branch_cb05_058bd48c/README.md).
These historical counts motivated the experiment; its measured result, not the
static opportunity count, supports adoption. Address equality and broader
combining remain outside this delivery.
