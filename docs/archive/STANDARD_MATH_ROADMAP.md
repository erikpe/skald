# Standard Math Library Implementation Roadmap

Status: complete; M00–M20 closed on 2026-12-10.
Design: [accepted and frozen standard math design](STANDARD_MATH_DESIGN_PROPOSAL.md).
Planning baseline: `0dfb39783ebdbc21ead475b8ba2c264eb0d30a0b`.
Confirmed implementation baseline: `77e7f20b` (freeze/roadmap commit).
The implementation baseline was confirmed before M00 code changes. The only
intervening commit from the planning baseline freezes the design and roadmap;
there are no unrelated changes in that range. Retain both boundaries for review.

Deliver the complete frozen scalar API with predictable binary64 behavior,
ordinary addressable functions, efficient direct lowering, normal executable
linkage and independent numerical qualification. The roadmap sequences delivery;
the design owns semantics, names, signatures, result layouts and accuracy classes.

## Scope and invariants

- Deliver every frozen `std::math` function, mathematical constant, inline result
  class and `std::f64` addition. A small subset sufficient for Traci is not closure.
- Preserve existing exact typing, nearest/ties-even arithmetic, subnormals,
  checked casts, source evaluation order, optional/ownership behavior and
  non-unwinding panic policy. Do not expose `errno` or floating exception flags.
- Keep public functions ordinary and usable through existing function values.
  Direct forwarder expansion is certified structural lowering, independent of
  MIR optimization profile; changed bodies use ordinary calls.
- Preserve source spans, callable identity where required, static-effect
  discovery, reachable definitions, runtime traces and deterministic products.
- Keep mathematical constants independently rounded, representation operations
  bit-exact and numerical NaN payload freedom unchanged. Do not fold using host
  libm, contract ordinary multiply/add, change `powi` order or enable fast-math.
- Carry closed operation identities and verified signatures/effects through
  HIR, preliminary/final MIR, shared LIR, selection and physical verification.
  Neither arbitrary externs nor same-spelled user functions acquire math purity.
- Land working vertical slices. Register new executable leaves only when their
  complete path works; do not admit unsupported operations behind phase gates.
- No new syntax, primitive method lookup, broad inliner, generic function system,
  unsafe pointer/buffer interop, integer number theory, vector math or Traci port.

## Baseline and ownership findings

At the baseline, `std/std/f64.ska` contains ordinary bit-conversion wrappers,
two canonical private intrinsics and `BoxF64`. There is no `std::math` module.
The closed intrinsic enum/registry, canonical module identities, HIR/MIR numeric
models and all checked lower-phase consumers need deliberate extensions.
The driver links the runtime archive without `-lm`; the runtime exports an
exact symbol inventory under ABI version 9. There is no math runtime owner.

The inspected Niflheim `std/math.nif`, `runtime/src/math.c` and math tests are
useful plumbing references. Their smaller API, C-round policy and same-libm
comparisons do not replace the frozen contract or independent reference data.

| Existing owner | Math responsibility |
| --- | --- |
| `std/std/` | Public functions/constants, private leaves, ordinary composition and inline results |
| Compiler `module`, `intrinsic`, `resolve`, `typeck` | Canonical identities, declarations, signature checking and wrapper certification |
| Compiler `hir`, `mir`, `passes/static_lifecycle` | Typed math vocabulary, lowering, independent verification, retention and observable effects |
| Compiler `backend/lir`, planning/lowering, `backend/x86_64_sysv/native` | Shared operation publication, instruction/runtime recipes, constraints, clobbers and physical checks |
| Compiler `driver/toolchain`, `runtime/` | Ordered math linkage, stable primitive C adapters, strict build configuration and compatibility |
| `crates/skald-binary64` | Existing target-independent evaluation authority; extend only when exact folding is separately proved |
| `tests/golden/`, `tests/runtime/`, `scripts/`, owner-local Rust tests | Source observations, C ABI behavior, independent corpora, replay and measurements |

Maintain concise Rust facades, cohesive private modules and owner-local tests
under the repository's Rust module-structure skill. Do not grow a central enum,
registry or emitter into a second math implementation. Reuse shared signature
facts while keeping validators independent of their producers.

## Settled delivery mechanics

### Runtime compatibility

Retain ABI version 9 and its existing marker for additive primitive math
exports. They do not change existing layouts, signatures, trace state or
ownership assumptions. Newly compiled math programs reference their required
prefixed symbols; an older version-9 archive missing them must fail linking
without replacing an existing output artifact. Existing version-8/version-9
incompatibility checks remain intact.

Extend the exact runtime symbol inventory as each real adapter lands; do not
pre-export stubs for future functions. An actual incompatible runtime change
would require an explicit design/roadmap revision and the coordinated marker,
header, backend and test transition specified by the runtime ABI contract.
M08 introduces target-owned `-lm` after the archive, through the shared
toolchain used by the CLI and golden runner. No user linker wrapper is required.

### Data and test placement

Use the existing golden ownership rules: generator/schema/provenance inputs
belong under the non-discovered `tests/golden/oracles/standard_math/`; actual
programs/specs under `tests/golden/standard_math/`, with imported providers under
`cases/` and spec-owned external data. Do not leave future programs orphaned in
the discovered tree. Every added family owns executable tests when it lands.

M00 fixes the reference record format, generator interface and exact-bit corpus
checks. MPFR is a regeneration-only dependency. Ordinary validation checks the
retained data and executes native consumers without installing/running MPFR.
Track coverage by exact public identity, signature, semantic category, owning
task and fixture provenance, including all constants and result fields. This
manifest is validation evidence, not a second language authority or codegen registry.

## Progress

- [x] M00 — Independent reference fixtures and coverage manifest
- [x] M01 — Constants and inline result classes
- [x] M02 — Typed absolute-value vertical slice
- [x] M03 — Certified intrinsic-forwarder expansion
- [x] M04 — Binary64 classification, navigation and total comparison
- [x] M05 — Sign, selection and clamp policies
- [x] M06 — Integral rounding and fractional parts
- [x] M07 — Native correctly rounded square root
- [x] M08 — Strict math runtime/linkage and fused multiply-add
- [x] M09 — Exact floating remainders
- [x] M10 — Binary decomposition and scaling
- [x] M11 — Exponentials and logarithms
- [x] M12 — Real roots, magnitude and floating powers
- [x] M13 — Trigonometry, paired results and angle conversion
- [x] M14 — Inverse trigonometry and branch cuts
- [x] M15 — Hyperbolic and inverse hyperbolic functions
- [x] M16 — Error functions and complementary tails
- [x] M17 — Specified integer exponentiation
- [x] M18 — Complete numerical qualification and composition audit
- [x] M19 — Emitted-code and performance acceptance
- [x] M20 — Cumulative review, cleanup and closure

## PR-sized implementation sequence

All tasks include their corresponding living documentation and availability
updates. Detail checkboxes and summary boxes are checked only after the actual
results, focused tests and exit criteria pass. A listed task is one primary
responsibility; if implementation uncovers a substantially larger boundary,
split it explicitly before expanding the active change.

### M00 — Independent reference fixtures and coverage manifest

**Purpose:** establish reproducible numerical expectations before runtime
results can influence the oracle or acceptance thresholds.

- [x] Add the complete public-identity/signature/constant/result inventory and
  category-to-task coverage manifest from the frozen design.
- [x] Add a small reference generator with recorded MPFR/tool versions, exact
  input bits, convergence procedure, exponent/subnormal handling and deterministic
  case selection. Include independent validation of raw-bit and NaN fixture data.
- [x] Retain independently rounded constant bits, exact boundary cases and an
  initial qualified-function corpus. Generate additional hard cases with each
  owning family, without replacing the initial acceptance set.
- [x] Add finite/classification/sign-aware comparison support. Unexpected NaN,
  infinity and wrong zero signs must fail deliberately. Separate exact results,
  the four/eight-step qualification thresholds and specified compositions.
- [x] Add `make math-reference-test` for dependency-free retained-data/tooling
  checks and include it in ordinary validation. Document optional regeneration;
  do not make MPFR a normal build/test dependency.
- [x] Establish focused `docs/language/MATH.md` as the frozen source contract,
  retaining explicit availability boundaries and links to the design/roadmap.

**Tests:** `make math-reference-test`, `make docs-check`; generator/schema tests
must reject corrupted bits/categories, unresolved convergence, stale manifest
entries and NaN-tolerant comparisons. Regenerate a sample twice and compare bytes.

**Exit criteria:** all frozen public entries are inventoried, constant/reference
provenance is retained, normal checks need no MPFR, and no library behavior is
claimed implemented. Record the confirmed first-code baseline here.

M00 completion evidence (2026-12-07; changes awaiting manual commit): the
manifest covers 90 functions/constants/types/fields; 32 retained reference cases
include all floating constants and an initial numerical subset. MPFR 4.2.1
regeneration produced identical bytes on repeated runs. Ten dependency-free
reference tests, documentation checks and `git diff --check` pass. `make check`
passed, including 1,477 golden leaves and no stage failures; final tooling
refinements were rechecked with the focused reference suite. No Rust changes
require an MSRV check. Source semantics moved verbatim into the frozen language
contract; no public math implementation or temporary compiler scaffolding landed.

### M01 — Constants and inline result classes

**Purpose:** land the ordinary-source storage/layout boundary without compiler
math operations or speculative native APIs.

- [x] Add `std::math::Constants`, `std::f64::Limits`, `SinCos` and
  `ExponentParts` with the exact fields, private namespace-class initializers
  and independently rounded bits required by the design.
- [x] Use existing final static fields, inline classes, bit construction and
  synthesized lifecycle. Add no top-level constant syntax or eager heap caches.
- [x] Add `standard_math` specs/providers with unambiguous ownership and update
  standard-library/module documentation for the implemented subset.

**Tests:** math goldens for every constant bit pattern, public field/type/privacy
rules, static reachability, ordinary result construction/copy/assignment and
parameter/result transport; `make docs-check`.

**Exit criteria:** constants and result types compile and execute through the
existing pipeline, with no Skald heap allocation or custom native result ABI.

M01 completion evidence (2026-12-07; task baseline `3cdb27b2`; changes
awaiting manual commit): all 24 constants and both inline result classes are
implemented. Fifteen math golden leaves and eleven reference-tooling tests pass.
`make check` passed after replacing one resolver test's brittle global-library
initializer count with application-owned initializer checks. The M00 manifest's
`max_normal_exponent` type was corrected to the frozen `i64` contract and is
now checked explicitly. The generated constant consumer is checked against the
retained corpus; production source remains independently maintained. Assembly
inspection in both MIR profiles found no allocation/free/math-runtime references
in the primitive-only probe and exactly its three referenced static initializers.
Documentation and diff/whitespace checks pass. No Rust target, manifest or
supported-syntax contract changed; no new runtime ABI or temporary scaffold was
introduced. Constants/results use existing final/static/inline lifecycle paths.

### M02 — Typed absolute-value vertical slice

**Purpose:** prove the complete pure-math operation path with one exact,
small operation before generalizing its consumers.

