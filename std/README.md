# Standard Library

This directory contains the installed Skald standard-library source. The
canonical `std::str::Str` module provides the frozen byte-string descriptor,
safe byte-copying construction, checked observation and slicing, ASCII
whitespace stripping, independent array conversion, read-only structural byte
indexing and omitted-bound descriptor slicing, byte equality against generic
objects, concatenation, and
canonical formatting plus optional parsing for every primitive type. Its
integer methods delegate to type-named helpers in
`std::str::format_integer` and `std::str::parse_integer`; the descriptor keeps
no decimal integer algorithm of its own. Its `to_f64` facade recognizes
special values with ordinary string equality and
delegates finite conversion to `std::str::parse_f64`; `from_f64` similarly
keeps special spellings in the facade and delegates finite formatting to
`std::str::format_f64`. The exact standard-stream and primitive-line-output
APIs are implemented in Skald, with no scalar runtime observation surface.

The type-named `std::i64`, `std::u64`, `std::u8`, `std::f64`, and `std::bool`
modules provide explicit `BoxI64`, `BoxU64`, `BoxU8`, `BoxF64`, and `BoxBool`
classes. Every box exposes its exact primitive payload as one public final
`value` field and implements ordinary `Equatable` and `Hashable` interfaces.
The field is directly readable without a getter; replacing a complete mutable
box value remains valid. Integer and boolean boxes use exact primitive
equality; `BoxF64` uses exact binary representation. Each class XORs its `u64`
representation with a distinct fixed domain before `std::hash::mix_u64`, so
same-looking values in different primitive domains do not start from the same
mixer input. Boxing is explicit and adds no compiler or runtime machinery.

The `std::f64` module additionally provides exact `to_bits(f64) -> u64` and
`from_bits(u64) -> f64` value reinterpretation. Its public functions are
ordinary Skald wrappers over two private compiler intrinsics. Typed HIR,
verified MIR, and x86-64 lowering preserve every binary64 bit inline; the
module adds no foreign call or runtime ABI surface. Its inline `BoxF64` class
implements `Equatable` and `Hashable` using the exact binary representation:
signed zeroes and distinct NaN payloads remain distinct, while identical bit
patterns compare equal. Its hash code domain-separates those bits and passes
them through `std::hash::mix_u64` for well-distributed output.

The `std::hash` module provides `mix_u64`, a deterministic SplitMix64 finalizer
over one complete `u64`. Primitive box classes apply their own fixed domain
separation before calling this shared mixer. It is an ordinary
non-cryptographic library function and introduces no runtime or compiler
support.

