# Standard math goldens

The complete frozen scalar API is implemented. These goldens exercise ordinary
source functions, qualified native functions, representation helpers, constants
and inline results against independent retained data. The [contract](../../../docs/language/MATH.md)
owns availability and semantics; the [completed roadmap](../../../docs/archive/STANDARD_MATH_ROADMAP.md)
records numerical/composition, performance and cumulative validation.

`math.golden.toml` owns all sources here. The constants program imports the
provider under `cases/`, generated from the independent retained oracle data.
It checks every constant's exact bits/type, including NaN encoding and signed
limits. Run `make math-reference-test` to check that provider is current;
regeneration instructions live in the [oracle README](../oracles/standard_math/README.md).

The result program checks public final fields, explicit and synthesized copies,
whole-value assignment, value parameters/results, nested inline fields, static
initialization dependencies and preservation of zero/signaling-NaN bits. The
primitive-only probe supports emitted-code inspection without assertion-library
failure paths. Negative cases reject namespace-class construction, static/field
replacement and unsigned exponent construction. Default, optimization-none and
reachability-disabled variants exercise ordinary static and inline lifecycle.
The constants and result tests need no math intrinsic or external aggregate ABI.

```sh
make golden-filter GOLDEN_FILTER='standard_math/**'
```

To inspect static activation and allocation references without assertion failure
paths, emit the primitive-only probe in each MIR profile:

```sh
target/golden/skac tests/golden/standard_math/inline_probe.ska --emit asm -o /tmp/math-inline.s
target/golden/skac tests/golden/standard_math/inline_probe.ska --mir-optimization none --emit asm -o /tmp/math-inline-none.s
```

The reachable assembly should reference no `ska_rt_alloc`, `ska_rt_free` or
math-runtime helper. Its static-init trace contexts should name only
`Constants.pi`, `Limits.min_positive_subnormal` and `Limits.min_normal_exponent`.
This checks these values use the existing field-grained activation path;
reachability-disabled goldens separately check the complete declared surface.

The abs cases check exact non-sign bits for both signs of finite/subnormal values,
zeros, infinities and quiet/signaling NaNs; ordinary function-value calls;
qualified/selective imports; one-time argument effects; pure static initialization;
and effectful lookalikes. Compile-fail cases reject foreign intrinsic identities,
private leaf imports and non-f64 arguments. Certified direct-call expansion is implemented; indirect calls retain ordinary bodies.

Forwarder-order cases check nested argument effects and managed temporary cleanup.
The custom standard-library provider under `cases/changed_forwarders/` deliberately
adds counter writes to the canonical wrappers. Its direct calls, function values
and static initializer must preserve those writes instead of expanding a changed
body. The provider belongs to its spec's replacement standard-library root.

For direct-call inspection, emit `forwarder_order.ska` with each MIR profile.
It must have no calls to the abs/to_bits/from_bits wrappers. Emit `abs.ska` to
check the same absence of direct calls while retaining callable wrapper bodies
for its three function values. Ordinary calls to effectful test helpers remain.

The representation cases consume retained binary64-definition fixtures and an
explicit table of 20 encodings covering both signs of zeros, subnormal/normal
boundaries, finite extremes, infinities and signaling/quiet NaN payloads. All eight
predicates and both adjacent-value results are checked for every encoding. All
400 ordered pairs check exact comparison results against the table's order,
including antisymmetry and transitive ordering. Function-value calls exercise
boolean, floating and signed results. The order program checks effects across
optional unwrapping, managed temporary cleanup and explicit comparator sorting.

To inspect direct representation lowering, emit `representation_probe.ska` with
`--emit asm` under the default and `--mir-optimization none` profiles. The
`probe` function must have no calls or floating arithmetic/comparisons. The whole
assembly still contains ordinary entry/ABI code and may retain unrelated class
methods in the unoptimized profile; those are outside the primitive probe.

The selection matrix checks all ordered pairs of fourteen explicitly ordered
non-NaN encodings, both argument orders with four signed signaling/quiet NaNs,
and every NaN pair. Expected numeric selection comes from table position, not
production order-key logic. It checks all six function values and exact copysign
bits. Retained binary64-definition fixtures independently cover all seven sign,
selection and clamp functions; `make math-reference-test` rejects stale consumers.

Clamp cases cover equal signed-zero bounds, infinities, finite interval endpoints,
NaN values, static initialization and argument order. Failure cases assert the
fixed message and exact direct, indirect and static-initializer traces in both
MIR profiles, plus trace omission. The changed-wrapper provider also checks
counter writes in a binary sign-copy wrapper. Managed temporary cleanup and
optional RHS control effects exercise the shared operand-preservation path.

Emit `selection_probe.ska` with `--emit asm` under each MIR profile to inspect
the dynamic `probe` function: it must contain no calls, floating operations or
hardware minimum/maximum instructions. Ordinary entry and unrelated retained
class methods elsewhere in the assembly are outside that probe.