- [x] Add the canonical math module identity and private abs leaf, plus an
  ordinary public `abs` wrapper. Reject spoofed paths, signatures and visibility.
- [x] Carry abs through typed HIR, preliminary/final MIR, effect extraction,
  retention, dumps, shared LIR publication, selected and physical verification.
- [x] Lower to sign-bit clearing using existing integer/bit machinery. Preserve
  every non-sign bit, including signaling NaN payload bits; use no C call.
- [x] Keep operation/signature/effect facts cohesive and typed; register no future
  leaf whose executable path is not yet implemented.
- [x] Update intrinsic/compiler documentation and current availability.

**Tests:** owner-local declaration, malformed-IR, static-effect and backend checks;
exact-bit native abs cases; qualified/selective calls and ordinary function-value
calls in both MIR profiles. Inspect the wrapper body's code and allocation absence.

**Exit criteria:** abs is executable end to end; arbitrary externs gain no new
purity. The wrapper remains an ordinary callable. Direct wrapper-call removal
is explicitly due in M03, not asserted by this task.

M02 completion evidence (2026-12-07; task baseline `a9fc82f1`; changes
awaiting manual commit): the canonical private abs leaf and ordinary public
wrapper execute end to end. Abs normalizes before completed HIR to two typed
bit reinterpretations around a U64 AND mask; existing preliminary/final MIR,
effect/retention, shared LIR, selected and physical machinery independently
checks that primitive representation. No opaque abs IR gate or runtime helper
was introduced. The unary scalar signature validator is shared with the existing
bit leaves, and canonical test-source fixtures now include math.

Two owner-local tests cover declaration failures, normalized typed products,
native publication and malformed MIR rejection. Twenty-one math golden leaves
cover both signs of finite/subnormal values, infinities and quiet/signaling NaNs,
static initialization, source effects, lookalikes, function values and access/type
failures. `make check` passed with 1,498 golden leaves and no stage failures;
`make msrv-check`, reference tests, documentation and diff checks pass. Assembly
inspection in both MIR profiles found an integer AND and no calls in the abs
body, no allocation/math-runtime references in the probe, and retained ordinary
wrapper calls as expected before M03. There is no temporary compiler scaffold;
the public wrapper remains permanent for ordinary callable use.

### M03 — Certified intrinsic-forwarder expansion

**Purpose:** make cheap direct math calls efficient without changing public
callability or depending on a broad inliner.

- [x] Certify exact canonical ordinary wrapper bodies containing only a return
  of the designated validated intrinsic with unchanged primitive arguments.
- [x] Lower eligible direct calls structurally in both optimization profiles,
  evaluating every argument once in source order. Apply the mechanism to abs
  and eligible existing `to_bits`/`from_bits` wrappers.
- [x] Keep ordinary bodies for function values and indirect calls. Preserve
  signature-based effects, reachability, source spans and required trace identity.
- [x] Changed wrappers, reordered/duplicated arguments, extra effects and
  lookalikes must fall back to ordinary checked calls without losing behavior.
- [x] Document the certification boundary and replace any provisional M02
  direct-call expectations. Do not retain duplicate expanded-call machinery.

**Tests:** malformed certificate rejection; direct versus indirect calls;
side-effecting/nested argument order; changed-body/static-effect cases; compile
and assembly determinism. Direct abs/bit conversion must have no wrapper or
runtime call in either MIR profile.

**Exit criteria:** one certified mechanism provides direct lowering while all
ordinary function-reference behavior and fallback effects remain observable.

M03 completion evidence (2026-12-07; task baseline `5369f78f`; changes
awaiting manual commit): type checking certifies the exact canonical ordinary
abs/to_bits/from_bits forwarders by current-program FunctionId, signature,
private leaf identity and parameter-binding order. It feeds the original caller
arguments to the existing typed intrinsic construction. No persistent proof,
cache, duplicate normalizer, public intrinsic conversion or broad inliner was
introduced; nonmatching bodies retain ordinary calls and argument diagnostics.

Owner-local tests reject changed bodies/signatures, alias parameters, duplicated
arguments and recursion, and inspect primitive-only direct HIR with retained
addressable bodies. Twenty-six math golden leaves cover actual function values
for all three wrappers, nested argument effects, managed temporary destruction,
and changed-wrapper direct/indirect/static effects. `make check` passed with
1,503 golden leaves and no stage failures; `make msrv-check`, reference and
documentation checks pass. Assembly inspection in both MIR profiles found no
direct calls to any of the three wrappers, while all three bodies remain when
function values use them. The primitive-only order probe has no allocation
reference. Existing cross-process pipeline determinism checks pass. The permanent
M02 wrapper bodies are retained; their provisional direct-call cost is removed.
No temporary implementation artifact or independent discovery remains pending.

### M04 — Binary64 classification, navigation and total comparison

**Purpose:** deliver exact representation queries using the established pure
leaf and direct-call path.

- [x] Implement all eight classification/sign predicates, `next_up`,
  `next_down` and `total_cmp` in `std::f64`, with private leaves where required
  for the frozen direct-lowering expectations.
- [x] Use checked bit/integer lowering for classification and adjacency. Preserve
  NaN bits for navigation, zero signs at subnormal endpoints and the exact
  unsigned total-order-key definition.
- [x] Cover bool/i64 result signatures and verification without conflating
  numerical equality, representation equality or existing operator evidence.
- [x] Document the additions and explicit sorting-comparator use.

**Tests:** exact-bit signed/signaling NaNs; every representation class and
endpoint; comparator antisymmetry/transitivity samples; direct/function-value
calls; malformed result signatures. Inspect direct code for no runtime calls.

**Exit criteria:** every frozen representation helper is implemented and its
raw-bit semantics agree across source execution and independent fixture checks.

M04 completion evidence (2026-12-08; task baseline `6fbd59d8`; changes
awaiting manual commit): all eleven ordinary public representation helpers are
implemented behind private canonical leaves. A closed typed HIR family normalizes
to existing checked integer MIR. Operands evaluate once in source order; binary
lowering reuses the established preservation path across control effects. Primitive
builders derive result types from their operations. No runtime, libm, external ABI,
MIR opcode, comparison evidence or boxing/hash change was needed.

Declaration checks reject malformed bool/f64/i64 results, operand types, arity,
alias modes, visibility, linkage and reserved-name nonfunctions. New leaves may be
absent in small replacement-library fixtures; every present leaf is validated,
and the shipped module declares all eleven. Certification tests also reject
swapped/duplicated/transformed binary parameters and changed bodies.

Thirty-three math golden leaves now cover the new exact-bit boundary table,
400 ordered pairs, function values, optional operand control effects, managed
temporary cleanup and explicit sorting comparators. Eleven retained independent
binary64-definition records bring the reference corpus to 43 cases; dependency-free
checks validate its generated source consumer. The primitive representation probe
contains no calls or floating arithmetic/comparisons in either MIR profile.

`make check` passed with 3,296 compiler unit tests and 1,510 golden leaves, with
no stage failures. `make msrv-check`, all 12 reference checks and documentation
checks pass. Living API/compiler documentation and indexes reflect availability.
All new lowering and validation code has permanent ownership; no temporary
scaffolding or independent discovery remains pending.

### M05 — Sign, selection and clamp policies

**Purpose:** make the frozen NaN, zero and interval policies explicit in source
and verified lowering.

- [x] Implement `copysign`, zero-preserving `signum`, propagating `min`/`max`,
  and `min_number`/`max_number`, using the direct math path as appropriate.
- [x] Implement ordinary `clamp` with bound validation, the fixed panic message,
  NaN-value propagation and in-range zero preservation.
- [x] Preserve panic/static effects for clamp; do not certify its body as a
  pure primitive forwarder or substitute incompatible target min/max behavior.
- [x] Update selection/sign contracts and availability in living documentation.

**Tests:** both argument orders for NaNs, signed zeros and infinities; exact
bit preservation for copysign; clamp invalid and equal-zero bounds, NaN value
with invalid bounds, argument effects, panic traces and static initializers.

**Exit criteria:** all seven functions have their specified selection behavior;
the only library precondition panic remains the documented clamp failure.

M05 completion evidence (2026-12-08; task baseline `937338dd`; changes
awaiting manual commit): all seven functions are implemented. The six pure
sign/selection functions retain ordinary addressable wrappers and certified direct
lowering through a closed typed HIR family. Dedicated lowering reuses checked
scalar-bit builders, shared order keys and binary operand preservation. Selection
handles NaNs explicitly and uses the frozen representation order for non-NaNs,
including zero ties; no hardware min/max behavior, libm or new runtime ABI is used.
The shared key builder now uses an equivalent XOR mask, with the existing
representation tests retained. Homogeneous scalar-family declaration validation
is shared rather than duplicated, including result, arity, parameter mode/type,
visibility, linkage and reserved-name checks.

Ordinary source `clamp` validates bounds before its value and retains direct,
indirect and static-initializer panic effects. Certification explicitly remains
inapplicable to its body. Tests cover all six pure function values, clamp function
values, both NaN argument orders/policies, all ordered pairs of fourteen non-NaN
encodings, four signed signaling/quiet NaNs, exact copysign bits, signed-zero
bounds, infinities, finite interval endpoints, operand effects, optional control
flow and managed temporary cleanup. Changed binary-wrapper bodies retain counter
writes. Invalid-bound tests assert the fixed message and exact direct, indirect
and static-init traces, plus trace omission.

`make check` passed with 3,299 compiler unit tests and 1,532 golden leaves,
including 55 math leaves and no stage failures. `make msrv-check`, all 13
reference checks and documentation checks pass. Thirty-six independent retained
binary64-definition cases bring the corpus to 79 records; a shared policy-aware
renderer produces checked native consumers. Both MIR profiles emit no calls,
floating operations or hardware min/max in the six-operation dynamic probe.
Living documentation and indexes reflect current availability.

No temporary scaffold remains. Shared builders/validators replace their former
representation-only ownership. The separate [discoveries](../roadmaps/STANDARD_MATH_DISCOVERIES.md)
record preserves measured code-size evidence and a checked word-selection
follow-up for after this roadmap; it does not expand the active math delivery.

### M06 — Integral rounding and fractional parts

**Purpose:** implement every rounding policy without checked integer casts or
an accidental dependency on the host's default `round` function.

- [x] Implement `floor`, `ceil`, `trunc`, `round_ties_even`,
  `round_ties_away` and `fract` through exact bit/primitive lowering.
- [x] Preserve zero signs and already-integral large inputs, and handle NaNs,
  infinities and subnormals under each operation's exact contract.
- [x] Stay within baseline target capabilities; add no unconditional SSE4.1
  instruction or floating-environment mutation.
- [x] Document integer conversion as a separate explicit checked operation.

**Tests:** ties and neighboring representable inputs, +/-0.5, large integral
values, negative integral fractions, infinities/NaNs; successful/failing casts
after rounding; both profiles and direct/function-value execution.

**Exit criteria:** rounding and fract match exact fixtures, preserve specified
signs and introduce no hidden range panic or higher-ISA requirement.

