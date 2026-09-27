# x86 integer compare-to-branch adoption measurement

**Decision: go.** The committed CB04 form at `058bd48c` satisfies the frozen
[design gate](../../../../docs/roadmaps/X86_INTEGER_COMPARE_BRANCH_FUSION_DESIGN_PROPOSAL.md#measurement-and-adoption)
against committed CB03 `f4467bd8`. CB03 is the causal pre-formation comparator:
its verified renderer already includes the independently useful fallthrough
change. The [CB01 capture](../compare_branch_baseline_e5c80b7d/README.md)
at `e5c80b7d` remains the historical pre-roadmap reference.

## Matched capture and replay

`manifest.json` fixes the commits, corpus executable hash, `golden` profile,
toolchain, machine, and runtime archive hash. The corpus source, benchmark
sources, standard library, lockfile, and runtime archive are identical between
snapshots. Both commits were extracted with `git archive` to isolated `/tmp`
directories and built with separate `CARGO_TARGET_DIR` values. The capture
executable compiled the same eight cases with per-callable `ReportDetail::Details`
in counterbalanced order: baseline/candidate/candidate/baseline twice. A third
pair repeated the order with CPU time. Assembly and linked binaries stayed
outside the repository. The two archived typed-metric runs per side are
`{baseline,candidate}-{1,2}-metrics.tsv.gz`; `summarize.py` verifies exact
repeatability, callable inventory, retained reasons, and one fewer selected
instruction per eligible site in **each of 811 matched callables**, then
regenerates `metrics.tsv` and `callable-deltas.tsv.gz`. `assembly-summary.tsv`
records identical hashes across the two captures of each side and counts
materialized `setcc` and boolean zero retests. Pass `--assembly-root` to
`summarize.py` to regenerate it from the temporary assembly directories. `compile-times.tsv` retains all
wall, CPU (last pair), and peak RSS samples.

To repeat from the recorded commits on the same machine and toolchain, extract
each with `git archive <commit> | tar -x -C <snapshot>`, then build each snapshot:

```sh
CARGO_TARGET_DIR=<isolated-target> cargo build --manifest-path <snapshot>/Cargo.toml --locked --profile golden -p skald-compiler --example immediate_eligibility
/usr/bin/time -f '%e\t%U\t%S\t%M' -o <timing.tsv> <isolated-target>/golden/examples/immediate_eligibility <snapshot> <assembly-dir> > <metrics.tsv>
gzip -n -c <metrics.tsv> > <side>-<run>-metrics.tsv.gz
python3 tests/measurements/low_level_compiler/compare_branch_cb05_058bd48c/summarize.py --assembly-root <capture-root>
python3 tests/measurements/low_level_compiler/integer_immediate_xi01_880ad06e/capture_binaries.py <assembly-dir> build/runtime/libskald_runtime.a --output <side>-binaries.tsv
python3 tests/measurements/low_level_compiler/integer_immediate_xi06_49738332/capture_runtime.py <baseline-assembly-dir> <candidate-assembly-dir> <runtime.tsv> --pairs 21
```

Run the two sides alternately and preserve the same runtime archive. The
binary-capture script records `.text`, status, and hashes. `runtime.tsv` retains
21 alternating native pairs per case with status, stdout/stderr hashes, and
elapsed time. `diagnostics.tsv` records exact paired stdout/stderr hashes and
status for the retained syntax and type-error witnesses under `witnesses/`:

```sh
<isolated-target>/golden/skac tests/measurements/low_level_compiler/compare_branch_cb05_058bd48c/witnesses/malformed_type.ska --no-stdlib --emit asm -o <temporary-output.s>
```

Run the same command with `malformed_syntax.ska` and both compiler binaries.
No source-level benchmark or compiler code was instrumented for this adoption
capture.

## Structural and native result

Every eligible site formed: the selected instruction reduction equals the
eligible count per callable, and the emitted assembly loses exactly one `setcc`
and one boolean zero retest per site. For example, `u64_while` changes
`cmp; setb al; cmp al, 0; je` into `cmp; jae`. Numeric-correction and excluded
comparisons stay on the ordinary path. All figures below are whole-binary/case
deltas, candidate minus baseline; negative means smaller. Shared `std::`
callables recur across cases, so the rows are not independent opportunities.

| Case | Formed | Selected Δ | Physical Δ | `.text` Δ | Moves Δ | Spills Δ | Preservation Δ | Frame sum Δ |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u64_while` | 2 | -2 | -4 | -16 B | 0 | 0 | 0 | 0 |
| `u8_range` | 3 | -3 | -6 | -16 B | 0 | 0 | 0 | 0 |
| `scalar_omitted` | 104 | -104 | -206 | -592 B | 0 | 0 | +2 | 0 |
| `scalar_enabled` | 104 | -104 | -204 | -560 B | 0 | 0 | +4 | +16 B |
| `allocation_pilot` | 5 | -5 | -10 | -32 B | 0 | 0 | 0 | 0 |
| `vec_growth` | 49 | -49 | -99 | -288 B | -1 | 0 | 0 | 0 |
| `primitive_profile` | 117 | -117 | -234 | -736 B | 0 | 0 | 0 | 0 |
| `vm_modules` | 1,298 | -1,298 | -2,608 | -7,440 B | +11 | +2 | -31 | +32 B |

Disjoint source-named callables also reduce physical instructions in all eight
cases; for example, `primitive_operator_profile::` falls by 30 and
`vm_benchmark::` by 1,555. Thus text and physical improvement is not merely
repeated standard-library code. The maximum frame size in each whole case is
unchanged. In the VM, the largest compensation is
`std::map::Map<std::str::Str, u64>.index_set`: 18 formed sites remove 22 net
physical instructions but allocation adds 13 moves, two spills, five reloads,
eight spill bytes and a 16-byte frame increment. Other 16-byte increments and
preservation changes are itemized in `callable-deltas.tsv.gz`. These are local
allocation changes from the new operand/live-range arrangement; they do not
reverse the whole-case physical or text reductions. The VM's whole-case
preservation and placement-transfer counts fall by 31 and 13 respectively.
No family has a material whole-case text, frame-maximum, or physical regression.

All 21 paired native runs per case have identical exit status, stdout hash, and
stderr hash, including trace-enabled and omitted variants and the status-1
failure-path cases. The two direct malformed-source captures also have
byte-identical diagnostics and status across commits. The two longer-running loop witnesses are consistently
faster: `u64_while` median 15.330→14.306 ms and `u8_range` 85.950→65.651 ms;
the candidate wins all 21 pairs in both. Other cases run in roughly 0.4–0.8 ms
and timing ratios are dominated by process-start noise. No credible slowdown
appears there, and no speedup is claimed from their counts. The source and
malformed-draft tests cover excluded use shapes and independent selected and
physical rejection; the full golden gate supplies diagnostic and behavior
coverage for the chosen production compiler.

Compile capture wall time varies substantially on this WSL host. Baseline
samples are 7.29–9.90 s and candidate samples 9.78–10.16 s, so wall samples
alone cannot establish a regression. In the CPU-timed pair, baseline user CPU
was 8.94/9.10 s and candidate 8.97/8.88 s; peak RSS ranges overlap at
137,848–142,540 KiB. The typed backend counters and final CPU pair do not show
sustained material compile-cost growth. Build and measurement provenance is in
`manifest.json` and the raw files, not inferred from the static eligibility
audit.

The frozen rule therefore accepts the form: exact boolean removal, independent
checks, text improvement across distinct maintained families, no material case
regression, no credible runtime slowdown, and a net benefit despite localized
allocator/frame compensation. This is an adoption decision, not the final
cumulative cleanup; the roadmap's closing task still reviews the whole diff.
