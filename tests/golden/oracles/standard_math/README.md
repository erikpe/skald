# Standard math conformance foundation

This non-discovered oracle directory supports the frozen [math contract](../../../../docs/language/MATH.md).
These oracle fixtures define expectations independently of the library implementation.

- `manifest.json` inventories 60 frozen implemented functions, 24 constants, two result
  types and four fields, with exact signatures, numerical category and roadmap
  owner. Integer limit constants include their exact values.
- `recipes.json` is the independently reviewable input set: binary64-definition
  cases plus positive MPFR expressions for constants and a separate whitelist of
  flat signed unary calls for exponential/logarithmic qualification.
- `corpus.json` retains 21,694 cases, including all floating constants, signed-zero,
  signaling-NaN and subnormal abs cases, and initial elementary-function inputs.
  All functions now have complete-corpus native replay plus their owning broad
  sweeps. This remains sampled evidence, not an exhaustive accuracy guarantee.
- `reference.py` validates data, typed inputs/results, provenance and acceptance
  policies. It compares binary64 representations before considering distance,
  distinguishing wrong classes, signs, zeros and unexpected NaNs.
- `generate.py` is an optional MPFR generator; `test_reference.py` needs only
  Python's standard library. No native compiler or MPFR is loaded by the reference tooling checks.

Run `make math-reference-test` from the repository root. This target is included
in `make test-core` and therefore `make check`. Tests cross-check function
identities/signatures against the frozen contract, retained recipes against
cases, basic constant values, corrupt schemas/encodings, categories, convergence
certificates, comparison failures and typed result layouts. Review manifest
changes alongside the source contract. The retained manifest's task ownership
is historical delivery metadata linked to the archived roadmap; it does not
select implemented features or current test coverage. Tests use semantic
families and exact public identities.

To regenerate, install a compatible MPFR shared library in the development
host's loader path, then run:

```sh
python3 tests/golden/oracles/standard_math/generate.py
make runtime-test
python3 tests/golden/oracles/standard_math/qualify_exp_log.py
python3 tests/golden/oracles/standard_math/qualify_roots_power.py
python3 tests/golden/oracles/standard_math/qualify_trigonometry.py
python3 tests/golden/oracles/standard_math/qualify_inverse_angles.py
python3 tests/golden/oracles/standard_math/qualify_hyperbolic.py
python3 tests/golden/oracles/standard_math/qualify_error_functions.py
make golden-tools
python3 tests/golden/oracles/standard_math/audit_qualification.py
make math-reference-test
```

The generator uses MPFR's documented C structure layout and primitive functions
via `ctypes`; its precision/exponent types follow the MPFR C `long` ABI. It
records the actual MPFR version. It imports no host transcendental algorithm
and converts exact input bits directly to MPFR. Each supported positive
expression is enclosed using downward/upward rounding at 128 bits, doubling
through 4096 bits if needed. Division reverses the denominator's rounding
bound. Each endpoint is converted directly with `mpfr_get_d` in nearest/ties-even
mode, including binary64 subnormal rounding. Matching endpoint encodings certify
the final rounding; disagreement at the precision cap is a hard generation
failure. No intermediate conversion to binary64 supplies a nested argument.
This avoids both host-libm dependence and double rounding at underflow.

The initial expression language is deliberately limited to positive expressions
with known monotonicity; trig/error functions accept exact literal inputs only.
Additional domains/functions need explicit enclosure support and tests when their
families land. Do not extend it by calling arbitrary MPFR symbols or assuming
all functions are monotone. Special-value raw-bit fixtures do not pass through
Python floating arithmetic or MPFR's NaN representation.

Regeneration was performed twice with MPFR 4.2.1 during the foundation task and
produced identical bytes. Ordinary checks validate the retained certificates
and inputs; they do not rerun or independently prove MPFR computations. Future
native consumers must apply each record's comparison policy and budget (four
adjacent-value steps for qualified unary functions/hypot; eight for real pow).
Exact/representation cases have zero budget, and specified compositions are
checked against their operation sequence rather than a single-rounding oracle.
Use spec-owned providers under `cases/` and external fixture data when adding
executable golden consumers; do not copy this tooling into compiler production.

The generator also updates the spec-owned provider
`tests/golden/standard_math/cases/constant_checks.ska`, which checks every floating
constant against retained bits and every integer limit against its exact value.
`make math-reference-test` rejects a stale generated provider. The library source
is maintained separately and is never generated as an oracle expectation.