M06 completion evidence (2026-12-08; task baseline `f53b9c2a`; changes
awaiting manual commit): all five rounding functions and `fract` are implemented
behind private validated leaves and ordinary addressable wrappers. A closed unary
HIR family supports certified direct lowering in either MIR profile. Exact
exponent/fraction operations implement directed, truncating and both nearest tie
policies. Comparing twice the discarded fraction avoids an extra shift; the
retained integer's low bit resolves even ties. Small magnitudes choose signed
zero/one explicitly; integral large values and nonfinites are handled separately.
Finite fractional parts use exact subtraction with signed-zero restoration;
nonfinite fractional parts yield NaN. No floating-to-integer conversion, libm,
higher-ISA requirement or floating-environment mutation was introduced.

The shared secured-shift builder retains source shift order, operand spans and
the existing independently verified check/carrier/result protocol. Both internal
counts are valid for every encoding (constant 52 or masked to 0..63), so no math
shift-range failure is possible. Rounding HIR is marked internally control-changing
so completed left values survive RHS shift diamonds even with a pure RHS input.
Some unreachable guard code remains in both profiles; the separate
[discoveries](../roadmaps/STANDARD_MATH_DISCOVERIES.md) records bounded-count proof/discharge
for after this roadmap without weakening current shift verification.

Independent exact-rational tooling supplies a retained sweep of 8,796 encodings:
every exponent and both signs, extreme fractions, halfway neighbors, carry
boundaries and 512 reproducible mantissa samples. All six functions execute through
direct and function-value calls in default, optimization-none and reachability-
disabled variants. Ninety-six compact metadata records bring the general corpus
to 175 cases without duplicating every sweep row in JSON. Tests round-trip exact
encodings and reject stale retained data without host floating arithmetic or MPFR.

Owner-local tests reject malformed signatures and corrupted normalized shifts,
check the absence of float-to-integer conversion and certify every public wrapper.
Context tests cover static initialization, nested evaluation, optional RHS control
flow, managed temporary cleanup and changed-wrapper effects. Separate successful
and failing casts retain the ordinary range checks and trace location after rounding.
The dynamic probe has no math-wrapper calls, float-to-integer conversions, SSE4.1
rounding instructions or floating-environment operations in either MIR profile.

`make check` passed with 3,302 compiler unit tests and 1,548 golden leaves,
including 71 math leaves and no stage failures. `make msrv-check`, all 16 reference
checks, documentation checks and whitespace checks pass. Living API/compiler
contracts and indexes reflect current availability and independent integer casts.
No temporary scaffold remains; the shared shift builder, rational oracle and
retained data have permanent owners and replayable validation.

### M07 — Native correctly rounded square root

**Purpose:** add a real native floating math instruction under the full checked
target pipeline before introducing runtime-backed math.

- [x] Add the private sqrt leaf and ordinary public wrapper with typed verified
  semantics, native instruction recipes and independent physical checks.
- [x] Specify scalar register operands/clobbers, result production and the
  existing default binary64 environment; retain -0 and subnormal behavior.
- [x] Keep NaN-domain results executable. Do not add host-based constant folding
  or reciprocal-square-root approximations.
- [x] Update native/compiler/language documentation together.

**Tests:** independent rounded results including tiny/subnormal/boundary inputs,
negative-domain NaNs and -0; malformed recipes, direct/indirect calls, and
assembly checks requiring no runtime/wrapper call for direct sqrt.

**Exit criteria:** direct sqrt uses baseline native binary64 square root and
passes exact reference cases through the checked pipeline.

M07 completion evidence (2026-12-08; task baseline `9cadd5ca`; changes
awaiting manual commit): the private canonical sqrt leaf and ordinary public
wrapper execute through typed HIR/MIR unary operations and an exact shared LIR
binary64 signature. Certified direct calls evaluate their input once and bypass
the wrapper; function values retain the ordinary body and calling convention.
Constant evaluation explicitly leaves roots executable, algebraic involution
elimination excludes sqrt and existing floating CSE exclusions are retained.
No host folding, reciprocal-root approximation, numerical-domain trap, runtime
adapter or linkage change was introduced.

Native selection publishes independent 64-bit XMM input/output operands without
a tie, scratch, general flag clobber or call effect. One fixed-binary64 physical
cell formats baseline SSE2 `sqrtsd`. Independent selected and physical checks
reject wrong types/widths, register banks/numbers, extraneous clobbers, substituted
arithmetic and incorrect allocated input/output associations. Ordinary placement,
frame, preservation and publication checks remain intact. Source sqrt semantics
retain signed zero/subnormal behavior and numerical NaN domains under the existing
nearest/ties-even environment; NaN payload/signaling bits remain unspecified.

Independent integer/rational tooling supplies 19 compact records and 12,972 native
sweep inputs, covering every exponent/sign, zero/minimal/maximal fractions, exact
square neighbors and 512 reproducible mantissa samples. Neighboring-encoding squared
midpoint certificates independently validate every positive finite oracle result.
All inputs execute through direct and function-value calls in three profiles.
Context cases cover live inputs, nested roots, statics, argument effects, optional
unwrapping, managed cleanup, changed-wrapper effects and ordinary lookalikes;
negative cases reject spoofed/private/wrong-type leaf use.

`make check` passed with 3,309 compiler unit tests and 1,559 golden leaves,
including 82 math leaves and no stage failures. `make msrv-check`, all 19 reference
checks, documentation and whitespace checks pass. Both MIR profiles emit one
`sqrtsd` and no calls in the dynamic probe, with a second native instruction for
the constant-input call. The general reference corpus contains 194 records.

Living API/compiler/native contracts and indexes reflect current availability.
Exact binary64 rational helpers are shared by the independent oracles; backend
tests can now load an explicit standard-library module closure through a shared
fixture without synthesizing fake math IR. These permanent utilities replace
local coupling/duplication; no temporary scaffold or new independent discovery
remains pending. Earlier discoveries retain their post-roadmap scope, with the
rounding evidence baseline updated to its committed boundary.

### M08 — Strict math runtime/linkage and fused multiply-add

**Purpose:** establish the shared native math boundary with one operation that
requires correct fallback on the baseline CPU.

- [x] Add a cohesive C math header/source owner with a prefixed primitive FMA
  adapter; retain ABI version 9 under the additive policy above.
- [x] Add target-owned `-lm` after the archive through the shared toolchain;
  update driver/golden links, exact symbol checks and runtime build records.
- [x] Reject incompatible fast-math/finite-only math builds and integrate a
  focused C math harness into `make runtime-test`.
- [x] Add typed ternary FMA leaf/lowering and the ordinary public function.
  Use the qualified libm fallback on the baseline; no unconditional FMA3/AVX.
- [x] Preserve single rounding and call clobbers; do not contract ordinary
  multiply/add. Document linkage, symbols and compatibility tests.

**Tests:** C and source independent exact FMA cases, overflow cancellation and
fused/unfused differences; call/signature/clobber checks; normal CLI/golden
links; math code against pre-math version-9 archive; existing incompatible-marker
and artifact-preservation tests; rejected strictness-breaking builds.

**Exit criteria:** baseline FMA and normal executable math linkage work without
user flags, and missing symbols fail safely. Optional hardware FMA selection
may remain deferred unless an existing explicit target capability supports it.

M08 completion evidence (2026-12-08; task baseline `7b34abcb`; changes
awaiting manual commit): the private ternary leaf and ordinary public `fma`
wrapper preserve one fused HIR/MIR operation. All three operands participate in
shared use/rewrite traversal and independent type checking. Left-to-right
snapshots survive control effects in later arguments and retain full-expression
cleanup. Constant evaluation leaves FMA executable; floating CSE excludes it,
and ordinary multiply/add remains uncontracted.

The closed `MathFma` runtime service carries a ternary binary64 signature and
only the call effect. It uses ordinary checked ABI transfer, XMM0/XMM1/XMM2
inputs, XMM0 output, full caller clobbers and live-value preservation. Arbitrary
source externs retain their existing conservative effects. Both MIR profiles
emit one `ska_rt_math_fma` call in the dynamic probe, without a public-wrapper
call or FMA3/AVX requirement. The C object references libm `fma` under strict
compilation options rather than introducing a baseline hardware instruction.

`skald_math.h` and `runtime/src/math.c` own the additive primitive adapter.
The shared target-owned link policy places `-lm` after the archive for CLI and
golden links. Runtime build records include math options/libraries, the exact
export inventory includes the adapter, and unsafe math build requests fail.
ABI version 9 remains unchanged: an archive assembled from its pre-math owners
still links old code, while a consumed FMA result fails with the missing symbol
and preserves the previous executable. Existing version-8 incompatibility and
atomic artifact tests continue to pass.

Independent rational tooling supplies 77 compact cases and 4,679 native triples,
covering every normal exponent with cancellation, 512 reproducible triples,
fused/unfused differences, overflow cancellation, subnormal ties, zero signs,
infinities and NaNs. Direct and function-value calls run in both MIR profiles
and with reachability disabled. Context cases cover statics, nested FMA,
argument order, optional control effects, managed cleanup, live values across
the runtime call, changed canonical wrappers and effectful lookalikes. The C
harness consumes the same independently generated compact cases.

`make check` passed with 3,316 compiler unit tests and 1,567 golden leaves,
including 90 math leaves and no stage failures. `make msrv-check`, all 22
reference checks, runtime build/symbol/strictness checks, documentation and
whitespace checks pass. The final compatibility fixture was replayed after its
source-string readability cleanup. The general reference corpus now contains
271 records. Living language/compiler/runtime documentation and indexes reflect
the implemented surface and linkage.

Small maintenance fixes keep link dependencies target-owned and correct the
existing square-root CSE exclusion's reporting category. Earlier tests now
assert their specific absent adapters rather than excluding every math symbol.
No temporary scaffold remains and no new independent discovery requires a
post-roadmap task; existing discoveries retain their documented scope.

### M09 — Exact floating remainders

**Purpose:** implement quotient-policy-specific remainders without unsafe
floating quotient/subtraction compositions.

- [x] Add `rem_trunc` and `remainder_nearest` leaves, runtime adapters and
  ordinary public wrappers, extending the exact export/dependency inventories.
- [x] Preserve zero signs, quotient ties, huge ratios and all nonfinite rules.
  Leave integer `%` and floating operator syntax unchanged.
- [x] Document the distinction from floor integer remainder and native mapping.

**Tests:** exact raw-bit remainder fixtures, ties, extreme exponent ratios,
signed zeros/infinities/NaNs, both profiles, and normal executable linkage.

**Exit criteria:** both remainder policies return exact specified results and
do not derive the quotient by first rounding `x/y` to a float.

M09 completion evidence (2026-12-08; task baseline `31ac0747`; changes
awaiting manual commit): private `rem_trunc`/`remainder_nearest` leaves and
ordinary public wrappers preserve the two exact quotient policies. Certified
direct calls become distinct binary64 HIR/MIR binary operations, reusing ordinary
left-to-right snapshots, identity traversal, static/retention analysis and
independent operand/result verification. Both policies remain executable rather
than using host constant evaluation, floating CSE or algebraic substitution.
Integer floor division/remainder and the rejection of floating `%` are unchanged.

