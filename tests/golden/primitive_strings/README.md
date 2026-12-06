# Primitive string fixtures

`values.golden.toml` owns shared default-empty construction, byte-preserving
values, slices, copies, conversions, concatenation, equality, joining,
delimiter splitting, and line splitting across LF, CRLF, and CR separators.
`string_strip.ska` tests all 256 byte values against the ASCII whitespace set,
empty and whitespace-only inputs, interior preservation, sliced/temporary
receivers, hash-cache independence, and retained views under both MIR profiles.
Iteration coverage includes empty and singleton strings, ordered binary bytes,
slice bounds and retained backing, exhausted iterator state, interface and
generic-bound dispatch, nested loops, loop exits, and produced string sources.
Operator coverage includes `+`, `==`, and `!=` on literals, dynamic values,
slices, empty strings, and binary bytes, plus generic and interface dispatch.
`conversions.golden.toml` owns primitive parsing and formatting observations.
The larger binary64 stdin/stdout corpora remain external byte files and are
generated independently by the scripts in `../oracles/`.

Run this group with `scripts/golden.sh --filter 'primitive_strings/**'`.