Eleven binary64-definition records cover every representation helper, including
signaling NaNs, signed subnormal endpoints and reversed negative NaN payload order.
The generator also writes `standard_math/cases/representation_checks.ska`;
ordinary reference checks reject a stale consumer or missing family identities.
The source golden adds a broader table of exact boundary expectations and checks
all pairs in its explicit representation order. None of these expected results
uses host floating arithmetic, libm or MPFR NaN handling.

Thirty-six further binary64-definition records cover sign/selection/clamp,
including both NaN argument orders, both zero ties, numeric-preferred NaNs,
signaling copysign payloads, zero-preserving signum and valid clamp boundaries.
`standard_math/cases/selection_checks.ska` is generated alongside the existing
consumers. Numerical NaN records check classification, not a particular payload.
The shared scalar-fixture renderer applies the retained policy without computing
expected floating results. Invalid clamp bounds are checked by executable panic
goldens because the retained numerical-result schema does not describe failures.

Rounding adds 96 compact binary64-definition records and a separately retained
8,796-row native sweep in `standard_math/rounding_input.txt`. `rounding.py` decodes
binary64 into exact `Fraction` values, computes integer quotients/remainders, and
encodes only exactly representable results. It rejects any encoding step requiring
rounding. It uses no Python floating arithmetic, host libm or MPFR. The sweep
covers all 2,048 exponent fields with both signs and zero/maximal fraction fields,
halfway/carry neighbors and 512 inputs from a fixed 64-bit recurrence seeded with
606. NaN results are checked by classification; zeros use exact sign bits.

Regenerate the dependency-free sweep from the repository root with:

```sh
python3 tests/golden/oracles/standard_math/rounding.py
make math-reference-test
```

The general MPFR regeneration command also writes this sweep. Ordinary checks
compare retained sweep bytes and compact records with the rational definitions,
round-trip exact encodings, and check the frozen halfway examples independently.
The complete reference suite now has 16 tests. Compact metadata avoids duplicating
all sweep rows in both JSON recipe and corpus; the native consumer owns the data.

Square root adds 19 compact records and 12,972 native sweep rows. `square_root.py`
uses integer square root of an exact scaled rational and compares squared midpoint
bounds to choose nearest/ties-even encodings. It uses no host floating arithmetic,
libm or MPFR. Independent tests certify each positive finite result against the
squared midpoints of its adjacent binary64 encodings, round-trip exact squares,
and check fixed roots such as sqrt(2), minimum subnormal and minimum normal.
The native sweep covers all exponent fields and signs, zero/minimal/maximal
fractions, neighbors of exact squares and 512 recurrence inputs seeded with 707.

Regenerate with `python3 tests/golden/oracles/standard_math/square_root.py`;
the general MPFR generator also updates this sweep. `make math-reference-test`
checks retained bytes and records without MPFR. There are now 19 reference tests.
Numerical NaNs are checked by classification, including all negative nonzero
inputs; signed zeros and positive finite roots use exact bits.

`exact_binary64.py` owns the shared rational decode/encode and power-of-two
helpers used by rounding, square-root and FMA qualification. Family modules retain
their own algorithms, case selection and retained-data consumers.

FMA adds 77 compact records and 4,679 native triples. `fma.py` computes finite
products/sums as exact rationals, then rounds once with ties-to-even and explicit
underflow/overflow. Special-value classification and zero-sign rules are separate.
It uses no host floating arithmetic, libm or MPFR. Fixed examples distinguish
fused/unfused arithmetic and finite overflow cancellation; sweep cases broaden
exponent/cancellation coverage and use 512 recurrence triples seeded with 808.

`python3 tests/golden/oracles/standard_math/fma.py` regenerates both the native
`standard_math/fma_input.txt` and C `tests/runtime/math_reference_cases.h` consumers;
the general generator also updates them. Ordinary checks compare retained bytes
and records, plus exact underflow/overflow halfway examples. There are now 40
reference tests. Both the C runtime harness and native source consumer enforce
zero-budget bits or numerical NaN classification against these independent data.