The rounding consumer reads the generated `rounding_input.txt`: 8,796 encodings
cover every exponent and sign, zero/maximal fractions, halfway neighbors, carry
boundaries and 512 reproducible mantissa samples. Every case checks all six
operations through both direct and function-value calls against an independent
exact-rational oracle. Regeneration and retained metadata live in the
[oracle README](../oracles/standard_math/README.md). Cast failures separately prove
rounding does not bypass integer conversion checks. Context cases cover nested
operations, source order, static initialization, managed cleanup and preservation
of values across an internally control-changing RHS with a pure input.

Emit `rounding_probe.ska` under both MIR profiles to inspect baseline lowering.
Its dynamic `probe` must have no calls to math wrappers, float-to-integer conversion,
SSE4.1 `roundsd` or floating-environment mutation. `fract` may use ordinary SSE2
subtraction. Existing internal shift guards retain unreachable panic paths in both profiles; all generated counts are constant or masked
within range. They are separate from an explicit cast in the probe's `main`.

Square-root cases consume 12,972 encodings from `square_root_input.txt`, covering
every exponent and both signs, zero/minimal/maximal fractions, square neighbors,
nonfinite/domain values and 512 reproducible mantissa samples. Direct/function-value
calls require exact result bits except numerical NaNs. Context cases cover live
inputs across the root, nested roots, argument order, optional unwrapping, managed
cleanup, statics and effectful lookalikes. A changed canonical wrapper retains its
counter writes. Compile-fail cases reject manufactured/private/wrong-type leaves.

Emit `square_root_probe.ska` with `--emit asm` under either MIR profile. Its dynamic
`probe` must contain one `sqrtsd` and no calls. The constant-input root in `main`
also remains a native `sqrtsd`; root calls must not reference math-runtime/libm
symbols. Ordinary entry/ABI code elsewhere remains unchanged.

FMA consumes 4,679 exact-rational triples through direct and function-value calls
under three profiles. Fixtures cover fused/unfused differences, overflow
cancellation, gradual underflow/ties, zero signs, infinities and NaNs. Context tests
cover all three argument snapshots across optional control effects, managed cleanup,
static initialization, nested calls, live values across the runtime call, changed
wrapper effects and ordinary lookalikes. Emit `fma_probe.ska` under either profile:
its dynamic probe must call `ska_rt_math_fma` once, with no public-wrapper call or
unconditional FMA3/AVX instruction. CLI and golden linking supplies `-lm` after the
archive; runtime C tests use the same independently generated compact fixtures.

Remainder cases consume 8,960 exact-rational pairs through both policies and
both direct/function-value calls in three profiles. They cover every normal
exponent with tiny divisors, halfway quotients across normal/subnormal scales,
both zero/divisor signs, nonfinite classes, large quotients that lose integer bits,
and 512 reproducible pairs. Context cases cover later-operand control effects,
managed cleanup, statics, nesting, live values across both adapter calls, changed
canonical wrappers and effectful lookalikes. Compile-fail cases reject private,
wrong-type and spoofed leaves; existing operator tests still reject floating `%`.

Emit `remainders_probe.ska` under either MIR profile. Its dynamic `probe` must
contain one `ska_rt_math_rem_trunc` and one `ska_rt_math_remainder_nearest` call,
without public-wrapper calls, floating division, quotient-to-integer conversions
or inline x87 remainder instructions. Ordinary entry/ABI and unrelated retained
methods elsewhere in the assembly are outside that probe.

Binary decomposition consumes 13,102 encodings: every normal exponent with both
signs and zero/minimal/maximal fractions, subnormal leading-bit boundaries,
nonfinite values and 512 reproducible encodings. Each input checks direct and
function-value inline results plus exact recomposition with `scale_pow2`.
Scaling consumes 25,794 pairs covering all output-exponent transitions,
subnormal ties/carries across input exponents, full-width integer extremes and
recomposition pairs. Both consumers run under three MIR/pass profiles.
Context tests cover inline copy/assignment/transport/static storage, argument
order, optional exponent control effects, managed cleanup, live values across
scaling, nesting, changed-wrapper effects and ordinary lookalikes. Compile-fail
cases reject manufactured/private/wrong-type scaling leaves.

Emit `exponents_probe.ska` under either MIR profile. Its dynamic `scale` function
must use one `ska_rt_math_scale_pow2` call with an unchanged integer exponent,
without a public-wrapper call, floating exponent cast or power computation.
The `split` path uses ordinary inline result transport and source bit logic;
it must not reference a decomposition runtime symbol, C output-pointer ABI or
Skald allocation service. Unrelated retained methods and entry code elsewhere
in the assembly are outside these probes.

