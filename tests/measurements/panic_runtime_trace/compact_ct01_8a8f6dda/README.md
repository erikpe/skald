# CT01 checked native trace baseline

This capture freezes the checked emitter before compact trace recipes are introduced.
[`report.json`](report.json) retains all nine timed samples for each enabled and
omitted policy, assembly instruction and byte counts, linked executable size,
and runtime archive identity. [`manifest.json`](manifest.json) records the source
HEAD, exact rebuilt compiler and harness hashes, runtime, toolchain, and host.
The source HEAD contains the roadmap; the CT01 observation code was uncommitted
when the compiler was built. Emission recipes were unchanged from HEAD.

Rebuild with `make runtime golden-tools`, then run the command in the manifest
from the repository root. The standard harness uses two warmups and nine timed
runs per policy; timings are diagnostic rather than pass/fail thresholds.

| Workload | Enabled / omitted instructions | Delta | Enabled / omitted assembly bytes | Enabled / omitted executable bytes | Enabled / omitted median ms |
|---|---:|---:|---:|---:|---:|
| call_recursion | 125 / 73 | 52 | 5797 / 2602 | 17064 / 16984 | 35.644 / 26.642 |
| tight_loop | 118 / 92 | 26 | 4891 / 3259 | 17064 / 16984 | 26.883 / 28.088 |
| allocation | 197 / 145 | 52 | 8274 / 5146 | 17064 / 17064 | 37.251 / 34.652 |
| representative_golden | 28721 / 26095 | 2626 | 928294 / 769718 | 177496 / 140632 | 0.442 / 0.448 |

The compiler-owned checked physical observer, exercised by focused tests,
attributes the three dedicated workload deltas exactly:

| Workload | Push / pop / location events | Recipe instructions | Adjacent allocator-transfer instructions | Whole-program delta |
|---|---:|---:|---:|---:|
| call_recursion | 2 / 4 / 2 | 20 + 20 + 10 = 50 | 2 | 52 |
| tight_loop | 1 / 2 / 1 | 10 + 10 + 5 = 25 | 1 | 26 |
| allocation | 2 / 3 / 3 | 20 + 15 + 15 = 50 | 2 | 52 |

An event is identified by its checked lower origin and selected site. Recipe
instructions belong to that event's physical group; transfer instructions are
physical edit groups immediately before or after the site. This keeps placement
cost separate from trace recipes, and neither count depends on assembly labels
or mnemonic text. The whole-program delta also includes any unrelated code or
metadata-derived layout effects; equality in these three fixtures is an
observation, not a general invariant. Assembly bytes include metadata;
executable bytes include linker layout. The representative golden is a
whole-program size/timing witness, not an isolated event-budget fixture.
