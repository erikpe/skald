# Standard Math Discoveries

Status: actionable follow-up; standard math delivery is complete.
Evidence baselines are recorded per finding.
The [completed delivery roadmap](../archive/STANDARD_MATH_ROADMAP.md) records the delivered
contract. These candidates require their own measured implementation boundaries.

## Checked word selection

Evidence baseline: `f53b9c2a` (committed sign/selection implementation).

Priority: medium; implement after math delivery, with measured target evidence.
Likely owners: MIR primitive modeling/lowering, shared LIR publication, x86 selected
and physical verification, and owner-local tests.

The shared `bits_select` builder expresses an eager `u64` selection using a
boolean-to-integer conversion, a wrapping mask, complement, two ANDs and an OR.
This preserves NaN payloads and works through existing checked primitives. It is
used repeatedly by sign/selection and representation operations. The six-operation
dynamic `selection_probe.ska` function currently emits 317 textual instructions
in both MIR profiles, including its frame/transfer instructions. This is code-size
evidence, not a timing result or attribution of every instruction to selection.

Reproduce using the [math golden probe instructions](../../tests/golden/standard_math/README.md).
A later checked `u64` select operation could retain the intent in MIR/LIR and
permit a target conditional move instead of recovering masked selection patterns.
Keep both alternatives already evaluated: this must not speculate operands across
failures, calls, cleanup or static activation. Require independent type/result,
flag-lifetime, placement and physical checks; preserve exact bits and both profiles.

Bound the follow-up to word selection and its complete checked native path.
Compare the existing implementation with dynamic chains and mixed kernels before
adoption; include total comparison, navigation and both NaN selection policies.
The math roadmap's emitted-code/performance task can supply further measurements,
but this broader compiler change is not required for sign/selection correctness.

## Proven internal shift bounds

Evidence baseline: `9cadd5ca` (committed rounding implementation).
Priority: medium; implement after math delivery.
Likely owners: MIR shift-range proof/discharge, shared LIR checked-operation
publication and independent verification; target lowering only where needed.

Rounding reuses the standard checked-shift protocol, with constant count 52 and
a dynamic count masked by 63. Both counts are in range for every input encoding.
The six-operation `rounding_probe.ska` nevertheless retains twelve unreachable
shift-range panic paths in each MIR profile. This is emitted-code evidence of
conservative checks, not an observable numerical-domain failure or a timing result.
Standard checked lowering also requires carriers and surrounding scalar preservation
across these internal control-flow diamonds.

A bounded follow-up should prove constant/low-mask count ranges through the actual
secured carriers and remove redundant checks using the existing checked-operation
proof path. Keep independent MIR/LIR verification; do not exempt math identities,
change source shift semantics, or introduce unchecked operations by source spelling.
Retain negative tests for unknown/out-of-range counts and corrupted proofs, plus
nested operand order, managed cleanup, static activation and both MIR profiles.
Measure checks, carriers/frame traffic and timings before adopting wider changes.

Additional evidence (2026-12-09; baseline `3a1bff50` plus uncommitted integer
power): the ordinary `powi` loop shifts its unsigned magnitude by the literal
count one. Its body nevertheless retains one unreachable "shift count out of
range" panic path in both MIR profiles. This is another instance of the same
proof opportunity, not a reason to add an unchecked math helper or change source
shift semantics. Include this loop in the bounded constant-count follow-up and
retain its exact sequence/exponent-extreme tests.

## Shared integer leading-bit operations

Evidence baseline: `8fd9da51` for existing integer/string implementations;
binary decomposition committed in `dd69e48b`.
Priority: low; design after math delivery.
Likely owners: `std::u64`, scalar intrinsic validation/lowering, checked native
instruction selection/verification, and owner-local tests.

