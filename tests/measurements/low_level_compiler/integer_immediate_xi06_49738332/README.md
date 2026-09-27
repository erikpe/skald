# x86 integer-immediate adoption decision

**Decision: no-go for the frozen implementation.** The structural gate passed,
and the candidate formed every eligible site in this corpus. All eight whole
binaries reduced verified physical instructions and ELF `.text`; six of the
eight reduced physical count by at least the formed-site count. Paired native
outputs and exit statuses matched. But the accepted design also required no
compensating allocator edits, spills, preservation transfers, or frame growth.
The candidate increased these costs in shared library code, reproducibly, so
it does not meet the frozen rule. The roadmap restores production backend code
to `366aa649` and retains this evidence rather than silently relaxing the rule.

## Matched snapshots and replay

- Baseline: `366aa649219991e9eeb07ee2f33cd524c8b6dad9`, the last accepted
  reporting-only implementation after the XI01 gate. Candidate:
  `49738332d839ab6865a34617a95bb6b013547793`, after XI05.
- The eight-case source list, standard-library selection, trace policy, runtime
  sources, manifests, and lockfile are unchanged across these commits.
  `manifest.json` records the installed Rust/CC, machine, capture-executable
  hashes, and shared runtime-archive hash. Separate Cargo target directories
  were used; an initial shared-target build was discarded because it produced
  identical copied executables. The isolated baseline's linked binaries
  exactly reproduce all eight XI01 binary SHA-256 and `.text` values.
- Each capture executable compiled the same eight cases to assembly twice,
  in baseline→candidate then candidate→baseline order. `*-metrics-*.tsv.gz`
  retain typed per-callable phase counters. Assembly bytes were identical
  between repeated runs of each side. `summarize.py` verifies deterministic
  counts, matching callable inventories and eligibility, and regenerates
  `metrics.tsv`; it excludes nondeterministic phase timings.
- `*-binaries.tsv` records linked executable hashes, `.text`, status, and
  three initial elapsed samples. The XI01 `capture_binaries.py` command in
  `manifest.json` links with the same runtime archive. `capture_runtime.py`
  generated `runtime.tsv` with 21 alternating paired native runs per case;
  rerun it with the linked binary directories to reproduce the timing method.
  The emitted assembly and executable files themselves are transient build
  artifacts under `/tmp/skald-xi06`, not source-controlled data.

## Observations

Whole-binary results from `metrics.tsv` and `*-binaries.tsv` (negative deltas
are reductions):

| Case | Formed | Physical Δ | `.text` Δ | Allocator moves Δ | Spills Δ | Preservation transfers Δ | Frame-byte sum Δ |
|---|---:|---:|---:|---:|---:|---:|---:|
| `u64_while` | 1 | -1 | -16 B | 0 | 0 | 0 | 0 |
| `u8_range` | 3 | -3 | -16 B | 0 | 0 | 0 | 0 |
| `scalar_omitted` | 103 | -104 | -592 B | -1 | 0 | 0 | -16 B |
| `scalar_enabled` | 103 | -104 | -576 B | -1 | 0 | 0 | 0 |
| `allocation_pilot` | 12 | -12 | -64 B | 0 | 0 | 0 | 0 |
| `vec_growth` | 47 | -46 | -272 B | -1 | 0 | +2 | +16 B |
| `primitive_profile` | 1,559 | -1,563 | -9,440 B | 0 | 0 | -4 | -16 B |
| `vm_modules` | 4,409 | -4,376 | -26,112 B | +17 | +3 | +15 | +96 B |

The VM also added eight reloads and 32 placement transfers. The vector case
added one placement transfer. No maximum per-callable frame size increased;
the frame-byte sum counts new 16-byte frames in individual shared callables.
The largest individual transfer regressions occurred in `std::map` insertion
and `std::str` decimal parsing. Some candidate callables reduced their net
physical count despite extra transfers, but those transfers and frame bytes
still violate the acceptance rule. Exact per-callable counters, including
retained reasons, spill bytes, frame maxima, and source-only scopes, are in the
compressed capture and `metrics.tsv`.

Disjoint source-named families also improved physical counts: `u64_while`
44→43, `u8_range` 60→57, scalar calls 474→466 (omitted) and 536→528 (enabled),
vector growth 186→182, operator profile 1,670→1,641, and VM modules
75,962→74,953. The source-only view avoids treating shared `std::` callables
as independent workload-family evidence.

Whole-corpus compilation wall times were 96.12/95.33 s (baseline) and
94.55/95.98 s (candidate); peak RSS was 157,628/159,604 KiB and
149,584/148,340 KiB respectively. These are aggregate capture-process
observations, not per-case compiler benchmarks. All 21 paired native runs per
case had matching exit status, stdout, and stderr hashes. Median elapsed
ratios were 0.918 for `u64_while` and 0.985 for `u8_range`. Other binaries
completed in roughly 0.4–0.8 ms or exited with status 1; their timing ratios
mostly reflect process-start noise, not a demonstrated runtime speedup.

The outcome does not show the target-owned immediate representation was
incorrect. It shows this all-site formation policy did not satisfy the chosen
no-compensation gate. A future design could study pressure-aware formation
with a separate measurement and acceptance rule; this experiment does not add
an adaptive fallback or retain unused selected/physical variants.
