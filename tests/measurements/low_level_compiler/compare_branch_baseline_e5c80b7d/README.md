# Integer compare-to-branch pre-formation baseline

The implementation baseline is committed `e5c80b7d`; the earlier [eligibility audit](../../../../docs/roadmaps/X86_INTEGER_COMPARE_BRANCH_FUSION_INVESTIGATION.md) used `1df286a1`. The baseline executable was built from `e5c80b7d` **before** the reporting-only analysis was added. Its SHA-256, toolchain, target, runtime archive hash, Git tree, and capture policies are in `manifest.json`. `source-manifest.tsv.gz` is the complete committed `git ls-tree -r HEAD` file/blob manifest, so it identifies all source and configuration inputs rather than relying on an uncommitted worktree. The eight cases and trace/standard-library settings are fixed in [the corpus executable](../../../../crates/skald-compiler/examples/immediate_eligibility.rs).

`callable-metrics.tsv.gz` contains the baseline's full typed metrics by case, callable, phase, metric and unit. `binaries.tsv` records exit status, ELF `.text`, binary hash, and three short wall-clock observations; nonzero benchmark statuses are captured behavior, not passing benchmark results. `assembly-sha256.tsv` records the pre-change `.s` hashes and sizes. Native timing samples here are provenance, not an adoption decision. Raw generated assembly and binaries remain outside the repository.

`eligibility-summary.tsv` is a separate CB01 reporting-only measurement over the same verified lower graph. The eligible totals exactly reproduce the audit: 2, 3, 104, 104, 5, 49, 117, and 1,298 in corpus order. Every lower `Compare` gets one primary category. The `other types` category includes address, boolean and floating comparisons; `nonterminal` counts **numeric** comparisons only, so it differs from the audit's all-nonfloating nonterminal column. A `branch-kind` result has no ordinary branch as its consumer. `formation-conflict` means address formation already omits a result or operand. These two categories and `extra-use` are zero in this corpus, but remain explicit for future sources. Shared `std::` callables recur across cases: totals are per case and must not be added as independent whole-program opportunities. The source-family comparison should filter by callable name as in the earlier immediate-corpus measurement.

Replay the baseline from a detached worktree at `e5c80b7d`, using Rust 1.97.1, the `golden` profile, and the recorded runtime archive hash:

```sh
cargo build --locked --profile golden -p skald-compiler --example immediate_eligibility
mkdir -p /tmp/skald-compare-branch/assembly
target/golden/examples/immediate_eligibility "$PWD" /tmp/skald-compare-branch/assembly > /tmp/skald-compare-branch/callable-metrics.tsv
python3 tests/measurements/low_level_compiler/integer_immediate_xi01_880ad06e/capture_binaries.py /tmp/skald-compare-branch/assembly build/runtime/libskald_runtime.a --output /tmp/skald-compare-branch/binaries.tsv
```

After adding the reporting analysis, run the same corpus executable again to obtain the extra `compare-branch` metric rows. At this checkpoint all eight `.s` files are byte-identical to the committed baseline, and the existing metric rows are unchanged. No selected opcode, physical recipe, or production selection path changed.
