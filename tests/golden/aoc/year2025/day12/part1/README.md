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