The pure runtime services carry exact two-parameter binary64 signatures and only
the call effect, using the existing checked XMM ABI, full caller clobbers and
live-value preservation. Shared math-call construction now serves FMA and both
remainders; the earlier FMA-specific publication branch is removed. Independent
LIR/selected tests cover all three adapters' arity, operand/result types, narrowed
effects, ABI bindings and clobbers. Source tests cover direct/function-value
calls, changed-wrapper effects, ordinary lookalikes, later-operand control flow,
managed cleanup, statics, nesting and values live across successive runtime calls.

The C adapters use `fmod` and `remainder`, without forming a rounded floating
quotient or checked integer conversion. Build configuration records the additional
builtin-disabling flags, and the exact export/service inventories include both
symbols. ABI version 9 and target-owned libm linkage remain intact. Compatibility
tests replay all three math exports against a pre-math version-9 archive: old code
still links; missing math symbols fail without replacing the prior executable.

Independent unbounded rational/integer tooling adds 336 compact records and 8,960
native pairs. Exact residual encoding rejects unexpected rounding; independently
checked distance, quotient-integrality, tie-parity and sign certificates cover
all finite sweep pairs. Cases include normal/subnormal halfway scales, every
normal exponent with tiny divisors, ratios exceeding finite binary64 quotients,
large quotients that lose integer bits, both zero/divisor signs, infinities,
NaNs and 512 reproducible pairs. The C harness shares the independently generated
compact cases. The full retained reference corpus now contains 607 records.

`make check` passed with 3,320 compiler unit tests and 1,578 golden leaves,
including 101 math leaves and no stage failures. `make msrv-check`, all 25
reference checks, runtime build/symbol/strictness checks, documentation and
whitespace checks pass. Both MIR profiles emit exactly one adapter call per
remainder policy in the dynamic probe, without public-wrapper calls, floating
division, integer conversions or inline x87 remainder instructions. Runtime
object inspection confirms libm references to `fma`, `fmod` and `remainder`.

Living API/compiler/runtime documentation and indexes reflect current behavior.
The shared math call builder, generalized ABI tests and C result checker remove
small duplication with permanent owners. No temporary scaffold or new independent
discovery remains; existing post-roadmap discoveries retain their recorded scope.

### M10 — Binary decomposition and scaling

**Purpose:** deliver exact binary exponent manipulation with an unrestricted
Skald `i64` exponent and an ordinary inline result.

- [x] Implement `split_exponent` using exact bit logic and `ExponentParts`;
  fix exponent zero for nonfinite/zero cases as designed.
- [x] Implement `scale_pow2` with final-only rounding, correct gradual underflow
  and guards before any native exponent narrowing. Extend adapters only if used.
- [x] Use ordinary result construction; expose no C pointer-output or aggregate ABI.
- [x] Document exponent conventions, subnormal endpoints and recomposition.

**Tests:** all exponent transitions, minimum subnormal, zero/nonfinite outputs,
recomposition, halfway underflow cases and both `i64` exponent extremes; inline
return/copy/static composition and symbol/type checks.

**Exit criteria:** decomposition/scaling satisfy their exact/rounded contracts
for boundary fixtures without exponent truncation or spurious intermediate overflow.

M10 completion evidence (2026-12-09; task baseline `8fd9da51`; changes
awaiting manual commit): `split_exponent` uses ordinary source bit logic and
inline `ExponentParts` construction. Normal inputs replace the exponent field;
nonzero subnormals normalize in at most six bounded shifts. Zero and nonfinite
inputs retain their value class/sign with exponent zero. Source-to-observation
tests cover copying, assignment, transport, fields, statics and aggregate-return
function values without a decomposition runtime symbol or foreign output pointer.

The private scaling leaf and ordinary public wrapper carry by-value `f64`/`i64`
parameters and a binary64 result. Scalar-family declaration checks now record
explicit parameter types; forwarder certification also admits the signed integer
binding while still requiring unchanged original bindings in order. Dedicated
HIR/MIR scaling nodes preserve the full exponent and use the shared left-snapshot
path across exponent control effects. Independent type checking, shared operand
traversal/use indexing, static/retention analysis and liveness cover both operands.
Host constant evaluation, algebraic rewriting and floating CSE leave scaling
executable. The mixed-operand snapshot helper now names its left type explicitly.

The checked pure `MathScalePow2` service uses XMM0 for the value, RDI for the
full-width exponent and XMM0 for the result, with ordinary full caller clobbers.
Its C adapter handles zeros/nonfinite inputs first; finite nonzero inputs beyond
+/-2098 produce appropriately signed infinity/zero before any narrowing. Only the
bounded exponent reaches `scalbn` as a C `int`, providing final-only rounding and
gradual underflow. Strict builtin-disabling flags, build records, exact exports,
service dependencies and old-version-9 artifact-preservation tests include the
new adapter. ABI version 9 and target-owned libm ordering remain unchanged.

Independent rational tooling adds 366 compact records, 13,102 decomposition
encodings and 25,794 scaling pairs. Decomposition certificates prove normalized
range, exact reconstruction, exponent limits and recomposition. Scaling fixtures
cover all output-exponent transitions, underflow ties/carries across normal input
exponents, both full-width integer extremes, finite guard boundaries, zero signs,
nonfinite classes and exact recomposition. The C harness consumes 336 compact
scaling cases. The complete retained reference corpus now contains 973 records.
Source consumers exercise direct and function-value calls in both MIR profiles
and with reachability disabled, plus control effects, managed cleanup, changed
wrappers, effectful lookalikes, nested calls and live values across the adapter.

`make check` passed with 3,324 compiler unit tests and 1,592 golden leaves,
including 115 math leaves and no stage failures. `make msrv-check`, all 28
reference checks, runtime build/symbol/strictness checks, documentation and
whitespace checks pass. Both MIR profiles emit one runtime adapter call in the
dynamic scaling probe without a public-wrapper call, floating exponent cast or
power computation. Decomposition emits ordinary inline constructor calls without
allocation or a native aggregate transfer; existing internal checked-operation
paths remain. Runtime object inspection confirms the new libm `scalbn` reference.

Living API/compiler/runtime documentation and indexes reflect current behavior.
No temporary scaffold remains. A general shared integer leading-bit operation
could replace duplicated word scans in decomposition, big integers and decimal
parsing; that larger API/checked-native task is recorded in the indexed
[discoveries](../roadmaps/STANDARD_MATH_DISCOVERIES.md) for after math delivery. Earlier
word-selection and internal-bound discoveries retain their existing scope.

### M11 — Exponentials and logarithms

**Purpose:** deliver the complete exponential/logarithmic family with the
accurate small-argument operations included from the start.

- [x] Add `exp`, `exp2`, `exp_m1`, `ln`, `log2`, `log10` and `ln_1p` through
  qualified scalar adapters and the established pure leaf/wrapper path.
- [x] Add independent family fixtures, domain/pole/zero cases and retained
  accuracy observations using the frozen four-step corpus threshold.
- [x] Extend exact symbol inventories, public coverage and source documentation;
  do not add natural-log aliases or naive helper substitutions.

**Tests:** tiny inputs lost by `1+x` or `exp(x)-1`, endpoints, final overflow/
underflow, domain NaNs, both profiles, direct/function-value calls and C linkage.

**Exit criteria:** every family entry is usable and qualified against independent
data, with no undocumented domain panic or changed helper accuracy contract.

M11 completion evidence (2026-12-09; task baseline `dd69e48b`; changes
awaiting manual commit): the complete `exp`, `exp2`, `exp_m1`, `ln`, `log2`,
`log10` and `ln_1p` family uses private canonical scalar leaves and ordinary
addressable wrappers. A closed family identity validates exact by-value binary64
signatures and certifies only unchanged forwarding bodies. Distinct HIR/MIR
unary operations reuse ordinary operand evaluation, control snapshots, identity
traversal, static/retention analysis and independent type checking. Host folding,
algebraic involution elimination and floating CSE leave these operations executable.

Every direct operation publishes one non-reporting checked runtime call with a
binary64 argument/result, only the call effect and full caller-clobber handling.
Independent LIR/selected tests cover all eleven math adapters' signatures, narrowed
effects, ABI bindings and clobbers. Strict C adapters call `exp`, `exp2`, `expm1`,
`log`, `log2`, `log10` and `log1p`; small-argument helpers remain distinct rather
than using cancellation compositions. No natural-log alias, numerical-domain
panic, host-status API, inline x87 approximation or new ISA requirement is added.
ABI version 9, ordered libm linkage and exact export/service inventories extend
additively to the seven implemented adapters.

MPFR 4.2.1 generated 1,113 directed enclosures, all converging at 128 bits, alongside
135 definition-based special cases. The new flat signed-unary generator has an
explicit operation whitelist and exact finite operands; it shares the convergence
engine without relaxing the earlier positive nested-expression rules. Special
values remain bit/definition-based. The 1,248 new cases include tiny arguments,
pole/domain neighbors, exp overflow/underflow threshold neighbors, exp2 exponent
transitions, normal/subnormal inputs and 64 deterministic samples per function.
Every previous reference value is unchanged; regenerated corpus ordering follows
the exact/expression/unary recipes. The full corpus now contains 2,221 records.

The retained [family qualification](../../tests/golden/oracles/standard_math/EXP_LOG_QUALIFICATION.md)
records all C-adapter observations, a family-only data digest, per-function worst
errors and exact host/libc/compiler/flags provenance. On the recorded glibc 2.39 /
GCC 13.3 host the worst finite errors are one adjacent-value step for `exp`,
`exp_m1`, `log10`, `ln_1p`, and zero for `exp2`, `ln`, `log2`, with no classification,
sign or accuracy failures. The frozen acceptance bound remains four steps.
Dependency-free checks reject stale/corrupt certificates, consumers and qualification
observations. Ordinary C/native consumers recheck the same policies without MPFR.

Source goldens exercise all cases through direct and function-value calls in both
MIR profiles and with reachability disabled. Context cases cover statics, every
function's managed cleanup, optional control effects, argument order, nested calls,
live values across successive calls, changed canonical bodies and an effectful
lookalike. Explicit tiny-argument checks reject naive `exp(x)-1`/`ln(1+x)` helpers.
Malformed/private/spoofed leaves and corrupted unary types are rejected.

`make check` passed with 3,328 compiler unit tests and 1,603 golden leaves,
including 126 math leaves and no stage failures. `make msrv-check`, all 32
reference checks, runtime build/symbol/strictness checks, documentation and
whitespace checks pass. Both MIR profiles emit exactly seven runtime calls in
the dynamic family probe, one per function, with no public-wrapper/allocator
calls or x87 transcendental sequence. Runtime object inspection confirms the
seven dedicated native library references.

Small maintenance changes derive builtin-disabling flags from one explicit
native-function list, share MPFR enclosure convergence, and capture replayable
qualification without a Python host-math oracle. The pre-math version-9 compatibility
fixture now compiles one source referencing all adapters rather than recompiling
once per adapter. Its final focused replay passed and verified all eleven missing
symbols, continued old-program compatibility and prior-artifact preservation.
Living contracts and indexes reflect current availability. No temporary scaffold
or new independent discovery remains; existing post-roadmap findings retain their
recorded scope. Committing remains manual.

