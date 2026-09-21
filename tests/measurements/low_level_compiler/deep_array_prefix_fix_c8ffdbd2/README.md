# Deep-array prefix-lowering correction checkpoint

Captured on 2026-09-21 from committed boundary `c8ffdbd2f435266d5351d5a1ab0636acd8a0f1a8` plus the uncommitted `backend/lowering/{place,array}.rs` correction and its two tests. The checked CLI and gate runs used the same [isolated cutover patch](../cutover_correction_cc07_c5b201df/isolated-cutover.patch) as the [pre-fix investigation](../deep_array_compile_cost_cc07_c5b201df/README.md), SHA-256 `d5bef6627d8e0fce4dd80b12926ee0e112ca2a27b074fcc0e947ac07c83d1043`. It was reversed after measurement; production remains on the direct backend. No placement-checker code was changed.

The source generator and CLI command are recorded in the pre-fix bundle. Each run below compiled one exact generated source with warm build artifacts, `--no-stdlib --emit asm --report-level details`, and `/usr/bin/time`; `timings.tsv` retains exact wall and peak RSS observations. Single runs locate scaling, not stable benchmark results.

| Depth | MIR instructions | Selected `main` values | Wall | Peak RSS | Main selection | Main placement/check |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 37 | 132 | 0.04 s | 26 MiB | 6 ms | 14 ms |
| 2 | 66 | 268 | 0.09 s | 27 MiB | 12 ms | 32 ms |
| 4 | 124 | 588 | 0.20 s | 30 MiB | 28 ms | 86 ms |
| 6 | 182 | 972 | 0.36 s | 33 MiB | 54 ms | 174 ms |
| 8 | 240 | 1,420 | 0.57 s | 37 MiB | 89 ms | 294 ms |
| 10 | 298 | 1,932 | 0.86 s | 42 MiB | 134 ms | 477 ms |
| 12 | 356 | 2,508 | 1.23 s | 48 MiB | 195 ms | 721 ms |
| 14 | 414 | 3,148 | 1.77 s | 56 MiB | 276 ms | 1,091 ms |
| 16 | 472 | 3,852 | 2.40 s | 65 MiB | 377 ms | 1,543 ms |

At depth 8, wall time fell from 6.98 to 0.57 seconds, selected `main` values from 7,657 to 1,420, selection from 1,131 to 89 ms, and placement/checking from 5,455 to 294 ms. The complete LIR program now contains 1,493 values at depth 8, down from 7,730. The 16-level witness now finishes; previously depth 10 timed out before placement completed. This result supports the repeated-prefix diagnosis. It does not establish that `State::forget` is optimal for larger unrelated programs, and no second optimization is justified by this checkpoint alone.

With the isolated cutover applied, `make check` passed formatting, workspace build, Clippy, docs, CLI, **3,558 compiler-library tests**, and the six-test generative robustness suite. Its deep-array determinism member completed; the whole generative suite took 27.04 seconds. The gate then reached `pipeline_determinism` and failed **3 of 53** tests. Two helper processes report checked lowering/planning `AbsentBody` for indexed-array frontend products and imported unused static products. The generic-operator helper still asserts a direct-emitter assembly spelling (`.method.op_add.`). The [focused failure log](pipeline-determinism-check.log.gz) retains all three. These are later cutover coverage/shape issues, not a deep-array timeout; CC07's full-gate criterion remains unmet.

The checked cutover patch was reversed and only the focused lowering correction and tests remain. The restored direct-production worktree passes [full `make check`](restored-make-check.log.gz), including 650 golden cases, and [`make msrv-check`](msrv-check.log.gz) on Rust 1.82.0. Continue the cutover proof separately; do not weaken or shorten the depth-16 witness. Any change to placement-state invalidation should have its own post-lowering measurement and correctness proof.
