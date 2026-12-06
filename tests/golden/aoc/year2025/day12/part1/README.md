# Christmas Tree Farm solver

The solver uses occupied shape area as a necessary condition, and a constructive
bounding-square packing as a sufficient condition. Each present gets its own
square whose side is the largest diagram dimension among the requested shapes.
These checks independently settle all 1,000 real regions: 508 fail the occupied
area bound, and 492 fit in separate squares. Neither condition alone decides
the sample's interlocking layouts.

Other regions use exact search. Shape orientations cover all rotations and
reflections, normalized and deduplicated. Every legal placement is indexed by
the tiles it covers. Search chooses the available tile with the fewest legal
placements and branches over covering it with a remaining present or leaving
it empty. Empty tiles consume the region's spare area. Failed layouts are
memoized by blocked tiles and remaining quantities; board storage has no
64-tile limit. This is an exponential fallback, appropriate for ambiguous
small cases, rather than a polynomial general packing algorithm.

## Compiler findings

Two compiler limitations were encountered. They are worked around in this
solver; no compiler changes are included.

Copying a class-valued field directly from an array element panics in
`check_object_source_place` at `crates/skald-compiler/src/typeck/expression/place.rs`
with `cast receiver was rejected above`:

```ska
from std::vec import Vec;
class Holder {
    values: Vec<i64>;
    init() { self.values = Vec<i64>(); }
}
fn main() -> i64 {
    var holders: Holder[] = Holder[](1u);
    var values: Vec<i64> = holders[0].values;
    return 0;
}
```

Save this as `/tmp/array_field_repro.ska` and compile with
`target/golden/skac /tmp/array_field_repro.ska -o /tmp/array_field_repro`.
Copying `holders[0]` into a named `Holder` first avoids the panic. The solver
uses that form when accessing a shape's orientation vector. Direct iteration
over `shapes[kind].variants` also produced a `TYP046` cast-relative-field
restriction, despite there being no source cast.

An ordinary initializer with a read-only array parameter rejects a named array
with `TYP030`, even though the displayed argument and parameter element types
match:

```ska
class Item {
    values: i64[];
    init(ref values: i64[]) { self.values = values; }
}
fn main() -> i64 {
    var values: i64[] = i64[]{1};
    var item: Item = Item(values);
    return 0;
}
```

The orientation initializer therefore takes its small cell array by value.