### M12 — Real roots, magnitude and floating powers

**Purpose:** implement real-power/magnitude semantics including their nontrivial
special-case ordering and scaling requirements.

- [x] Add `cbrt`, `hypot` and `pow` through qualified adapters and ordinary wrappers.
- [x] Cover negative real cube roots, hypot's infinity-over-NaN rule, and every
  ordered pow special case, including odd/integral classification without casts.
- [x] Retain independent accuracy evidence: four steps for cbrt/hypot and eight
  for real pow on the agreed corpus, with classification/sign checks separate.
- [x] Update exports and public documentation without replacing sqrt or adding
  a power operator.

**Tests:** premature-square overflow/underflow cases, NaN/infinity combinations,
negative bases and nonintegral exponents, parity near `2^53`, signed underflow
and zero results; direct/indirect calls and exact/qualified fixture replay.

**Exit criteria:** roots/magnitude/power conform to the frozen real-valued API;
no integer exponent cast or textbook hypot replacement hides exceptional cases.

M12 completion evidence (2026-12-09; task baseline `3164910a`; changes
awaiting manual commit): private `cbrt`, `hypot` and `pow` leaves have exact scalar
signatures and ordinary addressable wrappers. Distinct HIR/MIR unary/binary
operations reuse operand evaluation, left snapshots across later control effects,
identity traversal, static/retention analysis and independent type/result checks.
Canonical forwarders require the exact leaf and original bindings in order;
changed bodies keep their source effects. Constant folding, involution elimination
and floating CSE leave the operations executable. Existing sqrt and operator
syntax remain unchanged.

Each operation publishes one non-reporting checked runtime call with its exact
binary64 signature, only the call effect and full caller-clobber handling. The
shared LIR/selected tests cover all fourteen math adapters' signatures, effects,
ABI bindings and clobbers. Strict native adapters preserve cbrt zero/infinity
signs, resolve hypot infinity before any NaN and use native scaled hypot rather
than squares. Pow implements every ordered identity/NaN/infinite-exponent/zero/
infinite-base/negative-domain rule before native evaluation. Its finite exponent
parity classifier inspects binary64 fields with bounded integer shifts and no
floating-to-integer cast; representable integers at/beyond `2^53` are even.
Native pow receives a positive base magnitude and the adapter applies the odd
negative-base sign, including for final signed zero/infinity results.

Independent recipes add 2,477 cases: 1,006 definition records and 1,471 MPFR
directed enclosures, all converging at 128 bits. The new family consumer also
retains the original foundation cube-root case, for 2,478 observations. Inputs
cover negative/subnormal cube roots, huge/tiny/unbalanced magnitudes, legitimate
final range loss, every signed infinity/NaN precedence category, all ordered
power special cases, nonintegral exponents, the last fractional values below
`2^52`, parity around `2^53`, signed underflow/overflow and 64 deterministic
samples per function. Reference parity uses exact rational integrality rather
than duplicating the runtime bit classifier. Every prior reference record is
unchanged; the complete corpus now contains 4,698 records.

The retained [family qualification](../../tests/golden/oracles/standard_math/ROOTS_POWER_QUALIFICATION.md)
owns every C-adapter observation, its family digest and exact supported-host/
libc/compiler/build provenance. On the recorded glibc 2.39 / GCC 13.3 host,
worst finite errors are three adjacent-value steps for cbrt, zero for hypot and
one for pow, with no classification, sign or accuracy failures. The frozen limits
remain four/four/eight. Shared dependency-free qualification checks prove that
the eight-step power allowance does not weaken four-step families. The flat MPFR
interface admits only explicit unary/binary primitives with exact finite operands;
positive nested-expression rules and the enclosure convergence gate stay intact.

Source goldens replay all observations through direct and function-value calls
in both MIR profiles and with reachability disabled. Context cases cover statics,
later-operand optional control effects, managed cleanup, left snapshots, nesting,
live values across calls, changed canonical bodies and an effectful lookalike.
Explicit examples reject naive magnitude squares and exercise signed power
underflow. Malformed/private/spoofed leaves and corrupted operand/result types
are rejected. ABI version 9, target-owned libm ordering, strict build records,
exact exports and pre-math archive compatibility/artifact preservation extend
additively to all fourteen implemented adapters.

`make check` passed with 3,332 compiler unit tests and 1,614 golden leaves,
including 137 math leaves and no stage failures. `make msrv-check`, all 36
reference checks, runtime build/symbol/strictness checks, documentation and
whitespace checks pass. Both MIR profiles emit exactly three runtime calls in
the dynamic family probe, without wrapper/allocator calls, integer exponent
conversions, square composition or x87 approximations. Runtime object inspection
confirms native cbrt/hypot/pow references and no floating-to-integer conversion.

Small maintenance changes share numerical source-consumer checks, C distance/
classification checks, native qualification capture/replay and exact-operand MPFR
evaluation between the delivered families. Existing exponential/logarithmic
observations remain valid under their unchanged family digest; unused extraction
bridges were removed. Living contracts, qualification records and indexes reflect
current behavior. No temporary scaffold or new independent discovery remains;
existing post-roadmap findings retain their scope. Committing remains manual.

### M13 — Trigonometry, paired results and angle conversion

**Purpose:** deliver forward angular functions and ordinary multi-result use
without requiring a nonstandard native paired-output ABI.

- [x] Add `sin`, `cos`, `tan` and `sin_cos`, constructing `SinCos` inline from
  scalar leaves initially. Do not require C `sincos` or exact paired-call identity.
- [x] Add `to_radians`/`to_degrees` as the specified one-multiply compositions
  with independently rounded conversion factors.
- [x] Qualify large-argument range reduction and component results; extend
  export/coverage inventories and angular documentation.

**Tests:** huge finite angles, signed zeros/nonfinite inputs, near-pole cases,
paired result transport/copy/static use, single evaluation of effectful input,
and exact conversion-factor/composition fixtures.

**Exit criteria:** all six entry points work with no paired-result heap box,
new foreign aggregate signature or incorrect exact-zero assumption at rounded pi.

M13 completion evidence (2026-12-09; task baseline `f49fd8d8`; changes
awaiting manual commit): private `sin`, `cos` and `tan` leaves have exact scalar
signatures, distinct HIR/MIR unary operations and ordinary addressable wrappers.
Certified direct forwarding requires the original binding and exact leaf; changed
bodies keep source effects. Evaluation, snapshots, identity traversal, liveness,
static/retention analysis and independent type checking reuse existing unary
owners. Constant evaluation, involution elimination and floating CSE leave the
operations executable. Checked pure runtime calls use binary64 input/output,
only the call effect and full caller-clobber handling. C adapters preserve
sine/tangent zero signs, return one for cosine of either zero, classify nonfinite
inputs as numerical NaNs and use native full finite range reduction.

`sin_cos` is an ordinary body constructing inline `SinCos(sin(x), cos(x))`.
The argument is evaluated once; components, result destinations, constructors,
copying, transport, fields, statics and aggregate-return function values retain
ordinary checked value semantics. The implementation uses two scalar calls,
without a C sincos dependency, aggregate intrinsic, foreign pointer-output ABI
or heap result. Component tests compare independently certified mathematical
results rather than separate-call bit identity or an exact rounded identity.

`to_radians` and `to_degrees` are ordinary one-multiply bodies with independently
rounded mathematical pi/180 and 180/pi factors, bits `3f91df46a2529d39` and
`404ca5dc1a63c1f8`. MPFR factor expressions and directed certificates are retained
separately from library source. Exact rational multiplication supplies conversion
expectations, including signed zeros and gradual/final range loss. No conversion
intrinsic, runtime adapter, division or reassociation by rounded pi is introduced.
Ordinary public bit-helper effects remain observable if its body is replaced.

Independent recipes add 2,640 records: 1,296 directed scalar MPFR enclosures,
432 component-certified pairs and 912 definition/composition cases. The native
scalar consumer also replays all three original foundation cases, for 1,323
observations. Paired source consumers check 440 records and angle conversions
check 880 exact compositions. Inputs cover huge finite encodings, both signs over
broad exponent ranges, rounded angular/pole neighbors, subnormals, zero/nonfinite
classes and 64 deterministic magnitude samples with both signs. The validator
requires each finite pair's exact field shape and matching scalar identity,
input, expected result and resolved enclosure; corrupt cross-input/field/bound
references are rejected. No aggregate native MPFR primitive is admitted.

The retained [angular qualification](../../tests/golden/oracles/standard_math/TRIGONOMETRY_QUALIFICATION.md)
owns scalar observations, factor evidence, component references, a family digest
and exact supported-host/libc/compiler/flags provenance. On the recorded glibc
2.39 / GCC 13.3 host, each scalar function's worst finite error is one adjacent
binary64 step with no classification, sign or accuracy failures. The frozen
four-step bound is unchanged. Earlier family digests and all 4,698 prior records
remain valid; the complete reference corpus now contains 7,338 records.

Source consumers exercise direct and function-value calls in both MIR profiles
and with reachability disabled. Context cases cover single argument evaluation,
inline paired copy/assignment/transport/field/static storage, optional control
flow, managed cleanup, nested conversions, live values across native calls and
effectful lookalikes. Replacement-library tests retain changed scalar, paired,
conversion and public bit-helper effects, including scalar effects inside the
paired composition. Malformed/private/spoofed leaves and corrupted unary types
are rejected; MIR tests retain exactly one floating multiply per conversion body.

`make check` passed with 3,336 compiler unit tests and 1,631 golden leaves,
including 154 math leaves and no stage failures. `make msrv-check`, all 40
reference checks, runtime build/symbol/strictness checks, documentation and
whitespace checks pass. Both MIR profiles emit three adapter calls in the scalar
probe, two scalar calls plus an ordinary inline constructor in the paired body,
and exactly one `mulsd` with no calls or other floating arithmetic in each
canonical conversion body. No wrapper/allocator call, nonstandard sincos symbol
or inline x87 approximation is used in direct scalar lowering. Runtime object
inspection confirms sin/cos/tan references and no C paired dependency.

Strict build options, exact exports, service dependencies and pre-math version-9
compatibility/artifact-preservation tests extend additively to all seventeen math
adapters. ABI version 9 and target-owned libm ordering remain unchanged. Living
contracts, qualification evidence and indexes reflect current behavior. No
temporary scaffold or new independent discovery remains; existing post-roadmap
findings retain their recorded scope. Committing remains manual.

### M14 — Inverse trigonometry and branch cuts

**Purpose:** make principal ranges and signed branch-cut behavior explicit.

- [x] Add `asin`, `acos`, `atan` and `atan2(y,x)` through qualified adapters.
- [x] Normalize only where required for frozen special angular constants and
  zero signs; preserve argument order and principal ranges.
- [x] Add complete sign/quadrant/domain fixtures and family qualification;
  update exports and inverse-angle documentation.

