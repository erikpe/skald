# BigInt Standard Library Discoveries

Resolved compiler findings from the
[bigint roadmap](BIGINT_STANDARD_LIBRARY_ROADMAP.md), retained as a historical
record. The implemented behavior belongs to the
[library contract](../language/BIGINT.md) and linked language/compiler guides.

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

## Resolved: operator-result method receivers

Found during BI02; resolved by admitting unary/binary expressions to the
existing produced-receiver resolver path when their selected output is an
exact inline class. Existing type checking erases the selected operator to an
ordinary producer call and grants read-only access. Existing MIR temporary
ownership, result securing, reverse cleanup and native ABI apply unchanged.
Mutable methods remain rejected; primitive, optional and array outputs do not
become inline receivers, and shared owners still require explicit dereference.
Failed or context-dependent operator selections retain resolution diagnostics.

[Compiler regressions](../../crates/skald-compiler/src/typeck/tests/operator_overloading/produced_results.rs)
cover output selection, inheritance/virtual projection, grouping, chaining and
carrier rejection. [Native receiver regressions](../../tests/golden/produced_receivers/operator_results.golden.toml)
check evaluation order, absence of receiver copies, shared-resource ownership,
reverse cleanup, skipped paths, returned values and producer/argument failure.
[Bigint regressions](../../tests/golden/standard_bigint/operator_receivers.ska)
exercise direct arithmetic methods and chained results under both optimization
profiles. Single-use named bindings in arithmetic tests have been simplified;
locals still used for multiple assertions or ownership checks remain intentional.
The living bigint guide no longer requires named operator results.
