# AoC 2025 golden tests

Each problem lives in `dayDD/partN/`, with its input and golden tests.
Solvers export `public solve(input: Str) -> Str` and retain a small
stdin/stdout `main` for their individual golden runs.

`all.ska` imports both parts of Days 1–11 and Day 12 part 1, and
prints a labeled result for each. It reads each input from its problem directory.

The runner uses `.::` imports so it can also be imported by the
[AoC-wide runner](../all.ska). Its public `solve(prefix: Str) -> unit` prepends
the supplied prefix to input paths; standalone `main` passes an empty prefix.

Compile from the repository root with:

```sh
cargo run --locked --profile golden -p skac -- tests/golden/aoc/year2025/all.ska \
  --module-root tests/golden/aoc/year2025 -o /tmp/aoc2025
```

Run the executable with this year directory as its working directory. Run the
year's golden tests with:

```sh
make golden-filter GOLDEN_FILTER='aoc/year2025/**'
```
