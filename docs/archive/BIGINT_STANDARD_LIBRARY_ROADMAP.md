# Arbitrary-Precision Integer Standard Library Roadmap

Status: complete; BI01–BI07 delivered and cumulatively reviewed.
Planning baseline: `528605d5243eb767972c9e2d33637d7502372502`.
Implementation baseline: `528605d5243eb767972c9e2d33637d7502372502`
(the planning documents were uncommitted at the start of BI01).

Provide a reasonably efficient signed arbitrary-precision integer implemented
in ordinary Skald, with existing operator protocols and collection integration.
The implementation should serve numerical applications without compiler
intrinsics, a native bigint dependency, or fixed input-dependent capacity.

## Current behavior and references

- Skald has primitive integers, boxed integer operator implementations in
  `std/std/i64.ska` and `std/std/u64.ska`, and the protocols in
  `std/std/ops.ska` and `std/std/lang.ska`.
- `BigUnsigned` in `std/std/str/parse_f64.ska` provides fixed-capacity,
  base-2^32 magnitude arithmetic for the exact floating-point parser fallback.
  Preserve that helper's capacity and failure contracts throughout this work.
- The sibling Niflheim implementation, `../niflheim/std/bigint.nif` relative to
  the repository root, provides immutable signed magnitudes, conversion,
  comparison, hashing, addition, subtraction, and multiplication. It has no
  general division/remainder API. Its multiplication splits packed 64-bit limbs
  into 32-bit digits; decimal parsing allocates per digit and formatting works
  bit by bit. Reuse algorithms and boundary-test ideas, not its representation
  and allocation patterns unchanged.
- Skald's authoritative contracts are [integer semantics](../language/TYPES_AND_VALUES.md),
  [shared ownership](../language/SHARED_OWNERSHIP.md),
  [class lifecycle](../language/CLASSES_AND_LIFECYCLE.md),
  [aliases](../language/ALIASES_AND_OWNERSHIP.md),
  [grammar](../language/GRAMMAR.md), [strings](../language/STRINGS.md), and
  [sorting](../language/SORTING.md). The [compiler architecture](../compiler/README.md)
  remains unchanged by the proposed library implementation.

## Scope and invariants

### Representation and ownership

- Public type: `std::bigint::BigInt`. Own the implementation in
  `std/std/bigint.ska`; keep magnitude and scratch types nonpublic. Split helpers
  only where current module visibility permits doing so without exposing
  representation as public API.
- An immutable descriptor contains a sign, a shared `u64[]` backing, and a
  logical limb count. Limbs are little-endian base 2^32 digits: each used limb
  is at most `0xffffffffu`. Physical backing may include unused capacity.
- A nonzero value has a nonzero highest used limb. Zero has zero used limbs,
  a nonnegative sign, and shared empty backing. Normalization is mandatory at
  every publication boundary; do not expose mutable limb aliases or constructors
  accepting caller-owned storage.
- Synthesized value copying retains shared storage rather than cloning limbs.
  Assignment and destruction use ordinary shared ownership. `abs`, unary
  negation, and unchanged-result fast paths may share published storage.
- Arithmetic builds results in private mutable storage. Once a backing is
  published, no retained scratch owner may mutate it. Allocate each scratch or
  result buffer once at its required capacity, or grow it geometrically when
  parsing; avoid per-limb/per-digit allocation and trim-copying solely to shrink
  backing capacity.
- Guard capacity/byte-count arithmetic before allocation. Resource exhaustion
  is not an invalid-parse result. No fixed mathematical size ceiling is imposed
  beyond addressable storage and the runtime's allocation limits.

### Public contract

The following is the target API, introduced incrementally by its owning task:

| API | Contract |
| --- | --- |
| `BigInt.zero()` | Canonical zero |
| `BigInt.from_i64(value)` / `from_u64(value)` | Exact construction, including signed minimum and unsigned maximum |
| `BigInt.parse(ref text: Str) -> BigInt?` | Entire decimal byte string; optional leading `-`; at least one digit; no `+`, whitespace, separators, or radix prefixes; leading zeroes accepted; `-0` normalizes to zero |
| `to_i64() -> i64?` / `to_u64() -> u64?` | Exact checked conversion; no wrapping, saturation, or implicit narrowing |
| `to_string() -> Str` | Canonical decimal text, no leading zeroes or positive sign |
| `compare(ref other: BigInt) -> i64` | Exactly -1, 0, or 1 |
| `is_zero()`, `is_negative()`, `abs()`, `bit_length()` | Predicates, nonnegative magnitude, and magnitude bit length; zero has bit length zero |
| `+`, `-`, unary `-`, `*`, `/`, `%` | Existing typed `std::ops` protocols; exact mathematical results subject to allocation limits |
| `==`, `!=`, `<`, `<=`, `>`, `>=` | Existing equality/ordering protocols and normal operator lowering |
| `equals(ref other: Obj)`, `hash_code()` | `Equatable` and `Hashable`; equal values have equal hashes regardless of construction history |
| `div_rem(ref other: BigInt) -> DivRem` | One division returning both results; `std::bigint::DivRem` exposes final `quotient: BigInt` and `remainder: BigInt` fields |

