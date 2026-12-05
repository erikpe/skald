# Standard bigint golden tests

`bigint.golden.toml` owns the current immutable `std::bigint::BigInt` surface.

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
- The compile-fail cases reject external access to shared limb storage and
  direct use of the representation constructor.

Primitive factories and arithmetic construct values of arbitrary limb count.
Decimal conversion, division, and the larger differential
corpus will extend these tests as those public operations are implemented. The
tests do not expose representation solely to manufacture test values.

Run with:

```sh
make golden-filter GOLDEN_FILTER='standard_bigint/**'
```

The implemented contract is in the
[bigint guide](../../../docs/language/BIGINT.md).
