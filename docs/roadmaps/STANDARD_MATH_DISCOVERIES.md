# Standard Math Discoveries

Status: deferred follow-up after the standard math implementation roadmap.
Evidence baseline: `937338dd` plus the uncommitted sign/selection implementation.
The [delivery roadmap](STANDARD_MATH_ROADMAP.md) remains the active scope.

## Checked word selection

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