The `std::io` module has an implemented
[whole-stream source contract](../docs/language/IO.md) and a separate
[compiler/runtime contract](../docs/compiler/IO.md). Its five private
byte-array declarations, compiler HIR/MIR, and x86-64 lowering are implemented,
and runtime ABI version 9 provides independently tested host byte operations.
All nine public functions are ordinary Skald library code over those private
`u8[]` intrinsics and the canonical primitive `Str` conversions. Reads own
geometric buffering, EOF loops, exact-length trimming, normal file close, and
the existing final `Str.from_bytes` copy. The exact conversion surface and text
contract are documented in
[Skald Strings](../docs/language/STRINGS.md#frozen-primitive-textual-conversions)
and its completed rollout is recorded in the archived
[primitive string conversions roadmap](../docs/archive/PRIMITIVE_STRING_CONVERSIONS_ROADMAP.md).

The `std::process` module has an implemented
[process-argument contract](../docs/language/PROCESS.md). Its `args()` function
composes existing `std::io`, raw-byte strings, arrays, loops, and modules to
read the Linux invocation vector. It introduces no compiler intrinsic,
entry-function parameter, static cache, or runtime ABI addition.

The dependency-free `std::lang` module provides the foundational `Equatable`
and `Hashable` interfaces. Equality accepts a read-only `Obj` view so an
implementation can return `false` for values outside its equality domain;
hashing returns one `u64`. Both declarations are ordinary explicitly imported
library interfaces without implicit prelude behavior or compiler machinery.

The dependency-free `std::iter` module provides the canonical generic
`Iterable<Item, State>` interface. Resolution validates its exact public
template and requirement identities when the canonical module is requested.
General `for-in` syntax supplies implicit `std::iter` dependency evidence.
Resolution selects exact nominal applications, including frozen generic
bounds, and the structured HIR lowers through ordinary calls and cyclic MIR.

The `std::range` module imports the foundational iteration and ordering
protocols, provides canonical `Successor<Output>`, and implements ordinary
half-open ascending `Range<T> implements Iterable<T, T>`. Resolution validates
their exact identities when explicitly reachable. Exact classes implement
ordering and successor ordinarily; definition-site generic bound calls over
`u8`, `u64`, and `i64` use compiler-provided static evidence without creating
primitive interface objects or runtime support. Concise range syntax is not
installed yet.

The implemented [operator-overloading contract](../docs/language/OPERATOR_OVERLOADING.md)
assigns the dependency-free `std::ops` module one complete canonical bundle of
generic arithmetic, bitwise, shift, typed-equality, and direct-ordering
interfaces. Ordinary explicit protocol imports or direct entry selection make
it reachable; operator punctuation creates no dependency. Classes can already
use the declarations through ordinary claims, bounds, interface types, and
manual method calls. The complete non-generic punctuation surface selects
eligible class applications when the module is already reachable and erases
them to ordinary interface calls, including ordinary receiver carriers,
result ownership, dispatch, evaluation, cleanup, effects, and target
retention. Definition-site generic selection closes to ordinary class-witness
dispatch or one of the sixty exact compiler-owned primitive evidence cells.
The feature adds no runtime service, primitive object conformance, or ABI
surface.

The `std::vec` module provides the implemented generic
[`Vec<T>` vector](../docs/language/VECTORS.md). It owns independent `T?[]`
capacity storage and infers its element lifecycle requirements from ordinary
method operations. Heterogeneous shared-object code uses `Vec<shared Obj>`.
The vector provides checked requested capacity and geometric growth, positive
and negative indexing through compatibility methods and structural brackets,
independent logical-length slices, equal-length snapshot slice replacement,
push, pop, last, replacement, clear, and ordinary allocation-free-state
`Iterable<T, u64>` traversal without Vec-specific compiler or runtime
machinery. Capacity counts above `i64::MAX` fail before backing allocation.

The `std::map` module provides a generic `Map<K, V>` whose keys implement both
`Equatable` and `Hashable`. It uses power-of-two open-addressed storage, cached
hashes, linear probing, tombstones, and geometric growth. The map supports
membership testing, checked lookup, insertion and replacement, removal,
clearing, requested capacity, and structural bracket reads and writes without
compiler or runtime machinery. Requested capacity is normalized once to at
least eight and the next power of two. Counts above `2^62`, and growth beyond
that largest `i64`-representable power of two, terminate with
`Map: capacity too large` before backing allocation. Load-factor comparisons
avoid overflowing multiplication.

The `std::error` module declares the compiler-known
`panic(message: std::str::Str) -> unit` intrinsic and imports `std::str`
explicitly. Call statements execute through the compiler's non-returning panic
terminator and the length-delimited runtime reporter. It is not an external
function or an exception API.

The `std::test` module provides ordinary source-level assertions for golden
and application tests. It exports exact equality helpers for `i64`, `u64`,
`u8`, `f64`, and `Str`, boolean truth helpers, and an unconditional `fail`
helper. Assertion failures format values through the canonical `Str`
conversions and terminate through `std::error::panic`; the module adds no
compiler intrinsic or runtime ABI surface. Floating-point equality uses
ordinary exact `f64` equality, so signed zeroes compare equal and NaN values
do not.

`std::str` selectively imports that panic declaration for invalid byte and
slice bounds, forming an ordinary two-module cycle with `std::error`. It also
imports the integer and binary64 formatting and parsing descendant modules in
one direction. The integer helpers depend only on primitive values and arrays.
The binary64 parser and formatter depend only on primitive values and arrays,
and independently import `std::f64` for bit conversion. Their private cached
powers are initialized directly as static `u64[]` fields before execution.

A module and descendant module may coexist: the `std/str.ska` source is
`std::str`, while files below `std/str/` are distinct descendant modules.
`std::str::format_integer` provides `format_i64`, `format_u64`, and
`format_u8`, each returning a fresh exact-length `shared u8[]`.
`std::str::parse_integer` provides the corresponding `parse_i64`, `parse_u64`,
and `parse_u8` functions over validated backing-array ranges. `Str` lends its
private backing only for each parse call; direct users can pass only arrays
they already possess.

The binary64 parser's public
`parse(ref storage: u8[], start: i64, length: u64) -> f64?`
validates its range and is available for direct decimal parsing. `Str.to_f64`
borrows its private backing only for that call; the call-scoped alias cannot
expose the backing to callers. The formatter's public `format(value: f64) ->
shared u8[]` requires a finite value because the `Str` facade owns special
spellings. It uses fixed-width Ryū arithmetic over a reusable private static
cached-power table set and allocates only the returned exact-length array per
value. The public
`BigUnsigned` class now lives in `std::str::parse_f64` beside its only consumer
and remains a narrow parser implementation entry point, not part of the
supported `Str` conversion surface. The parser keeps the existing exact small
path, uses fixed-width Eisel-Lemire conversion for ordinary decimals, and
rescans only ambiguous inputs into a 768-digit exact fallback. Its static
powers and arithmetic helpers are independent from the formatter. Third-party-
derived standard-library code is listed in
[Third-party notices](THIRD_PARTY.md).

Import and call the panic intrinsic as a standalone statement:

```ska
from std::error import panic;

fn main() -> i64 {
    panic("configuration is missing");
}
```

The reporter writes `panic: `, the exact string bytes, and a line feed to
standard error, then terminates unsuccessfully. It does not unwind or run
remaining cleanup.

Named private standard-library members begin with `_` by convention, including
private fields and private instance or static methods. Declarations without a
member name, such as `private init(...)`, are unchanged. Parameters and local
variables use ordinary descriptive names unless they independently require an
underscore.

The public string contract is documented in
[Skald Strings](../docs/language/STRINGS.md). Feature maturity and the
remaining broader library scope are tracked in the
[status matrix](../docs/language/STATUS.md#not-implemented).

The `std::math` module currently provides independently rounded final static
`Constants` fields and the inline result classes `SinCos` and `ExponentParts`.
`std::f64::Limits` supplies exact binary64 limits and encodings. Namespace-class
initializers are private; result fields are public and final, and complete result
values retain ordinary copy and assignment behavior. These additions use existing
bit conversion, static lifecycle and inline result transport without a new
intrinsic, runtime symbol or heap allocation. Other numerical families remain frozen for later implementation. See the
[math contract](../docs/language/MATH.md) for availability and exact definitions.

`std::math::abs(x: f64) -> f64` clears only the sign bit, preserving all other
bits including signaling NaN payloads. Its private validated intrinsic normalizes
to the existing checked primitive vocabulary. The public function supports normal
function values. Certified direct calls avoid wrapper-call overhead; indirect
calls retain the ordinary body and calling convention. It requires
no libm/runtime change; other numerical functions remain pending.

`std::f64` also supplies eight classification/sign predicates, `next_up`,
`next_down` and `total_cmp`. These ordinary addressable functions use exact integer
bit operations; direct calls expand without a wrapper call in either MIR profile.
Navigation preserves all NaN bits, and total comparison orders exact encodings.
See the [math contract](../docs/language/MATH.md#additions-to-stdf64) for endpoints
and an explicit sorting-comparator example.

`std::math` supplies `copysign`, zero-preserving `signum`, NaN-propagating
`min`/`max`, numeric-preferred `min_number`/`max_number` and ordinary `clamp`.
The six pure functions use checked bit operations and certified direct lowering.
`clamp` validates bounds before its value and panics with
`math.clamp: invalid bounds` for NaN/reversed bounds. It preserves an in-range
zero's sign, supports function values, and retains ordinary static/panic effects.
See the [selection contract](../docs/language/MATH.md#magnitude-selection-and-interval-restriction).

`floor`, `ceil`, `trunc`, `round_ties_even`, `round_ties_away` and `fract` return
`f64` values and support function values and certified direct lowering. They
preserve specified zero signs, handle subnormals/nonfinites and leave already
integral large values unchanged. Baseline bit/primitive lowering needs no libm,
SSE4.1 or floating-environment changes. Integer conversion remains a separate
explicit checked cast. See the [rounding contract](../docs/language/MATH.md#rounding-and-fractional-parts).

`std::math::sqrt(x: f64) -> f64` is implemented as correctly rounded native
binary64 square root. It preserves negative zero, handles subnormal inputs, and
returns NaN for negative nonzero inputs. Its ordinary wrapper supports function
values; certified direct calls use baseline SSE2 `sqrtsd` without a wrapper/runtime
call or libm dependency. Constant inputs retain native execution. See the
[root contract](../docs/language/MATH.md#roots-magnitude-and-fused-arithmetic).

`std::math::fma(x, y, z)` rounds the exact product-plus-sum once, preserving finite
cancellation when a separately rounded product would overflow. Direct calls reach
one primitive runtime adapter; ordinary function values remain supported. Normal
compiler/golden links include target-owned libm dependencies automatically. The
adapter requires a math-capable version-9 runtime archive; an older archive missing
its symbol fails linking without replacing an existing executable. Ordinary
`x * y + z` remains unfused. See the [fused arithmetic contract](../docs/language/MATH.md#roots-magnitude-and-fused-arithmetic).

`std::math::rem_trunc(x, y)` uses an exact quotient truncated toward zero;
`remainder_nearest(x, y)` uses an exact nearest/ties-even integer quotient.
Both support function values and lower direct calls to one strict libm adapter,
without first rounding `x / y`. Exact zero keeps the dividend sign; infinite
dividends and zero divisors yield NaN. These policies are separate from signed
integer `%`, whose quotient floors. See the [remainder contract](../docs/language/MATH.md#remainders-and-binary-decomposition).

`std::math::split_exponent(x)` returns inline `ExponentParts` with an exact
significand in `[0.5, 1.0)` in magnitude and a binary exponent. Subnormals are
normalized; zero and nonfinite values use exponent zero. It uses source bit logic.
`std::math::scale_pow2(x, exponent)` accepts every `i64` exponent and rounds the
mathematical scaling once, including gradual underflow. Its direct path uses one
strict adapter with guards before narrowing to the native scaling operation.
Both support function values. See the [decomposition/scaling contract](../docs/language/MATH.md#remainders-and-binary-decomposition).

`std::math::exp`, `exp2`, `exp_m1`, `ln`, `log2`, `log10` and `ln_1p` provide the
complete exponential/logarithmic family. The `exp_m1`/`ln_1p` operations retain
small arguments that naive subtraction/addition compositions lose. All support
ordinary function values and certified direct calls to strict scalar libm
adapters. Numerical poles/domains/overflow yield the specified infinity/NaN/zero
results without a language panic. Finite results follow the four-step independent
qualification policy; see the [numerical contract](../docs/language/MATH.md#exponentials-logarithms-and-real-powers)
and [retained qualification](../tests/golden/oracles/standard_math/EXP_LOG_QUALIFICATION.md).

`std::math::cbrt` returns the real cube root, including negative values.
`hypot(x, y)` computes a nonnegative magnitude without premature square overflow/
underflow and gives infinity precedence over NaN. Floating `pow(base, exponent)`
implements the ordered identity/domain/sign rules, including large integer parity
and signed underflow/overflow, without an integer exponent cast. All three support
function values and certified direct scalar calls. The finite qualification limits
are four steps for cbrt/hypot and eight for pow; [family evidence](../tests/golden/oracles/standard_math/ROOTS_POWER_QUALIFICATION.md)
records the independent corpus and observations. No power operator is added.

`std::math::sin`, `cos` and `tan` take radians and use qualified full-range native
reduction, including huge finite angles. `sin_cos` evaluates its argument once
and returns ordinary inline `SinCos` components from scalar calls. Both direct
and aggregate function-value use preserve normal source value semantics.
`to_radians` and `to_degrees` each perform one multiplication by an independently
rounded fixed factor; they support ordinary function values with no new runtime
adapter. The [angular contract](../docs/language/MATH.md#trigonometry-inverse-functions-and-angle-units)
and [qualification evidence](../tests/golden/oracles/standard_math/TRIGONOMETRY_QUALIFICATION.md)
cover special signs/classes, huge range reduction, component accuracy and exact
conversion composition. Rounded pi is not treated as an exact trigonometric root.

`std::math::asin`, `acos`, `atan` and `atan2(y, x)` return principal angles in
radians. Strict adapters own domains, signed zeros, endpoint angles and all
zero/infinity branch cuts. Finite inputs use the corresponding qualified libm
operation without a preliminary ratio. Direct and function-value calls preserve
source argument order and wrapper effects. See the [angular contract](../docs/language/MATH.md#trigonometry-inverse-functions-and-angle-units)
and [retained inverse-angle evidence](../tests/golden/oracles/standard_math/INVERSE_ANGLES_QUALIFICATION.md).

`std::math::sinh`, `cosh`, `tanh`, `asinh`, `acosh` and `atanh` provide the complete
real hyperbolic family. Strict scalar adapters explicitly handle zeros,
infinities, domains and poles; ordinary finite inputs use stable libm algorithms
for tiny arguments and huge inverse inputs. Both direct and function-value calls
are supported. See the [hyperbolic contract](../docs/language/MATH.md#hyperbolic-and-error-functions)
and [retained qualification](../tests/golden/oracles/standard_math/HYPERBOLIC_QUALIFICATION.md).

`std::math::erf` and `erfc` provide the error function and its stable complement.
They use separate native algorithms; erfc retains small positive tails that a
subtraction from one would lose. Adapters explicitly handle signed/special
endpoints and correct erfc's rounded-zero boundary using independent certificates.
Both direct and function-value calls are supported. See the [numerical contract](../docs/language/MATH.md#hyperbolic-and-error-functions)
and [retained qualification](../tests/golden/oracles/standard_math/ERROR_FUNCTIONS_QUALIFICATION.md).

`std::math::powi(base, exponent)` takes an f64 base and i64 exponent. Its ordinary
source body preserves all exponent bits, handles the signed minimum via unsigned
magnitude arithmetic, and applies the [specified binary64 sequence](../docs/language/MATH.md#exponentials-logarithms-and-real-powers).
Negative exponents take the reciprocal before squaring. It supports ordinary
function values and introduces no runtime power symbol. [Composition evidence](../tests/golden/oracles/standard_math/POWI_COMPOSITION_EVIDENCE.md)
separates exact sequence checks from real-power error, which has no uniform small
ULP bound and can include different final classes at extreme exponents.

The complete frozen scalar API has [per-entry numerical qualification](../tests/golden/oracles/standard_math/COMPLETE_NUMERICAL_AUDIT.md)
for direct/function-value calls in both MIR profiles and with reachability
disabled. The retained inventory includes all constants and inline result fields;
range checks and exact composition rules remain separate from real-power error.
[Emitted-code/performance acceptance](../tests/measurements/standard_math/efficiency_8401f7c9/README.md)
passes the structural requirements and records observed costs and compiler
follow-ups. Cumulative roadmap closure remains pending.
