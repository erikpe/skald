# Standard Math Library Design Proposal

Status: proposed; not an implemented or frozen language contract.
Assessment baseline: Skald `27383e9c`, inspected on 2026-12-07.
Next step: review the API and numerical contracts, then create an implementation
roadmap. Record its implementation baseline before changing compiler/runtime code.

## Purpose and scope

Provide a general scalar math library for Skald with explicit numerical
semantics, a useful breadth of operations, and efficient implementations of
common primitives. Application compatibility, including the
[Traci port](TRACI_PORT_FEASIBILITY.md), must be implemented on top of this
contract rather than determining it.

The proposed first complete scope includes binary64 elementary and hyperbolic
functions, accurate small-argument exponential/logarithmic functions, rounding,
roots and powers, fused multiply-add, remainders, exponent decomposition,
error functions, classification, adjacent representable values, total
representation ordering, and mathematical/numeric constants. This is a scalar
standard library, not a linear-algebra or scientific-computing framework.

The design uses existing module imports, exact primitive types, ordinary
functions, inline result classes, final static fields and private compiler
intrinsics. It requires no new source syntax, implicit conversions, method
overloads, primitive methods, general native buffer interop or generic functions.
Compiler work is nevertheless needed for efficient lowering and trusted math
effects; runtime/link work is needed for libm-backed operations.

Integer arithmetic keeps its existing wrapping and floor-division rules.
Integer number theory, checked integer arithmetic, complex numbers, vectors,
matrices, random distributions, statistics, arbitrary-precision floating point
and configurable floating environments are separate libraries/designs. An
`f64`-focused math module does not silently convert integer arguments or revise
the existing `std::i64`, `std::u64` and `std::bigint` surfaces.

## Existing decisions to preserve

The authoritative starting points are [types and values](../language/TYPES_AND_VALUES.md),
[module/interoperation rules](../language/MODULES_AND_INTEROP.md),
[function values](../language/FUNCTION_VALUES.md),
[static fields](../language/STATIC_FIELDS.md), and the
[feature status matrix](../language/STATUS.md).

| Existing decision | Consequence for math |
| --- | --- |
| `f64` is IEEE-754 binary64, using the default nearest, ties-to-even environment | Use the same arithmetic model, gradual underflow and rounding environment |
| Floating division by zero, overflow and invalid arithmetic yield floating values | Ordinary numerical domain/range failures yield NaN, infinity, subnormal or zero; they do not panic |
| Numeric comparisons are unordered for NaNs; signed zeros compare equal | Keep operators unchanged; give selection and representation ordering their own explicit contracts |
| Numerical operations do not promise NaN payload/sign or signaling-state preservation | Preserve that freedom except for specifically documented representation operations |
| `to_bits`/`from_bits` preserve every bit | Reuse them as the representation authority; do not confuse bit conversion with numeric casts |
| `f64`-to-integer casts are checked truncating conversions | Rounding functions return `f64`; callers explicitly cast when they want an integer and accept its checked failure |
| Arguments evaluate once in source order; calls have exact signatures | Math keeps those rules, including when a call lowers to an instruction |
| Intrinsics have closed canonical identities; lower phases do not recognize source spellings | Validate math identities early, then carry typed operations through verification |
| Compiler binary64 evaluation is target independent | Do not fold math using the compiler host's ordinary floating library |
| Intrinsics/externs are not function values; ordinary top-level functions are | Keep public math entry points ordinary functions, including when their direct calls have special lowering |

The library neither exposes `errno`/floating exception flags nor installs
recoverable floating exceptions. It does not change the rounding mode or flush
subnormal values to zero. Trusted foreign code must restore the supported
floating environment before returning to Skald, as required for existing
primitive arithmetic too. No per-call save/restore of that environment is
proposed.

## Public organization

Use three responsibilities:

| Module | Responsibility |
| --- | --- |
| `std::math` | Numerical functions, named small result classes and mathematical constants |
| `std::f64` | Existing bit conversion/boxing plus classification, representation navigation, total comparison and binary64 limits |
| Private implementation descendants/runtime | Algorithms, canonical intrinsic leaves, C adaptation and platform linkage |

Explicit imports remain required. Do not duplicate every `std::f64` helper in
`std::math`, introduce a prelude, or add `value.sqrt()` primitive lookup.
The natural logarithm is named `ln`; no second natural-log alias named `log`
is proposed. Use descriptive names for the two different floating remainders
and rounding tie policies.

Illustrative future source, not a program that compiles at the baseline:

```ska
import std::math as math;
import std::f64 as floating;

fn main() -> i64 {
    var angle: f64 = math::Constants.half_pi;
    var distance: f64 = math::hypot(3.0, 4.0);
    var root: fn(f64) -> f64 = math::sqrt;
    var value: f64 = root(distance);
    if (!floating::is_finite(value)) {
        return 1;
    }
    return 0;
}
```

## Proposed numerical API

Each name in a grouped row denotes a separate ordinary public function with
the stated signature. All parameters are by value. These APIs produce no
Skald heap allocation or shared-owner traffic; multi-result functions return
small inline class values.