- Signed division matches Skald: quotient rounds toward negative infinity;
  `a = q*b + r`, `abs(r) < abs(b)`, and nonzero remainder has the divisor's sign.
  For example, `-7 / 3 == -3` and `-7 % 3 == 2`. BigInt has no primitive-width
  overflow exception for signed-minimum divided by -1.
- Division by zero panics with `BigInt: division by zero`; arithmetic capacity
  overflow panics with `BigInt: capacity overflow`. Allocation failures retain
  the runtime's existing behavior. Parsing malformed text returns `none`.
- The API uses `ref BigInt` operands rather than copying magnitudes. Natural
  `Sort<BigInt>` and `Map<BigInt, V>` work through existing nominal protocols.
  No boxed primitive operand overloads or implicit primitive conversions.
- Do not expose limb count, radix, backing ownership, or scratch helpers as
  public representation commitments.

### Exclusions

Public BigUint, bitwise operations, shifts, floating-point conversion, alternate
text radices, serialization, powers/GCD/modular arithmetic, Karatsuba/FFT,
inline-small-value storage, and mutable public arithmetic are deferred.
Do not change compiler syntax, primitive overflow/division, runtime ABI,
existing numeric conversions, the floating parser, or AoC solvers as part of
this roadmap. A compiler issue discovered during implementation requires a
separately scoped prerequisite; do not silently expand a library task.

## Progress

- [x] BI01 — Immutable value representation, comparison, and hashing
- [x] BI02 — Signed addition and subtraction
- [x] BI03 — Multiplication
- [x] BI04 — Division and floor remainder
- [x] BI05 — Decimal parsing and formatting
- [x] BI06 — Differential coverage, integration, and efficiency measurements
- [x] BI07 — Cumulative review, cleanup, and closure

## PR-sized implementation sequence

### BI01 — Immutable value representation, comparison, and hashing

**Purpose:** Establish canonical values and cheap copying before arithmetic
and collection consumers depend on them.

- [x] Record the implementation baseline; implement shared empty backing,
  descriptor construction, normalization, exact primitive factories and checked
  conversions, sign predicates, `abs`, `bit_length`, and typed comparison.
- [x] Implement equality, hashing, and all comparison operator protocols.
  Use the existing hash helpers; identity and capacity must not affect equality
  or hashing. Keep backing and scratch storage encapsulated.
- [x] Add `docs/language/BIGINT.md`, indexed from the language and documentation
  entry points, describing only the API and representation behavior implemented
  in this task. Add `tests/golden/standard_bigint/` and its test inventory.

**Tests:** Zero, sign, 2^32 boundaries, signed minimum/maximum, unsigned maximum,
failed narrowing, negative-zero normalization through available factories,
copies/assignments/returns, temporary destruction, equal hashes, map lookup
through copied keys, and natural sorting. Run focused goldens and `make check`.

**Exit criteria:** Canonical, immutable values survive all ordinary lifecycle
paths and work as collection keys without deep copies or compiler changes.

BI01 validation: `make golden-filter GOLDEN_FILTER='standard_bigint/**'`
passed all four focused cases; `make check` passed, including all 1,156 golden
leaves (984 executions and 172 compile-fail cases). Emitted copy/return code
was inspected and retains the shared owner without limb allocation/copying.
At BI01 validation the implementation and tests were uncommitted relative to
the baseline above; they were subsequently committed with BI02.
No compiler/runtime changes, temporary adapters, or independent follow-up
maintainability findings were needed. Public factories currently cover at most
two limbs; wider arithmetic/reference coverage follows the later tasks rather
than exposing representation for testing.

### BI02 — Signed addition and subtraction

