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

## Comparison conditions mistaken for generic applications

Found during BI04; priority: medium, frontend parsing. A valid scalar comparison
condition can be mistaken for an explicit generic application when a later `>`
is immediately followed by a parenthesized expression. Minimal reproducer:

```ska
fn main() -> i64 {
    var residual: u64 = 0u;
    var estimate: u64 = 1u;
    var data: shared u64[] = new u64[](2u);
    while (residual < 0x100000000u && estimate * data->[0] > (residual << 32u) + data->[1]) {
        break;
    }
    return 0;
}
```

This produces `PAR002: expected a generic type argument` at the first literal.
The division implementation instead gives the guarded intermediate a name and
uses an early break inside the residual-bounded loop, making overflow reasoning
clearer as well. No parser change or public adapter is required for division.

After the bigint roadmap, review expression-parser generic-application lookahead
in `crates/skald-compiler/src/parse/` and its handling of nested grouping and
boolean/comparison operators. Preserve accepted explicit generic applications
and cast syntax. Add positive comparison-condition and generic-call regression
cases before changing disambiguation; evaluate diagnostic behavior on malformed
inputs as well. Exit criterion: this valid condition parses as comparisons
without requiring statement restructuring, with existing generic syntax intact.
