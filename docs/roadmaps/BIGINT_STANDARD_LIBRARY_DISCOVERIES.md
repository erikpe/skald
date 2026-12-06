# BigInt Standard Library Discoveries

Actionable follow-ups found during the
[bigint roadmap](../archive/BIGINT_STANDARD_LIBRARY_ROADMAP.md). These are separate from
the implemented [library contract](../language/BIGINT.md).

## Operator-result method receivers

Found during BI02; priority: medium, language ergonomics. This is an existing
frontend restriction, not a BigInt arithmetic regression.

With `a` and `b` of type `BigInt`, `(a + b).to_i64()` and
`(-a).to_i64()` fail with `RES009: member receiver must be an object place`.
Binding the operation to `var result: BigInt = a + b;` and calling
`result.to_i64()` works. Direct factory-produced method receivers already work.
The arithmetic goldens use ordinary named results rather than requiring a
compiler change. No temporary public adapter was introduced.

The existing [operator-overloading tests](../../crates/skald-compiler/src/typeck/tests/operator_overloading.rs)
also cover this receiver rejection. Relevant owners are expression/place
resolution in `crates/skald-compiler/src/resolve/resolver/body/place.rs`,
produced-receiver type checking, and expression-temporary lifecycle lowering.

After the bigint roadmap, assess support for read-only receivers on selected
unary/binary operator results. Define the allowed receiver expressions and
full-expression ownership behavior before changing resolution; retain rejection
of mutable receivers on produced values. Cover grouping, chaining, nested
arguments, cleanup, and failure paths in focused compiler and native golden
tests, and update the class/lifecycle and alias documentation if adopted.

Exit criterion: operator-produced exact-class values can serve as read-only
method receivers with the same lifetime guarantees as other supported produced
receivers, or an explicit design decision keeps and documents the restriction.

## Profile large arithmetic before selecting an advanced algorithm

Found during BI06; priority: low, performance follow-up. The retained
[measurement report](../development/BIGINT_MEASUREMENTS.md) shows balanced
512-limb multiplication around eight milliseconds on the measured host, with
quadratic scaling consistent with the accepted schoolbook design. Copying and
negation remain flat across the measured sizes, and digit loops allocate no
partial-product objects. This is not a failure of the current roadmap contract.

If representative applications need substantially larger operands, profile
arithmetic digit loops and emitted bounds/alias/call overhead before selecting
Karatsuba, specialized squaring, or backend improvements. Compare candidates
against the retained balanced/unbalanced workload shapes with fresh paired
measurements and independent integer fixtures. Keep thresholds local until a
stable crossover is demonstrated. Owners are `std/std/bigint.ska` and, only if
profiling supports it, the compiler's ordinary indexed-access lowering. Exit
criterion: a separately scoped measured proposal with a demonstrated benefit
and an explicit complexity/maintenance tradeoff; no algorithm is preselected.

## Resolved: produced object returned directly into an optional

Found during BI05; resolved by accepting an exact-class `OptionalPayload`
projection on caller-owned `Return` storage in MIR call verification. Lowering
already initializes the wrapper as absent, constructs the object in that
payload, and publishes presence after the producer completes. Whole optional
wrappers remain invalid destinations for exact-class calls; no lowering or ABI
change was necessary.

The regression tests in
[`optional_object_results.rs`](../../crates/skald-compiler/src/mir/tests/optional_object_results.rs)
verify the destination/publication sequence and reject a malformed destination.
The [native goldens](../../tests/golden/optionals/object_results.golden.toml)
cover static, instance, free and indirect producers, constructors, grouping,
local/owning-argument cleanup, optional forwarding, absence and producer failure
under default and unoptimized MIR. Observable lifecycle counts and shared-owner
release check ownership. `BigInt.parse` now directly returns `BigInt.zero()`
and `BigInt._from_parts(...)`; its named `zero`/`result` workaround is removed.

## Resolved: optional parser result consumed in a string-array loop

Found during BI05; resolved in backend lifecycle-resource projection. Array
metadata retained for explicit elements required a default constructor solely
because some array lifecycle work was needed. Under optimized MIR the unused
constructor body was absent; under unoptimized MIR generated work could revive
unused bodies whose class cleanup helpers had not been planned.

Default helper references now follow the constructor's semantic reachability
for reachable artifact plans, and body availability for complete plans. A live
default constructor remains available; explicit elements do not require one.
Retained resource projection also includes class lifecycle dependencies from
physically present callable bodies, without promoting metadata-only lifecycle
nodes into independent resource roots. MIR reachability and array semantics
are unchanged.

[Planning tests](../../crates/skald-compiler/src/backend/planning/tests/array_defaults.rs)
cover inline/shared class elements, complete and reachable artifact policies,
retained-but-unused defaults, and cleanup-only class helper requirements.
[Native regressions](../../tests/golden/whole_world_reachability/array_lifecycle_resources.golden.toml)
check the parser loop, explicit/indexed/shared arrays, copies, destruction and
live defaults with default, unoptimized and reachability-disabled MIR.
`tests/golden/standard_bigint/decimal.ska` now loops over malformed strings;
the explicit-assertion workaround is removed without reducing grammar coverage.

## Resolved: comparison conditions mistaken for generic applications

Found during BI04; resolved in `syntax::parser::generic` lookahead. Balanced
angle brackets alone incorrectly selected a generic head across value
expressions, including the division condition's literal and logical operators.
Lookahead now probes the existing type-argument grammar in isolated parser
state, preserving focused list diagnostics, nesting limits, and generic-head
precedence for genuinely type-shaped ambiguous forms. A pending closer split
from `>>` also stops inner suffix parsing, keeping following `?`/`[]` on the
correct enclosing type.

[Syntax regressions](../../crates/skald-compiler/src/syntax/tests/generic_lookahead.rs)
cover comparison operands, grouping, calls, shifts, the original condition,
complex generic arguments, casts, arrays, diagnostic recovery and syntax-depth
limits. [Native regressions](../../tests/golden/operators/comparison_generic_heads.golden.toml)
exercise comparisons in conditions and generic arguments, short-circuit side
effects, nested applications, arrays and casts under default and unoptimized
MIR. `BigInt._divide_normalized` now uses the guarded comparison directly in
its `while` condition; the named-intermediate/early-break workaround is removed.
The residual bound still short-circuits formation of the two-digit numerator.
