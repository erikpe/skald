# BE04 Baseline Native Emission Cleanup Checkpoint

This retained subset checkpoint measures the three baseline-emission corrections
at committed revision `3c3484e829fa65b44baf3507970ea04651419b96` against the
preserved pre-migration compiler at
`2e7e3a42f83fd2dad3f8f4cb562d1127d4d73f8c`. It covers the exact omitted-trace
u64-while and scalar/call witnesses used by the preceding investigation.

Two independent paired captures used reversed starting order on CPU 14. Each
used one warmup, five compile samples, and nine native samples per compiler and
workload. Both compilers used the golden profile, x86_64 SysV target, default
MIR optimization, the same Rust 1.97.1 toolchain, runtime, standard library,
manifest, and 60-second process deadline. [`checkpoint.json`](checkpoint.json)
records all source, compiler, runtime, harness, host, and tool identities.

The maintained foundation collector now records `emission` alongside frame and
text metrics. It counts explicit instructions and moves, frame-address `lea`,
preserved-GPR references/saves/restores/slots, callable-entry and prologue-exit
jumps, and referenced/unreferenced private data. Focused parser tests reject an
empty function inventory and distinguish explicit trampolines from verified
entry alias/fallthrough.

## Structural result

| Witness | Instructions before → now | Preserved references | Entry/prologue jumps | Private data before → now | Unreferenced now |
| --- | ---: | ---: | ---: | ---: | ---: |
| u64 while | 157 → 127 | 25 → 0 | 4 → 0 | 13 → 0 | 0 |
| scalar/calls | 14,637 → 13,921 | 550 → 0 | 100 → 0 | 31 → 23 | 0 |

The instruction reductions also include one u64 and 66 scalar/call terminal
jumps whose verified targets became the next emitted block. The u64 assembly
fell from 6,882 to 3,996 bytes; scalar/calls fell from 551,739 to 513,608 bytes.
Every BE01–BE03 structural target therefore passes without moving the cost into
another private-data definition, preservation slot, or layout trampoline.

Assembly and linked-executable hashes are identical across the two current
captures. Every warmup and measured native execution matches the independent
manifest result and the legacy compiler. Physical-product inspection remains
explicit and deterministic under the focused compiler regressions; only final
assembly observes fallthrough.

## Legacy comparison and residual

| Witness | Native median ratio, pair 1 / pair 2 | Native text | Maximum frame | Static frame accesses | Frame-address `lea` |
| --- | ---: | ---: | ---: | ---: | ---: |
| u64 while | 1.025× / 1.038× | 1,607 vs 1,383 bytes | 296 vs 184 bytes | 64 vs 49 | 13 vs 0 |
| scalar/calls | 1.853× / 1.856× | 78,680 vs 30,664 bytes | 5,816 vs 952 bytes | 7,931 vs 2,346 | 1,011 vs 88 |

The u64 runtime is within the ordinary timing review limit. Its remaining 42
instructions include the 13 exact address materializations already assigned to
x86 address-mode formation. Scalar/calls improves modestly from the roughly
1.92× pre-cleanup runtime observation, while retaining the expected large text,
frame, and traffic gap. Its 1,011 frame-address materializations are the next
bounded target shape; the broader residual is whole-callable value-home traffic
owned by LA06 allocation. No new unexplained regression or new local cleanup
class appeared.

Compile medians remain higher for the checked compiler: 1.59×/1.67× on u64 and
1.23×/1.24× on scalar/calls. Peak RSS is 1.23×/1.25× on u64 and 1.07×/1.08× on
scalar/calls. These are the previously accepted checked-pipeline costs and are
outside generated-code recovery scope.

[`comparison.json`](comparison.json) reports `review-required` for the repeated
legacy differences and also records that a two-workload subset cannot qualify a
foundation adoption. This checkpoint intentionally makes neither an adoption
decision nor the combined LA05R go/no-go decision. It proves the three cleanup
targets and promotes the separate address-mode design.

## Replay

The two compressed reports retain raw events, samples, static metrics, semantic
hashes, and complete provenance. Recompute the comparison with:

```text
gzip -dc pair-1.json.gz > /tmp/be04-pair-1.json
gzip -dc pair-2.json.gz > /tmp/be04-pair-2.json
python3 scripts/measure_cleanup_baseline.py compare-foundation \
  /tmp/be04-pair-1.json /tmp/be04-pair-2.json \
  --output /tmp/be04-comparison.json
```

The comparison exits nonzero for the expected `review-required` result. Its
metrics and decisions reproduce the retained record; when replayed under
different paths, only the final `captures` path strings differ. The exact
capture configuration and commands are in
[`build-record.json`](build-record.json).
Large repeated assemblies and executables remain in ignored measurement storage;
the reports retain their hashes and the checked-in sources reproduce them.
