# AM07 x86 address-mode formation checkpoint

This bundle retains the exact two-witness AM07 checkpoint at committed AM06
endpoint `a6caf3e62e0a11adba70722f372aac8a0dd3677c`. It compares the production
compiler with preserved legacy compiler `2e7e3a42f83fd2dad3f8f4cb562d1127d4d73f8c`
using the BE04 procedure: five compile samples and nine native samples per role
and workload, one warmup of each kind, CPU 14 affinity, and two independent
captures with reversed starting order.

The structural checkpoint passes. The u64 witness forms all 13 eligible object
accesses. The scalar/call witness forms all 1,072 eligible accesses, which
includes every one of the 841 exact candidates identified before formation.
There are no eligible-but-unformed accesses in either witness. The scalar/call
fallback consists of 179 ordinary value-address accesses: 3 static and 176
unknown addresses. These are named legal fallback categories, not missed
object candidates.

| Observation | u64 legacy | u64 AM06 | scalar legacy | scalar AM06 |
| --- | ---: | ---: | ---: | ---: |
| Instructions | 85 | 88 | 6,213 | 9,925 |
| Moves | 60 | 63 | 3,813 | 7,397 |
| Frame-address `lea` | 0 | 0 | 88 | 44 |
| Direct frame traffic | 49 | 51 | 2,346 | 6,304 |
| Maximum frame bytes | 184 | 184 | 952 | 3,752 |
| Native text bytes | 1,383 | 1,383 | 30,664 | 55,448 |
| Selected values / homes | — | 19 / 19 | — | 2,406 / 2,406 |
| Object-address homes / `lea` | — | 0 / 0 | — | 44 / 44 |

Relative to BE04, scalar instructions fall from 13,921 to 9,925, moves from
10,261 to 7,397, address `lea` from 1,011 to 44, direct frame traffic from 7,931
to 6,304, the largest frame from 5,816 to 3,752 bytes, and native text from
78,680 to 55,448 bytes. U64 returns to the legacy text and frame sizes and runs
within the comparison limits in both captures. Scalar runtime remains
1.819–1.821x legacy and text remains 1.808x; the two captures reproduce those
material residuals.

The remaining 44 address `lea` instructions correspond exactly to 44 retained
object-address values and homes. They belong to named static/unknown fallback
paths. The dominant residual is the baseline policy's 2,406 general selected
values, each with a whole-callable home, producing 7,397 moves, 6,304 direct
frame accesses, and the 3,752-byte maximum frame. Fixing that residual requires
liveness, register residency, coalescing, spilling, and stack-slot reuse. AM07
therefore selects **proceed to LA06 register allocation** and rejects another
local address-formation extension.

The generic foundation comparison reports `review-required` and records that
this is a subset rather than a full adoption run. That is expected: AM07 uses
the two exact BE04 decision witnesses, and the remaining scalar regression is
the decision input. Exact semantics match the frozen manifest; assembly,
executables, phase observations, and semantic output hashes agree across both
captures for each compiler role.

`pair-1.json.gz` and `pair-2.json.gz` contain all raw timing/resource samples,
provenance, input and tool hashes, artifact hashes, structural assembly metrics,
and parsed backend observations. `observations.json.gz` retains the raw trace
stderr and native stdout/stderr used for replay. `checkpoint.json` records the
candidate accounting, BE04 reference, full observations, attribution, and
decision. Reproduce integrity and comparison replay with:

```text
python3 scripts/verify_address_mode_formation.py \
  tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6
```
