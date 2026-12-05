# AoC 2024 golden tests

Each completed problem lives in `dayDD/partN/`, with `solver.ska`, `input.txt`,
and `solver.golden.toml`. Solvers export `public solve(input: Str) -> Str` and
retain a small stdin/stdout `main` for their individual golden runs.

`all.ska` imports both parts of Days 1–21 directly from those
directories and prints a labeled result for each part. It reads each part's own `input.txt`,
relative to this year directory. It does not use the temporary `inputs` archive.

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
