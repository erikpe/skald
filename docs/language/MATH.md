# Standard Scalar Math

Status: **public scalar API implemented; numerical and structural efficiency checks pass; closure pending**. This document
owns the accepted source API and numerical contract. Constants, inline result
classes, representation helpers, abs, sign/selection/clamp, rounding/fract, sqrt,
fma, both remainders, decomposition/scaling and the complete exponential/logarithmic
family, real cube root, safe magnitude, floating real power, forward trigonometry,
paired sine/cosine, angle conversions, inverse trigonometry, the complete
hyperbolic/inverse hyperbolic family and both error functions are implemented.
`powi` is implemented as an ordinary source composition. The complete numerical/
composition audit and structural efficiency checks pass.
[Retained measurements](../../tests/measurements/standard_math/efficiency_8401f7c9/README.md)
record observed costs and compiler follow-ups; cumulative closure remains tracked
by the roadmap.

`std::math::Constants`, `std::f64::Limits`, `SinCos` and `ExponentParts` use ordinary
source statics and inline values. Functions remain addressable through ordinary
function values. Canonical direct calls bypass public wrappers only when their
bodies are certified primitive forwarders; changed bodies retain their ordinary
semantics and costs. `clamp` and source bit decomposition keep ordinary bodies.

The [accepted design](../roadmaps/STANDARD_MATH_DESIGN_PROPOSAL.md) owns implementation
boundaries and rationale; the [roadmap](../roadmaps/STANDARD_MATH_ROADMAP.md) owns
delivery progress. Follow [types and values](TYPES_AND_VALUES.md) for existing
primitive arithmetic/casts and [status](STATUS.md) for availability.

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

Illustrative future source: constants and representation helpers are implemented;
this example also calls `hypot`, which remains unavailable:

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

## Frozen numerical API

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

Classification uses representation tests, without arithmetic on a signaling NaN.
Sign predicates answer a representation question: a NaN's sign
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

These helpers are ordinary addressable functions. Certified direct calls lower
to checked integer operations in either MIR profile, without runtime calls or
floating arithmetic/comparison. Representation ordering of NaN results depends
on the actual bits produced by preceding numerical operations.

For explicit representation sorting with `std::sort`:

```ska
import std::f64 as f;
from std::sort import Comparator, SortBy;

class RepresentationOrder implements Comparator<f64> {
    init() {}
    fn less(ref left: f64, ref right: f64) -> bool {
        return f::total_cmp(left, right) < 0;
    }
}
```

Pass a `RepresentationOrder` instance to
`SortBy<f64, RepresentationOrder>.array(values, order)` or `.vector(values, order)`.
This distinguishes negative and positive zero and orders every NaN encoding.
Ordinary comparisons, natural sorting and `BoxF64` equality/hashing retain their
existing contracts.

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

The six pure sign/selection helpers use checked integer bit operations, without
libm or hardware minimum/maximum NaN conventions. They support ordinary function
values and certified direct lowering in either MIR profile. `clamp` is an ordinary
source function; it is not certified as a pure primitive. Invalid-bound failures
retain its stack frame and participate in ordinary static-initializer effects.
Apart from `copysign`, numerical NaN result encodings remain unspecified even
where the implementation can return an input NaN unchanged.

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

These six ordinary addressable functions are implemented through certified direct
lowering in either MIR profile. Integer exponent/fraction operations implement
rounding, with no floating-to-integer conversion, SSE4.1 requirement, libm call or
floating-environment mutation. Finite `fract` uses exact subtraction from the
truncated value and restores the input sign at zero. Nonfinite fractional parts
are NaN; numerical NaN encodings remain unspecified.

Rounding and integer conversion are separate operations:

```ska
var integral: f64 = math::floor(-2.5); // -3.0
var integer: i64 = (i64) integral;    // explicit checked conversion
```

An integral-valued result may still lie outside an integer type's range. A later
cast retains the usual range checks and rejects NaNs, infinities and out-of-range
values; rounding does not grant an unchecked conversion or an implicit integer
result type.

### Roots, magnitude and fused arithmetic

`sqrt` is correctly rounded under the existing nearest, ties-to-even model.
It preserves either zero, returns positive infinity for positive infinity,
and NaN for negative nonzero values. The implemented ordinary function supports
function values and certified direct lowering to baseline SSE2 `sqrtsd` on x86-64.
It requires no wrapper/runtime call, libm linkage, reciprocal-root approximation or
floating-environment mutation for direct calls. NaN encodings remain unspecified;
negative-domain values return NaN rather than panicking. Constant inputs remain
executable native square roots rather than using a host constant folder.

