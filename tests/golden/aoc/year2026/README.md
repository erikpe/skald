# AoC 2026 golden tests

Each completed problem lives in `dayDD/partN/`, with `solver.ska`, `input.txt`,
and `solver.golden.toml`. Solvers export `public solve(input: Str) -> Str` and
retain a small stdin/stdout `main` for their individual golden runs.

`all.ska` imports both parts of Days 1–6 directly from those directories and
prints a labeled result for each part. It reads each part's own `input.txt`,
relative to this year directory.

The runner uses `.::` imports so it can also be imported by the
[AoC-wide runner](../all.ska). Its public `solve(prefix: Str) -> unit` prepends
the supplied prefix to input paths; standalone `main` passes an empty prefix.

Compile from the repository root with:

```sh
cargo run --locked --profile golden -p skac -- tests/golden/aoc/year2026/all.ska \
  --module-root tests/golden/aoc/year2026 -o /tmp/aoc2026
```

Run the executable with this directory as its working directory. Run the
aggregate golden test with:

```sh
scripts/golden.sh --filter 'aoc/year2026/all::**'
```