**Tests:** every signed-zero/infinity atan2 quadrant, endpoints and adjacent
domain inputs, NaNs, independently rounded angular special results, ordinary
range cases and direct/function-value argument order.

**Exit criteria:** no branch-cut result or argument-order choice is delegated
implicitly to an unchecked native convention.

M14 completion evidence (2026-12-09; task baseline `cb0a7bb1`, committed
M13; current changes awaiting manual commit): four private scalar leaves have
exact by-value signatures, distinct typed unary/binary HIR/MIR operations and
ordinary addressable public wrappers. Atan2 retains y as its left/first operand
and x as its right/second operand. Existing evaluation snapshots, verification,
identity traversal, static/retention analysis and liveness apply. Forwarder
certification requires the matching leaf and each original binding in order;
changed bodies retain ordinary effects. Constant evaluation, floating CSE and
algebraic rewriting leave the native operations executable.

Strict C adapters own NaN precedence, domains, signed zeros, asin/acos endpoints,
atan infinities and every atan2 zero/infinity axis and quadrant. Frozen angular
results use independently nearest-rounded mathematical pi, pi/2, pi/4 and
3*pi/4, with separately retained directed certificates. Ordinary finite inputs
call the corresponding libm function; atan2 receives both operands directly.
There is no intermediate division, general range clamping or rounded-pi
composition. Checked runtime calls retain scalar ABI types, only the call effect
and full caller-clobber handling. Exact exports, strict builtin-disable flags,
build dependencies and pre-math version-9 compatibility/artifact-preservation
tests extend additively to all twenty-one adapters; ABI version 9 is unchanged.

Independent recipes add 3,276 records: 2,678 directed MPFR enclosures and 598
bit-definition cases. All 7,338 earlier records are unchanged, and earlier family
digests still validate. The complete reference corpus contains 10,614 records.
The [inverse-angle qualification](../../tests/golden/oracles/standard_math/INVERSE_ANGLES_QUALIFICATION.md)
retains all native observations, host/libc/compiler/flags provenance, exact
angular constants and separate principal-range/sign replay. On the recorded
glibc 2.39 / GCC 13.3 host, worst finite error is zero steps for asin/atan and
one step for acos/atan2, with no classification, sign, accuracy or range failures.
The four-step limit is unchanged. A replay regression rejects an atan result one
step beyond its upper endpoint despite satisfying the accuracy budget.

Source consumers check the complete family through direct and function-value
calls in both MIR profiles and with reachability disabled. Context cases cover
y-before-x evaluation, optional later-operand control flow, static initialization,
managed temporary cleanup, nesting, live values across native calls and effectful
lookalikes. Replacement-provider tests preserve changed wrapper effects in both
call forms. Malformed/private/spoofed leaves and corrupted unary/result/both
binary operand types are rejected. Emitted probes in both MIR profiles contain
exactly four adapter calls with no wrapper/allocator call, intermediate division,
integer conversion or x87 approximation. Runtime object inspection retains all
four intended libm references. Shared classification/distance checks are reused;
range replay remains specific to inverse angles. No temporary scaffold or new
independent discovery remains; existing deferred findings retain their scope.

Validation: `make check` passed with 3,341 compiler unit tests and 1,642 golden
leaves, including 165 math leaves and no stage failures or cancellations.
`make msrv-check`, all 44 reference-tool tests, strict runtime build/export
checks, documentation validation, formatting and whitespace checks pass.
Committing remains manual; M15 is next.

### M15 — Hyperbolic and inverse hyperbolic functions

**Purpose:** round out general elementary math with stable real-domain
hyperbolic operations.

- [x] Add `sinh`, `cosh`, `tanh`, `asinh`, `acosh` and `atanh` through qualified
  adapters with explicit zeros, poles, infinities and domain handling.
- [x] Include large finite inverse inputs that reject unsafe intermediate
  squaring, plus tiny arguments and near-domain-boundary cases.
- [x] Extend exports, four-step family qualification and living documentation.

**Tests:** independent finite fixtures, odd/even behavior samples, signed zeros,
atanh +/-1 and adjacent inputs, acosh at/below 1, huge asinh/acosh, and normal links.

**Exit criteria:** all six functions meet the frozen domains and corpus threshold
without replacing stable libm algorithms with unsafe compositions.

M15 completion evidence (2026-12-09; task baseline `e814edee`, committed
M14; current changes awaiting manual commit): the closed `MathHyperbolic` family
reuses the established exponential/logarithmic registration and signature pattern.
Six private by-value binary64 leaves lower to distinct typed unary HIR/MIR
operations and ordinary addressable wrappers. Exact forwarder certification
requires each matching leaf and unchanged original operand; modified bodies keep
ordinary effects. Existing evaluation, snapshots, identity traversal, static/
retention analysis, liveness and independent type verification apply. Primitive
evaluation, algebraic rewriting and floating CSE leave the operations executable.

Strict scalar C adapters explicitly own zeros, infinities, domains, poles and
NaN propagation. Ordinary finite inputs use the corresponding native stable
algorithm without exp/log composition or intermediate squaring. Legitimate
sinh/cosh overflow remains a numerical infinity; huge finite asinh/acosh inputs
remain finite. Checked runtime calls retain binary64 signatures, only the call
effect and full caller-clobber handling. Exact exports, required builtin-disable
flags, header dependencies and pre-math version-9 compatibility/artifact-preservation
tests extend additively to all 27 math adapters; ABI version 9 is unchanged.
The growing runtime-test header prerequisites are wrapped for maintainability.

Independent recipes add 3,778 records: 3,087 directed MPFR enclosures and 691
bit-definition cases. All 10,614 earlier records are unchanged, earlier family
digests still validate, and the complete corpus contains 14,392 records. The
[hyperbolic qualification](../../tests/golden/oracles/standard_math/HYPERBOLIC_QUALIFICATION.md)
retains native observations and exact host/libc/compiler/flags provenance. On the
recorded glibc 2.39 / GCC 13.3 host, worst finite error is two adjacent binary64
steps for tanh and one for the other five functions, without classification,
sign, accuracy or range failures. The frozen four-step limit is unchanged.
Separate cosh/tanh/acosh range checks reject one-step escapes that the accuracy
budget alone would accept. Ordinary retained-data checks do not load MPFR.

The complete family executes through direct and function-value calls in both
MIR profiles and with reachability disabled. Cases cover signed special values,
dyadic odd/even targets, subnormals, tiny inputs, pole/domain neighbors, saturation,
overflow and huge finite inverse inputs. Context cases cover statics, optional
argument control flow, single evaluation, managed temporary cleanup, nesting,
live values across calls and effectful lookalikes. Changed wrappers retain effects
in both call forms. Malformed/private/spoofed leaves and corrupted operand/result
types are rejected. Emitted probes in both profiles contain exactly six intended
adapter calls, without public-wrapper/allocator calls, squaring, division,
conversion or x87 composition; runtime object inspection retains all six libm
references. Shared qualification/classification machinery is reused and range
replay stays family-specific. No temporary scaffold or new independent discovery
remains; existing deferred findings retain their scope.

Validation: `make check` passed with 3,345 compiler unit tests and 1,653 golden
leaves, including 176 math leaves and no stage failures or cancellations.
`make msrv-check`, all 48 reference-tool tests, strict runtime build/export
checks, documentation validation, formatting and whitespace checks pass.
Committing remains manual; M16 is next.

### M16 — Error functions and complementary tails

**Purpose:** supply useful probability-library foundations without cancellation
in complementary tails.

- [x] Add `erf` and `erfc` through qualified native leaves and ordinary wrappers.
- [x] Retain independent tail, underflow, zero/nonfinite and finite-accuracy cases;
  do not implement erfc by subtracting erf from 1.0.
- [x] Extend exact exports, four-step family qualification and documentation.

**Tests:** positive/negative tails, tiny erfc outputs, signed erf zeros, erfc
zero/infinity endpoints, NaNs and representative function-value calls.

**Exit criteria:** both error functions meet their distinct result contracts and
qualification criteria, including complementary tails.

M16 completion evidence (2026-12-09; task baseline `37000b38`, committed
M15; current changes awaiting manual commit): two private by-value binary64
leaves lower to distinct `ErfF64`/`ErfcF64` unary HIR/MIR operations and ordinary
addressable wrappers. Exact forwarder certification requires the corresponding
leaf and unchanged original operand; changed wrappers retain source effects.
Existing evaluation, snapshots, identity traversal, static/retention analysis,
liveness and independent type verification apply. Primitive evaluation,
algebraic rewriting and floating CSE leave the operations executable. Existing
scalar-math signature/lowering matches are extended without another duplicate
unary family dispatcher.

Strict C adapters own signed zero, NaN and infinity results. Finite erfc uses its
own native algorithm rather than subtraction from erf. Independent adjacent
MPFR enclosures certify the first rounded-subnormal input (`403a8b12fc6e4892`)
and first rounded-zero input (`403b39dc41e48bfd`). Uncorrected glibc erfc retained
the least subnormal for five cases at/just above the correct zero threshold.
The adapter returns positive zero at/above the certified threshold; the
predecessor's nonzero result and decreasing mathematical erfc justify this
binary64 cutoff independent of libc version. Other finite results retain native
evaluation. Generation validates both boundary certificates/classes before
writing consumers, and corrupted endpoint evidence is rejected. This permanent
correction preserves the frozen exact-zero requirement without general clamping,
extended-precision ABI, new native dependency or a weakened accuracy bound.

Recipes add 3,758 records: 3,742 directed MPFR enclosures and 16 bit-definition
cases. Both original error-function foundation records remain in the native and
source consumers, for 3,760 observations. All 14,392 earlier records are unchanged;
the complete corpus contains 18,150 records and earlier family digests validate.
The [error-function qualification](../../tests/golden/oracles/standard_math/ERROR_FUNCTIONS_QUALIFICATION.md)
retains native observations and exact host/libc/compiler/flags provenance. On the
recorded glibc 2.39 / GCC 13.3 host, worst finite error is one adjacent binary64
step for erf and two for erfc, with no classification, sign, accuracy or range
failures after correction. The frozen four-step limit is unchanged. Separate
range replay rejects one-step escapes despite meeting that accuracy budget.
Ordinary checks load no MPFR and expectations never use native production output
or subtractive complement.

The complete family executes through direct and function-value calls in both
MIR profiles and with reachability disabled. Cases cover both signs, tiny inputs,
special endpoints, positive/negative tails, gradual underflow and final zero.
Source context cases retain statics, optional control effects, single evaluation,
managed temporary cleanup, nesting, live values across native calls, changed
wrapper effects and ordinary lookalikes. Malformed/private/spoofed leaves and
corrupted operand/result types are rejected. Emitted probes in both profiles
contain exactly two separate adapter calls, without public-wrapper/allocator
calls, subtractive complement, conversion or x87 approximation. Runtime object
inspection retains both intended libm references. Exact exports, strict build
flags, header dependencies and pre-math version-9 compatibility/artifact-preservation
tests extend additively to all 29 math adapters; ABI version 9 is unchanged.
Shared classification/distance/digest machinery is reused. No temporary scaffold
or new deferred independent discovery remains; existing findings retain their scope.

