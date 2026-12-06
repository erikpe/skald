# Skald Functions and Control Flow

Status: authoritative for implemented callable, binding, scope, statement,
control-flow, return, evaluation-order, and primitive-binding-reassignment
semantics, including implemented `while` loops, `break`, `continue`, and
short-circuit logical expressions with selected-path cleanup, including the
implemented call-order and lifetime boundary for produced exact-class
read-only aliases. The
[status matrix](STATUS.md) is authoritative for feature maturity, the
[grammar](GRAMMAR.md) defines accepted source syntax, and
[types and values](TYPES_AND_VALUES.md) defines expression typing.

## Callable boundary

The [modules and interoperation contract](MODULES_AND_INTEROP.md) defines the
current single-file compilation unit and top-level namespace. All top-level
declarations are known before any body is resolved, so a function may call a
later function and direct recursion is supported. Calls select a named
function, a named instance method, or a class-selected static method directly.
Accessible internal top-level functions and static methods may also form
capture-free values; calls through those values are receiverless and evaluate
the callee once before explicit arguments. The complete value boundary is in
[Capture-Free Function Values](FUNCTION_VALUES.md).

The callable rules in this document also apply to instance and static methods
where their class-owned rules permit. Initializers, copy assignment, and
copy construction and destructors use more specialized body and result
contracts owned by
[class and lifecycle semantics](CLASSES_AND_LIFECYCLE.md).

## Function declarations

A function definition has a name, an ordered parameter list, an explicit
result type, and a body. Calls to internal and external functions use the same
arity and exact-type checking. The bodyless external form, entry point, and
interoperation trust boundary are defined by
[modules and foreign interoperation](MODULES_AND_INTEROP.md).

## Parameters

Parameters are ordered bindings initialized when the callable begins. Their
binding category is separate from the declared type:

| Source category | Implemented meaning |
|---|---|
| `name: T` | A value parameter owning callee-local parameter storage. Primitive arguments are copied as values; exact-class arguments are copy-constructed for the call. |
| `ref name: T` | A call-scoped read-only alias to an eligible existing place or compatible produced exact-class object. |
| `mut ref name: T` | A call-scoped mutable alias to an eligible existing place. |

