# Arbitrary-Precision Integer Values

Status: **implemented contract**. `std::bigint::BigInt` is an immutable signed
integer with checked primitive conversions, decimal parsing/formatting, exact
arithmetic, floor division/remainder, comparison, hashing, and collection
integration. Magnitude storage grows with values beyond primitive range.
The [status matrix](STATUS.md) owns feature maturity.

## Construction and observation

```ska
from std::bigint import BigInt;

var negative: BigInt = BigInt.from_i64(-42);
var magnitude: BigInt = negative.abs();
var largest: BigInt = BigInt.from_u64(18446744073709551615u);
var fits_signed: i64? = largest.to_i64(); // none
```

| API | Behavior |
| --- | --- |
| `static fn zero() -> BigInt` | Return canonical nonnegative zero. |
| `static fn from_i64(value: i64) -> BigInt` | Exact signed construction, including -9223372036854775808. |
| `static fn from_u64(value: u64) -> BigInt` | Exact unsigned construction, including 18446744073709551615. |
| `static fn parse(ref text: Str) -> BigInt?` | Parse a complete decimal byte string, or return `none` for invalid syntax. |
| `fn to_string() -> Str` | Return canonical decimal text. |
| `fn to_i64() -> i64?` | Exact signed conversion; `none` outside the signed range. |
| `fn to_u64() -> u64?` | Exact unsigned conversion; `none` for negative or oversized values. |
| `fn is_zero() -> bool` | Whether the value is zero. |
| `fn is_negative() -> bool` | Whether the value is strictly negative. |
| `fn abs() -> BigInt` | Nonnegative magnitude sharing the original backing. |
| `fn bit_length() -> u64` | Number of bits in the magnitude; zero returns zero. |
| `fn compare(ref other: BigInt) -> i64` | Exactly -1, 0, or 1 for less, equal, or greater. |

Conversions do not wrap or saturate. In particular, the absolute value of the
signed minimum is a valid positive BigInt which converts to `u64` but not to
`i64`. Its bit length is 64. There are no implicit primitive conversions.

All six comparison operators are supported through `OpEq<BigInt>`,
`OpLess<BigInt>`, `OpLessEq<BigInt>`, `OpGreater<BigInt>`, and
`OpGreaterEq<BigInt>`. `!=` uses the ordinary equality protocol. Comparison is
by mathematical value, including reversed magnitude order for negative values.

## Decimal text conversion

```ska
from std::bigint import BigInt;

var value: BigInt = BigInt.parse("-123456789012345678901234567890")!;
var text: Str = value.to_string();
```

Parsing accepts exactly an optional leading `-` followed by one or more ASCII
digits. It accepts leading zeroes, normalizing every spelling of zero (including
`-000`) to nonnegative zero. It rejects `+`, whitespace, separators, prefixes,
exponents, embedded NUL, and non-ASCII bytes. There is no partial consumption:
invalid trailing bytes return `none` even after a long valid prefix. The full
input is validated before allocating magnitude storage. The library then skips
leading zeroes; an all-zero input needs no magnitude allocation.

Significant digits are processed in groups of up to nine. Each group multiplies
one private magnitude buffer by the corresponding power of ten and adds the
group's value. With multiplier at most 10^9 and carry below that multiplier,
each limb intermediate is at most `2^32 * 10^9 - 1`, below 2^62. One extra
32-bit digit suffices for carry. A full buffer grows geometrically with one
slice copy of its used prefix; publication normalizes without shrinking it.
There is no BigInt construction or backing allocation per input digit.

Formatting returns `"0"` for zero. Otherwise it copies the active magnitude
once and repeatedly divides that private scratch buffer in place by 10^9.
The scalar division kernel is shared with ordinary single-limb division. A
preallocated chunk buffer uses `ceil(bit_length / 29)` slots, a safe bound
because 10^9 exceeds 2^29. Neither extraction nor digit rendering allocates
per chunk. The highest chunk determines its own digit count; every lower chunk
is padded to nine digits, preserving internal zeroes. A single minus sign is
written only for negative values.

