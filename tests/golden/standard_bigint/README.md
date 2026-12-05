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
  extraction, repeated cleanup, map growth and replacement through equivalent keys, and natural array/Vec sorting.
- `arithmetic.ska` checks every signed pair from -32 through 32 and a signed
  32-bit-boundary corpus against primitive results; signed/unsigned extrema;
  carry/borrow propagation through 513 bits; negation and cancellation;
  normalization of large buffers back to small values; equivalent hashes;
  and retained operands, wide map keys, and sorting after arithmetic.
- The compile-fail cases reject external access to shared limb storage and
  direct use of the representation constructor.

Primitive factories and additive arithmetic construct values of arbitrary limb
count. Decimal conversion, multiplication/division, and the larger differential
corpus will extend these tests as those public operations are implemented. The
tests do not expose representation solely to manufacture test values.

Run with:

```sh
make golden-filter GOLDEN_FILTER='standard_bigint/**'
```

The implemented contract is in the
[bigint guide](../../../docs/language/BIGINT.md).
