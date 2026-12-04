# Sorting

Status: **implemented contract**. `std::sort` provides ordinary generic Skald
helpers for in-place heapsort of fixed-size arrays and `Vec<T>` values.

## Natural ordering

```ska
from std::sort import Sort;
from std::vec import Vec;

var numbers: i64[] = i64[]{3, 1, 2};
Sort<i64>.array(numbers);

var values: Vec<i64> = Vec<i64>.from_array(numbers);
Sort<i64>.vector(values);
```

`Sort<T>` requires the exact canonical `std::ops::OpLess<T>` bound. Its static
`array(mut ref values: T[])` and `vector(mut ref values: Vec<T>)` methods sort
ascending according to `<`. The existing operator evidence supports `i64`,
`u64`, `u8`, and `f64` without boxing. Classes must declare effective nominal
conformance to `OpLess<T>`; merely having a same-named method is insufficient.

These requirements belong to the sorting helper. Arrays and vectors remain
usable with elements that have no ordering.

## Custom ordering

```ska
from std::sort import Comparator, SortBy;

class Descending implements Comparator<i64> {
    init() {}

    fn less(ref left: i64, ref right: i64) -> bool {
        return left > right;
    }
}

var numbers: i64[] = i64[]{3, 1, 2};
var order: Descending = Descending();
SortBy<i64, Descending>.array(numbers, order);
```

`Comparator<T>` declares `fn less(ref left: T, ref right: T) -> bool`.
`SortBy<T, Order>` requires `Order: Comparator<T>`, with no ordering bound on
`T`. Its static entry points are:

```text
array(mut ref values: T[], ref order: Order) -> unit
vector(mut ref values: Vec<T>, ref order: Order) -> unit
```

The explicit comparator type argument uses existing class-level generic
bounds; it requires neither generic methods nor method overloading. Comparator
arguments and compared elements are borrowed. A single comparator instance is
used throughout the sort. Natural sorting delegates to the same implementation
through a private comparator adapter.

The comparator must define a strict weak ordering: it is irreflexive and
transitive, and the equivalence relation defined by neither operand being less
than the other must be transitive. It must not change its ordering answers
during the operation or mutate the collection being sorted. The library does
not validate these laws. Ordinary `f64` `<` does not satisfy this contract for
arbitrary NaNs mixed with other values. Natural floating-point sorting therefore
requires NaN-free input; callers sorting NaNs must supply a comparator with a
consistent policy. Signed zero values compare equivalent.

## Algorithm, storage, and ownership

Both helpers mutate the collection in place, preserving its element multiset.
They are unstable: equivalent elements can change relative order. Empty and
singleton collections are accepted. Vector sorting preserves length and
capacity and visits only logical elements, excluding spare slots.

Heapsort builds a maximum heap in linear time and repeatedly extracts the root
into the sorted suffix. It uses `O(n log n)` worst-case comparisons and element
operations, constant auxiliary element storage, and no recursion. Index
arithmetic checks for a child before calculating its position. Array and vector
entry points use their respective ordinary indexing operations, without an
array-to-vector conversion or a complete collection copy.

Elements must support the ordinary storage, copying, assignment, and destruction
operations used by the helper. No default initializer for `T` is required.
Inline copies and shared-owner retention follow normal language semantics;
element operations may themselves allocate. The sorter adds no collection-sized
scratch buffer, compiler intrinsic, or runtime ABI entry point. Comparator or
element-operation failures use ordinary failure behavior; sorting is not
transactional.
