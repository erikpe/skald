# Compact checked native trace endpoint

This capture measures the committed direct record/TLS-cell implementation before
any closing cleanup. [`report.json`](report.json) retains nine alternating timed
samples per policy and workload; [`manifest.json`](manifest.json) identifies
the compiler, runtime archive, harness, source commit, toolchain, and host.
[`make-output.txt`](make-output.txt) retains the separate required Make-target
run. The two timing runs varied materially on this host, so timing is
non-gating. The assembly and linked-size counts were identical between runs.

| Workload | Push/pop/location events | Recipe instructions | Adjacent transfers | Enabled/omitted instructions | Delta | Enabled/omitted assembly bytes | Enabled/omitted executable bytes | Enabled/omitted median ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Call recursion | 2/4/2 | 12+8+4=24 | 0 | 97/73 | 24 | 5,271/2,602 | 17,064/16,984 | 35.221/26.986 |
| Tight loop | 1/2/1 | 6+4+2=12 | 0 | 104/92 | 12 | 4,629/3,259 | 17,064/16,984 | 28.181/27.917 |
| Allocation | 2/3/3 | 12+6+6=24 | 0 | 169/145 | 24 | 7,776/5,146 | 17,064/17,064 | 37.523/36.067 |
| Representative golden | broader fixture | not event-attributed | not event-attributed | 27,229/26,095 | 1,134 | 902,586/769,718 | 169,304/140,632 | 0.466/0.504 |

The first three event counts and instruction groups come from the checked
physical observer, which uses lower origins and selected sites. Their
whole-program instruction deltas equal the group totals. No trace-local
transfer, frame/prologue instruction difference, or unrelated instruction
remains above the six/two/two event budget in these fixtures. The representative
golden is a whole-program size and smoke-timing witness, not an isolated event
budget. Metadata and linker alignment still contribute to byte counts. Trace
metadata layout and data emission are unchanged from the initial checked
capture: the intervening compact-recipe commits did not change the runtime or
the native data renderer. The measured size reduction accompanies the lower
instruction count; trace metadata was retained.

Compared with the [initial checked capture](../compact_ct01_8a8f6dda/README.md),
the focused instruction deltas fell from 52/26/52 to 24/12/24; the
representative golden delta fell from 2,626 to 1,134. Omitted instruction and
assembly counts stayed unchanged across captures. The linked-size increase for
the representative golden fell from 36,864 to 28,672 bytes. Timings are
compared within each run only: the structured run measured enabled/omitted
medians of 35.221/26.986 ms for recursion and 37.523/36.067 ms for allocation;
the separate Make run measured 101.202/87.149 ms and 63.296/59.457 ms. This
spread precludes a robust cross-run timing conclusion, while both runs passed
behavior and omission checks.