Task baseline: BI01 remains uncommitted on top of
`528605d5243eb767972c9e2d33637d7502372502`; the pre-BI02
`std/std/bigint.ska` SHA-256 is
`5fd5f0dda5af7abceeb75c74b1de430ef46619767b10b37c95efae856ab46341`.
Preserve the accepted BI01 implementation and planning changes during review.

**Purpose:** Build the core carry/borrow operations and signed dispatch.

- [x] Implement magnitude addition/subtraction with bounded u64 intermediates,
  magnitude comparison, sign selection, zero cancellation, and normalization.
- [x] Implement `OpAdd<BigInt, BigInt>`, `OpSub<BigInt, BigInt>`, and
  `OpNeg<BigInt>`. Negation and absolute value share storage safely.
- [x] Document arithmetic behavior and complexity in the living bigint guide.

**Tests:** All sign combinations, 32/64-bit carry and borrow boundaries,
unequal operand sizes, long carry/borrow chains built by repeated arithmetic,
`a-a`, `a+(-a)`, and operand/retained-copy immutability. Run focused goldens
and `make check`.

**Exit criteria:** Exact additive operations allocate bounded result storage
and preserve canonical values without mutating either operand.

BI02 validation: all five `standard_bigint/**` focused cases passed;
`make check` passed all repository gates, including 1,157 golden leaves
(985 executions and 172 compile-fail cases). Native output was inspected:
negation has no allocation call, and each magnitude operation calls the
shared checked allocator once before publishing its result. The source change
adds no per-limb allocation, compiler change, or runtime dependency.

The checked allocator is a permanent private owner of capacity validation,
shared by primitive construction and additive result construction. No temporary
adapter or export was introduced. The existing operator-result receiver gate
is recorded in [the discoveries file](../roadmaps/BIGINT_STANDARD_LIBRARY_DISCOVERIES.md)
for work after this roadmap; named result locals keep arithmetic tests within
the implemented language contract. BI01 and BI02 were subsequently committed together in
`804901853080b0a41bda454e76a9b2b38fa9e12e`.

### BI03 — Multiplication

Task baseline: `804901853080b0a41bda454e76a9b2b38fa9e12e`
(the combined, validated BI01/BI02 implementation).

**Purpose:** Supply practical multiplication with predictable allocation and
no wide native arithmetic dependency.

- [x] Implement schoolbook magnitude multiplication, O(n*m) in limb counts,
  with one n+m-limb result buffer and no temporary BigInt per partial product.
- [x] Prove the inner bound for 32-bit digits: product + existing result digit
  + carry fits u64, including maximal digits. Add zero and one fast paths.
- [x] Implement `OpMul<BigInt, BigInt>` and document its complexity.

**Tests:** Maximal-digit products, unbalanced lengths, signs, squares, zero,
one, distributivity, and a factorial beyond primitive range. Check known
products by assembling expected values from primitive chunks until decimal
conversion is available. Run focused goldens and `make check`.

**Exit criteria:** Multiplication handles carry propagation correctly without
per-inner-loop allocation, 128-bit primitives, or packed-limb conversion.

BI03 validation: all six `standard_bigint/**` focused cases passed;
`make check` passed all repository gates, including 1,158 golden leaves
(986 executions and 172 compile-fail cases). The multiplication corpus includes
primitive reference products, independently calculated chunk constants through
unbalanced 20-word operands, signed maximal-digit products, 514-bit squares,
distributivity/associativity, retained values/map keys, and the 215-bit value
of 50!. Expected arbitrary-size values are assembled with addition alone.
Native output shows one checked allocation and one publication call in
`op_mul`, with no per-partial-product allocation.

The BI03 implementation was subsequently committed as
`2fd19d02174f6a5a1df8c7217aee5063fce79da7`. No
compiler/runtime changes, temporary adapters/exports, or new independent
follow-up findings were introduced; existing receiver work stays deferred in
the discoveries file. No Rust or manifest changes require an additional MSRV
check for this task.

### BI04 — Division and floor remainder

Task baseline: `2fd19d02174f6a5a1df8c7217aee5063fce79da7`
(the validated BI03 implementation).

**Purpose:** Complete arithmetic and provide the single-limb division needed
for efficient decimal formatting.

- [x] Implement unsigned magnitude div/rem: smaller/equal magnitude and
  single-limb fast paths, then normalized base-2^32 long division with quotient
  estimation, correction, multiply/subtract, and add-back.
- [x] Document intermediate bounds, normalization shifts, and quotient-estimate
  edge cases. Reuse preallocated scratch buffers through the quotient loop.