Exponential/logarithmic cases consume 1,248 independent records for all seven
functions: 135 definition-based special cases and 1,113 directed-MPFR cases.
The consumer checks direct and function-value calls in three profiles. Exact
classes/zero signs precede the four-step finite comparison; wrong NaNs,
infinities, signs or zero underflows cannot pass by distance. Tiny-argument
examples explicitly distinguish `exp_m1`/`ln_1p` from naive compositions.
Context cases cover statics, optional control effects, managed cleanup for every
function, argument order, nested functions, live values across consecutive calls,
changed canonical wrappers and an effectful lookalike. Compile-fail cases reject
manufactured/private/wrong-type leaves.

Emit `exp_log_probe.ska` under either MIR profile. Its dynamic `probe` must have
one prefixed runtime call per family function, without public-wrapper calls,
allocations or inline x87 transcendental approximations. The [qualification record](../oracles/standard_math/EXP_LOG_QUALIFICATION.md)
owns C-adapter observations, provenance and replay commands; source consumers
independently enforce the same frozen bounds through the checked compiler path.

Real-root/magnitude/power tests consume 2,478 independent cases, including the
foundation's original cube-root input. All three functions execute through direct
and function-value calls in three profiles. Cases cover negative real cube roots,
large/tiny scaled magnitudes, all signed infinity/NaN precedence pairs, ordered
power identities/domains, nonintegral exponents, parity around `2^52`/`2^53`,
signed zero/infinity results and final underflow/overflow. The shared spec-owned
`cases/qualified_checks.ska` enforces exact classification/sign rules before
finite distance checks for both this family and exponentials/logarithms.

Context cases cover static activation, optional later-operand control effects,
source snapshots, managed cleanup, nested operations, live values across calls,
changed canonical bodies and an effectful power lookalike. Negative cases reject
manufactured/private/wrong-type leaves. Emit `roots_power_probe.ska` in either MIR
profile: its dynamic function must contain one runtime call per operation, with
no public-wrapper/allocator call, integer exponent conversion, square composition
or inline x87 power approximation. The [family qualification](../oracles/standard_math/ROOTS_POWER_QUALIFICATION.md)
owns native observations and reproducible commands.

Forward trigonometry consumes 1,323 scalar cases, including all three original
foundation inputs, with direct/function-value calls in three profiles. Huge
finite arguments, rounded pole/constant neighbors, signed zeros/nonfinite inputs,
subnormals and deterministic samples enforce four-step finite qualification with
exact classes/signs. `sin_cos.ska` separately consumes 440 component records,
checking both fields against matching MPFR enclosures instead of comparing to
separate source calls or assuming an exact rounded identity. Angle conversion
consumes 880 exact one-multiply compositions using independently certified factors.

Context cases cover single argument evaluation, aggregate function values, inline
copy/assignment/transport/field/static storage, optional control effects, managed
cleanup, live components across calls, nested conversions and effectful lookalikes.
Replacement-library cases preserve changed scalar/paired/conversion bodies and
changed public bit-helper effects. The three invalid-leaf cases cover private,
wrong-type and manufactured trig declarations.

Emit `trigonometry_probe.ska` under either profile. Its dynamic scalar function
must contain three checked runtime calls. Inspect `std::math::sin_cos` for two
scalar calls and ordinary inline construction, without allocation or a C paired
symbol. Each `std::math::to_radians`/`to_degrees` body must contain one `mulsd`,
no other floating arithmetic and no runtime/wrapper/helper call in the canonical
library. The source probe callers themselves keep ordinary calls to compositions.
The [qualification record](../oracles/standard_math/TRIGONOMETRY_QUALIFICATION.md)
owns native observations, paired certificates and factor provenance.

Inverse trigonometry consumes 3,276 independent records (2,678 directed MPFR
cases and 598 definition cases) for asin/acos/atan/atan2. Direct/function-value
calls run in three profiles. Endpoint/domain neighbors, signed zeros/infinities,
all atan2 quadrants, NaN precedence, broad finite exponents and unbalanced ratios
exercise four-step accuracy and exact special cases. Principal ranges and atan2
result signs are checked separately, including underflowed signed zeros.
Context and replacement-provider cases retain argument order, optional later
control flow, static initialization, managed cleanup, live values across calls
and ordinary wrapper/lookalike effects. Negative cases cover private, wrong-type
and manufactured leaves.

Emit `inverse_angles_probe.ska` under either profile. Its dynamic scalar function
must contain exactly one call to each of `ska_rt_math_asin`, `_acos`, `_atan` and
`_atan2`, with no public-wrapper/allocator call, intermediate division, integer
conversion or inline x87 approximation. Atan2 receives y in XMM0 and x in XMM1.
The [qualification record](../oracles/standard_math/INVERSE_ANGLES_QUALIFICATION.md)
owns native observations, independently certified angular constants and range
replay alongside the common classification/distance checker.