`remainders.py` adds 336 compact records (168 pairs for two policies) and 8,960
native pairs. It computes the mathematical quotient with unbounded rational/
integer arithmetic, chooses the truncated or nearest/even integer, then requires
the exact residual to be representable. It uses no host floating arithmetic,
libm or MPFR. Independent certificates check integral quotient, remainder bounds,
dividend signs, tie parity and exact zero signs for every finite sweep pair.
Fixed examples cover both tie parities and extreme ratios that would overflow a
floating quotient or lose its integer bits. Scaled halfway pairs cover every
normal/subnormal scale; 512 recurrence pairs use seed 909.

`python3 tests/golden/oracles/standard_math/remainders.py` regenerates
`standard_math/remainders_input.txt` and `tests/runtime/remainder_reference_cases.h`;
the general generator also updates them. Ordinary checks compare retained records
and consumer bytes, then C/native execution checks exact bits or numerical NaNs.

`exponents.py` adds 366 compact records, including ordinary `ExponentParts`
fields and signed integer exponent inputs. Rational logarithm bounds determine
the normalization exponent, and exact encoding produces the significand.
Certificates check its range, reconstruction equation, exponent limits and
bit-exact recomposition for all 13,102 decomposition encodings. Scaling uses the
exact rational result with one nearest/ties-even rounding. Magnitude bounds avoid
constructing astronomically large powers for full-width exponents. It uses no
host floating arithmetic, libm or MPFR, and does not duplicate the runtime's
universal exponent clamp or source bit-normalization algorithm.

The 25,794 scaling pairs include output-exponent transitions, underflow ties and
boundary carries for all normal input exponents, and decomposition recomposition.
The compact C corpus has 336 cases and covers both integer extremes, zeros,
nonfinite inputs, finite guard boundaries and final-rounding examples.
`python3 tests/golden/oracles/standard_math/exponents.py` regenerates
`standard_math/decomposition_input.txt`, `standard_math/scaling_input.txt` and
`tests/runtime/scaling_reference_cases.h`; the general generator also updates them.

The exponential/logarithmic family adds 1,248 records (135 definition cases and
1,113 directed MPFR enclosures) from deterministic `exp_log.py` recipes. Inputs
include signed zero/nonfinite classes, tiny nonzero arguments, one/pole neighbors,
normal/subnormal values, exp overflow/underflow threshold neighbors, exp2 exponent
transitions and 64 reproducible samples per function (seed 1111).

The generator's separate `certify_unary` interface accepts only the seven named
MPFR primitives with exact finite binary64 operands, including negative values.
It rounds directed results directly to binary64 with the same convergence gate.
It does not loosen the nested positive-expression grammar or assume monotonicity
for expressions with signed results. Special-value fixtures stay definition-based.
Corpus generation uses the canonical exact/expression/unary recipe order.

The generated `exp_log_input.txt` and `exp_log_reference_cases.h` carry policy and
budget to source/C consumers. `test_exp_log.py` checks recipes, consumer bytes,
certificates, signed-domain admission rules and corrupt qualification evidence
without loading MPFR or invoking a compiler. The [qualification record](EXP_LOG_QUALIFICATION.md)
links all retained observations and documents native capture and replay. Capture
uses the built C harness's `--observe-exp-log` mode and never uses host Python
transcendentals as an oracle. Its digest covers only this family's records, so
adding unrelated families does not invalidate existing evidence.

`roots_power.py` adds 2,477 records: 1,006 definition cases and 1,471 directed MPFR
cases. Its consumer also replays the foundation's original cube-root record,
for 2,478 observations. Mathematical rational decoding classifies integral/odd
power exponents independently of the runtime's bit-field algorithm. The matrix
covers every ordered special-case category, both zero/infinity signs, signaling/
quiet NaNs, nonintegral exponents, parity at/beyond `2^53` and the last fractional
values below `2^52`. Real cube roots cover both signs over broad exponent ranges;
hypot covers large/tiny scales, legitimate final overflow, gradual underflow and
infinity-over-NaN precedence. Each function adds 64 deterministic samples (seed 1212).

Flat MPFR admission adds signed `cbrt` and exact finite two-operand `hypot`/`pow`
primitives. Both operands are exact; directed rounding therefore needs no nested
interval monotonicity assumption. The common enclosure engine rejects unresolved
results. Retained binary recipes carry explicit operations and inputs, and ordinary
checks load no MPFR library. The earlier positive-expression grammar stays closed.