The produced-object alias rule allows an exact-class
producer to establish a hidden caller-owned place for a read-only `ref`.
`mut ref` remains restricted to an existing mutable place. Its complete source
and lifetime contract is defined by
[aliases and ownership](ALIASES_AND_OWNERSHIP.md#implemented-produced-read-only-alias-arguments).

Value parameters may use implemented primitive or exact-class types. Alias
parameters support the implemented primitive, object-view, inline-optional,
and array families only on internal callables. Aliases do not own or copy
their designated value. Their access, source-place, forwarding, overlap, and
non-escape rules are defined by
[aliases and ownership](ALIASES_AND_OWNERSHIP.md).

Parameter names must be unique within one callable. Parameters and the
callable body's outermost block occupy the same lexical scope, so an outermost
local cannot redeclare a parameter. A nested block may shadow it.

## Calls and results

A call supplies exactly one argument per parameter. Value arguments must have
the exact declared type. Alias arguments must designate a compatible place and
provide the required access, or be an accepted compatible exact-class producer
for read-only `ref`. The latter is represented as one produced HIR view; it
does not turn the expression or parameter into a storable reference value. The
complete argument list is checked even when one argument is invalid, so
independent source errors can be reported.
When an alias argument borrows a shared pointee, the caller must write
`*owner`; passing the raw shared handle instead selects an owning value and is
rejected for the alias parameter.

Functions and methods are not overloaded. The ordinary-initializer overload
set reuses these argument-binding rules, then applies its separate compile-time
applicability and specificity rules from
[classes and lifecycle](CLASSES_AND_LIFECYCLE.md#ordinary-initializer-overloads).

A primitive-returning call is an expression of its declared type. A
`unit`-returning call has no result payload. An exact-class-returning internal
call produces an object for one of the supported object initialization,
assignment, argument, or return contexts; it is not an ordinary scalar value.

Exact-class value arguments are distinct callee-owned objects. Each is
copy-constructed before the call, transferred to its value parameter, and
destroyed by the callee after its body-owned locals. Exact-class results are
completed as caller-owned objects. Detailed copy selection, result-object
lifetime, temporaries, and permitted elision are defined by
[class lifecycle semantics](CLASSES_AND_LIFECYCLE.md#owning-value-parameters).

The implemented shared-ownership profile adds non-null shared value parameters
and results without changing source evaluation order. Named
arguments and returns copy an owner; produced values transfer their existing
owner; the callee owns each shared value parameter; and the caller owns a
completed shared result. Explicitly dereferenced shared receivers and alias
arguments use hidden anchors where needed. Dereferenced checked places extend
those anchors
through their complete immediate consumer. The complete rule is owned by
[Shared Ownership and Heap Allocation](SHARED_OWNERSHIP.md#strong-owner-value-semantics).

## Produced exact-class method receivers

This section defines the implemented source-to-native behavior. An expression
that produces one exact inline class may serve
directly as the receiver of a read-only instance method. The compiler will
materialize the producer into one hidden caller-owned object place and borrow
that place as the receiver; source does not gain a reference value or an
implicit binding.

The accepted producer families are:

- exact-class construction;
- a canonical literal whose language-item type is an exact class, including a
  `Str` literal;
- an exact-class result from a direct function, static method, instance
  method, or interface call;
- an exact-class result from a selected unary or binary operator; and
- any of those forms surrounded by grouping.

Operator results use the same read-only temporary receiver rule as calls.
Write `(left + right).read()` or `(-value).read()` to select a method on the
result; ordinary operator/postfix precedence is unchanged. The selected
operator's output type must be an exact inline class. Primitive, optional,
array, and raw shared-owner outputs do not become inline object receivers.

Closed generic specialization composes mechanically with this rule. After
specialization, an exact result such as `Vec<Str>.last()` is the same ordinary
exact-class call result as a non-generic producer. The selected receiver may
call a direct or virtual method, an inherited method through its canonical
base projection, or an interface requirement authorized through a closed
generic bound. Projection never slices the hidden object, and virtual or
interface dispatch observes its exact complete-object identity and dynamic
class.

Only an ordinary read-only `fn` method is eligible. A `mut fn` method still
requires an existing mutable object place and is rejected on a produced
receiver. A produced `shared T` remains an owner and still requires explicit
`->` or `*` access; dot selection does not implicitly dereference it.

Receiver production occurs exactly once, before every explicit argument. The
producer completes directly in the hidden caller-owned storage, without a
copy made merely to obtain a receiver. Cleanup ownership is registered only
after successful completion. Later arguments then evaluate left to right and
the completed receiver remains live through all of them, the complete method
call, and securing or transferring any call result. At the enclosing full-
expression boundary, completed temporaries are destroyed in reverse
completion order after the result has been preserved for its consumer.

If receiver production terminates, no explicit argument or outer call runs
and the incomplete storage owns no cleanup. A receiver on a skipped
short-circuit path creates no storage, effect, view, or cleanup. Failure in a
later argument retains the language's existing abrupt-termination boundary
for already completed owners.

The current compiler admits the read-only produced-object field surface below,
but not temporary field writes, mutable temporary receivers, optional or array
receiver families, independently storable references, or escaping aliases. It
adds no grammar form, internal or external calling-convention rule, backend
representation, runtime service, or runtime ABI-version change. The compiler
representation is defined
by [Compiler Phases and Intermediate Representations](../compiler/PHASES_AND_IR.md#produced-exact-class-method-receiver-representation),
and the [status matrix](STATUS.md#implemented-language) records the implemented
boundary.

### Produced-object field reads

The source-visible contract for reading fields from a produced exact-class
object is implemented. Every readable field category is typed through
verified MIR and native execution: primitives, exact inline classes,
optionals, inline arrays, shared and optional-shared owners, shared arrays,
and optional boxes. The implemented slice accepts the same producer families
as the method-receiver rule,
including a class result
from structural indexing or slicing after that getter has become an ordinary
exact-class call result. Grouping and closed generic specialization do not
change eligibility.

An accepted producer establishes one hidden caller-owned, read-only root. Dot
selection may follow canonical inherited-base projections and exact inline
class fields without copying or slicing the complete produced object.
Declaring-class privacy and ordinary nearest-member lookup apply before this
temporary rule; being produced grants no additional member visibility.

The final selected field retains its ordinary type-specific meaning:

| Final field category | Consumption rule |
|---|---|
| Primitive | Load one scalar value before the produced root is destroyed. |
| Exact inline class | Retain a read-only projected subobject for an immediate method, `ref`, checked-view, copy, owning argument, assignment-source, or return-copy consumer; it is not an ordinary scalar value. |
| Primitive or exact-class optional | Copy or otherwise secure the optional value before root cleanup; a checked payload view remains bounded by its complete immediate consumer and ends first. |
| Inline array, including recursively nested arrays | Reuse ordinary indexing, slicing, read-only alias, deep-copy, argument, assignment-source, and result rules while the root keeps the selected backing reachable. |
| Shared owner or optional shared owner, including shared arrays | Secure the owner or establish its existing bounded anchor before releasing the produced root; crossing the owned edge still requires explicit `*` or `->`. |

The producer evaluates exactly once at its ordinary source position and
completes directly in the hidden root. Cleanup ownership begins only after
successful completion. The root remains live through the complete immediate
field consumer and the enclosing full expression; scalar loads, owning copies
or transfers, backing anchors, optional guards, and exact-class copies are
secured before reverse-ordered root cleanup. A skipped logical path creates no
root, a failed producer exposes no field, and later failure retains the
existing non-unwinding boundary for completed owners.

The root exposes read-only access regardless of the temporary storage's
internal initialization capability. Direct or nested field assignment,
whole-object replacement, mutable methods, and `mut ref` remain invalid.
Fields cannot escape as aliases or independently storable references. Produced
primitive, optional-container, array, and raw shared-owner expressions do not
become implicit dot roots; they retain their existing family-specific syntax
and diagnostics.

This extension adds no grammar form, source binding, reference value,
backend representation, internal or external calling-convention rule, runtime
service, or runtime ABI-version change. Resolution retains one eligible
producer, its canonical base and intermediate field projections, and the final
selected field. Type checking represents primitive reads as ordinary field
places over one read-only produced view, with no inspection binding. Exact
inline-class fields may immediately feed read-only methods, `ref`, checked
views, explicit copies, owning arguments, assignment sources, and return
copies. Optional, array, shared-owner, and optional-box fields enter their
ordinary typed copy, transfer, alias, anchor, guard, and result paths.
Lowering materializes the root once and secures every independent result or
bounded view before reverse full-expression cleanup.

## Lexical scopes and locals

A block is a lexical scope, except that a callable's outermost block shares the
parameter scope. Each nested block creates a child scope. Each `if`, `elif`,
and `else` body is a separate child scope.

A local declaration creates owning storage and requires an explicit type and
initializer. Its initializer is resolved and evaluated before the new binding
becomes visible. The local is visible from the following statement through the
end of its block.

Two bindings cannot have the same name in one scope. A nested scope may shadow
an outer binding, and the outer binding becomes visible again after the nested
scope. A local binding also shadows a same-named top-level callable at an
expression or call site. Type names continue to resolve in the top-level type
namespace rather than through local value bindings.

Leaving a block destroys successfully initialized owning class locals from
last completed initialization to first. Primitive locals require no lifetime
cleanup. Detailed destruction behavior is owned by class lifecycle semantics.

### Primitive binding reassignment

An initialized primitive `var` local or primitive value parameter is
replaceable with an exactly typed value:

```text
var count: i64 = 1;
count = count + 1;

fn advance(value: i64) -> i64 {
    value = value + 1;
    return value;
}
```

This contract applies to `i64`, `u64`, `u8`, `f64`, and `bool`. The
left-hand identifier resolves before the right-hand expression and must select
an already-declared `var` local or value parameter. Parenthesizing the complete
destination is transparent: `(count) = 2;` selects the same binding identity.
Normal lexical lookup applies, so an assignment inside a nested scope updates
the innermost visible declaration and an outer local or parameter becomes
visible again when that scope ends. Parameters are callee-local value storage;
reassignment does not mutate the caller's argument.

The right-hand expression must have exactly the binding's declared primitive
type. It is evaluated exactly once, and its value is stored only after that
evaluation succeeds. Any full-expression temporaries created while evaluating
the source are cleaned after the store under their existing lifetime rules.
Reassignment neither begins a new lifetime nor changes cleanup registration;
primitive locals remain initialized from declaration through the end of their
scope, and primitive value parameters remain initialized from callable entry
through callable exit.

Primitive binding reassignment is a statement and produces no value. Assignment
expressions, chaining, compound assignment, increment and decrement,
destructuring, local aliases, alias-parameter rebinding, and non-primitive
value-parameter rebinding are not part of this contract. Existing
primitive-field, object, shared-owner, optional, array, and array-element
assignment retain their own rules.
Initializer and copy-constructor bodies that admit only direct receiver-field
initialization do not gain local reassignment.

The parser retains an identifier or grouped identifier followed by `=` as
assignment-shaped syntax. Resolution classifies the primitive-local meaning
and preserves the selected local identity through typed HIR and verified MIR.

## Statements and blocks

The implemented general body forms are:

- local declarations;
- nested blocks;
- `if`/`elif`/`else` conditionals;
- returns;
- call statements;
- primitive binding reassignment;
- assignment-shaped class and field operations.

Assignment operation selection and initializer-body restrictions are
[class semantics](CLASSES_AND_LIFECYCLE.md#ordinary-initializer-contract).
Arbitrary expression statements are not supported. An expression
statement is valid only when its outer operation, through any grouping, is a
function or method call returning `unit`. A value-returning call cannot be
discarded.

## Conditionals

An `if` statement has one `if` arm, zero or more `elif` arms, and an optional
final `else`. Every condition must have type exactly `bool`; there is no
truthiness conversion. A conditional is a statement and does not produce a
value.

The [optional-values contract](OPTIONAL_VALUES.md#presence-tests) adds
`value is some` and `value is none` as `bool`-producing tests. They execute for
primitive and exact-class optional locals, fields, parameters, and produced
call results and
do not add optional truthiness. A presence test does not narrow the declared
type. Primitive payload use spells checked postfix unwrap `value!`; a class
payload unwrap supplies a bounded checked place to its immediate field,
method, alias, cast, type-test, or owning-copy consumer.

Conditions are evaluated in source order. Evaluation stops at the first
condition producing `true`, and only that arm executes. If no condition is
true, the `else` body executes when present; otherwise execution continues
after the conditional.

Each `if` or `elif` condition is one full expression. Its result is preserved,
and every temporary completed on its selected evaluation path is cleaned
before control enters the arm or proceeds to the next condition. No condition
temporary remains live in an arm body or after the conditional.

Each condition resolves in the scope containing the complete conditional.
Each arm body has its own child scope. A binding declared in one arm is not
visible in another arm, in a later `elif` condition, or after the conditional.

## While loops and loop exits

`while`, `break`, and `continue` are implemented. The selected
[grammar](GRAMMAR.md#while-loops-and-loop-exits) is:

```text
while (condition) {
    statements
}

break;
continue;
```

The parentheses and body block are mandatory. `while` is a statement and
produces no value. `break` is a statement, carries no value, and must end with
`;`. `continue` is likewise a value-free statement ending with `;`. Labels
and labeled exits are not part of this contract.

The condition must have type exactly `bool`; loops add no truthiness
conversion. Execution evaluates the condition before the first possible
iteration and once before every later attempted iteration. It preserves the
resulting primitive boolean, completes the condition's full-expression
cleanup, and only then enters the body for `true` or continues after the loop
for `false`. No condition temporary, checked view, optional guard, shared
temporary, or array anchor remains live during the body or after the loop.

The condition resolves in the scope containing the complete `while`
statement. The statement introduces no additional lexical scope of its own.
Its body is an ordinary child block scope, and a binding declared there is not
visible in the condition or after the loop. Each entered iteration begins a
fresh dynamic lifetime for every body-local binding. Normal body completion
destroys live owning body locals in the ordinary reverse order before the next
condition evaluation. Enclosing locals remain live across the loop and retain
assignments performed by the body.

An unlabeled `break` selects the nearest lexically enclosing loop; using it
outside a loop is an error. It cleans every live owning local in nested scopes
and the selected loop's body scope before continuing after that loop. It does
not clean a local declared before the loop. Cleanup follows the existing
inner-to-outer, reverse-declaration order. `return` continues to clean every
exited function scope, while unrecoverable panic remains non-unwinding.

An unlabeled `continue` selects the nearest lexically enclosing loop; using it
outside a loop is an error. It cleans every live owning local in nested scopes
and the selected loop's body scope, then begins the next condition test. It
does not clean enclosing locals or jump directly to the body.

For definite-return analysis, every `while` conservatively has a
condition-false fallthrough path, including `while (true)`. A non-`unit`
callable therefore cannot rely only on such a loop to satisfy its return
requirement. Later constant folding may remove an executable false edge but
does not change source acceptance or definite-return diagnostics.

The general `for (item in expression)` statement and nominal state-based
iteration protocol are implemented under their separate
[contract](ITERATION.md). The implemented [generic-range contract](RANGES.md)
adds direct `for (item in lower .. upper)` sources and ordinary explicit
`Range<T>` iterable values. Concise `..` syntax is not accepted in any other
expression position. `do while`, an unconditional `loop` form,
loop expressions, value-carrying `break`, loop `else`, and labels remain
unfrozen.

## Returns and definite return

A callable returning `unit` uses `return;` and may also fall through the end of
its body. It cannot attach a value to `return`.

A callable returning a primitive or exact-class value must use a matching
`return` value on every reachable path. Reaching the closing brace is an error.
A nested block definitely returns when its reachable execution cannot reach
that block's closing brace. A conditional definitely returns only when it has
an `else` body and every `if`, `elif`, and `else` body definitely returns.

The implemented [`std::error::panic`](ERRORS.md#frozen-panic-design) call is a non-returning
call statement. Its reachable path cannot reach the block's closing brace, so
it satisfies definite return. This special flow result does not add a general
`never` type or permit the call in expression position.

Return first evaluates and preserves its result. An exact-class result is
fully constructed or copied into its result object. Full-expression
temporaries are then destroyed in reverse completion order, followed by live
owning locals from inner scopes to outer scopes and owning value parameters in
reverse parameter order. The preserved result is transferred only after those
cleanups. Normal `while` body completion, `break`, and `continue` perform
their implemented loop cleanup. Exceptional cleanup remains exploratory. The
current abrupt-termination boundary and constraints on future exceptional
cleanup are owned by
[errors and exceptional control flow](ERRORS.md#cleanup-and-abrupt-termination).

## Evaluation order

Skald uses deterministic source order. The following includes implemented
expressions, calls, and explicit array element-list construction:

1. a unary operand is evaluated before its operator;
2. eager binary operands are evaluated exactly once from left to right;
3. `&&` evaluates its right operand only after a `true` left result, while
   `||` evaluates its right operand only after a `false` left result;
4. a field receiver place is selected before the field is read;
5. an assignment destination place is selected before its right-hand source;
6. a method receiver is selected before explicit arguments;
7. explicit function, instance-method, static-method, and constructor
   arguments are evaluated left to right; a static call's class spelling and
   a static field's class selection are not evaluated;
8. an exact-class value-argument copy completes before the next argument is
   evaluated; a produced read-only alias temporary likewise completes before
   the next argument;
9. object destination storage is selected before construction or an
   object-producing call, then the receiver and explicit arguments follow the
   ordering above;
10. under explicit array element-list construction, outer backing
    allocation succeeds before the first element expression; listed
    expressions then evaluate exactly once from left to right, each slot
    initialization completes before the next expression, and publication
    follows the final completed slot;
11. conditional conditions are evaluated in arm order, each selected condition
    is cleaned before its branch, and evaluation stops after the first true
    result;
12. a `while` condition is completed and cleaned before its branch, and each
    normal body completion or `continue` is cleaned before the next condition
    evaluation;
13. a return result is completed before its cleanup sequence begins.

Grouping does not change the order of the enclosed expression. It can affect
the limited object-materialization and elision rules, which are class lifecycle
concerns.

Each element-list expression remains part of the enclosing full expression.
Its completed temporaries survive to that existing boundary unless an ordinary
immediate-consumer rule ends them sooner. The unpublished element storage is
not a temporary and becomes part of the array only through complete
publication. The authoritative list construction and failure rules are in
[Arrays](ARRAYS.md#explicit-element-list-construction).

Indexed array construction extends this order. Its length evaluates once before
checked allocation. The element expression then evaluates once for each
increasing immutable `i64` index, directly initializes that position, advances
the dynamic prefix only after completion, and cleans the element's
non-transferred temporary epoch before the next index begins. Publication
follows only after the prefix equals the requested length. This per-element
cleanup boundary deliberately differs from a static element list's enclosing
full-expression lifetime so dynamic construction retains bounded temporary
storage. The complete rule is in
[Arrays](ARRAYS.md#indexed-array-construction).

For a produced read-only alias, the producer runs exactly once at its
argument position after any receiver and before every later argument. The
materialized caller-owned object remains live through those later effects and
the complete call, then joins ordinary reverse cleanup at the enclosing
full-expression boundary. The detailed eligibility, forwarding, failure, and
non-escape rules are owned by
[aliases and ownership](ALIASES_AND_OWNERSHIP.md#implemented-produced-read-only-alias-arguments).

Primitive binding reassignment uses item 4 without introducing
an effectful destination computation: resolution selects the binding identity,
the source evaluates once, the completed scalar is stored, and source
full-expression cleanup follows the store.

Static-field reads, destinations, and aliases use their declaration identity
directly, so selecting one adds no receiver effect. Expressions used to update
or consume the selected place retain the same ordering, short-circuiting,
loop, panic, and full-expression rules as the corresponding local or instance
place operation.

Each explicit static initializer is one ordinary full expression with these
same evaluation rules. Whole-program dependencies choose which field's full
expression runs next, so declaration order is only the deterministic tie-break
for otherwise independent fields. Every initializer publishes its completed
value and finishes post-publication temporary cleanup before the next field
activates. Program entry starts only after all fields are live; after a normal
entry return, current static values are destroyed in exact reverse activation
order while the entry result is preserved.

The frozen [object-cast profile](OBJECT_CASTS.md) evaluates its source once,
establishes any required lifetime anchor, performs a dynamic check when needed,
then supplies the checked place or shared owner to its consuming context.
Postfix calls on a cast result use explicit grouping, for example
`((Leaf) value).read()`. Cast execution does not reorder receivers or later
arguments.

The shared copy-allocation form `new T(copy source)` is one such
consuming context. It evaluates and target-checks the copy source before
allocating the destination, keeps the source and any anchor live through
exact-`T` copy construction, and secures the produced owner before
full-expression cleanup.

The panic call uses these ordinary argument rules: its one exact
`std::str::Str` value argument is evaluated and copied exactly once. An
unrecoverable failure during that production wins; after reporting starts,
the call terminates without performing remaining cleanup.

## Frozen overloaded-operator evaluation

The frozen
[interface-based operator-overloading contract](OPERATOR_OVERLOADING.md#evaluation-aliases-and-cleanup)
reuses ordinary eager-call ordering. A binary expression evaluates and secures
its left receiver once, then evaluates and secures its RHS once, binds the
protocol's read-only alias, performs one selected interface call, secures the
result, and joins reverse completion-order cleanup at the enclosing full-
expression boundary. Unary protocol operations evaluate and secure one
receiver before their call.

Produced exact-class operands use the existing caller-owned object temporary
rules. Produced primitive RHS expressions use the implemented read-only scalar
alias materialization rule. `mut ref` remains place-only. Operator
methods retain ordinary observable effects and are not implicitly pure.

This ordering is frozen but not implemented for class operators. Existing
primitive operators and calls retain their implemented behavior.

## Short-circuit logical expressions

Exact-`bool` `&&` and `||` are implemented as control-flow expressions rather
than eager scalar operations:

- `left && right` returns `false` without evaluating `right` when `left` is
  `false`;
- `left || right` returns `true` without evaluating `right` when `left` is
  `true`; and
- otherwise the right operand evaluates exactly once and supplies the result.

A skipped operand performs no call, allocation, ownership operation, optional
unwrap, cast or bounds check, panic, or cleanup. A temporary belonging only to
that operand never becomes live.

Every owning object or shared-owner temporary and hidden full-expression
anchor completed on the selected path remains live until the enclosing
full-expression boundary. A left-operand temporary therefore remains live
while an evaluated right operand runs. Completed temporaries are cleaned in
reverse completion order at the boundary.

This lifetime rule is path-dependent: an evaluated right path may own
temporaries that the skipped path does not. It does not extend a bounded
immediate-consumer construct. An inline-class optional payload view and its
presence guard end after their complete immediate consumer; a primitive unwrap
ends after copying; and an optional shared-owner unwrap secures an ordinary
owner whose resulting temporary follows the full-expression rule. Checked
object-place casts retain their existing consuming full-expression lifetime.

When a logical expression is an `if`, `elif`, or `while` condition, its
selected-path cleanup completes before either successor. Treating `&&` or `||`
as eager, cleaning one operand early, or accepting only effect-free operands
does not implement this contract. The
[status matrix](STATUS.md) records the implemented compiler boundary.

The compiler currently accepts at most 10 nested short-circuit operations on
one expression-tree path. This is an implementation resource limit rather than
a change to the evaluation rules; split a larger logical expression into
smaller statements. The exact syntax-budget behavior is documented in
[Grammar and Syntax](GRAMMAR.md#syntax-errors-and-nesting).

## Unsupported control flow and callability

General `for-in` iteration is implemented under the separate
[General Iteration](ITERATION.md) contract. Other loop forms, broader iterator
protocols, closures, and lambda literals are neither implemented nor frozen.
Capture-free function values and calls through
function-typed expressions are implemented under the separate
[Capture-Free Function Values](FUNCTION_VALUES.md) contract. No semantics for
open callability features should be inferred from legacy examples.

## Implementation boundary

The source semantics above do not require a particular control-flow graph,
intermediate representation, block numbering, hidden result argument, frame
layout, register assignment, symbol spelling, or calling convention. Those are
compiler, backend, runtime, and interoperability concerns. An implementation
may choose different internal structures while preserving scope, ordering,
result, and cleanup behavior.