Validation: `make check` passed with 3,349 compiler unit tests and 1,664 golden
leaves, including 187 math leaves and no stage failures or cancellations.
`make msrv-check`, all 52 reference-tool tests, strict runtime build/export
checks, documentation validation, formatting and whitespace checks pass.
Committing remains manual; M17 is next.

### M17 — Specified integer exponentiation

**Purpose:** deliver full-width integer powers with the accepted portable
binary64 composition rather than lossy exponent conversion.

- [x] Implement ordinary `powi` using the frozen accumulator/factor order,
  reciprocal-before-squaring rule and safe unsigned exponent magnitude.
- [x] Handle `i64::MIN`, exponent zero and all base classes without adding
  checked-cast panics or runtime symbols.
- [x] Retain an independent sequence oracle and separate real-power error
  observations; update documentation without implying a single-rounding guarantee.

**Tests:** both integer extremes, parity beyond exact f64 integer range,
negative/signed-zero/infinite/NaN bases, underflow/overflow and examples sensitive
to multiplication order; both profiles and direct/function-value calls.

**Exit criteria:** every result follows the specified binary64 sequence; no
optimization substitutes real pow or reorders multiplications.

M17 completion evidence (2026-12-09; task baseline `3a1bff50`, committed
M16; current changes awaiting manual commit): ordinary `powi(base: f64,
exponent: i64)` implements the frozen low-bit accumulator sequence. Exponent
zero returns one for every base; integer reinterpretation and wrapping unsigned
subtraction form the complete magnitude without negating the signed minimum.
Negative exponents take the reciprocal before any squaring. Each multiply/divide
uses existing binary64 rounding, and no unused final square is evaluated.
At most 64 loop iterations preserve every exponent bit, including parity beyond
2^53. No intrinsic, HIR/MIR vocabulary, runtime service, export or ABI change is
introduced; direct and function-value calls keep the ordinary body. Changed
source bodies retain both their effects and changed result.

An independent exact rational oracle rounds every product/reciprocal separately,
with explicit NaN/infinity/zero rules and a bit-position scheduler distinct from
the source loop. Its 3,540 bit-definition cases cover both i64 extremes, each
exponent bit, all base classes, near-one bases, broad magnitudes, final range loss
and deterministic samples. A 2^512 base at exponent -2 distinguishes reciprocal
first from final inversion; rounded 1.1 at exponent 5 distinguishes accumulator
order from linear multiplication. Every non-NaN result is checked bit-exactly;
NaN payload freedom is preserved. All 18,150 earlier corpus records remain
unchanged, earlier family digests validate, and the complete corpus contains
21,690 records. Ordinary reference checks load no MPFR.

The [composition evidence](../../tests/golden/oracles/standard_math/POWI_COMPOSITION_EVIDENCE.md)
retains separate real-power observations for 460 selected cases, with directed
MPFR pow_si enclosures at exact signed 64-bit exponents. Regeneration requires a
64-bit C long for that interface; there is no floating exponent conversion or
extension of the existing floating/positive-expression whitelists. Replay
validates provenance/digest, matching sequence records, certificates and summary.
Among 240 comparable finite results, the largest adjacent-value distance is
6,701,910,561,829,931. Two cases overflow under the sequence while mathematical
real power remains finite. These consequences of initial reciprocal rounding
are documented explicitly; real-power observations impose no ULP or equal-class
acceptance threshold on the specified composition.

Source consumers check the complete sequence corpus through both call forms in
both MIR profiles and with reachability disabled. Context cases retain statics,
optional later arguments, base snapshots, evaluation even at exponent zero,
managed cleanup, nesting, live values, changed provider bodies and ordinary
lookalikes. Wrong base/exponent types, unsigned exponents and manufactured
intrinsic leaves are rejected. Forwarder tests retain powi as an ordinary
composition. The driver compatibility test builds and executes integer power
against a version-9 archive without the math object, then preserves existing
missing-native-symbol and output-preservation checks.

Both emitted profiles retain an ordinary power body with one reciprocal division
and two multiply sites, no math-runtime/allocator reference and no exponent-to-f64
conversion. The constant shift by one retains an unreachable range-panic path
under existing checked-shift publication; this additional site is recorded in
the existing deferred proof finding. The stale math-golden availability summary
now links the authoritative complete source API. No temporary scaffold remains;
performance, complete numerical/composition and cumulative audits remain next.

Validation: `make check` passed with 3,349 compiler unit tests and 1,676 golden
leaves, including 199 math leaves and no stage failures or cancellations.
`make msrv-check`, all 56 reference-tool tests, strict runtime/export checks,
documentation validation, formatting and whitespace checks pass. The focused
pre-math archive execution/output-preservation test also passes.
Committing remains manual; M18 is next.

### M18 — Complete numerical qualification and composition audit

**Purpose:** demonstrate the whole public library's numerical and integration
coverage before performance acceptance and closure.

- [x] Reconcile the complete M00 inventory with implemented source, constants,
  leaves, runtime exports, specs and ordinary function-value signatures.
- [x] Publish per-function target/libc/compiler/flags/corpus provenance, observed
  worst error, classification/sign failures and exact-result checks.
- [x] Replay the full independent corpus and add cross-family/native compositions,
  static initializers, explicit casts, nested arguments and both MIR profiles.
- [x] Resolve failures within the frozen contracts. Record an explicit design
  revision before any threshold exception; do not weaken the corpus silently.
- [x] Audit verification/effect/retention/dump coverage and document the completed
  numerical surface with any remaining measured performance obligations.

**Tests:** full math reference/native suite, malformed compiler products,
strict-runtime C harnesses, direct/indirect/static/panic compositions and normal
CLI/golden linkage. No live MPFR dependency in the ordinary gate.

**Exit criteria:** every public entry has its required semantic and independent
numeric evidence; there are no unqualified families, skipped failures or
unknown coverage entries. Performance and cumulative closure remain pending.

M18 completion evidence (2026-12-09; task baseline `d543aaa6`, committed M17;
changes awaiting manual commit): the read-only inventory audit reconciles all
90 frozen entries (60 functions, 24 constants, two result layouts and four fields)
with public source signatures, namespace construction/finality, 56 private
leaves including the legacy bit conversions, and all 29 runtime declarations,
definitions and exact exports. It rejects missing numeric coverage, changed
signatures/modes and inconsistent C signatures/exports. Existing f64 bit-conversion
functions and BoxF64 remain explicitly outside the frozen additions.

Four integer limit constants previously had only generated source assertions;
independent exact records now close their common-corpus coverage. All 21,690
prior records remain unchanged and earlier family digests still validate. The
complete corpus contains 21,694 records. An inventory-generated explicitly typed
source consumer executes every function through direct/function-value calls and
reads every constant in default, optimization-none and reachability-disabled
profiles. Native capture records 130,164 observations over six profile/form runs,
with identical streams deduplicated without losing any run binding. It separately
compiles and executes the typed constructor/field/copy/transport/static results
program in all three profiles.

The [per-entry numerical audit](../../tests/golden/oracles/standard_math/COMPLETE_NUMERICAL_AUDIT.md)
and retained JSON publish target, host/libc, Skald/C compiler, strict runtime
configuration, implementation baseline, capture date, source/corpus digests,
per-entry exact-case counts, worst finite errors and class/sign/accuracy/exact/
range failures. Every failure count is zero. Existing four/eight-step limits,
exact-result/zero signs, composition order and erfc cutoff remain unchanged;
no exception or design revision was needed. Existing family range policies are
reused, including protection against within-budget endpoint escapes. Native
capture remains explicit; ordinary reference tests validate retained evidence
without loading a compiler or MPFR, and current source goldens replay the same
independent expectations.

Corruption tests reject missing profile/forms or layouts, source signature/mode
and C declaration/definition/export drift, stale digests, changed summaries,
and self-consistently rehashed numerical/range failures. Consumer generation and
per-entry Markdown are checked for byte-for-byte currency. The complete compiler
owner audit records exact canonical publication, conservative forwarding,
independent MIR operand/result checks, shared identity traversal, control effects,
static/retention paths, exhaustive dumps, floating folding/CSE exclusions and
checked native ABI/effects/clobbers, with the corresponding owner-local malformed
product and deterministic phase-product tests. No compiler verifier or purity
boundary changed.

New cross-family compositions use only frozen exact special cases or specified
exact operations, without inventing a composed approximation budget. They retain
static activation, optional/nested argument order, managed cleanup, inline and
function-value transport, live values and successful explicit casts. Separate
domain, native-overflow and source-power/inline cases carry numerical NaN/infinity
to the explicit invalid integer cast before the expected cast panic. Existing
invalid-clamp and detailed trace goldens retain their distinct panic/attribution
contracts. All cases execute in both MIR profiles and with reachability disabled.

Validation: `make check` passed with 3,349 compiler unit tests and 1,691 golden
leaves, including 214 math leaves, with no stage failures or cancellations.
`make msrv-check`, all 60 reference-tool tests, current complete native capture,
strict C/build/export harnesses, documentation, formatting and whitespace checks
pass. Final read-only validator/documentation refinements were replayed through
the complete reference-tool suite and documentation check. No temporary scaffold,
unknown coverage entry, unresolved numerical failure or new deferred independent
finding remains. Measured performance acceptance and cumulative closure remain
M19/M20 work; existing discoveries keep their boundaries. Committing stays manual.

### M19 — Emitted-code and performance acceptance

**Purpose:** verify the frozen efficiency expectations using final interfaces.

- [x] Add opt-in `make math-benchmark` over dynamic-input loops, dependent chains
  and mixed kernels with consumed results; compare against an equivalently strict
  C reference on the same host and retained input set.
- [x] Record assembly, call counts, Skald allocations, code size and repeated
  timing observations under `tests/measurements/standard_math/`; index the record.
- [x] Require call-free direct abs/sign/classification/sqrt paths, no scalar or
  paired-result Skald heap allocation, and one runtime path per direct scalar
  libm call. Separate expected indirect-call overhead from direct lowering.
- [x] Fix bounded violations in their owning code; split substantial compiler
  optimization work into an explicit task or separate discoveries record.
- [x] Document observed costs and numerical equivalence before timing conclusions.
  Add no fast-math flags, broad inliner dependency or unsupported ISA requirement.

**Tests:** replay math correctness, inspect native code in both profiles, run the
opt-in benchmark repeatedly and verify consumed dynamic data prevents dead work.

**Exit criteria:** the structural efficiency expectations pass and timings/code
costs are reviewable. The frozen design sets no universal C/Skald timing ratio;
unexplained material overhead must be attributed and resolved or explicitly
recorded for review rather than hidden by an invented pass threshold.

M19 completion evidence (2026-12-10; task baseline `8401f7c9`, committed M18):
`make math-benchmark` owns eight dynamic/chain/mixed kernels, consumed bit
checksums and strict scalar C comparison. Two retained captures each contain
144 pre-timing validation rows and 720 repeated observations over three seeds,
both MIR profiles, zero/full iteration controls and alternating product order.
[Retained efficiency evidence](../../tests/measurements/standard_math/efficiency_8401f7c9/README.md)
owns provenance, original/bridged/C/probe assembly, call/mnemonic/stack counts,
code sizes, allocations, numerical agreement, raw timings and their limits.