The exact output byte count is checked and allocated before rendering. The
finished bytes are passed to `Str.from_bytes`, whose existing contract copies
into fresh immutable string storage. There is one final byte copy, no public
storage-adoption API, and no per-chunk strings. Published integer backing and
caller-owned text remain unchanged throughout conversion.

Malformed text returns `none`; unrepresentable index spans, magnitude/scratch
capacities, or output sizes panic with `BigInt: capacity overflow`. Allocation
failure retains the runtime's existing behavior rather than becoming an invalid
parse result. Decimal output is canonical and independent of locale.

## Signed addition, subtraction, and negation

`OpAdd<BigInt, BigInt>`, `OpSub<BigInt, BigInt>`, and `OpNeg<BigInt>` provide
`+`, binary `-`, and unary `-`. Their results are exact mathematical integers,
including values outside both primitive integer ranges.

```ska
from std::bigint import BigInt;

var one: BigInt = BigInt.from_i64(1);
var wide: BigInt = BigInt.from_u64(18446744073709551615u) + one;
var negative: BigInt = -wide;
var restored: BigInt = wide - one;
var primitive: u64 = restored.to_u64()!;
```

Both binary operators borrow their operands. A shared signed-dispatch helper
chooses magnitude addition when effective signs agree and magnitude subtraction
otherwise. For subtraction the effective right sign is inverted without copying
its limbs. Equal magnitudes of opposite effective signs yield canonical zero.
Negating zero also yields nonnegative zero; negating the signed primitive
minimum produces its exact positive magnitude.

A magnitude operation allocates one destination array, fills it using bounded
u64 intermediates, then publishes through the normalizing factory. Adding two
32-bit digits and a carry requires at most 33 bits. Subtraction compares a digit
against the other digit plus borrow (at most 2^32), adding the radix explicitly
when a borrow is needed. No signed overflow or wrapping limb arithmetic is
needed. Logical normalization does not shrink-copy backing storage.

Zero fast paths and negation share existing backing; source operands and any
retained descriptors or map keys remain unchanged. Named self-use such as
`value = value + value` and `value = value - value` follows ordinary owning
assignment semantics.

Capacity is checked before reserving an extra carry limb or allocating storage.
A buffer may have at most `floor(u64::MAX / 32)` limbs, keeping magnitude bit
length, signed indices, and its eight-byte-per-limb allocation size representable.
The limit is an internal metadata bound, not an available-memory guarantee.
An unrepresentable capacity panics with `BigInt: capacity overflow`; runtime
allocation failure retains existing behavior. No public raw-capacity constructor
is provided.

## Multiplication

`OpMul<BigInt, BigInt>` provides exact signed `*` with borrowed operands.
The result is negative exactly when one nonzero operand is negative. A zero
operand yields canonical nonnegative zero; multiplying by either sign of one
shares the other operand's backing with the appropriate result sign.

For other operands the implementation uses schoolbook multiplication directly
on the base-2^32 digits. It checks the sum of operand lengths before allocating
one n+m-limb, zero-initialized destination. Each outer row accumulates one input
digit's partial products into this destination and passes its carry along the
row. Zero input digits can skip their row entirely. The final carry slot for a
row has not been touched by earlier rows, so no additional propagation loop or
scratch array is required.

For radix B = 2^32, each multiply/add intermediate is bounded by
`(B-1)^2 + (B-1) + (B-1) = B^2-1`, exactly the largest u64. Splitting its low
32 bits and high carry therefore needs no wrapping or 128-bit arithmetic.
Capacity overflow uses the same checked allocation contract as addition.
Publication normalizes logical length without copying the destination.

Operands may be the same value or share backing. `value = value * value`
computes into fresh storage before replacing the descriptor, leaving retained
copies and map keys unchanged. Results can receive read-only methods directly,
as in `(a * b).to_string()` or `(-a).abs()`. The compiler keeps the result alive
through the method call and secures its return value before full-expression
cleanup; no copy is introduced merely to obtain a receiver.

## Floor division and remainder

