# Standard vector golden tests

`vectors.golden.toml` owns executable behavior for generic `std::vec::Vec<T>`.
`from_array()` coverage checks empty and populated arrays, exact initial
capacity, subsequent growth, array round trips, inline and nested-array copy
independence, optional elements, and retained shared interface owners.
`extend()` coverage checks empty and cleared sources, logical-prefix copying,
growth and spare capacity, source independence, self-extension with and without
growth, non-defaultable inline values, optional elements, and retained shared
owners with prompt final release.
Coverage includes default and requested capacity, geometric growth, positive
and negative indexing, replacement, pop and clear cleanup, independent
structural copies, logical-length bounds, empty last/pop failure, exact inline
values, strings, nested optionals, arrays, nested generic vectors, shared
exact/interface owners, heterogeneous shared `Obj` owners, optional shared
owners, shared optional boxes, optional box owners, prompt last-owner release,
cross-module applications, and all four structural bracket protocols.
`to_array()` coverage proves exact logical-prefix length for empty, spare, and
grown vectors; ordinary copying for primitive, non-defaultable exact-class,
nested-array, and optional elements; retention for exact, base, interface,
`Obj`, optional, and optional-box shared owners; independence from the source
vector; return, field, module-boundary, and postfix consumers. Slice
coverage exercises logical-length bounds, every omission shape, normalized
negative bounds, independent results, equal-length replacement, self and
overlap snapshots, prompt replacement cleanup, growth after slicing, and
primitive, class, shared-owner, optional, and nested-vector elements. The
positive generic type-shape matrix keeps every specialization in its own
function within one compilation unit and forces each vector through geometric
growth. Requested-capacity coverage preserves exact zero and small capacities
and verifies that a count above `i64::MAX` fails before allocation under a
one-second process deadline.

Iteration coverage exercises empty, singleton, and multi-element vectors;
optional, exact-class, array, nested-vector, shared-owner, optional-owner, and
shared-optional-box elements; inherited specialization; generic-bound
interface dispatch; nested loops; and break, continue, and return cleanup.

`generic_failures.golden.toml` owns contextual rejection of bare interface
and `Obj` storage, the grammar-level rejection of `unit`, and unavailable
element lifecycle operations. Resolver-stage failures share one source and
one compile-fail leaf with independently named diagnostic matchers. The
parser-stage `unit` rejection remains a separate source because parsing stops
before resolver diagnostics can be produced. Full golden determinism repeats
these source-to-observation cases across independent compiler and native
processes.

Run this group with `scripts/golden.sh --filter 'standard_vec/**'`.
