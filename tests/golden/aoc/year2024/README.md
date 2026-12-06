# AoC 2024 golden tests

Each completed problem lives in `dayDD/partN/`, with `solver.ska`, `input.txt`,
and `solver.golden.toml`. Solvers export `public solve(input: Str) -> Str` and
retain a small stdin/stdout `main` for their individual golden runs.

`all.ska` imports both parts of Days 1–24 and Part 1 of Day 25 directly from those
directories and prints a labeled result for each part. It reads each part's own `input.txt`,
relative to this year directory. It does not use the temporary `inputs` archive.

The runner uses `.::` imports so it can also be imported by the
[AoC-wide runner](../all.ska). Its public `solve(prefix: Str) -> unit` prepends
the supplied prefix to input paths; standalone `main` passes an empty prefix.

Compile from the repository root with:

```sh
cargo run --locked -p skac -- tests/golden/aoc/year2024/all.ska \
  --module-root tests/golden/aoc/year2024 -o /tmp/aoc2024
```

Run the executable with this directory as its working directory. Run the
aggregate golden test with:

```sh
scripts/golden.sh --filter 'aoc/year2024/all::**'
```

Day 24 Part 2 repairs the ripple-carry adder structure found in the puzzle input.
Its tests use generated adders with known output swaps and exhaustively verify
all input combinations for each five-bit circuit after repair. The description's
bitwise-AND illustration is not an addition circuit, so it is not used as a
Part 2 solver input.
