# Standard bigint golden tests

`bigint.golden.toml` owns the current immutable `std::bigint::BigInt` surface.

`operator_receivers.ska` calls methods directly on arithmetic results under
default and unoptimized MIR, including unary negation, all binary arithmetic,
chaining through `DivRem`, zero normalization, and returned-owner lifetimes.

Malformed decimal strings are checked through an indexed `Str[]` loop;
this also exercises backend lifecycle-resource retention for array elements
passed to the optional-returning parser.

- `value.ska` checks zero, sign, primitive round trips and narrowing failures,
  signed/unsigned extrema, bit lengths across 32-bit limb boundaries, absolute
  value, all comparison operators over an ordered unsigned boundary corpus,
  signed comparison over negative and positive boundaries, cross-type equality,
  and equal hashes across construction paths.
- `lifecycle.ska` checks synthesized and explicit copies, assignment through a
  mutable alias, self-assignment, produced read-only aliases, returned values,
  source destruction/replacement, heap copies, owning parameters, optional
  extraction, repeated cleanup, map growth and replacement through equivalent
  keys, and natural array/Vec sorting.
- `hashing.ska` checks repeated hashing, copies before and after hashing,
  cached-value assignment and optional/heap lifetimes, sign changes sharing
  backing, arithmetic results, and map lookup through independently built keys.
- `arithmetic.ska` checks every signed pair from -32 through 32 and a signed
  32-bit-boundary corpus against primitive results; signed/unsigned extrema;
  carry/borrow propagation through 513 bits; negation and cancellation;
  normalization of large buffers back to small values; equivalent hashes;
  and retained operands, wide map keys, and sorting after arithmetic.
- `multiplication.ska` compares all signed pairs from -20 through 20 and a
  signed 31-bit-boundary corpus against primitive products. Fixed high-first
  base-2^32 numeric chunks cover maximal digits, carry propagation, sparse rows,
  unbalanced lengths, and signs; expected products were calculated with Python
  integers and assembled using addition alone. It also checks 50! against its
  fixed 215-bit value, algebraic identities, alias/self-assignment, zero and
  unit-magnitude fast paths, and retention of map keys.
- `division.ska` checks every dividend from -32 through 32 and every nonzero
  divisor in that range against primitive floor division/remainder. Fixed Python
  `divmod` reference chunks cover all sign combinations, 32-bit divisors,
  normalization shifts 0 and 31, estimate clamping and two corrections,
  multiply/subtract add-back, exact division, and unbalanced 1025-bit operands.
  It also checks reconstruction/remainder bounds, canonical zero/hashes, and
  ownership across operand replacement and map use. The random reference inputs
  were fixed with Python seed 2404 before calculating expected constants.
- `division_by_zero.ska` checks the stable panic prefix through `/`, `%`, and
  `div_rem`, including 0/0.
- `support.ska` owns the shared addition-only, high-first numeric-chunk builder
  used by multiplication and division reference tests. It uses no private API.
- `decimal.ska` covers complete-input grammar rejection, raw invalid bytes,
  canonical zero/leading zeroes, primitive limits, every decimal length from 1
  through 100, zero-filled chunk padding, positive/negative 1,000- and
  10,000-digit round trips, and ownership/map-key independence.
- `decimal_reference.ska` consumes the fixed `decimal_reference_input.txt`
  corpus: canonical decimal text, magnitude bit length, and high-first numeric
  32-bit chunks separated by `|`. Its 53 cases include 50!, signed powers of two
  and their neighbors through 2^1024, decimal chunk boundaries, and a 100-digit
  decimal power. Python integers supplied these constants; addition-only
  construction independently checks formatting and parsing against the same
  mathematical values rather than relying solely on round trips.
- The compile-fail cases reject external access to shared limb storage and
  direct use of the representation constructor.

Primitive factories, arithmetic, and decimal parsing construct arbitrary-size
values. The broader differential corpus and performance measurements follow in
the remaining roadmap tasks. No test-only raw-limb API is exposed.

Run with:

```sh
make golden-filter GOLDEN_FILTER='standard_bigint/**'
```

The implemented contract is in the
[bigint guide](../../../docs/language/BIGINT.md).

## Generated differential corpus

`reference.ska` consumes the committed `reference_input.txt`; golden runs do not
invoke Python. `scripts/generate_bigint_references.py` owns this corpus, using
format version 1 and seed 2406. Regenerate or verify it from the repository root:

```sh
python3 scripts/generate_bigint_references.py
make bigint-reference-check
```

Python 3.10+ is needed only for these developer commands. On Python versions
with an integer-to-decimal digit limit, the generator disables that limit only
while converting its trusted generated values, then restores it. Case order is
fixed; no timestamp, host version, or filesystem path enters fixture bytes.
Changes to the schema require a format-version update and reader changes.

The header records version, seed, and case count. Each remaining `|`-separated
row has these columns, in order:

1. Case name, canonical dividend `a`, canonical divisor `b`.
2. Expected `a+b`, `a-b`, and `a*b`.
3. Python floor quotient and divisor-sign remainder, or `none` for zero divisor.
4. Three-way comparison, absolute value of `a`, negated `a`, magnitude bit length.
5. Exact i64 and u64 conversions of `a`, or `none` when outside their ranges.

The 386 cases cover small/extreme values, long carry/borrow chains, signed limb
boundaries, division correction/add-back cases, deterministic random values,
and balanced/unbalanced values through 8,192-bit operands (16,384-bit products).
The reader checks every arithmetic entry point, all comparisons, constructors,
checked conversion, canonical text, equivalent leading-zero spellings, and hash
equality. Zero-divisor behavior remains covered by the dedicated failure tests.
Earlier fixed reference cases remain independent hand-selected regression data.

`integration.ska` adds map/vector growth and natural array/Vec sorting with
80 distinct keys through 2,055 bits, equivalent keys calculated by arithmetic
and parsing, borrowed/owning/optional/returned values, mutable aliases, and
retained values after owner replacement. Vector indexing returns a value; the
mutable-alias test uses a named local before putting its result back.

Generator and measurement helper tests run through:

```sh
make measurement-support-test
```

Non-gating timings and allocation inspection are documented in
[BigInt measurements](../../../docs/development/BIGINT_MEASUREMENTS.md).
