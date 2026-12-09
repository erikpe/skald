# Capture-Free Function Values

Status: implemented contract. Syntax, canonical closed type identity, eligible
callable-reference resolution, stored/callable HIR, indirect-call type
checking, verified target-independent MIR, conservative whole-program effects,
and x86-64 native realization are implemented. The
[status matrix](STATUS.md) is authoritative for availability, and the
[implemented grammar](GRAMMAR.md) is the exact accepted source shape. Function
references can be inspected in resolved, HIR, preliminary MIR, and final MIR
compiler output. The compiler supports the frozen storage, copying,
assignment, internal value parameter/result positions, and indirect calls
through every ordinary argument/result family. Exact internal callable
addresses and receiverless calls execute natively through the ordinary ABI.
The [implementation roadmap](../archive/FUNCTION_VALUES_ROADMAP.md) records
the completed rollout and conformance work.

This contract adds non-null, capture-free function values to Skald. A function
value names one exact internal top-level function or static method and carries
no receiver or captured environment. It can be stored, copied, transported,
returned, and called through the same internal argument, result, ownership,
and cleanup rules as a direct call.

## Function types

The frozen recursive type syntax is:

```text
function-type           = "fn" "(" [function-type-parameter
                          {"," function-type-parameter}] ")"
                          "->" storage-type
function-type-parameter = storage-type
                        | "ref" storage-type
                        | "mut" "ref" storage-type
```

Parameter names do not occur in a function type. Parameter mode, parameter
type, order, arity, and result type all participate in exact type identity:

```ska
fn() -> unit
fn(i64, f64) -> bool
fn(ref Item, mut ref Counter) -> unit
fn(fn(i64) -> bool, i64) -> bool
fn(i64) -> fn(bool) -> unit
```

Function types are invariant. There is no parameter contravariance, result
covariance, mode adaptation, currying, argument omission, implicit receiver
binding, or generated wrapper. Grouping, import spelling, source spans, and
optional shorthand do not create different identities.

A function may return an array or optional value, but the implemented contract
does not admit a function value as an array element or optional payload:

```text
fn() -> i64[]       supported
fn() -> i64?        supported
(fn() -> i64)[]     excluded
(fn() -> i64)?      excluded
```

## Forming values and access

A value may be formed from an accessible internal top-level function or an
accessible static method on an ordinary class or closed generic-class
specialization:

```ska
var parse: fn(Str) -> i64 = parse_value;
var imported: fn(i64) -> bool = util::accept;
var ordinary: fn(i64) -> i64 = Math.increment;
var specialized: fn(i64) -> i64 = Identity<i64>.apply;
```

The current compiler resolves all four forms to an exact target and signature
and records the target as address-taken. Generic function signatures are closed recursively, so different
specializations retain different method targets even when they share one
canonical function type. References and indirect calls retain those exact
identities through verified MIR and native x86-64 execution.

The source name selects one exact callable identity and its canonical
signature. An expected function type validates that selection but does not
perform overload selection or adaptation.

Visibility is checked when the reference is formed. A private static method
may be captured only where it is nameable; a validly formed value can then be
passed or returned and called without repeating member-name access checks.
Module qualification and imports retain their ordinary lookup rules.

Instance, virtual, and interface method selections are not values. Neither are
initializers, copy/assignment/destruction members, generated lifecycle bodies,
external declarations, intrinsics, raw generic templates, or unclosed static
methods.

Lexical value lookup shadows a same-named top-level function. A direct named
call remains direct when no value binding shadows its callee name:

```ska
fn transform(value: i64) -> i64 { return value; }

fn apply(transform: fn(i64) -> i64, value: i64) -> i64 {
    return transform(value); // indirect call through the parameter
}
```

## Storage and lifecycle

A function value is an always-valid trivial scalar. It supports explicitly
initialized locals and reassignment, value parameters and results, instance
fields, explicitly initialized static fields, synthesized field copying and
assignment, and contextual generic storage.

Copying duplicates only the callable reference. There is no allocation,
capture environment, owner retain/release, copy constructor, destructor, or
runtime-managed resource. Ordinary locals and fields retain their existing
definite-initialization rules. A function-valued static must have an explicit
initializer because zero is not a valid function value:

```ska
class Hooks {
    static valid: fn() -> unit = default_hook;
    static invalid: fn() -> unit; // rejected
}
```

Function-valued fields add no destruction step. Explicit object-copy syntax
does not apply to function values. `ref` and `mut ref` parameters cannot alias
the variable slot holding a function value in the current contract.

## Internal callable composition

Function values may cross every internal callable family as ordinary value
parameters or results: top-level and static functions, initializers, instance
methods, virtual overrides, interface requirements and implementations, and
closed generic-class members. Override and conformance checking require exact
canonical function types.

The referenced function's own signature may use every supported internal
parameter and result family, including aliases, inline objects, arrays,
optionals, shared owners, aggregate caller-owned results, and another function
value. Indirect calls reuse those established ownership and result rules; they
do not define a primitive-only callback ABI.

## Indirect calls and evaluation

Every function-typed expression is callable with ordinary argument syntax:

```ska
callback(value)
holder.callback(value)
Hooks.callback(value)
choose_callback()(value)
factory.produce().callback(value)
```

The compiler now resolves and completely type-checks these forms. Calls
through declaration names remain direct; calls through bindings, fields,
static fields, returned values, and produced-object field chains become
explicit receiverless indirect-call HIR.