`OpDiv<BigInt, BigInt>` and `OpRem<BigInt, BigInt>` provide `/` and `%`.
`div_rem(ref other: BigInt) -> DivRem` computes both results once. The public
`std::bigint::DivRem` value has final `quotient: BigInt` and `remainder: BigInt`
fields and ordinary synthesized ownership/copy behavior.

```ska
from std::bigint import BigInt, DivRem;

var a: BigInt = BigInt.from_i64(-7);
var b: BigInt = BigInt.from_i64(3);
var result: DivRem = a.div_rem(b);
var quotient: i64 = result.quotient.to_i64()!; // -3
var remainder: i64 = result.remainder.to_i64()!; // 2
```

Division matches Skald's signed integer semantics: the quotient rounds toward
negative infinity, `a = quotient*b + remainder`, and a nonzero remainder has the
divisor's sign with magnitude strictly smaller than the divisor's. For example,
`7 / -3 == -3`, `7 % -3 == -2`, and `-7 % -3 == -1`. Exact division returns
canonical zero remainder. BigInt has no signed-minimum overflow exception:
signed minimum divided by -1 produces its exact positive magnitude outside
the i64 range.

All three entry points panic with `BigInt: division by zero` for a zero divisor,
including 0/0. Inputs are borrowed and their published backing is never modified.
The separate `/` and `%` operators each call `div_rem`; use the combined API
when both values are needed.

Magnitude division handles smaller and equal operands, and unit divisors,
before entering its arithmetic loops. Single-limb division scans high to low:
`remainder*2^32 + digit` fits u64 because remainder is smaller than the divisor,
which is at most 2^32-1. It copies the magnitude into a quotient buffer once, applies the same in-place
scalar division kernel used by formatting, and constructs the final scalar
remainder after the loop.

Multi-limb division uses normalized base-2^32 long division. It shifts copies
of both operands by 0–31 bits until the divisor's top digit has its high bit
set; the dividend receives one extra carry slot. Three buffers are allocated
before the quotient loop: normalized dividend, normalized divisor, and quotient.
Each quotient digit is estimated from two dividend digits divided by the top
normalized divisor digit. Equal high digits clamp the estimate to 2^32-1.
A second-digit comparison corrects an estimate up to twice; it forms the
comparison numerator only while the residual is below 2^32, preventing overflow.
Multiply/subtract tracks product carry and subtraction borrow separately;
underflow triggers one estimate decrement and divisor add-back. The inner
product plus carry fits u64, and subtract/add-back intermediates fit 33 bits.
No scratch allocation occurs inside the quotient loop.

After division, the low dividend digits are denormalized in place and published
as remainder backing. Quotient and remainder use logical normalization without
trim-copying. A final sign adjustment converts the unsigned result into floor
division: for differing signs and nonzero remainder, increment the quotient's
magnitude and complement the remainder within the divisor magnitude. This
adjustment runs once, after magnitude division, and may allocate additive
results. The remainder then receives the divisor's sign.

## Equality, hashing, and collections

`BigInt` implements `std::lang::Equatable` and `Hashable`.
`equals(ref other: Obj)` returns false for objects outside the BigInt hierarchy;
for BigInt views it compares the integer value. `hash_code()` depends only on
the sign and normalized magnitude. Equal values have equal hashes regardless
of factories, backing identity, copies, or use of `abs`. Exact hash numbers are
not a persistent serialization contract.

Like `Str`, each BigInt descriptor lazily caches its hash in a private `cell`.
The integer value remains immutable. Copies preserve the cache; construction
of a new value starts with an empty cache, including sign changes sharing backing.

```ska
from std::bigint import BigInt;
from std::map import Map;
from std::sort import Sort;

var counts: Map<BigInt, i64> = Map<BigInt, i64>();
counts[BigInt.from_u64(42u)] = 7;
var count: i64 = counts[BigInt.from_i64(42)];
var values: BigInt[] = BigInt[]{BigInt.from_i64(3), BigInt.from_i64(-2)};
Sort<BigInt>.array(values);
```

`Sort<BigInt>.vector` also supports `Vec<BigInt>`. Hashing and comparison borrow
their operands through `ref`; they do not copy limb arrays.

## Representation and ownership