- [x] Add public `DivRem`, `div_rem`, `OpDiv<BigInt, BigInt>`, and
  `OpRem<BigInt, BigInt>`. Apply sign/floor correction once after magnitude
  division; `/` and `%` delegate to the same algorithm.
- [x] Add the zero-divisor panic and update the bigint guide.

**Tests:** Exhaustive small signed pairs excluding zero divisors; all sign
combinations with exact and inexact division; `a=q*b+r` and remainder bounds;
32-bit single-limb divisors; normalization shifts 0 and 31; overestimated
quotient digits, correction/add-back, and unbalanced multi-limb sizes; explicit
zero-divisor failure goldens. Run focused goldens and `make check`.

**Exit criteria:** Both results satisfy Skald floor semantics and multi-limb
long division passes targeted correction cases without bit-at-a-time division.

BI04 validation: all 11 `standard_bigint/**` focused cases passed;
`make check` passed all repository gates, including 1,163 golden leaves
(991 executions and 172 compile-fail cases). Division tests cover 4,160 small
signed pairs and 27 fixed magnitude-reference cases with all sign combinations,
including 0/31-bit normalization, quotient clamping, two estimate decrements,
explicit add-back, unbalanced 1025-bit operands, floor correction growing the
quotient, ownership, and all three zero-divisor entry points including 0/0.

Native output was inspected: normalized division obtains its dividend,
divisor, and quotient buffers before the quotient loop; subtract-product and
add-back helpers allocate nothing. The dividend scratch becomes remainder
backing. The shared addition-only test builder is permanent test support,
extracted from multiplication tests for both arithmetic consumers. No temporary
public adapter or compiler/runtime change was introduced. A reproduced parser
comparison/generic-lookahead ambiguity is recorded in the discoveries file;
the explicit guarded-intermediate loop also improves the overflow proof.
The BI04 implementation was subsequently committed as
`42cfb6e9bc79f985d814063db5771ad2ccfd870f`. No Rust
or manifest changes require an additional MSRV check for this task.

### BI05 — Decimal parsing and formatting

Task baseline: `42cfb6e9bc79f985d814063db5771ad2ccfd870f`
(the validated BI04 implementation).

**Purpose:** Make arbitrary values convenient to construct and inspect while
avoiding Niflheim's per-digit allocation and bitwise formatting costs.

- [x] Parse decimal in groups of up to nine digits using magnitude
  multiply/add and a reusable growing scratch buffer. Validate the entire input
  before exposing a value; handle partial chunks and canonical zero.
- [x] Format using repeated single-limb div/rem by 10^9 on private scratch,
  then render the highest chunk normally and lower chunks with nine digits.
  Size output storage before rendering and use existing Str construction.
- [x] Implement the optional-returning parser and canonical formatter; document
  grammar, failure behavior, and conversion complexity.

**Tests:** Positive/negative round trips, leading zeroes, `-0`, chunk boundaries
at 9/18/27 digits, internal zero chunks, very long values, invalid bytes/signs,
empty/sign-only input, rejection of whitespace and `+`, and primitive boundary
cross-checks. Run focused goldens and `make check`.

**Exit criteria:** Decimal conversion is exact, has no per-digit backing
allocation, and round-trips independently supplied large reference values.

BI05 validation: all 13 `standard_bigint/**` focused cases passed;
`make check` passed all repository gates, including 1,165 golden leaves
(993 executions and 172 compile-fail cases). Conversion tests cover malformed
ASCII/raw bytes, canonical zero/leading zeroes, primitive limits, every length
from 1 through 100 digits, padded zero chunks, positive/negative 1,000- and
10,000-digit round trips, ownership/map use, and 53 independent decimal/chunk
reference values including 50! and signed powers through 2^1024.

Native output was inspected: parsing has one initial magnitude allocation and
calls the geometric growth helper when full; formatter chunk extraction uses
an allocation-free in-place division kernel shared with single-limb division.
Growth copies the logical prefix with one slice assignment. Formatting sizes
its output before rendering and uses the existing copying Str constructor.
No compiler/runtime change or new public storage-adoption API was introduced.
The BI05 implementation was subsequently committed as
`f8dedccf64eb99eb645cb6c61cb9ded7fb4be79a`. No Rust
or manifest changes require an additional MSRV check for this task.

Two reproduced compiler issues (direct object-to-optional return and missing
backend body for an optional parser result in an array loop) are recorded in
the discoveries file for work after this roadmap. Named publication locals and
explicit malformed-input assertions keep the current implementation/test corpus
within working compiler paths; their retention is recorded below.

