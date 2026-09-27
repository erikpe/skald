# Integer-immediate structural gate

Captured on the committed compiler baseline `880ad06e` (implementation baseline
`b6585526`), with an uncommitted **reporting-only** eligibility counter. No
selected opcode, physical recipe, or production selection behavior changed.
`manifest.json` records the toolchain and machine. The eight maintained cases,
module roots, standard-library policies, and trace policies are fixed in
[`immediate_eligibility.rs`](../../../../crates/skald-compiler/examples/immediate_eligibility.rs).

Replay from the repository root:

```sh
mkdir -p /tmp/skald-immediate-eligibility
cargo run -q -p skald-compiler --example immediate_eligibility -- "$PWD" /tmp/skald-immediate-eligibility > /tmp/callable-metrics.tsv
gzip -n -c /tmp/callable-metrics.tsv > tests/measurements/low_level_compiler/integer_immediate_xi01_880ad06e/callable-metrics.tsv.gz
python3 tests/measurements/low_level_compiler/integer_immediate_xi01_880ad06e/summarize.py
```

`callable-metrics.tsv.gz` preserves typed, per-callable selected and physical
baseline metrics, including allocator and frame metrics. `summary.tsv` counts
all callables in each case. `family.tsv` counts only source-named callables,
excluding shared `std::` and generated helper callables; the two trace policies
for `scalar_calls` are one workload family. Eligibility requires an exact-type,
encodable, same-block constant with one use: the right operand of integer
add/subtract or compare. Each retained candidate has one primary reason. The
multiple-use category includes uses in edges and numeric evidence. Left-hand
constants, multiply, and other operations are outside this candidate set.

| Independent source family | Eligible / verified physical | Potential removable share |
|---|---:|---:|
| Range loop (`u8_range`) | 3 / 60 | 5.00% |
| Scalar calls, trace omitted | 9 / 474 | 1.90% |
| Generic vector growth | 4 / 186 | 2.15% |
| Primitive operator profile | 29 / 1,670 | 1.74% |
| VM modules | 1,005 / 75,962 | 1.32% |

The allocation pilot is below the gate at 12 / 1,247 (0.96%).

**Decision: go.** Several distinct source families exceed the frozen 1% gate,
without relying on shared standard-library callables. The whole-case counts
are larger (for example 1,559 / 26,405 in the operator profile and 4,409 /
144,109 in the VM), but are not independent evidence of source-family savings.
An eligible site is an upper bound on one removable physical materialization;
this gate does not assert that allocation, machine text, or runtime improves.

`binaries.tsv` records the baseline executable SHA-256, ELF `.text` bytes,
exit status, and three wall-time observations. Replay it with
`python3 capture_binaries.py /tmp/skald-immediate-eligibility build/runtime/libskald_runtime.a`;
the script links each captured `.s` with the repository runtime archive. The recorded
nonzero exits for scalar calls and VM are baseline observations, not passing
benchmark timings. These short unpaired runs are provenance for a later matched
comparison, not evidence of a runtime gain. Machine-code bytes and runtime must
be remeasured under paired conditions at the adoption decision.
