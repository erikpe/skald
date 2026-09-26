# Register-allocation benchmark witnesses

`manifest.json` owns the retained RA09 comparison subset. It keeps the AM07
u64 and scalar/calls witnesses and adds `representative_pilot.ska`, a no-stdlib
self-checking program for straight-line arithmetic, control flow, joins, calls,
function values, integer and floating pressure, and preservation.

The manifest coverage map also names focused compiler tests for forced physical
spills and transfer cycles. Those are allocator correctness shapes rather than
natural source benchmarks: current lowering preserves semantic local storage
and selects loads near uses, so this source corpus does not manufacture spills
through an artificial reduced register target.