| Functions | Signature | Meaning |
| --- | --- | --- |
| `abs` | `(x: f64) -> f64` | Clear the sign bit |
| `copysign` | `(x: f64, sign: f64) -> f64` | Copy only the sign bit from the second argument |
| `signum` | `(x: f64) -> f64` | Mathematical sign, preserving either zero |
| `min`, `max` | `(a: f64, b: f64) -> f64` | Ordered selection with NaN propagation and defined zero ties |
| `min_number`, `max_number` | `(a: f64, b: f64) -> f64` | Select the numeric argument when exactly one argument is NaN |
| `clamp` | `(x: f64, lower: f64, upper: f64) -> f64` | Restrict to a validated interval |
| `floor`, `ceil`, `trunc` | `(x: f64) -> f64` | Integral-valued floating result in the named direction |
| `round_ties_even`, `round_ties_away` | `(x: f64) -> f64` | Nearest integral-valued float with the named tie rule |
| `fract` | `(x: f64) -> f64` | Signed fractional part relative to truncation |
| `sqrt`, `cbrt` | `(x: f64) -> f64` | Square and real cube roots |
| `hypot` | `(x: f64, y: f64) -> f64` | Euclidean magnitude without avoidable intermediate overflow/underflow |
| `pow` | `(base: f64, exponent: f64) -> f64` | Real floating exponentiation with explicit special cases |
| `powi` | `(base: f64, exponent: i64) -> f64` | Integer exponentiation without losing exponent bits through an `f64` cast |
| `exp`, `exp2`, `exp_m1` | `(x: f64) -> f64` | `e^x`, `2^x`, and accurate `e^x - 1` |
| `ln`, `log2`, `log10`, `ln_1p` | `(x: f64) -> f64` | Natural/base-two/base-ten log, and accurate `ln(1+x)` |
| `sin`, `cos`, `tan` | `(x: f64) -> f64` | Trigonometric functions, input in radians |
| `asin`, `acos`, `atan` | `(x: f64) -> f64` | Principal inverse trigonometric functions, result in radians |
| `atan2` | `(y: f64, x: f64) -> f64` | Quadrant-aware principal angle; argument order is deliberately `y, x` |
| `sin_cos` | `(x: f64) -> SinCos` | Both sine and cosine of one evaluated argument |
| `to_radians`, `to_degrees` | `(x: f64) -> f64` | Unit conversion with fixed binary64 conversion factors |
| `sinh`, `cosh`, `tanh` | `(x: f64) -> f64` | Hyperbolic functions |
| `asinh`, `acosh`, `atanh` | `(x: f64) -> f64` | Principal real inverse hyperbolic functions |
| `fma` | `(x: f64, y: f64, z: f64) -> f64` | Exact product-plus-sum rounded once |
| `rem_trunc` | `(x: f64, y: f64) -> f64` | Remainder using a mathematical quotient truncated toward zero |
| `remainder_nearest` | `(x: f64, y: f64) -> f64` | Remainder using a nearest, ties-to-even mathematical integer quotient |
| `split_exponent` | `(x: f64) -> ExponentParts` | Exact normalized binary significand and exponent |
| `scale_pow2` | `(x: f64, exponent: i64) -> f64` | Multiply by a mathematical power of two, rounding only the final result |
| `erf`, `erfc` | `(x: f64) -> f64` | Error function and its accurately evaluated complement |

`SinCos` has public final `sine: f64` and `cosine: f64` fields.
`ExponentParts` has public final `significand: f64` and `exponent: i64`
fields. Their ordinary initializers initialize all fields; synthesized copying
and assignment use the existing lifecycle rules. They contain no arrays,
owners, virtual metadata requirements or custom destructors. There is no
tuple syntax or pointer-output API hidden in these declarations.

`exp_m1`, `ln_1p`, `hypot`, `asinh`, `acosh`, `atanh` and `erfc` must use
numerically appropriate algorithms. Their contracts cannot be satisfied by
blindly substituting cancellation-prone or prematurely overflowing textbook
expressions. In particular, do not implement `erfc(x)` as `1.0 - erf(x)`.

No ambiguous `round`, floating `%`, arbitrary-base `log`, implicit integer
conversion, gamma family, Bessel functions or complex-valued extension is
included. The omitted special-function families can be added independently;
their absence does not narrow the ordinary elementary-math scope above.

## Representation API and constants

### Additions to `std::f64`

| Functions | Signature | Contract |
| --- | --- | --- |
| `is_nan`, `is_infinite`, `is_finite` | `(x: f64) -> bool` | Exactly one of these predicates is true for every binary64 encoding |
| `is_normal`, `is_subnormal`, `is_zero` | `(x: f64) -> bool` | Normal excludes zero/subnormal/nonfinite; zero includes both signs |
| `is_sign_negative`, `is_sign_positive` | `(x: f64) -> bool` | Inspect the sign bit, including for zeros and NaNs |
| `next_up`, `next_down` | `(x: f64) -> f64` | Adjacent value in numeric order, with specified endpoints |
| `total_cmp` | `(a: f64, b: f64) -> i64` | Return exactly `-1`, `0` or `1` under the representation order below |

Implement classification by representation tests, without arithmetic on a
signaling NaN. Sign predicates answer a representation question: a NaN's sign
is not a mathematical positive/negative classification. Together with the
existing `to_bits`/`from_bits`, these helpers preserve the distinction already
made by `BoxF64` between numeric equality and representation identity.

For `next_up`/`next_down`:

- Either NaN returns the input bits unchanged.
- `next_up(+infinity)` and `next_down(-infinity)` return the same infinity.
- The opposite direction from infinity returns the corresponding finite extreme.
- `next_up` of either zero is the smallest positive subnormal; `next_down` of
  either zero is the smallest-magnitude negative subnormal.
