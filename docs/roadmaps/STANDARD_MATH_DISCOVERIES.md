# Standard Math Discoveries

Status: deferred follow-up after the standard math implementation roadmap.
Evidence baselines are recorded per finding.
The [delivery roadmap](STANDARD_MATH_ROADMAP.md) remains the active scope.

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

Evidence baseline: `f53b9c2a` plus the uncommitted rounding implementation.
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