`std::math::split_exponent` normalizes a subnormal significand with six bounded
compare/shift steps. Existing `BigInt.bit_length` in `std/std/bigint.ska` and
`BigUnsigned.bit_length` in `std/std/str/parse_f64.ska` each count a leading limb's
bits with a repeated right-shift loop. These are three source implementations of
finding a word's leading bit. They are correct today, but there is no shared
word-level operation to express the intent or qualify its target mapping once.

A later general-purpose leading-zero/bit-length API could replace these word
scans while leaving each caller's normalization and multi-limb logic intact.
Settle the public name, result type, zero behavior and primitive-width policy
before implementation; do not introduce a math-only unchecked helper or expose
an instruction's undefined zero case. Any native path must support the baseline
CPU without assuming LZCNT, and retain the complete typed/verified lowering path.

Bound the first change to the shared word operation and these existing callers.
Test zero, every leading-bit transition, both width extremes and malformed native
products. Replay parsing/big-integer behavior and exact decomposition/recomposition
in both profiles. Measure code size and runtime before claiming an improvement;
this finding records duplication and an ownership opportunity, not a timing result.

## Primitive loop and frame traffic

Evidence baseline: `8401f7c9`, captured 2026-12-10; see the
[retained scalar math measurements](../../tests/measurements/standard_math/efficiency_8401f7c9/README.md).
Priority: medium; investigate after math delivery.
Likely owners: MIR scalar/carrier promotion, LIR storage planning and checked
register-allocation/transfer verification.

The dynamic generator/checksum baseline contains no math calls or allocations,
yet emits 48 instructions and 24 explicit stack operands versus C's 23 and zero;
it measures about 2.8 times C across the retained inputs/captures. The call-free
cheap-operation loop retains 30 stack operands and checked word selection, and
measures about 3.1 times C. This is general scalar-loop evidence, not a reason to
change math semantics. Counts include frame/transfer code and are static, not
executed memory-access totals; timings do not isolate each cost.

Bound a later investigation to promoting demonstrably unaliased primitive loop
carriers and avoiding redundant scalar transfers. Inspect MIR, storage plans,
register lifetimes and physical transfers before selecting an optimization.
Preserve aliasing, call clobbers, failure/cleanup order, static activation and
loop backedge verification; retain negative alias/control cases and both MIR
profiles. Compare the same baseline, dependent chain and mixed kernels before
claiming a speedup. Do not introduce math-specific storage exemptions or a broad
inliner as a prerequisite.

The same capture strengthens the existing shift-proof finding: `powi` has 84
instructions, 31 explicit stack operands and an unreachable shift-range panic
path, versus the strict C helper's 21 instructions, zero stack operands and zero
calls. The small negative-exponent workload measures 5.28–5.45 times C. Ordinary
call/loop/carrier work contributes alongside the redundant check; these timings
do not isolate the check's cost. Keep the specified reciprocal-first arithmetic
sequence while addressing general carrier and shift-proof ownership.

## Trivial inline result cleanup

Evidence baseline: `8401f7c9`, same retained scalar math captures.
Priority: medium; investigate after math delivery.
Likely owners: class destruction/triviality analysis, MIR cleanup planning and
checked call/ownership lowering.

A loop consuming `SinCos` calls the ordinary `sin_cos` body and an empty inline
class finalizer on each iteration. The callee also calls the ordinary constructor;
Skald's destination result ABI differs from C's register pair return. The pair
loop measures 1.46–1.60 times C, while transitive inspection and an independently
controlled allocation counter establish zero Skald heap allocation. Ordinary
cleanup/constructor/transfer costs remain visible even for two primitive fields.

Bound the first follow-up to proving and suppressing trivial inline destruction
through normal checked cleanup ownership. Require recursive field/triviality
proofs and negative tests for custom finalizers, managed/nested fields, optional
values, early returns and failures. Preserve value lifetimes, evaluation order
and both MIR profiles. Measure call sites, code bytes and the retained pair loop
before adoption. Constructor inlining and aggregate ABI redesign are separate
questions; neither should be smuggled into a math-only special case.