- Stepping upward from the negative smallest subnormal produces `-0.0`;
  stepping downward from the positive smallest subnormal produces `+0.0`.

Define the total-order key on the exact `u64` representation `b` as `~b` when
its sign bit is set and `b ^ 0x8000000000000000u` otherwise. Compare keys as
unsigned integers. This completely specifies zeros, infinities, signaling and
quiet NaNs, NaN signs and payloads without floating comparison or NaN
canonicalization. `total_cmp(a,b) == 0` means identical representations.
It does not redefine primitive `==`, `<`, `BoxF64` hashing or natural float
sorting. A `Comparator<f64>` can explicitly use it with existing sorting.

This proposal adds a named library operation for a previously deferred area;
it does not assert that total comparison is already implemented, or add new
operator/type-system ordering evidence. Representation ordering of NaN results
remains dependent on the actual bits produced by preceding numerical operations.

### Mathematical constants

`std::math::Constants` is a namespace class with a private initializer and
public final static `f64` fields:

| Fields | Mathematical definitions |
| --- | --- |
| `pi`, `tau`, `half_pi`, `quarter_pi`, `inv_pi` | pi, 2*pi, pi/2, pi/4, 1/pi |
| `e`, `ln_2`, `ln_10`, `log2_e`, `log10_e` | e and the named logarithms |
| `sqrt_2`, `inv_sqrt_2` | sqrt(2), 1/sqrt(2) |

Each field is independently rounded from its mathematical value to nearest
binary64, ties to even. Do not derive all constants by runtime arithmetic on an
already rounded pi/e/square root: that can introduce an extra rounding error.
Store and test authoritative bits, using validated decimal literals or existing
bit construction. The private degree/radian factors have the same independent
rounding requirement.

Use current `final static name: f64 = expression;` syntax and existing
reachability-gated static lifecycle. Top-level constants, const evaluation and
new constant syntax are not prerequisites. Scalar statics need no dynamic
allocation or per-call initialization guard. Constant propagation may improve
their loads later; this proposal does not claim that final static fields already
behave as compiler immediates.

### Binary64 limits

`std::f64::Limits` follows the same namespace-class convention:

| Field | Type | Exact meaning |
| --- | --- | --- |
| `max_finite` | `f64` | Largest finite positive value; bits `0x7fefffffffffffff` |
| `min_finite` | `f64` | Most negative finite value; bits `0xffefffffffffffff` |
| `min_positive_normal` | `f64` | `2^-1022`; bits `0x0010000000000000` |
| `min_positive_subnormal` | `f64` | `2^-1074`; bits `0x0000000000000001` |
| `epsilon` | `f64` | Distance from 1.0 to its next larger value, `2^-52` |
| `infinity`, `neg_infinity` | `f64` | The two binary64 infinities |
| `nan` | `f64` | One canonical quiet NaN, bits `0x7ff8000000000000` |
| `radix`, `significand_bits` | `u64` | 2 and 53, including the normal implicit leading bit |
| `min_normal_exponent`, `max_normal_exponent` | `i64` | -1022 and 1023 in the `1.fraction * 2^exponent` convention |

`epsilon` is not a generally valid comparison tolerance. The `nan` field fixes
one constant's bits; it does not require math results to use that encoding.
All hexadecimal values in this table describe bits, not new floating literals.

## Numerical semantics

Unless a rule below explicitly overrides it, any NaN input yields a NaN result.
Numerical results do not guarantee a particular NaN encoding or retain a
signaling state. `abs`, `copysign` and the representation APIs are the explicit
bit-preserving/manipulating exceptions. Branch-cut signs and the signs of
specified zero/infinity results are part of the contract.

All functions except invalid-bound `clamp` return for every input in the
declared primitive domains. There is no allocation-failure path intrinsic to
their result representation. This is separate from ordinary surrounding
program failures, such as a subsequent checked cast or unrelated stack use.

### Magnitude, selection and interval restriction

- `abs` clears only the sign bit; `copysign` replaces only that bit. These
  operations preserve all other bits, including NaN payload and signaling bit.
- `signum` returns `1.0` for positive nonzero values, `-1.0` for negative
  nonzero values, either zero unchanged, and NaN for NaN. Infinities follow
  their sign. It is not defined as `copysign(1.0, x)` at zero.
- `min`/`max` propagate NaN from either argument. For a zero tie, `min` selects
  negative zero if either zero is negative; `max` selects positive zero if
  either zero is positive. Other equal numeric arguments have the same result
  representation. Do not substitute bare C `fmin`/`fmax` or an uncorrected x86
  minimum/maximum instruction.
- `min_number`/`max_number` return the numeric argument when exactly one input
  is any NaN; both NaNs yield NaN. Zero ties use the same rules as `min`/`max`.
  The names express a distinct policy rather than making it accidental.
- `clamp` first rejects NaN bounds or `lower > upper`, using
  `panic("math.clamp: invalid bounds")`. Otherwise it returns `lower` when
  `x < lower`, `upper` when `x > upper`, and `x` otherwise. A NaN `x` yields
  NaN, and an in-range zero retains its sign. Equal signed-zero bounds are
  valid under the existing numeric comparison. Bound validation occurs even
  when `x` is NaN; ordinary evaluation of all three arguments still precedes it.