`cbrt` is the real cube root, including
negative inputs, and preserves signed zero and signed infinity. Its implemented
scalar adapter uses C `cbrt`, including the negative real domain.

`hypot` returns a nonnegative result, positive zero for two zeros, and positive
infinity if either argument is infinite, **including an infinite/NaN pair**.
Otherwise any NaN produces NaN. For finite inputs it must avoid overflow or
underflow caused solely by forming intermediate squares; legitimate final
overflow and gradual underflow remain possible. The implemented adapter resolves
infinity/NaN precedence before calling C `hypot`, with an explicit positive-zero
result for two zero inputs. It does not compose squares and square root.

`fma` rounds the exact real product-plus-sum once to binary64. It must not be
expanded to two rounded operations. Finite product cancellation can therefore
produce a finite answer even when a separately rounded product would overflow.
Any NaN yields NaN; zero times infinity and an infinite product opposed by an
infinite addend yield NaN. Exact nonzero cancellation produces positive zero
under nearest rounding; adding two negative signed-zero terms produces negative
zero. The runtime can use C `fma` when the selected ISA lacks an FMA instruction;
its single-rounding role is documented by the [Linux math interface](https://man7.org/linux/man-pages/man3/fma.3.html).

The implemented `fma` is an ordinary addressable function with certified direct
lowering. On the baseline target, a direct call uses one checked runtime adapter
call to `ska_rt_math_fma`, backed by C `fma`. The compiler supplies ordered libm
linkage automatically. No unconditional FMA3/AVX instruction, source-visible errno,
extra numerical-domain panic or host-based constant evaluation is introduced.
The adapter is built under strict floating-point options, with contraction disabled
and the explicit C function kept as a library call. ABI version 9 is retained;
older version-9 archives missing the additive symbol fail normal linking.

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

The implemented exponential/logarithmic functions use strict scalar adapters:
`exp`/`exp2` call their C counterparts, `exp_m1` calls `expm1`, `ln` calls `log`,
`log2`/`log10` call their C counterparts, and `ln_1p` calls `log1p`. Small-argument
helpers are distinct operations, never subtraction/addition compositions. No
natural-log alias is added. Direct calls use one checked runtime path; function
values retain the ordinary wrapper. Numerical domain/pole/overflow results do not
panic or expose host errno/floating status. Constant inputs remain executable.

Finite results are qualified under the four-step policy below; special-value
classes and specified zero signs remain exact requirements. The retained
[family qualification](../../tests/golden/oracles/standard_math/EXP_LOG_QUALIFICATION.md)
records independent MPFR inputs, observed errors and host/compiler/libm provenance.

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

The implemented `pow` adapter applies the ordered cases above before native
finite evaluation. A private bit classifier determines integral/odd exponents
without converting them to integers: values with magnitude below one are
nonintegral after zero is handled; values at least `2^53` are even; remaining
finite encodings use their significand bits. Native `pow` receives a positive
base magnitude, and the adapter applies the specified odd-negative-base sign to
finite, zero and infinity results. This keeps domain decisions and signed
underflow/overflow explicit without replacing native real-power evaluation.

`cbrt`, `hypot` and `pow` are ordinary addressable functions with certified direct
lowering to one checked runtime adapter each. They add no power operator or
integer exponent conversion. `sqrt` retains its existing native correctly rounded
implementation. Finite qualification limits are four adjacent-value steps for
`cbrt`/`hypot` and eight for `pow`, with zero signs and special classes checked
separately. The [retained family qualification](../../tests/golden/oracles/standard_math/ROOTS_POWER_QUALIFICATION.md)
owns observations, independent data and supported-host provenance.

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

The implemented source function reinterprets the exponent as u64 and uses wrapping
unsigned subtraction for negative magnitudes, including `i64::MIN`. It evaluates
both source arguments normally, returns early for exponent zero, takes at most
64 loop iterations and omits the unused final square. Direct and function-value
calls use the same ordinary body; no intrinsic forwarding or runtime power symbol
is involved. Replacing the public body preserves its ordinary effects and result.

Initial reciprocal rounding is part of the specified sequence. With extreme
exponents it can even change the final class relative to real power: for the
predecessor of 1.0 and exponent `-2^62`, the sequence overflows while mathematical
real power remains finite. The [integer-power composition evidence](../../tests/golden/oracles/standard_math/POWI_COMPOSITION_EVIDENCE.md)
retains exact sequence fixtures and separate independently certified real-power
error observations; that comparison has no four/eight-step acceptance threshold.

### Trigonometry, inverse functions and angle units

Finite trigonometric input is in radians. Infinite input to `sin`, `cos` or
`tan` yields NaN. `sin` and `tan` preserve either zero; `cos` of either zero
is 1.0. A rounded pi constant is not the mathematical pi, so `sin(Constants.pi)`
is not promised to be zero. Large finite arguments require proper range
reduction; a naive remainder by a rounded tau is not an acceptable replacement.
The implemented `sin`, `cos` and `tan` functions use strict scalar C adapters with
explicit zero/nonfinite handling and native full-range reduction. Certified direct
calls use one checked runtime path; ordinary function values remain supported.
Finite results follow the four-step qualification policy, including large arguments
and neighbors of rounded angular constants. No x87 approximation sequence is used.

`asin` has range `[-pi/2, pi/2]`, preserves signed zero and rejects values
outside `[-1,1]` with NaN. `acos` has range `[0,pi]`, maps +1 to positive zero
and -1 to rounded pi, and rejects inputs outside `[-1,1]`. `atan` has range
`[-pi/2, pi/2]`, preserves signed zero and maps either infinity to signed rounded pi/2.
Range endpoints here are the independently rounded binary64 angular constants.

`atan2(y,x)` uses signs to choose the quadrant in `[-pi, pi]`, with result sign
matching `y` (including zero). Its branch cuts are explicit:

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

All four inverse functions are implemented through strict scalar adapters.
`asin` endpoints, `acos` endpoints, `atan` infinities and all zero/infinity
`atan2` axes and quadrants are normalized explicitly, with NaN precedence.
Ordinary finite inputs use the corresponding libm function; `atan2` receives
`y` then `x` directly, without dividing first. There is no general clamping or
rounded-pi composition. Certified direct and ordinary function-value calls
preserve argument evaluation order and changed wrapper effects.
The [inverse-angle qualification](../../tests/golden/oracles/standard_math/INVERSE_ANGLES_QUALIFICATION.md)
retains four-step finite evidence, independently rounded pi, pi/2, pi/4 and
3*pi/4 certificates, and separate principal-range/sign checks.

`sin_cos` has the corresponding sine/cosine contracts for each field. It need
not be bit-identical to two separate libm calls, nor satisfy a rounded
sum-of-squares identity exactly. A shared range-reduction implementation may
be used when qualified; the baseline does not require a nonstandard C `sincos`
symbol. `to_radians` and `to_degrees` are each one ordinary multiplication by
an independently rounded pi/180 or 180/pi factor, respectively. Their zeros,
NaNs and infinities follow that existing multiplication.

The implemented `sin_cos` is an ordinary source function returning
`SinCos(sin(x), cos(x))` into an inline destination. Its argument is evaluated once,
its component results survive both native calls, and copying, static storage and
aggregate-return function values use existing value semantics. No C `sincos`,
foreign output-pointer convention or paired heap box is introduced. Component
fixtures carry independently validated sine/cosine enclosures; tests do not
require identity with separate calls or an exact sum-of-squares result.

Conversions are ordinary source functions containing exactly one multiplication:
`to_radians` uses factor bits `0x3f91df46a2529d39`, and `to_degrees` uses
`0x404ca5dc1a63c1f8`. These independently round mathematical pi/180 and 180/pi,
rather than computing with a rounded pi at each call. Their bodies use no runtime
adapter or division. They preserve ordinary source-call/function-value behavior,
including effects if their public bit helper or their own body is replaced.
The [retained angular qualification](../../tests/golden/oracles/standard_math/TRIGONOMETRY_QUALIFICATION.md)
owns scalar observations, component certificates and factor/composition evidence.

### Hyperbolic and error functions

`sinh`, `tanh` and `asinh` preserve signed zero. `sinh` and `asinh` map signed
infinities to signed infinities; `tanh` maps them to +/-1.0. `cosh` is even,
maps either zero to 1.0 and either infinity to positive infinity.

`acosh` returns NaN below 1.0, positive zero at 1.0 and positive infinity at
positive infinity. `atanh` preserves signed zero, returns signed infinity at
+/-1.0 and NaN outside `[-1,1]`. Large finite `asinh`/`acosh` inputs must not
overflow merely because an intermediate square would overflow. All six functions
propagate NaN. Tanh stays in `[-1,1]`, cosh is at least 1, and valid acosh results
are nonnegative.

All six hyperbolic functions are implemented through strict scalar libm adapters.
Adapters explicitly own the zero, pole, infinity and domain cases above. Ordinary
finite inputs use the corresponding native algorithm, including stable tiny-input
and large-inverse evaluation. They are not compositions of exp/log and squaring.
Legitimate sinh/cosh overflow remains a numerical infinity, without a language
panic. Certified direct calls use one checked runtime path; ordinary function
values and changed public wrapper effects retain their source semantics.
The [hyperbolic qualification](../../tests/golden/oracles/standard_math/HYPERBOLIC_QUALIFICATION.md)
retains four-step finite evidence and separate range checks. It covers both signs,
subnormals, near-pole/domain inputs, saturation, overflow and huge finite inverse
inputs; it does not promise universal correct rounding or shared last bits.

`erf` preserves signed zero and maps signed infinities to +/-1.0. `erfc` maps
either zero to 1.0, negative infinity to 2.0 and positive infinity to positive
zero. Both propagate NaN. Their stable evaluation, particularly the positive
tail of `erfc`, makes them useful foundations for later probability libraries.
Erf stays in `[-1,1]` and erfc in `[0,2]`, including positive zero after final
underflow. All finite results follow the four-step qualification policy, with
classes and zero signs checked before numerical distance.

Both functions are implemented through separate strict scalar adapters, with
explicit zero/NaN/infinity handling. Finite erfc uses its own native algorithm;
it is not computed as `1 - erf(x)`. A narrowly certified positive-zero cutoff
corrects native double rounding at the erfc underflow boundary: the first
binary64 input whose mathematical result rounds to zero has bits
`0x403b39dc41e48bfd`. Independent directed enclosures at that input and its
predecessor establish the cutoff, and decreasing erfc remains rounded zero
above it. Remaining finite evaluation uses the corresponding libm function.
There is no general clamping or claim of universal correct rounding.
The [error-function qualification](../../tests/golden/oracles/standard_math/ERROR_FUNCTIONS_QUALIFICATION.md)
owns the retained tail, gradual-underflow, cutoff and range evidence. Certified
direct calls and ordinary function values preserve changed wrapper effects.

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
native mapping for `rem_trunc`; C `remainder` supplies the nearest/ties-even
quotient policy for `remainder_nearest`.

Both functions are implemented as ordinary addressable wrappers with certified
direct lowering to one checked binary64 runtime call each. Their remainders are
exact, including for huge exponent ratios and subnormal results. No rounded
floating quotient, integer cast, quotient overflow or numerical-domain panic is
introduced; numerical NaN encodings remain unspecified. Normal executable links
supply libm automatically through the strict math adapter boundary.

The policies differ from signed integer `%`, whose quotient floors and whose
nonzero remainder has the divisor's sign: `-7 % 3` is `2`, while
`rem_trunc(-7.0, 3.0)` is `-1.0`. A nonzero truncated remainder has the dividend's
sign; a nearest remainder may have either sign. Reversing the divisor sign leaves
both remainders unchanged. Floating `%` remains unavailable.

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

`split_exponent` is implemented with ordinary source bit logic and inline
`ExponentParts` construction. Normal values replace the exponent field directly;
subnormals normalize their significand in at most six bounded shift steps.
It performs no floating arithmetic or C pointer-output call. Its ordinary body
supports direct calls, function values, copying, transport and static storage.

`scale_pow2` has an ordinary addressable wrapper with certified direct lowering
to a checked `f64`/`i64` runtime call. The adapter handles zeros and nonfinite
inputs first. For finite nonzero inputs, exponents above 2098 give signed infinity
and exponents below -2098 give signed zero. The remaining range fits even a
minimum-width C `int` and reaches `scalbn` for one final nearest/ties-even rounding.
The full exponent is tested before narrowing; no power-of-two intermediate is
materialized. Scaling a finite decomposition's significand by its exponent
recomposes the original input exactly, including subnormals.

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


## Complete numerical audit

The [per-entry numerical audit](../../tests/golden/oracles/standard_math/COMPLETE_NUMERICAL_AUDIT.md)
reconciles all 60 functions, 24 constants, two result layouts and four fields
with source signatures, private leaves and runtime exports. It retains current
host/libc/compiler/flags provenance, exact-result checks and per-function worst
finite error/classification/sign/range results. Every function executes through
direct and function-value calls under both MIR profiles and with reachability
disabled, against the entire independent common corpus. Typed layout construction,
copying, transport and static storage execute in all three profiles as well.

This is sampled conformance evidence, not an exhaustive input-space or universal
correct-rounding claim. Existing broad family sweeps, special-case/range checks,
malformed compiler-product checks, strict runtime tests and independent
composition oracles remain required. Cross-family tests preserve exact special
results, inline field transport, static activation, optional argument order and
explicit casts. Numerical NaNs/infinities do not panic until an explicit invalid
integer cast; invalid clamp bounds retain their separate language panic.