`qualification.py` owns shared digests, observations, provenance and per-function
acceptance for both families. The power limit is eight steps while cbrt/hypot stay
at four; corrupt-record tests prove these limits remain distinct. The C harness
shares its classification/distance checker and exposes `--observe-roots-power` for
explicit capture. [Family evidence](ROOTS_POWER_QUALIFICATION.md) links all retained
results, flags and replay instructions. Adding unrelated families leaves existing
family digests valid. Native consumers enforce the same data/policies through
both profiles, function values and the normal runtime/link pipeline.

`trigonometry.py` adds 2,640 records: 1,296 directed scalar MPFR enclosures, 432
paired component enclosures and 912 definition/composition records. The scalar
consumer additionally retains the three original foundation cases (1,323 native
observations), while 440 paired records and 880 conversions execute through source
consumers. Inputs cover huge finite range reduction, both signs over broad exponent
ranges, rounded pi/half-pi/tau neighbors, subnormals, nonfinite classes and 64
reproducible magnitude samples with both signs (seed 1313).

Finite paired records retain two scalar certificate references under
`mpfr-component-enclosures`. Validation requires exact sine/cosine field names,
matching input/identity/result and resolved scalar certificates for each field.
Zero/nonfinite pairs remain definition records. This certifies each component's
mathematical target without requiring identity with separate native calls. Flat
MPFR admission explicitly adds only scalar sin/cos/tan, leaving aggregate results
and nonfinite arguments outside the native oracle interface.

`angle_factors.json` retains directed MPFR pi/180 and 180/pi expressions, factor
bits and convergence certificates. The library source is maintained separately.
Exact rational multiplication by those binary64 factors supplies conversion
expectations, including gradual underflow/overflow and signed zero. Regeneration
rejects a changed factor instead of silently rewriting library code. New tests
check factor provenance, scalar/pair consumer bytes and malformed/incorrect-input
component certificates. Ordinary checks use no live MPFR.

[Angular evidence](TRIGONOMETRY_QUALIFICATION.md) links the scalar observation
record and component/factor data. Native capture uses `--observe-trigonometry`
through the shared qualification owner and leaves earlier family digests valid.
The ordinary C and source gates replay all frozen four-step and exact composition
policies. There is no C `sincos` dependency or source-to-source oracle.

`inverse_angles.py` adds 3,276 records for asin/acos/atan/atan2. Bit definitions
own domains, zero signs, endpoints and every signed zero/infinity quadrant;
flat exact-finite MPFR primitives own the remaining mathematical targets.
Inputs include endpoint neighbors, dyadic samples across [-1,1], broad exponents,
unbalanced atan2 ratios in both orders, signaling/quiet NaNs and deterministic
samples (seed 1414). No native libm result supplies an expectation.
`inverse_angle_constants.json` independently certifies mathematical pi, pi/2,
pi/4 and 3*pi/4; regeneration rejects changes to the chosen adapter constants.

The C harness and source consumer independently enforce principal ranges and
atan2 result signs in addition to the four-step/classification checks. Native
capture uses `--observe-inverse-angles`; `qualify_inverse_angles.py` layers
range replay over the shared qualification machinery. A negative replay test
rejects a one-step escape above atan's upper endpoint even though the accuracy
budget alone would accept it. [Family evidence](INVERSE_ANGLES_QUALIFICATION.md)
retains observations, provenance and replay instructions. Earlier family digests
remain valid; ordinary retained-data checks do not load MPFR.

`hyperbolic.py` adds 3,778 records: 3,087 directed MPFR enclosures and 691
bit-definition cases. All six functions cover both signs, exact zeros/nonfinite
rules, acosh's domain, atanh's poles and their encoding neighbors, subnormal/tiny
inputs, broad exponents and deterministic samples (seed 1515). Finite fixtures
cover sinh/cosh overflow neighborhoods, tanh saturation, dyadic odd/even samples
and huge asinh/acosh inputs whose intermediate square would overflow. The flat
MPFR whitelist admits the six scalar operations on exact finite input encodings;
the positive nested-expression grammar is unchanged.

The C and source consumers share existing classification/distance checks, with
separate hyperbolic range checks for cosh, tanh and acosh. Capture uses
`--observe-hyperbolic`; `qualify_hyperbolic.py` layers range replay over the
common qualification owner. Negative replay cases reject one-step escapes
below cosh's minimum or above tanh's maximum despite meeting the accuracy budget.
The [family evidence](HYPERBOLIC_QUALIFICATION.md) retains exact flags, provenance,
observations and replay instructions. Earlier records and family digests remain
valid; ordinary checks load no MPFR and never compute expectations with libm.

