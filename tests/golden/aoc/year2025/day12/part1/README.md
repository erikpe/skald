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
