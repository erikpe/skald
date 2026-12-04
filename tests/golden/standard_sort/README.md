# Standard sorting golden tests

`sort.golden.toml` owns the ordinary `std::sort` heapsort surface for arrays
and vectors. Primitive coverage exhausts all 1093 arrays of length zero through
six over three distinct values, checking exact multiplicities and sorted order
through both entry points. It also checks signed and unsigned extrema, byte
ordering, finite binary64 values and signed zero, and vector logical length and
spare capacity.

Object coverage checks natural class ordering, custom descending order,
non-defaultable unordered records with duplicate keys and distinct identities,
optional elements, and retained shared owners with prompt final release.
Ascending, descending, equal, and permuted larger inputs have broad comparison
bounds to detect quadratic regressions. Compile-failure cases reject missing
natural ordering and a comparator for the wrong element type.

Run with `scripts/golden.sh --filter 'standard_sort/**'`.