`error_functions.py` adds 3,758 records: 3,742 directed MPFR enclosures and 16
bit-definition cases. The consumers also replay both foundation records, for
3,760 observations. Separate erf/erfc primitives receive exact finite encodings;
the earlier positive-expression grammar is unchanged. Inputs cover both signs,
subnormals/tiny arguments, endpoint/nonfinite rules, ordinary dyadics, positive/
negative tails and reproducible samples (seed 1616). Dense dyadic neighborhoods
cover erfc's gradual underflow and final-zero transitions.

Independently selected first-subnormal and first-zero input encodings are
`403a8b12fc6e4892` and `403b39dc41e48bfd`. Directed erfc enclosures at each input
and its predecessor establish the corresponding rounded transitions. Generation
validates these certificates and classes before writing consumers, rejecting a
changed boundary rather than silently accepting it. The zero boundary certifies
a narrow adapter correction for native tail double rounding; source constants
do not generate the mathematical expectations. Erf(6)'s rounded target is one
while erfc(6) has a positive mathematical target; complementary expectations
never come from subtraction or native production output.

C/source consumers separately enforce erf in [-1,1] and erfc in [0,2]. Capture
uses `--observe-error-functions`; `qualify_error_functions.py` reuses shared
classification/distance/digest machinery and layers range replay over it. Negative
replay tests reject one-step range escapes that satisfy the accuracy budget.
The [qualification record](ERROR_FUNCTIONS_QUALIFICATION.md) retains host/compiler/
libc/flags provenance, observations, cutoff evidence and reproducible commands.
All earlier records and family digests remain valid; ordinary checks load no MPFR.

`powi.py` adds 3,540 bit-definition records for the specified integer-power
composition. Exact rational multiplication and reciprocal primitives classify
zeros/nonfinite values explicitly and round every finite operation independently
to binary64, including subnormal ties and overflow. A bit-position scheduler
selects the prescribed products independently of the library's mutable low-bit
loop. Python floating arithmetic, native pow and rounded floating exponents never
supply sequence expectations. The source consumer checks every non-NaN result
exactly, in both call forms and three profiles.

Cases include both i64 extremes, each magnitude bit, parity beyond 2^53, signed
zeros/infinities/NaNs, near-one bases, exponent-zero identities, broad magnitudes
and deterministic samples (seed 1717). A 2^512 base at exponent -2 distinguishes
reciprocal-before-squaring from final inversion; rounded 1.1 at exponent 5
distinguishes the accumulator order from linear repeated multiplication.

`powi_real_error.json` independently compares 460 selected sequence outcomes
with directed MPFR `pow_si` enclosures at exact integer exponents. Regeneration
requires a signed 64-bit C long for that interface, passes the i64 exponent
unchanged, and leaves the existing flat floating and positive-expression
whitelists closed. Shared enclosure machinery certifies the real mathematical
result. Ordinary replay checks digest, operation/provenance, matching sequence
records, certificates and summary, without loading MPFR. There is deliberately
no real-power ULP acceptance threshold or rejection of differing final classes.
The [composition evidence](POWI_COMPOSITION_EVIDENCE.md) records the observed
error and exact sequence validation separately. No new runtime export or native
observation harness is needed for this ordinary composition.

`audit_inventory.py` reconciles all 90 frozen entries, 56 private leaves (including
legacy bit-conversion leaves) and 29 runtime exports. It generates an explicitly
typed complete-corpus consumer and input with 21,694 records. Four added integer
limit records close missing common-corpus coverage; all earlier records remain
unchanged. Existing f64 bit-conversion functions/BoxF64 precede the frozen additions.
The separately executed results program covers constructors and final fields.

`audit_qualification.py` captures all three profiles and both call forms against
those independent expectations, plus successful layout executions. The [complete
per-entry table](COMPLETE_NUMERICAL_AUDIT.md) and [observation record](complete_qualification.json)
retain exact source/corpus digests, host/compiler/libc/flags, deduplicated streams,
profile/form bindings and per-function summaries. It reuses existing comparison
and family range policies. Source changes require explicit recapture; ordinary
checks only replay retained data. The generator updates consumers but never
silently manufactures new native observations. Capture is a separate explicit
step after rebuilding tools/runtime. Performance acceptance and cumulative
implementation closure remain separate work.
