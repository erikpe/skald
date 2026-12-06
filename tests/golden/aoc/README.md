# AoC golden tests

Each yearly `all.ska` imports its puzzle solvers through `.::` relative paths.
It can be compiled with that year as its module root, or imported by the
AoC-wide `all.ska` using the AoC directory as the module root. The yearly
runners export `public solve(prefix: Str) -> unit`; nonempty prefixes include
the trailing `/`. Their standalone entry points pass an empty prefix.

Compile the combined runner from the repository root:

```sh
cargo run --locked --profile golden -p skac -- tests/golden/aoc/all.ska \
  --module-root tests/golden/aoc -o /tmp/aoc-all
```

Run with `tests/golden/aoc` as the working directory. Run the combined golden
test with `scripts/golden.sh --filter 'aoc/all::**'`. When adding a yearly
result, update both its yearly `all.stdout` and the combined `all.stdout`.