The callee expression evaluates exactly once before explicit arguments. Its
value is secured in compiler-owned temporary storage; arguments then evaluate
exactly once from left to right. The call runs only after the callee and all
arguments complete successfully. Results are secured or transferred before
full-expression cleanup under the same rules as the corresponding direct
call.

If callee evaluation terminates, no argument runs. If an argument terminates,
the indirect call does not run. The existing non-unwinding abrupt-termination
boundary remains unchanged.

Cast precedence is deliberately unchanged. `(f)(argument)` remains an
object-cast candidate rather than grouped callable syntax; unambiguous forms
such as `f(argument)` and other postfix chains are available.

## Closed generic composition

Function types may contain class type parameters in parameter or result
positions. Specialization substitutes the complete structural signature and
interns one closed function type before ordinary class type checking. A static
method reference inside a template becomes an exact callable reference only
while specializing that body.

Function types may also be explicit closed generic arguments. They satisfy
ordinary stored-scalar, value parameter/result, copying, assignment, and
destruction requirements. They do not satisfy requirements for optional
payloads, array elements, shared targets, or alias targets in the initial
feature.

Separate closed class specializations retain separate static-method target
identities even when their substituted signatures share one function type.
Generic top-level functions, method-level type parameters, and runtime generic
callable identities remain excluded.

## Deliberate exclusions

The implemented capture-free contract excludes:

- lambdas, nested functions, captures, closures, and capture inference;
- bound or unbound instance methods and virtual/interface method values;
- nullable function values, null literals, optional function values, and
  arrays of function values;
- `shared` function values and callback-slot aliases;
- casts, equality, ordering, hashing, formatting, reflection, serialization,
  and byte conversion involving function values;
- external, intrinsic, runtime, initializer, lifecycle, and generated-body
  references;
- source-visible calling conventions, raw addresses, C callbacks, and stable
  separate-compilation ABI; and
- any promise that future closures use the same representation or implicitly
  convert to capture-free function values.

The target-independent and x86-64 realization is frozen in the
[compiler contract](../compiler/FUNCTION_VALUES.md). The complete decision
record is preserved in the
[archived design proposal](../archive/FUNCTION_VALUES_DESIGN_PROPOSAL.md).

Canonical ordinary math/bit wrappers (`std::math::abs`, `std::f64::to_bits`,
`std::f64::from_bits`, `std::math::sqrt`, `std::math::fma`, `std::math::rem_trunc`,
`std::math::remainder_nearest`, `std::math::scale_pow2`), the pure math sign/selection and
rounding/fract functions, and the
`std::f64` classification/sign, navigation and
total-comparison functions remain valid function-value targets. Their certified direct
calls may normalize to primitive operations, while function references retain the
ordinary callable identity/body and indirect ABI. Intrinsic declarations themselves
remain excluded, and changing a wrapper body does not bypass its effects.
`std::math::clamp` is also addressable, with ordinary direct/indirect calls and
its bound-validation panic effects retained.

`std::math::split_exponent` also supports `fn(f64) -> std::math::ExponentParts`
through ordinary inline result destinations. Its source body remains an ordinary
call; no aggregate intrinsic or foreign output-pointer ABI is involved.

The complete exponential/logarithmic family (`exp`, `exp2`, `exp_m1`, `ln`, `log2`,
`log10`, `ln_1p`) supports `fn(f64) -> f64`. Certified direct forwarding uses one
checked runtime call; function values execute the ordinary wrapper body. Changed
canonical bodies keep their source effects in both forms.

`std::math::cbrt` supports `fn(f64) -> f64`; `hypot` and floating `pow` support
`fn(f64, f64) -> f64`. Both direct and function-value calls preserve the specified
special-case ordering. Only unchanged canonical forwarders bypass public bodies.

`std::math::sin`, `cos`, `tan`, `to_radians` and `to_degrees` support
`fn(f64) -> f64`; `sin_cos` supports `fn(f64) -> std::math::SinCos` through ordinary
inline result destinations. Scalar trig forwarders can bypass unchanged public
bodies. The paired function and conversion compositions keep ordinary bodies and
calls, preserving custom wrapper/helper effects and single argument evaluation.

`std::math::asin`, `acos` and `atan` support `fn(f64) -> f64`; `atan2` supports
`fn(f64, f64) -> f64`, with y evaluated before x. Both forms retain the domains,
principal ranges and signed branch cuts in the [angular contract](MATH.md#trigonometry-inverse-functions-and-angle-units).
Only unchanged canonical forwarding bodies bypass public calls; modified bodies
retain their effects in direct and function-value calls.

The complete hyperbolic family (`sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`)
supports `fn(f64) -> f64`. Both call forms preserve the [hyperbolic numerical
contract](MATH.md#hyperbolic-and-error-functions), including signed zeros,
infinities, poles and domain NaNs. Certified direct calls bypass only unchanged
public forwarding bodies; modified bodies retain their source effects.

`std::math::erf` and `erfc` each support `fn(f64) -> f64`. Both call forms preserve
the [error-function contract](MATH.md#hyperbolic-and-error-functions), including
independent complementary-tail evaluation and specified endpoint/zero signs.
Only unchanged canonical forwarding bodies bypass public calls; modified bodies
retain their source effects.

`std::math::powi` supports `fn(f64, i64) -> f64`. Both call forms preserve the
[specified binary64 sequence](MATH.md#exponentials-logarithms-and-real-powers),
including reciprocal-before-squaring and the full-width exponent. It keeps an
ordinary source body; source replacements retain their effects and result.
