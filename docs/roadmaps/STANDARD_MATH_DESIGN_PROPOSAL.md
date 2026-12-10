# Standard Math Library Design Proposal

Status: accepted and frozen on 2026-12-07; implementation is in progress.
Assessment baseline: Skald `27383e9c`, inspected on 2026-12-07.
Accepted design revision: `0dfb3978`, with the freeze recorded in this change.
Delivery: [standard math implementation roadmap](STANDARD_MATH_ROADMAP.md).
Next step: cumulative review, cleanup and closure; conformance fixtures, constants,
inline results, abs, certified forwarders, binary64 representation helpers,
sign/selection/clamp, rounding/fract, native square root, strict runtime/FMA,
exact floating remainders, binary decomposition/scaling, exponentials/logarithms,
real roots/magnitude/power, forward angles/pairs/conversions, inverse angles/branch
cuts, the hyperbolic family, error functions/complementary tails and specified
integer power are complete. The complete numerical inventory and cross-family
compositions have been audited. Emitted-code/performance acceptance passes with
[retained costs and follow-ups](../../tests/measurements/standard_math/efficiency_8401f7c9/README.md);
cumulative closure remains.

The public surface, numerical policies, accuracy classes and implementation
boundaries below are settled for implementation. Changes to these decisions
require an explicit design revision; implementation convenience or host-library
defaults do not supersede them. Frozen design does not imply compiler support.
The [status matrix](../language/STATUS.md) owns current availability, and the
roadmap owns task ordering and progress.

## Purpose and scope

Provide a general scalar math library for Skald with explicit numerical
semantics, a useful breadth of operations, and efficient implementations of
common primitives. Application compatibility, including the
[Traci port](TRACI_PORT_FEASIBILITY.md), must be implemented on top of this
contract rather than determining it.

The frozen initial complete scope includes binary64 elementary and hyperbolic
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
included.

## Frozen source contract

The [standard math language contract](../language/MATH.md) is authoritative for
the complete public API, constants, numerical semantics and accuracy classes.
Those accepted sections were moved there without semantic changes in the
conformance-foundation task. This decision record retains implementation
boundaries and rationale; do not duplicate the source contract here.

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

Frozen layers and owners:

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

## Relationship to Niflheim and delivery

Niflheim's `std/math.nif` and `runtime/src/math.c` are useful references for
scalar runtime wiring and explicit NaN/zero-aware min/max. Its API is a smaller
curated libm subset, with C ties-away rounding and no intrinsic fast path for
the cheap operations in that wrapper architecture. Reuse its lessons and
relevant cases, not its public contract wholesale. The existing
[Traci capability probes](../../tests/measurements/traci_port/feasibility_27383e9c/README.md)
already establish scalar libm ABI feasibility; they do not qualify this design's
accuracy, breadth, intrinsic lowering or normal linker integration.

The [implementation roadmap](STANDARD_MATH_ROADMAP.md) divides delivery into
PR-sized tasks, owns the baseline and artifact ledger, and defines numerical
and efficiency acceptance plus the cumulative closure gate. Measured costs
remain in the retained efficiency record. No Traci work is a prerequisite.

The accepted review decisions are the propagating `min`/`max` policy, two
named rounding policies, zero-preserving signum, invalid-bound clamp panic,
representation ordering, specified `powi` sequence, qualified-libm accuracy
model, namespace-class constants and narrow intrinsic-forwarder mechanism.
They were approved together with the general-purpose scope and preservation of
existing Skald floating-point decisions. This freeze changes documentation
status and delivery planning; it introduces no library or compiler behavior.
