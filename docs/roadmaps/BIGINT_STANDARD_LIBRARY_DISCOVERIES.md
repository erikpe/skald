# BigInt Standard Library Discoveries

Actionable follow-ups found during the
[bigint roadmap](BIGINT_STANDARD_LIBRARY_ROADMAP.md). These do not expand its
current implementation scope.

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
