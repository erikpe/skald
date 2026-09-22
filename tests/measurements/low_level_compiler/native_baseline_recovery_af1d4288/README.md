# Native Baseline Recovery Static Investigation

This record supports the focused investigation at production revision
`af1d4288`. It compares emitted assembly from `target/golden/skac` with the
preserved pre-migration compiler
`build/preserved/low-level-adoption/legacy-skac-2e7e3a42` for:

- `tests/benchmarks/range_loop/u64_while.ska` with runtime traces omitted;
- `tests/benchmarks/low_level_compiler/scalar_calls.ska` with runtime traces
  omitted.

Each compiler was invoked with:

```text
<compiler> <source> --omit-runtime-trace --emit asm -o <assembly>
```

[`analysis.json`](analysis.json) records assembly hashes, byte and instruction
counts, exact zero-displacement object-address folding opportunities,
callee-save traffic, physical entry/prologue jumps, and unreferenced private
data definitions. Assembly files are intentionally omitted: the sources and
preserved compilers reproduce them, and the hashes tie this analysis to the
larger retained AD06R evidence.

The parser treats nonempty, non-label, non-directive assembly lines as
instructions. An address opportunity is counted only for the exact sequence
`lea frame-object; spill address; reload address; load/store [address+0]`.
Consequently it is a conservative structural count, not a claim that all
address expressions can be folded. A private data definition is unreferenced
when its local symbol occurs only at its definition; referenced data may still
be reached transitively through another initializer.

The record is diagnostic evidence, not a benchmark. Runtime, executable text,
frames, and repeated timing remain owned by the qualifying AD06R captures.