### BI06 — Differential coverage, integration, and efficiency measurements

Task baseline: `f8dedccf64eb99eb645cb6c61cb9ded7fb4be79a`
(the validated BI05 implementation).

**Purpose:** Validate the complete public API independently and establish
measured performance before considering more complicated algorithms.

- [x] Add a deterministic Python-integer reference generator under `scripts/`,
  with committed golden fixtures for constructors, arithmetic, comparison,
  decimal conversion, and signed floor div/rem. Include seed/version and
  regeneration instructions; normal golden runs consume fixtures without
  requiring Python. Cover values through several thousand bits, limb boundaries,
  long carry chains, and division estimate-correction cases.
- [x] Exercise arbitrary-size map keys, equal values built by different
  calculations, natural array/Vec sorting, alias operands, returned temporaries,
  and shared-copy independence through public APIs.
- [x] Measure parsing/formatting at roughly 100, 1,000, and 10,000 digits, balanced
  and unbalanced multiplication/division at representative limb counts, and
  copy/negation scaling. Record toolchain, optimization flags, inputs, and
  repeatable commands. Keep timing thresholds out of correctness tests.
- [x] Inspect ownership/allocation behavior: shared copies and negation must not
  duplicate limbs, and arithmetic inner loops must not allocate. Fix failures of
  these design requirements here; record unrelated optimization ideas separately.
- [x] Document achieved complexity, measured limits, and fixture/measurement
  regeneration. Use the existing Makefile validation interface; no new CI.

**Tests:** Reference-fixture regeneration diff, all bigint goldens, affected
collection/string goldens, measurements, and `make check`. Use
`make msrv-check` if any Rust target, manifest, or supported Rust syntax changed.

**Exit criteria:** Every supported operation agrees with independent reference
cases, collection/lifecycle integration works, and measured behavior supports
the allocation/complexity claims without speculative advanced algorithms.

BI06 validation: `make bigint-reference-check` confirms byte-for-byte
regeneration of all 386 version-1/seed-2406 reference cases. All 15 focused
bigint golden leaves pass; `make measurement-support-test` passes all 77 tests,
including oracle/check-mode and measurement inspection tests. `make check`
passes all repository gates, including 1,167 golden leaves (995 executions and
172 compile-fail cases). No Rust target, manifest, or supported syntax changed,
so an additional MSRV gate is not required for this task.

The retained [measurement protocol and results](../development/BIGINT_MEASUREMENTS.md)
record 27 workload shapes, one warmup pair and five measured baseline/batch
pairs per shape, checked Python checksums, exact source/compiler/runtime/input
identities, all samples, and native allocation-call observations. Copies and
negation stay around 0.14–0.15 microseconds across 1/32/512 limbs; 10,000-digit
parse/format estimates are about 12.6/7.3 milliseconds on the recorded host.
These are local baseline-adjusted consistency observations, not timing gates.
Native/source inspection confirms shared-copy ownership, pre-loop arithmetic
allocation, geometric parse growth, and allocation-free formatter chunk loops.

No production bigint implementation or compiler/runtime change was needed.
The large-arithmetic profiling candidate is recorded in discoveries rather
than selecting a speculative advanced algorithm. Generator, oracle fixtures,
integration tests, benchmark worker/collector/unit tests, retained report, and
measurement guide are permanent validation assets. BI06 was subsequently
committed as `d1bce9da`; BI07 includes those assets in its cumulative review.

### BI07 — Cumulative review, cleanup, and closure

**Purpose:** Review the library as one coherent result before declaring it
complete.

- [x] Review cumulative source, tests, and docs from the implementation baseline
  through HEAD, including staged, unstaged, and untracked work. Check API scope,
  signed arithmetic contracts, normalization, ownership publication boundaries,
  encapsulation, allocation bounds, and absence of duplicate public APIs.
- [x] Remove temporary adapters, measurement scaffolding without a continuing
  owner, unused helpers, and stale transitional documentation. Reconcile the
  artifact ledger and ensure task codes occur only in roadmap/archive records.
- [x] Verify that existing parser helpers and primitive behavior are unchanged;
  ensure the living guide and indexes describe the final supported API.
- [x] Run `make check` from an artifact-free snapshot or clean checkout, plus
  required MSRV checks. Preserve unrelated user files, including local binaries.
