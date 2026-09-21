# Checked deep-array compile cost investigation

Captured on 2026-09-21 from committed boundary `c5b201dffeb156f6cfaf3c79ddf94f051dcaf33d`, with the uncommitted CC07 test corrections in the [CC07 proof bundle](../cutover_correction_cc07_c5b201df/README.md). The checked runs used that bundle's `isolated-cutover.patch` (SHA-256 `d5bef6627d8e0fce4dd80b12926ee0e112ca2a27b074fcc0e947ac07c83d1043`); direct runs used the same worktree after reversing it. No exploratory instrumentation or cutover change is retained in production. Rust 1.97.1, x86_64 Linux/WSL2, debug `skac` built with `cargo build --locked -p skac`.

`generate.py` reproduces the exact source construction in `bounded_deep_indexed_arrays_compile_deterministically` in `crates/skald-compiler/tests/generative_robustness.rs`. Each CLI run compiled one source, with warm build artifacts, `--no-stdlib --emit asm --report-level details`, and `/usr/bin/time` for wall time and peak RSS. The direct comparison used `--report-level off` because the direct compiler does not publish the same phase details. Times are single samples, intended to locate the growth rather than establish a stable benchmark. The depth-10 and depth-12 checked runs were stopped by `timeout 30s` (observed wall time about 28 seconds); their partial phase counters are retained. The test compiles each depth twice, so its full cost is greater than these single-run measurements.

For example, from the repository root after applying the recorded isolated cutover and building `skac`:

```sh
python3 tests/measurements/low_level_compiler/deep_array_compile_cost_cc07_c5b201df/generate.py 8 > /tmp/generated_indexed_array_8.ska
/usr/bin/time -f 'elapsed=%e user=%U rss_kb=%M exit=%x' \
  target/debug/skac /tmp/generated_indexed_array_8.ska \
  --no-stdlib --emit asm --report-level details -o /tmp/generated_indexed_array_8.s
```

The same command with `timeout 30s` before `target/debug/skac` bounded the two incomplete depths. All four source-split variants are retained in `witnesses/`; only the indexed read changes the cost dramatically. Exact single-run wall/RSS observations are in `timings.tsv`.

| Depth | MIR instructions | Checked selected `main` values | Checked wall | Checked peak RSS | Main selection | Main placement/check | Direct wall |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 37 | 134 | 0.04 s | 26 MiB | 6 ms | 15 ms | — |
| 2 | 66 | 283 | 0.09 s | 28 MiB | 13 ms | 36 ms | — |
| 4 | 124 | 797 | 0.29 s | 31 MiB | 47 ms | 133 ms | 0.02 s |
| 6 | 182 | 2,283 | 0.97 s | 40 MiB | 170 ms | 618 ms | 0.02 s |
| 8 | 240 | 7,657 | 6.98 s | 70 MiB | 1,131 ms | 5,455 ms | 0.03 s |
| 10 | 298 | 28,583 | >28 s, timed out | 178 MiB | 13,005 ms | not completed | 0.05 s |
| 12 | 356 | not reached | >28 s, timed out | 131 MiB | not completed | not reached | 0.06 s |
| 14 | — | — | not attempted | — | — | — | 0.07 s |
| 16 | — | — | not attempted | — | — | — | 0.09 s |

Depth 8 with reporting off took 6.95 seconds, so detail reporting is not the cause. The complete depth-8 LIR program has 7,730 values, whereas the selected `main` body has 7,657. The matching depth-4 and depth-6 LIR counts are 838 and 2,340. These counts include generated artifacts; the selected `main` count better tracks the source expression. The MIR instruction count grows linearly by 29 per two levels while selected values grow much faster.

The [source split](witnesses/empty_nested_deep_read_8.ska) isolates the trigger at depth 8. Construction with an unused value or an outer `len()` read takes 0.25 seconds and selects 559 or 574 `main` values. An empty outer array plus the eight-index read takes 6.68 seconds and selects 7,180 values, versus 0.11 seconds and 82 values when the empty array is not indexed. The empty-array read is a **compile-only** diagnostic witness; executing it would fail its bounds check. The full valid witness takes 6.98 seconds and selects 7,657 values.

## Phase diagnosis

`backend/lowering/place.rs::place_address` handles each `ArrayElement` by cloning and truncating the original place to the owner prefix, then calling `array_owner`. For non-shared prefixes, `backend/lowering/array.rs::array_owner` calls `load_place`, which calls `place_address` again. A chain of projections therefore re-emits already lowered prefixes at every level. This explains the superlinear LIR and selection growth. The exact correction must reuse the current prefix address/value while preserving inline/shared backing offsets, aliases and bounds semantics; caching an emitted value across incompatible blocks would be wrong.

Temporary **test-only** timers around the existing `compile_native_pipeline_profiled` path measured depth 6 at 1.00 seconds total: selection 199 ms, placement production 49 ms, placement checking 623 ms. At depth 8: total 7.10 seconds, selection 1.21 seconds, placement production 150 ms, placement checking 5.41 seconds. For the large `main` placement check, structure/collection/validation took about 101/22/132 ms; fixed-point convergence took 3.40 seconds and strict replay 1.65 seconds. `backend/placement/state.rs::State::forget` alone took about 4.33 seconds across both solver passes while scanning roughly 75 million active location entries. It calls `BTreeMap::retain` over all active locations for each defined token. This is a second, separately owned scaling cost; the state is sparse, and the reported 59.6 million *logical state bits* are a dimension metric, not allocated dense memory. The [temporary profiling patch](temporary-profiling.patch) (SHA-256 `a5e77fec5bc84c21ae0e4f255db6da0bb288742cbb70184304319ecb04216dd1`) records the exact timers; it is an evidence artifact, not applied source code.

The temporary timers and test entrypoint were reversed. [Raw CLI logs](logs/checked-8.stderr.gz) and [profile logs](logs/profile-8-forget.log.gz) are retained so the phase counts and interrupted runs can be checked. The direct production boundary is restored. The isolated cutover's full `make check` remains unproven.

## Correction order

1. Fix repeated array-owner prefix lowering at the lowering owner, with a phase-level regression that checks LIR size and checked native semantics for nested reads. Re-measure depths 1–16 before changing the determinism test or the checker. This is the dominant root cause and also inflates every later phase.
2. If placement checking remains material after LIR growth is bounded, replace global scans in `State::forget` with a proven inverse index or equivalent sparse invalidation. Preserve exact must-contents convergence and strict replay; test replacement, alias kills, loops and malformed placement negatives.
3. Re-run the isolated checked cutover's complete repository gate and record wall/RSS by depth. Keep the depth-16 determinism coverage. Only then clear CC07 and retry AD07.

No optimization or gate relaxation is part of this investigation.