Hyperbolic tests consume 3,778 independent cases (3,087 directed MPFR and 691
bit-definition records) through direct and function-value calls in three profiles.
Both signs, dyadic odd/even samples, subnormals, tiny inputs, pole/domain neighbors,
finite saturation/overflow and huge inverse inputs enforce four-step finite
qualification and exact specified classes/signs. Separate checks retain
cosh >= 1, tanh in [-1,1] and acosh >= 0. Context cases cover statics, optional
control effects, single evaluation, managed cleanup, nesting, live values across
native calls, changed wrappers and ordinary lookalikes. Negative cases reject
manufactured, private and wrong-type leaves.

Emit `hyperbolic_probe.ska` under either profile. Its dynamic scalar function
must contain exactly one call to each of `ska_rt_math_sinh`, `_cosh`, `_tanh`,
`_asinh`, `_acosh` and `_atanh`, with no public-wrapper/allocator call, intermediate
squaring, exp/log composition, conversion or x87 approximation. The [family
qualification](../oracles/standard_math/HYPERBOLIC_QUALIFICATION.md) owns native
observations and capture commands; the ordinary gates use retained independent
expectations without loading MPFR.

Error-function consumers replay 3,760 cases, including the two original
foundation records, through direct and function-value calls in three profiles.
Both signs, tiny inputs, signed zeros/nonfinite endpoints, ordinary values,
positive/negative tails, gradual underflow and final zero enforce the four-step
finite budget and exact classifications/signs. Erf/erfc ranges are checked
separately. Context cases cover statics, optional control effects, single
evaluation, managed cleanup, nesting, live values across native calls, changed
wrappers and ordinary lookalikes. Negative cases reject manufactured, private
and wrong-type leaves.

Adjacent MPFR-certified inputs at `0x403b39dc41e48bfc` and `0x403b39dc41e48bfd`
straddle erfc's first rounded zero. Native/source cases retain the exact zero
boundary without requiring universal correct rounding of nonzero finite results.
Emit `error_functions_probe.ska` under either profile: its dynamic scalar body
must contain exactly one call each to `ska_rt_math_erf` and `_erfc`, without
wrapper/allocator calls, subtractive complement, conversion or x87 approximation.
The [family evidence](../oracles/standard_math/ERROR_FUNCTIONS_QUALIFICATION.md)
records all observations and the necessary native underflow correction.

Integer-power tests consume 3,540 independent exact sequence records through
direct and function-value calls in three profiles. Both i64 extremes, each
exponent bit, odd parity beyond 2^53, all base classes, gradual/final range loss,
reciprocal-before-squaring and multiplication-order witnesses retain the frozen
composition. NaN encodings remain unspecified; every other sequence result is
bit-exact. Context cases cover statics, optional argument control, base snapshots,
single evaluation even for exponent zero, managed cleanup, nesting, live values,
changed source bodies and ordinary lookalikes. Type/spoof failures reject wrong
base/exponent types, unsigned exponents and manufactured intrinsic leaves.

Emit `powi_probe.ska` under either profile. Its caller and `std::math::powi` keep
ordinary calls and loop control, with one reciprocal division and the two
multiply sites in the source algorithm. The power body must reference no native
power symbol or allocator and perform no exponent-to-f64 conversion. Existing
checked-shift publication for constant count one remains allowed. [Composition
evidence](../oracles/standard_math/POWI_COMPOSITION_EVIDENCE.md) owns separate
MPFR real-power comparisons; these observations do not set an accuracy budget
for the specified binary64 sequence.

The generated `complete_corpus.ska`/input pair replays all 21,694 common records
through every frozen function signature and all constants, using direct and
function-value calls in three profiles. It adds the four integer limit records
that previously appeared only in generated constant assertions. The layout
results program separately covers both inline constructors and every field.
`compositions.ska` uses frozen exact special cases and exact primitive operations
across families, without inventing a composed approximation budget. Static
initializers, optional/nested arguments, inline/function-value transport, managed
cleanup, live values and successful casts share the checked pipeline. The three
`composition_cast` runs let numerical NaN/infinity values flow through native or
source/inline operations before their explicit integer cast triggers the existing
cast panic. Existing detailed trace goldens retain attribution coverage.

The [complete audit](../oracles/standard_math/COMPLETE_NUMERICAL_AUDIT.md) reports
per-entry errors and exact checks with shared target/compiler/libc/flag provenance.
Capture/replay code deduplicates identical streams across six call-form/profile
runs while preserving each run's binding and summary. Corruption tests reject
missing runs/layouts, signature/export drift, stale evidence, rewritten summaries
and even self-consistently rehashed numerical/range failures. Ordinary reference
checks load neither MPFR nor a compiler. Source goldens execute current code.