Invalid clamp bounds are an API precondition failure, like invalid collection
bounds; they are not a floating numerical domain error. This explicit exception
does not authorize panicking square roots, logarithms or overflows.

### Rounding and fractional parts

Rounding returns an integral-valued `f64`, never an implicitly converted integer.
The named tie policy is independent of the ambient arithmetic rounding mode:

| Input | `floor` | `ceil` | `trunc` | `round_ties_even` | `round_ties_away` |
| --- | --- | --- | --- | --- | --- |
| `2.5` | 2.0 | 3.0 | 2.0 | 2.0 | 3.0 |
| `3.5` | 3.0 | 4.0 | 3.0 | 4.0 | 4.0 |
| `-2.5` | -3.0 | -2.0 | -2.0 | -2.0 | -3.0 |
| `-0.5` | -1.0 | -0.0 | -0.0 | -0.0 | -1.0 |

Zeros and infinities retain their sign; NaNs remain NaNs. When a finite input
rounds to zero, the result has its input's sign. Finite values already integral
are unchanged, including all finite values of magnitude at least `2^52`.
Do not implement nearest rounding as `floor(x + 0.5)`, through an integer cast,
or through a routine whose tie rule depends on an external rounding setting.

For finite `x`, `fract` is the exact fractional part relative to truncation,
with `abs(result) < 1.0` and the sign of `x`, including at exact integers.
`fract(-2.0)` is `-0.0`; either infinity produces NaN. This is not a positive
modulo-one function. Traci/Java-specific rounding remains an application helper.

### Roots, magnitude and fused arithmetic

`sqrt` is correctly rounded under the existing nearest, ties-to-even model.
It preserves either zero, returns positive infinity for positive infinity,
and NaN for negative nonzero values. `cbrt` is the real cube root, including
negative inputs, and preserves signed zero and signed infinity.

`hypot` returns a nonnegative result, positive zero for two zeros, and positive
infinity if either argument is infinite, **including an infinite/NaN pair**.
Otherwise any NaN produces NaN. For finite inputs it must avoid overflow or
underflow caused solely by forming intermediate squares; legitimate final
overflow and gradual underflow remain possible.