- [x] Record reviewed baseline/endpoint, remaining uncommitted changes,
  validation, and artifact dispositions; archive this roadmap and update both
  roadmap/archive indexes. Leave committing to the user unless requested.

**Tests:** Complete repository gate, documentation-link checks, deterministic
fixture regeneration, and final cumulative diff/status review.

**Exit criteria:** All earlier tasks meet their exit criteria; the cumulative
review and complete validation pass; no temporary work or unresolved correctness
issue remains within scope.

BI07 cumulative review: baseline `528605d5243eb767972c9e2d33637d7502372502`
through `d1bce9da9c9d87cd1c7b20332c56c30b6fa747f2`, plus the closing
working-tree changes. Reviewed the cumulative diff/stat/file inventory, complete
library, fixed/generated reference tests, lifecycle/collection coverage,
measurement worker/collector/helper tests, retained report identities, and
living documentation. Signed dispatch, carry/borrow bounds, normalization,
floor correction, scratch publication, capacity checks, and private storage
meet the accepted contract. The original parser helper, primitive types,
compiler, runtime, manifests, and ABI are unchanged. No production fixup or
additional temporary API was needed; retained artifacts are reconciled below.

Validation: `make check` passed from a fresh tracked-source snapshot under
`/tmp/skald-bigint-closure-9w5wjtfm`, initially containing no target/build outputs,
runtime objects, or local `all` executable. Formatting, workspace build/lint,
documentation, workspace/runtime tests, and all 1,167 golden leaves passed
(995 executions, 172 compile-fail cases; zero failures). In that snapshot,
`make bigint-reference-check` reproduced all 386 cases and
`make measurement-support-test` passed all 77 tests. Retained measurement source
hashes match the current library, worker, and collector. No Rust target,
manifest, or supported syntax changed, so an additional MSRV gate is not
required. Final archive/index/link edits also passed `make docs-check`.

The uncommitted closing change consists of this archive move and review record,
ledger dispositions, documentation wording cleanup, and repaired indexes/links.
Compiler findings and arithmetic profiling remain in the active discoveries
record; its index now prioritizes the correctness findings. The user's untracked
`all` binary is preserved. No commits were created.

## Ordering and dependencies

BI01 establishes representation and the public value contract. BI02 depends on
it; BI03 builds on magnitude/sign handling; BI04 uses additive/multiplicative
primitives and bounds; BI05 uses single-limb division and multiply/add. BI06
validates the full API and performance; BI07 follows all implementation tasks.
Each task adds its own tests immediately rather than deferring correctness to
BI06. Plan public signatures now, but implement/document them only in their
owning task; do not add placeholder methods or feature flags.

No new language feature, runtime ABI, Rust dependency, or other roadmap is
required. Niflheim and the bounded float parser are references, not dependencies.
Reassess factoring shared magnitude machinery only after this implementation is
complete and measured; any parser migration is separate work.

## Artifact ledger

No temporary public adapters or exports were introduced in BI01–BI06. Record each
introduced bridge, workaround, adapter, or temporary export here with its
introducing task/commit, removal task, and final disposition. Committed reference
fixtures and their generator are permanent test assets, not temporary scaffolding.

Supported-form choices retained during BI05:

| File/symbol | Introduced | Removal/retention criterion | Disposition |
| --- | --- | --- | --- |
| `std/std/bigint.ska`, `BigInt.parse` exact `zero`/`result` locals | BI05, `f8dedccf` | Retain after closure; reassess after the optional-produced-return compiler finding is resolved | Reviewed in BI07: ordinary named publication values ensure valid destination storage; no API or algorithm change |
| `tests/golden/standard_bigint/decimal.ska`, explicit malformed-input assertions | BI05, `f8dedccf` | Retain the grammar coverage after closure; array-loop consolidation is optional after the backend body-retention finding is resolved | Reviewed in BI07: direct assertions compile and test the same invalid-input cases without a helper API |

BI06 permanent asset ownership: `scripts/generate_bigint_references.py` owns
`tests/golden/standard_bigint/reference_input.txt`; its native reader and
integration goldens stay in that test family. `scripts/measure_bigint.py` owns
the worker in `tests/benchmarks/bigint/`, ignored run artifacts, and the retained
report in `tests/measurements/bigint/`. Python helper tests remain under
`scripts/tests/`; the measurement guide is the authoritative protocol/result
summary. Reviewed in BI07 against `d1bce9da`: retain these assets after closure,
with no scheduled removal. Ignored build/run outputs remain local artifacts;
no duplicate implementation, temporary adapter, or extra public export remains.