The implementation owns these private final descriptor fields:

- `_negative: bool`;
- `_limbs: shared u64[]`;
- `_length: u64`, the logical number of used limbs.

A private `_hash_code: u64?` cell caches the hash without changing these fields
or the published backing.

Used limbs are little-endian base-2^32 digits stored in `u64`. Each is at most
`0xffffffffu`. Nonzero values have a nonzero highest used limb. Zero has zero
used limbs, a false sign, and shared private empty backing. Unused backing
capacity is not part of the mathematical value. These details are internal,
not caller-visible representation or serialization APIs.

A private publication factory normalizes logical length and zero without
copying or shrinking the backing. Fresh storage is mutable only while being
built inside the library; published backing is never modified. The descriptor
constructor, backing, and publication factory are inaccessible to callers.
`final` protects descriptor slots; encapsulation and the absence of mutating
methods protect the shared array contents.

BigInt declares no custom copy constructor, assignment, or destructor.
Synthesized field-wise lifecycle retains shared backing on copy, securely
replaces it on assignment, and releases it on destruction. Explicit copy
construction, owning parameters/results, arrays, vectors, optional values,
heap copies, and borrowed aliases follow the ordinary language rules. Replacing
one descriptor cannot alter values retained by copies or map keys. `abs` and
unary negation share backing even when changing the sign, without mutating
their source.

## Costs and current limits

| Operation | Cost |
| --- | --- |
| Zero construction | O(1), retaining the shared empty backing; no per-value allocation |
| Primitive construction | O(1), at most one allocation for one or two limbs |
| Copy, assignment, `abs`, unary negation | O(1) shared-descriptor operations; no limb copy |
| Checked primitive conversion | O(1); rejects magnitudes with more than two used limbs |
| Predicates | O(1) |
| Bit length | O(1), inspecting only the highest used limb |
| Comparison/equality | O(1) for differing signs or lengths; O(n) worst case for n limbs |
| Hashing | O(n) in used limbs on first use, O(1) afterward; no backing allocation |
| Addition/subtraction | O(max(n, m)) time and result storage for n- and m-limb operands; at most one backing allocation, with allocation-free zero/cancellation fast paths |
| Multiplication | O(n*m) worst-case time and O(n+m) result storage; one backing allocation, with allocation-free zero and unit-magnitude fast paths |
| Single-limb division | O(n) time and quotient storage for an n-limb dividend |
| Multi-limb division | O((n-m+1)*m) arithmetic plus O(n+m) normalization/storage for an n-limb dividend and m-limb divisor, n >= m |
| Decimal parsing | O(d + s²) worst-case time for d input bytes and s significant digits; O(s) magnitude storage and logarithmically many geometric growth allocations |
| Decimal formatting | O(n²) worst-case time for n limbs; O(n) scratch, chunks, and output storage; O(d) final copy for d output bytes |

Last-owner destruction also reclaims backing through the existing runtime.
The descriptor and operator implementation add no compiler intrinsic, runtime
ABI, or native bigint dependency. The bounded `BigUnsigned` floating-parser
helper retains its separate capacity and failure contracts.

Tests and their inventory are in
[standard bigint goldens](../../tests/golden/standard_bigint/README.md).

## Validation and measured scope

The generated Python-integer differential corpus exercises primitive factories,
all arithmetic/comparison entry points, floor division, conversion, and hashing
through 8,192-bit operands and 16,384-bit products. Collection/lifecycle coverage
includes keys through 2,055 bits. These are tested ranges, not library size
limits. Larger values remain subject to the documented metadata/allocation
bounds; the deterministic corpus is not an exhaustive correctness proof.

The opt-in [measurement protocol](../development/BIGINT_MEASUREMENTS.md) covers
100/1,000/10,000-digit conversion, balanced and unbalanced multiplication and
division, and shared copies/negation. It retains raw timing samples, setup
baselines, toolchain/source/runtime identities, and native allocation-call
observations. Timings are local observations with no correctness thresholds.
The current schoolbook/long-division/chunk-conversion complexity contracts
remain unchanged; no speculative advanced arithmetic algorithm is introduced.