`fma` rounds the exact real product-plus-sum once to binary64. It must not be
expanded to two rounded operations. Finite product cancellation can therefore
produce a finite answer even when a separately rounded product would overflow.
Any NaN yields NaN; zero times infinity and an infinite product opposed by an
infinite addend yield NaN. Exact nonzero cancellation produces positive zero
under nearest rounding; adding two negative signed-zero terms produces negative
zero. The runtime can use C `fma` when the selected ISA lacks an FMA instruction;
its single-rounding role is documented by the [Linux math interface](https://man7.org/linux/man-pages/man3/fma.3.html).

Ordinary `x * y + z` keeps its two operations. This proposal grants no automatic
contraction, reassociation, approximate reciprocal or fast-math permission.

### Exponentials, logarithms and real powers

`exp`/`exp2` map negative infinity to positive zero and positive infinity to
positive infinity; either zero maps to 1.0. `exp_m1` preserves signed zero,
maps negative infinity to -1.0 and positive infinity to positive infinity.

`ln`/`log2`/`log10` return negative infinity for either zero, NaN for negative
nonzero input, and positive infinity for positive infinity. `ln(1.0)` is
positive zero. `ln_1p` preserves signed zero, maps -1.0 to negative infinity,
values below -1.0 to NaN and positive infinity to positive infinity. It must
work on a tiny nonzero argument even when `1.0 + x` rounds to 1.0.

For `pow`, apply these ordered rules:

1. A zero exponent or base `+1.0` gives `1.0`, including NaN in the other
   argument. Base `-1.0` with an infinite exponent also gives `1.0`.
2. Remaining NaN inputs give NaN.
3. For infinite exponents, return positive zero or infinity according to
   whether `abs(base)` is below/above 1.0 and the exponent sign.
4. For zero/infinite bases and finite nonzero exponents, use a negative sign
   only for a negative-sign base and odd integral exponent. Positive exponents
   preserve zero/infinity; negative exponents exchange them.
5. A finite negative nonzero base with a nonintegral exponent gives NaN.
6. Otherwise evaluate the real power under the accuracy contract below.

Odd/integral tests inspect the `f64` value without checked integer conversion;
representable integers of magnitude at least `2^53` are even. The
[native power interface](https://man7.org/linux/man-pages/man3/pow.3.html)
is an adapter reference; Skald owns these API choices.

`powi` preserves all 64 exponent bits. Its initial value contract is a specified
composition of existing binary64 operations, not a correctly rounded real power:

- Exponent zero returns `1.0` for every base.
- Convert the exponent to an unsigned magnitude without negating `i64::MIN`.
- Set an accumulator to `1.0`; set the factor to the base for positive
  exponents or to `1.0 / base` for negative exponents.
- Repeatedly multiply the accumulator by the factor if the magnitude's low
  bit is set, then shift the magnitude right. If it is still nonzero, square
  the factor and repeat. Each operation rounds by existing `f64` rules.

This fixes multiplication order, takes logarithmic work, and avoids exponent
conversion loss. NaN payload freedom remains unchanged. It has no small uniform
ULP error bound relative to the real power: repeated rounding can accumulate.
Do not replace it by `pow(base, (f64) exponent)` or change multiplication order
as an optimization. A differently rounded algorithm would need a separate
contract review.

### Trigonometry, inverse functions and angle units

Finite trigonometric input is in radians. Infinite input to `sin`, `cos` or
`tan` yields NaN. `sin` and `tan` preserve either zero; `cos` of either zero
is 1.0. A rounded pi constant is not the mathematical pi, so `sin(Constants.pi)`
is not promised to be zero. Large finite arguments require proper range
reduction; a naive remainder by a rounded tau is not an acceptable replacement.

`asin` has range `[-pi/2, pi/2]`, preserves signed zero and rejects values
outside `[-1,1]` with NaN. `acos` has range `[0,pi]`, maps +1 to positive zero
and -1 to rounded pi, and rejects values outside that interval. `atan` preserves
signed zero and maps either infinity to signed rounded pi/2.

`atan2(y,x)` uses signs to choose the quadrant. Its branch cuts are explicit:

| Inputs | Result |
| --- | --- |
| `y = +/-0`, positive `x` or `x = +0` | `+/-0`, with the sign of `y` |
| `y = +/-0`, negative `x` or `x = -0` | `+/-pi`, with the sign of `y` |
| Nonzero finite `y`, `x = +/-0` | `+/-pi/2` |
| Finite `y`, `x = +infinity` | Signed zero with the sign of `y` |
| Finite `y`, `x = -infinity` | Signed pi with the sign of `y` |
| Infinite `y`, finite `x` | Signed pi/2 with the sign of `y` |
| Infinite `y`, `x = +infinity` | Signed pi/4 with the sign of `y` |
| Infinite `y`, `x = -infinity` | Signed 3*pi/4 with the sign of `y` |
| Any NaN | NaN |

Special angular results use independently nearest-rounded mathematical
constants. The [native atan2 interface](https://man7.org/linux/man-pages/man3/atan2.3.html)
supports this argument order and branch-cut model; adapter tests must cover all
sign combinations rather than just ordinary quadrants.

`sin_cos` has the corresponding sine/cosine contracts for each field. It need
not be bit-identical to two separate libm calls, nor satisfy a rounded
sum-of-squares identity exactly. A shared range-reduction implementation may
be used when qualified; the baseline does not require a nonstandard C `sincos`
symbol. `to_radians` and `to_degrees` are each one ordinary multiplication by
an independently rounded pi/180 or 180/pi factor, respectively. Their zeros,
NaNs and infinities follow that existing multiplication.

### Hyperbolic and error functions

`sinh`, `tanh` and `asinh` preserve signed zero. `sinh` and `asinh` map signed
infinities to signed infinities; `tanh` maps them to +/-1.0. `cosh` is even,
maps either zero to 1.0 and either infinity to positive infinity.

`acosh` returns NaN below 1.0, positive zero at 1.0 and positive infinity at
positive infinity. `atanh` preserves signed zero, returns signed infinity at
+/-1.0 and NaN outside `[-1,1]`. Large finite `asinh`/`acosh` inputs must not
overflow merely because an intermediate square would overflow.

`erf` preserves signed zero and maps signed infinities to +/-1.0. `erfc` maps
either zero to 1.0, negative infinity to 2.0 and positive infinity to positive
zero. Both propagate NaN. Their stable evaluation, particularly the positive
tail of `erfc`, makes them useful foundations for later probability libraries.

### Remainders and binary decomposition

`rem_trunc(x,y)` uses the exact mathematical integer quotient truncated toward
zero; `remainder_nearest(x,y)` uses the exact nearest integer quotient, choosing
an even quotient on ties. The resulting remainder is computed without first
rounding `x/y` to a float. Neither function changes the existing integer `%`
or adds floating `%` syntax.

| Expression | Result |
| --- | --- |
| `rem_trunc(-7.0, 3.0)` | -1.0 |
| `remainder_nearest(7.0, 4.0)` | -1.0 |
| `remainder_nearest(6.0, 4.0)` | -2.0, because quotient 2 wins the tie |
| `remainder_nearest(2.0, 4.0)` | 2.0, because quotient 0 wins the tie |

Finite `x` with infinite `y` returns `x`. Infinite `x`, zero `y` or a NaN
operand yields NaN. An exactly zero remainder has the sign of `x`.
Use qualified native remainder operations or equivalent exact algorithms;
`x - trunc(x/y)*y` is not a sound general implementation. C's
[fmod interface](https://man7.org/linux/man-pages/man3/fmod.3.html) is the
native mapping for `rem_trunc`.

For finite nonzero `x`, `split_exponent` returns the exact decomposition
`x = significand * 2^exponent`, with `0.5 <= abs(significand) < 1.0`.
It handles subnormals, whose exponent can reach -1073. Zeros return the same
signed zero with exponent 0. Infinities return the same infinity with exponent
0; NaNs return a NaN significand with exponent 0. The mathematical product
in this definition does not require materializing `2^exponent` as a finite float.
This resembles [frexp](https://man7.org/linux/man-pages/man3/frexp.3.html), but
fixes the nonfinite exponent result rather than exposing a C output pointer.

`scale_pow2` evaluates the mathematical scaling and rounds once, including
gradual underflow. It accepts every `i64` exponent. Zero/infinity retain their
sign regardless of exponent; NaN yields NaN. Extreme exponents on nonzero
finite input give appropriately signed infinity or zero. Do not cast the
exponent unchecked to C `int`, or form `pow(2.0, exponent)` as an intermediate.
The native adapter can guard extreme exponents and call a
[radix-scaling function](https://man7.org/linux/man-pages/man3/scalbn.3.html)
over a safely narrowed range.

## Accuracy and reproducibility

Semantic edge cases are portable requirements. Accuracy and reproducibility
are separated into three classes:

| Class | Operations | Required guarantee |
| --- | --- | --- |
| Exact/representation-defined or correctly rounded | Representation APIs/constants, `abs`, `copysign`, selection, signum, rounding, finite fractional part, remainders, exponent decomposition/scaling, `sqrt`, `fma` | The specified bits/value and zero signs; a nearest-rounded result where the mathematical operation requires rounding; numerical NaN encodings remain unspecified unless explicitly fixed |
| Qualified elementary functions | Trig/inverse/hyperbolic functions, exponential/logarithmic functions, `cbrt`, `hypot`, real `pow`, `erf`, `erfc`, components of `sin_cos` | Explicit domains/special cases plus platform-dependent numerical approximation, qualified against independent reference data |
| Specified compositions | `powi`, degree/radian conversions | The stated sequence/factors using existing binary64 operations; no stronger real-result rounding promise |

The initial implementation should use the supported platform's libm for the
second class. It must not promise universally correctly rounded transcendental
results or last-bit identity across libc versions, CPUs and targets. GNU libc
itself distinguishes exact IEEE operations from its broader elementary-function
accuracy goals in its [math accuracy documentation](https://sourceware.org/glibc/manual/latest/html_node/Errors-in-Math-Functions.html).

However, "uses libm" is not the complete release criterion. Before adoption,
publish a per-function qualification record containing the target, libc/libm
version, compiler flags, corpus version, observed worst errors and failures.
Initial review thresholds for finite reference results are four adjacent-value
steps for the qualified unary functions and `hypot`, and eight for real `pow`.
These are corpus acceptance thresholds, not a theorem about all possible inputs.
The roadmap must retain and explain any proposed exception before adoption;
it must not silently widen a threshold to accommodate a failed implementation.

Check signs, classification, domain endpoints and exact specified values
separately. Near underflow, overflow and zero, an ordered-bit distance alone
does not establish the right class/sign. A library result with the wrong
finite/infinite/NaN class cannot pass because its numeric difference happens
to compare unordered or fall within a loose tolerance.

Sane approximation of all supported inputs remains the implementation goal;
an observed gross inaccuracy is a bug even when it lies outside the retained
corpus. More reproducible or correctly rounded transcendental algorithms can
be introduced later within the published approximation contract. Preserve the
separately specified composition behavior unless that contract is reviewed.

## Implementation and efficiency design

### Ordinary public functions and private intrinsic leaves

Keep public functions ordinary and addressable. A program should be able to
pass `std::math::sqrt` as an existing capture-free function value; changing a
function's implementation from libm to an instruction must not remove that use.

Simple canonical wrappers should forward to private, signature-checked
intrinsic leaves. Add a narrow **intrinsic-forwarder expansion** for eligible
direct calls: validate the canonical wrapper's body as one return of its
designated leaf with unchanged primitive arguments, then lower the evaluated
arguments to that same typed operation. The expansion is structural lowering,
independent of the selectable optimization profile. It is not an unrestricted
inliner or permission to replace arbitrary same-named source functions.

The ordinary wrapper body remains available for function references/indirect
calls and uses the same operation. Retain the callable identity and call-site
attribution required by function-value effects, reachability and runtime
traces. Decline expansion for changed wrapper bodies and use ordinary checked
calls; never bypass unexpected source behavior. Do not widen the existing
public intrinsic/function-value contract merely to avoid wrapper calls.

Proposed layers and owners:

| Layer | Responsibility |
| --- | --- |
| Standard-library source | Public API, constants, inline results, clamp/powi/composition logic and private intrinsic declarations |
| Resolver/type checking | Closed canonical leaf registry, exact modes/signatures, wrapper-body certification and stable operation identity |
| Typed HIR/MIR | Explicit math operations, exact arity/type/effect evidence, ordinary evaluation and verified result production |
| Shared LIR/planning | Typed operation/signature/dependency publication; no host symbol or ISA guessing |
| Target selection and physical verification | Instruction or runtime recipe, operand constraints, target capabilities, call clobbers and frame obligations |
| Runtime/toolchain | Strict binary64 C adaptation, selected libm linkage and versioned ABI obligations |

Use the existing checked phase boundaries described by
[compiler architecture](../compiler/README.md),
[phases and IR](../compiler/PHASES_AND_IR.md),
[low-level publication](../compiler/LOW_LEVEL_IR.md) and
[native contracts](../compiler/X86_NATIVE_CONTRACTS.md). A math operation
must not survive as a string that a late emitter recognizes by name.

Math leaves are pure in Skald's observable model: no Skald static reads/writes,
ownership effects, user callbacks or unrecoverable numerical failure. Native
`errno`/floating flags are not Skald observables. This trusted classification
must be attached only to closed validated leaves, not arbitrary externs or an
unimplemented user purity annotation. Ordinary `clamp` retains its explicit
panic effect. Small result construction remains ordinary owning result flow.

### Lowering expectations

| Operations | Preferred implementation / constraint |
| --- | --- |
| Absolute value, sign copying, classification, sign tests | Direct bit/compare operations; no runtime call for ordinary direct use |
| `next_up`, `next_down`, `total_cmp` | Integer/bit logic with defined endpoint handling; no libm dependency |
| `sqrt` | Native binary64 square root on current x86-64, preserving -0 and subnormal behavior |
| Min/max policies | Explicit NaN/zero-correct selection, not a target instruction with incompatible operand-order behavior |
| Integral rounding | Target-independent bit logic or a semantically matching instruction; do not assume SSE4.1 on an SSE2 baseline |
| `fma` | Hardware only under an established target capability; otherwise a correctly rounded runtime implementation |
| Trig, hyperbolic, exponential/logarithmic, real roots/powers, error functions, hypot | One runtime/libm path per scalar direct call, with adapter fixes only where necessary |
| Paired results and exponent decomposition | Inline result destination; bit logic or qualified native helpers; no heap box or foreign aggregate signature |

For libm-backed functions, forwarding expansion should avoid an extra Skald
wrapper call on direct use. A small runtime C adapter remains useful for stable
symbols and edge-case normalization; compiler optimization of that adapter is
an implementation detail, not a reason to require tail calls or libc symbols
in source code.

The baseline target must not acquire an unconditional FMA3/AVX/SSE4.1 requirement.
Instruction lowering must preserve scalar register/clobber facts through the
checked selected and physical pipeline. No approximate x87 transcendental
instructions, guessed reciprocal square root, or hidden host CPU detection is
an acceptable substitute for the numerical contract.

Multi-result operations cannot use the current external ABI to pass Skald
class values or raw C output pointers. `split_exponent` can use bit logic;
`sin_cos` can construct an inline result from two ordinary scalar leaves.
Any later combined native implementation needs an explicitly reviewed internal
primitive transfer scheme, not a general FFI expansion hidden in this task.

### Runtime and linkage

Use prefixed private runtime symbols for operations that need a native adapter,
following the existing [runtime ABI](../compiler/RUNTIME_ABI.md). Specify their
exact C and Skald primitive representations; avoid C `long`/`int` width
assumptions for the public `i64` exponent. Keep math implementation cohesive
under its own runtime owner rather than mixing it into allocation or I/O.

The current [toolchain](../compiler/DRIVER_AND_ARTIFACTS.md#host-toolchain-and-runtime-selection)
does not add `-lm`. Add ordered target-owned math link dependencies after the
runtime archive, and cover them in the shared driver/toolchain API used by both
`skac` and the golden runner. The initial Unix target may consistently include
`-lm`; unused archive objects do not require a new runtime initialization phase.
Do not solve linkage by interpreting `CC` as a shell fragment or asking every
program to invoke a custom linker script.

Apply the established runtime compatibility/version policy when symbols and
compiler expectations change; record the chosen version transition in the
implementation roadmap. The C runtime build, its build-configuration record,
symbol checks and test links must agree on the new math object/dependencies.
Reject math builds that enable fast-math/finite-only assumptions and document
the supported strict compilation flags. Test that negative zero, NaNs and
subnormal behavior survive the actual build.

Library code must not allocate a Skald object for a scalar math result or cache
mutable global scratch. This is not a promise about every internal mechanism
of a platform's dynamic loader/libc; it is a bound on Skald's implementation
and public ownership cost.

### Constant evaluation and optimization

The [binary64 compiler authority](../compiler/PHASES_AND_IR.md#target-independent-binary64-evaluation)
already isolates primitive evaluation from host arithmetic. Extend it only
where an exact math evaluator is implemented and independently tested.
Runtime delivery does not require immediate folding of every new operation.
Unsupported folds simply retain the executable operation.

Do not call host Rust/C `sin`, `pow`, `sqrt` or other math functions from a
constant-folding pass and assume their bits are target results. Initially keep
libm-backed approximate calls executable, even for constant operands. Retain
the existing conservative policy for NaN-producing arithmetic unless a separate
change explicitly proves and reviews the stronger rule. Exact representation
operations may preserve known NaN bits according to their own contract.

Explicit `fma` must remain fused, and ordinary multiply-plus-add must remain
unfused. `x + 0.0`, `0.0 * x`, cancellation and reassociation are not generally
valid float simplifications. Do not replace accurate helpers with their naive
compositions, infer that a pure float result is finite, or change `powi` order.
Constant and dynamic input behavior must agree across both MIR profiles.

## Validation and release evidence

### Semantic cases

Use raw bits for zeros, extreme finite values, every exponent boundary,
subnormal transitions, infinities, several positive/negative quiet NaNs and
signaling NaNs. Verify exact representation operations without first evaluating
floating arithmetic on the fixture. Numeric NaN tests inspect classification,
not an unspecified payload.

Every exported function needs source-to-native coverage with direct and
qualified/selective imports. Representative functions also need ordinary
function-value calls, static initializers, produced/nested operands, and both
optimization profiles. Negative tests cover wrong exact types, invalid
intrinsic declarations, spoofed module identities and modified wrapper bodies.
`clamp` needs invalid-bound panic/trace tests, including a NaN value with invalid
bounds and signed-zero bounds. Integer casts after rounding retain their
existing checked failures; do not reinterpret a known failure as a source error.

Cover at least:

- All rounding ties/signs, already-integral large inputs and zero sign results.
- Selection policies in both operand orders, including NaNs and opposite zeros.
- `sqrt(-0.0)`, tiny square roots, FMA cancellation/overflow avoidance and
  examples where fused and unfused results differ.
- Hypot and inverse-hyperbolic inputs that expose unsafe intermediate squares.
- Tiny arguments for `exp_m1`/`ln_1p`, and complementary error-function tails.
- Every power special-case branch, exponents around `2^53`, and `powi` at both
  `i64` extremes, with negative/zero/infinite/NaN bases.
- Trig range reduction for huge finite inputs, inverse domains and all atan2
  signed-zero/infinity quadrants.
- Remainder ties, huge quotient ratios, nonfinite operands and exact-zero signs.
- Subnormal decomposition/recomposition, extreme `i64` scaling exponents,
  adjacent-value endpoints and total ordering of distinct NaN encodings.

### Independent numerical reference

Generate a retained corpus from MPFR or an equivalently reviewed independent
high-precision oracle. Record tool/version, input and expected output bits,
rounding policy, precision convergence procedure, category and per-function
acceptance threshold. Binary64 simulation must handle subnormal rounding and
exponent limits correctly: merely setting precision to 53 bits is insufficient.
MPFR documents an explicit binary64 emulation procedure involving exponent
limits and subnormalization in its [manual](https://www.mpfr.org/mpfr-current/mpfr.html).

Keep oracle generation out of normal build/test dependencies; commit its small
generator and resulting fixtures when implementing the library. Generate hard
cases as well as deterministic random/stratified inputs. For `powi`, test the
specified operation sequence independently and measure real-result error
separately rather than holding it to a nonexistent single-rounding guarantee.
Comparing a runtime wrapper with the same libm call is useful ABI plumbing
coverage, not an independent accuracy test.

Approximate assertions must first handle NaNs and infinities explicitly, then
apply the chosen finite error metric. Do not use only
`if abs(actual - expected) > tolerance`: an unexpected NaN would pass. ULP/bit
distance tests and combined absolute/relative tests have different purposes;
use exact bits for specified results and suitable qualified comparisons for
approximate ones. Identity checks alone are not numerical oracles.

### Compiler/runtime and performance checks

Extend owner-local Rust verification tests, C runtime harnesses and Skald
goldens. Check wrong op arity/types/effects, malformed lowered forms, target
capability rejection/fallback, register clobbers, runtime symbols and final
link ordering. Test emitted assembly and normal executable compilation so
manual `-lm` linkage is not the sole success path. Include FMA fallback on the
baseline CPU profile and classification/sign tests under optimized C builds.

For efficiency, inspect emitted code before promising speed:

- Direct abs/sign/classification/sqrt calls must not bounce through Skald and
  C wrapper layers or allocate.
- Libm-backed direct calls should have one runtime call path; paired results
  must not allocate or introduce a hidden generic container.
- Measure tiny-call loops, dependent chains and mixed numeric kernels against
  an equivalently strict C reference, with dynamic inputs and consumed results.
- Record call counts, assembly, allocations, code size and timings. Separate
  ordinary indirect-call costs from direct lowering and inherent libm cost.
- Do not require a broad inliner, vectorizer or compiler optimization roadmap
  to make this library usable. Promote additional optimization work only from
  measured evidence.

Use existing Makefile validation interfaces. During implementation run focused
math goldens, affected compiler tests and runtime harnesses; the full delivery
gate is `make check`, with `make msrv-check` when Rust support/manifests are
affected. The roadmap should give precise focused commands as their targets
and test paths land. Do not add a separate CI system for math.

## Relationship to Niflheim and implementation sequencing

Niflheim's `std/math.nif` and `runtime/src/math.c` are useful references for
scalar runtime wiring and explicit NaN/zero-aware min/max. Its API is a smaller
curated libm subset, with C ties-away rounding and no intrinsic fast path for
the cheap operations in that wrapper architecture. Reuse its lessons and
relevant cases, not its public contract wholesale. The existing
[Traci capability probes](../../tests/measurements/traci_port/feasibility_27383e9c/README.md)
already establish scalar libm ABI feasibility; they do not qualify this design's
accuracy, breadth, intrinsic lowering or normal linker integration.

Suggested dependency order for a later implementation roadmap:

1. Freeze module/API names, special-case/accuracy tables, constant bits, result
   classes and the runtime/link policy. Prepare independent numeric fixtures.
2. Establish representation helpers/constants and the validated intrinsic/
   forwarder path through checked compiler phases, including function values.
3. Deliver efficient exact operations, rounding, selection, square root,
   decomposition/scaling and correctly rounded FMA with baseline fallback.
4. Deliver the complete qualified elementary, hyperbolic and error-function
   surface plus `powi` and composed angle conversions, using the shared link path.
5. Complete numerical qualification, emitted-code/performance review, negative
   verification coverage and living documentation; close the cumulative roadmap.

These are ordering boundaries, not claims that each item fits a single PR.
The roadmap must split work by phase/library ownership and preserve a working,
reviewable implementation at each boundary. No Traci work is a prerequisite.

Review should explicitly accept the propagating `min`/`max` policy, the two
named rounding policies, zero-preserving signum, invalid-bound clamp panic,
representation ordering, specified `powi` sequence, qualified-libm accuracy
model, namespace-class constants and the narrow intrinsic-forwarder mechanism.
These are concrete proposed choices; none should be silently replaced by the
host library's defaults during implementation.
