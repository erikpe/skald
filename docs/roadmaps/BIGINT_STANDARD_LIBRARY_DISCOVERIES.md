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

## Produced object returned directly into an optional

Found during BI05; priority: high, compiler correctness. A direct object-returning
call in a function returning that object's optional type panics during preliminary
MIR verification, rather than producing a diagnostic or valid optional lifting:

```ska
class Value {
    number: i64;
    init(number: i64) { self.number = number; }
    static fn make() -> Value { return Value(1); }
    static fn maybe() -> Value? { return Value.make(); }
}
fn main() -> i64 {
    var result: Value = Value.maybe()!;
    return result.number;
}
```

The verifier reports that the object-returning call needs complete destination
storage. Binding the produced value to an exact local and returning that local
works. `BigInt.parse` uses explicit `zero` and `result` locals for this reason;
keep them during this roadmap. They are ordinary named publication values, not
new public adapters. After the roadmap, review optional return destination
selection in `crates/skald-compiler/src/mir/lower/` and its verifier contract.
Test fresh constructors, static/instance calls, grouping, owning lifetimes,
cleanup, and optional absence before changing lowering. Exit criterion: the
reproducer executes without a compiler panic and retains/destroys owners
correctly.

## Optional parser result consumed in a string-array loop

Found during BI05; priority: high, compiler backend/reachability correctness.
This valid source fails with `native pipeline planning failed: low-level
planning invariant: AbsentBody` under the default optimization profile:

```ska
from std::bigint import BigInt;
from std::str import Str;
from std::test import assert_true;
fn main() -> i64 {
    var inputs: Str[] = Str[]{""};
    for (index in 0 .. (i64) inputs.len()) {
        assert_true(BigInt.parse(inputs[index]) is none);
    }
    return 0;
}
```

Direct malformed-input assertions compile and preserve the intended conversion
coverage; `decimal.ska` uses those assertions. After the roadmap, isolate the
missing body and its reachability/native-planning provenance in
`crates/skald-compiler/src/passes/` and `crates/skald-compiler/src/backend/`.
Compare default and unoptimized MIR before selecting a fix; do not assume the
array, optional, or parser itself is the root cause. Exit criterion: this valid
program compiles and executes with both optimization profiles, with regression
tests for any affected metadata/body retention boundary.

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