All 12 cheap/classification probes are call-free and all 29 direct runtime
probes have exactly one native path in both profiles, with tracing enabled and
omitted. Both inline result classes' transitive construction/cleanup are free
of Skald allocation sites. All measured kernels allocate zero Skald objects;
each executable passes a separately allocating counter control. Indirect sine
retains its function-value call and ordinary wrapper. Material frame/carrier,
checked shift/selection and inline constructor/finalizer costs are explicitly
attributed and bounded in the discoveries record; no universal timing ratio is
invented and no library/compiler numerical or lowering contract changed.

The shared measurement build-identity reader now preserves the strict math
configuration as well as legacy records, rejecting partial configurations.
`make math-benchmark-check` adds offline structural/integrity/corruption tests
and retained-record replay to the ordinary gate; fresh timings remain opt-in.
`make check` passed: 3,349 compiler unit tests, 1,691 golden leaves (including
214 math leaves), no stage failures/cancellations, runtime/build/export checks,
all 60 math reference-tool tests and seven efficiency-tool tests.
`make measurement-support-test` passed all 85 tests. Documentation links,
source/harness capture hashes and whitespace checks pass. No Rust target,
manifest or supported syntax changed. The benchmark-only bridge/allocation
instrumentation has permanent validation ownership and a ledger retention
criterion. Cumulative review/cleanup/closure remains M20; committing stays manual.

### M20 — Cumulative review, cleanup and closure

**Purpose:** review the delivered library/compiler/runtime change as one whole
and remove transitions before marking the roadmap complete.

- [x] Review baseline-to-HEAD `--stat`, `--name-status` and complete diffs,
  including staged, unstaged and untracked work and any recorded baseline updates.
- [x] Reconcile all frozen API/semantics/accuracy/efficiency requirements and
  task exits, independently reviewed certificates/verifiers and native recipes.
- [x] Audit the artifact ledger plus symbol/history searches for stubs, duplicate
  math implementations, temporary admission gates, exported helper leaks,
  allowances, stale names and abandoned instrumentation. Remove due transitions.
- [x] Confirm retained generators/corpora/benchmarks have documented ownership,
  reproducibility and continuing purpose. Remove task codes from living code,
  test names and documentation; retain them only in roadmap/archive history.
- [x] Reconcile living language/compiler/ABI/toolchain/testing/stdlib documentation
  and the status matrix with the delivered library; retain findings needing
  independent work in a separately indexed discoveries record.
- [x] After final fixes, run `make check` and applicable `make msrv-check` from
  an artifact-free snapshot or clean checkout, then replay numerical qualification
  and the final efficiency evidence. Record exact commands/results and endpoint.
- [x] Mark complete only after those checks pass. Archive this roadmap and the
  completed design decision record, update both indexes and repair relative links.
  Leave committing to the user unless explicitly requested.

**Tests:** cumulative repository gates plus full math reference/golden/runtime
and qualification replay; final documentation links and diff/format checks.

**Exit criteria:** no required task, exit criterion or temporary artifact remains
unresolved; reviewed baseline/endpoint, uncommitted changes and artifact
dispositions are recorded, and current documentation describes actual behavior.

M20 completion evidence (2026-12-10; task baseline `3513d6f0`, committed M19):
cumulative review covered `77e7f20b..3513d6f0` (`--stat`, `--name-status` and
owner diffs), plus this uncommitted closing change. The intervening history is
exactly M00–M19, with no unrelated commits. The cumulative committed change has
356 files; generated corpora, source/C consumers and retained measurements are
reviewed through their independent validators and provenance rather than treated
as handwritten algorithms. Reviewed source ownership spans canonical declarations,
forwarder certification, typed HIR/MIR, evaluation/identity/effect traversal,
normalization, checked native recipes, runtime adapters and ordered target linkage.

All 90 frozen entries reconcile: 60 functions, 24 constants, two inline layouts
and four fields, with 56 private leaves including the two existing bit conversions,
and exactly 29 primitive runtime adapters. ABI version 9, full-width exponent
handling, nearest/ties-even arithmetic, subnormals, specified composition order,
NaN/zero policies, ordinary callable bodies, changed-provider effects, diagnostic/
trace attribution and malformed-product rejection remain intact. No accuracy
threshold, corpus record, native algorithm, public interface or compiler/runtime
behavior changed during closure. Living documentation now describes delivered
behavior rather than pending slices, and fixture coverage selects semantic
families/public identities rather than delivery task numbers. Manifest task labels
remain historical provenance in the retained reference data, not feature gates.

Symbol/history searches and the artifact ledger found no math stubs, temporary
admission gates, duplicate fallback algorithms, new lint allowances or exported
helper leaks. Public wrappers remain permanent callable APIs. Minimal replacement
standard-library support is intentional and retains canonical declaration checks.
Independent generators/certificates, source/C corpora and the benchmark-only
bridge/allocation instrumentation remain permanent, documented validation assets.
Their ownership, reproduction, instruction-preservation and allocation-control
checks justify retention; the ledger review is complete. The independently scoped
[discoveries](../roadmaps/STANDARD_MATH_DISCOVERIES.md) remain actionable; no new
correctness or delivery blocker was found.

Validation used a source-only snapshot at `/tmp/skald-math-closure-j08kzd1e`,
created without `target/` or `build/` and with a read-only Git metadata pointer
for provenance. `make check` passed from that artifact-free snapshot: 3,349
compiler unit tests, 1,691 golden leaves (214 math leaves), no stage failures or
cancellations, runtime/build/export checks, all 60 reference-tool tests and seven
efficiency-tool tests. `make msrv-check` passed with Rust 1.85.0. The closing
change also passes all 85 measurement-tool tests.

After those gates, the snapshot's `audit_qualification.capture` replayed the full
21,694-case corpus through all six profile/call-form runs: 130,164 observations
and three typed-layout executions exactly reproduce the retained streams and
summaries with zero numerical/range failures. The numerical replay calls
`audit_qualification.capture(Path("target/golden/skac"), Path("build/math-closure/numerical"), "2026-12-10")`
and compares its streams/run summaries with `complete_qualification.json`.
`make math-benchmark MATH_BENCHMARK_ARGS='--output build/math-closure/efficiency --captured-on 2026-12-10'`
produced 144 validation rows and 720 repeated observations; all zero-allocation/positive-control,
checksum, direct-call and trace-enabled/omitted structural rules pass. Both
profiles' complete structural records and kernel counts match the retained
acceptance capture. No portable timing ratio or new ISA assumption was introduced.
Fresh operational reports stay under the ignored snapshot build directory;
the published independent numerical and efficiency evidence remains unchanged.

Final archival/index/link changes are replayed through documentation, reference,
measurement and whitespace checks in the final source state. The roadmap and
frozen design record are archived together; the active index retains independent
discoveries and application feasibility work. Reviewed endpoint is committed
`3513d6f0` plus the uncommitted M20 documentation/test cleanup and archival changes.
All tasks and exit criteria are satisfied. Committing remains manual.

## Ordering and dependencies

The sequence above is the default review order, not a requirement to make
unrelated families depend on one another.

| Task | Required predecessors |
| --- | --- |
| M00 | Frozen design and confirmed baseline |
| M01, M02 | M00 |
| M03 | M02 |
| M04, M05, M06, M07 | M01, M03 |
| M08 | M01, M03, M07 |
| M09 | M06, M08 |
| M10 | M01, M04, M06, M08 |
| M11, M12 | M08 |
| M13 | M01, M08 |
| M14, M15, M16 | M08 |
| M17 | M01, M05, M06 |
| M18 | M00–M17 |
| M19 | M18 |
| M20 | M19 and every earlier exit criterion |

Shared compiler/runtime owners should land serially through coherent changes.
After the native call path exists, numerical family datasets and reviews can
advance independently. This dependency structure does not require delegation
or simultaneous edits. No task depends on Traci, Doom, new native buffer interop
or unrelated backend optimization work.

## Validation interface and documentation ownership

Each implementation task runs proportionate owner tests and the common focused
math checks. Once present, use:

```sh
make math-reference-test
make golden-filter GOLDEN_FILTER='standard_math/**'
make compiler-test
make runtime-test
make docs-check
```

`make math-reference-test` was introduced by M00; `make math-benchmark` and
offline `make math-benchmark-check` by M19. The offline replay joins `make check`;
fresh timings remain opt-in. Pure source/data tasks need only affected gates;
compiler/runtime changes require their owner tests and applicable supported-toolchain checks. Before marking a PR-sized
implementation task complete, run the documented full `make check` gate;
also run `make msrv-check` when Rust targets/manifests/supported syntax are
affected. Do not rerun extended unrelated benchmarks without new evidence.

Current language rules belong in `docs/language/MATH.md`, the focused `f64`
sections and `STATUS.md`; implementation facts belong in compiler math/phase,
native, ABI and toolchain documentation. Maintain documentation indexes when
adding files. Standard-library use belongs in `std/README.md` and the math
golden README. Reusable tooling/measurement commands belong in their owning
README/Makefile interfaces. No separate CI system is introduced.

Exact math constant folding beyond existing primitive evaluation is not required
for closure. Keep unsupported/approximate operations executable and do not
introduce a duplicate host-dependent oracle in the optimizer. Optional later
folding or ISA acceleration needs separately measured, contract-preserving work.

## Artifact ledger and follow-up discipline

Independent follow-up: [standard math discoveries](../roadmaps/STANDARD_MATH_DISCOVERIES.md)
records checked word selection, internal shift-bound proofs, shared integer
leading-bit operations, primitive frame traffic and trivial inline cleanup for
after this roadmap; current primitive lowering remains the validated implementation.

No temporary implementation artifacts exist at roadmap creation. Record new
transitions before their introducing task completes; use this ledger for bridges,
duplicate paths, provisional checks, instrumentation, stubs and lint allowances.

| Artifact / symbol | Introducing task / commit | Removal or review task | Final disposition |
| --- | --- | --- | --- |
| None at planning baseline | Freeze/roadmap change | M20 verified absence | No temporary implementation scaffold remains |
| Benchmark-only assembly aliases/entry rename and allocation wrapper | M19; task baseline `8401f7c9` | M20 retention audit passed | Retained permanent validation machinery: only generated benchmark binaries use it; retain while instruction preservation, allocation controls and offline evidence replay remain checked |

M02's ordinary public wrapper is permanent, not disposable scaffolding; M03
removed direct-call overhead while preserving its function-value body. Reference
generators, exact-bit data and opt-in measurements are permanent validation
assets if replayable and owner-scoped. Do not populate the ledger with fictitious
temporary code merely to fill the table.

Record independent discoveries outside this roadmap when they arise, with
evidence, priority, likely owner and a useful boundary. Create/index a discoveries
record when there is an actual finding; do not expand an active math task into
an unrelated compiler cleanup or optimization project.
