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

The remaining compiler limitation below is worked around by copying a shape
into inline storage before accessing its orientation vector.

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

### Borrowed shared-array owner forwarding

Initializer-alias regression testing also exposed a pre-existing, independent
MIR failure in ordinary calls that forward a shared-array owner through a
read-only owner-handle alias:

```ska
fn read(ref values: i64[]) -> i64 { return values[0]; }
fn forward(ref owner: shared i64[]) -> i64 { return read(*owner); }
fn main() -> i64 {
    var owner: shared i64[] = new i64[]{7};
    return forward(owner);
}
```

Compiling this fails preliminary MIR verification with `shared copy requires
compatible source and destination owner storage`. `lower_shared_source` in
`crates/skald-compiler/src/mir/lower/shared.rs` uses the alias parameter's storage
as a shared-owner copy source instead of loading the owner through its alias
place. This also reproduces without any constructor or initializer alias.
It is outside the initializer-selection fix and is not used by this solver.
