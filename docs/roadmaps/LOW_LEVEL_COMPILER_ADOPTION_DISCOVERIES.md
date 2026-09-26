# Low-Level Compiler Adoption Discoveries

Status: the checked deep-array compile blocker, full-suite cutover gaps,
bounded LA05R recovery, and general allocation obligation are resolved. Broader
compiler time/RSS optimization and one target-neutral diagnostic follow-up
remain. The archived
[native baseline recovery investigation](../archive/LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md)
and [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md)
record how the material generated-code cost was assigned to the completed LA06
workstream.
None may be addressed by weakening phase authority, independent checking, or
correctness gates.

## D01 — Checked-pipeline compile cost and resident phase state

**Status:** deep-array pathology corrected; indexed selected-origin lookup
implemented and measured. Broader compile/RSS optimization remains open after
adoption and register allocation. Placement checking and resident phase
products are separate evidence-driven follow-ups.

The AD06R full pairs reproduce increased compile wall time and peak RSS across
the foundation corpus. The checked pipeline constructs and validates planning,
lowered LIR, selected LIR, placement, frame, physical and closure products. The
maintained large-CFG workload now completes in roughly 14.8 seconds and 206 MiB
after the placement-checking scalability repair, but remains substantially more
expensive than direct lowering.

The corrected unconditional cutover passed all 3,556 compiler-library tests,
but the repository `make check` run spent at least 15 minutes in the deep
indexed-array determinism test before it was interrupted. Formatting, build,
Clippy, documentation, CLI, and the compiler-library gates had passed. The
[isolated proof record](../../tests/measurements/low_level_compiler/cutover_correction_cc07_c5b201df/README.md)
retains the command, toolchain, patch, and interrupted log. After rollback,
the restored full `make check` passed and the same six-test generative suite
finished in 2.56 seconds. This was the concrete blocking profile target;
its deterministic depth coverage remains part of the cutover gate.

The [focused depth and phase investigation](../../tests/measurements/low_level_compiler/deep_array_compile_cost_cc07_c5b201df/README.md)
isolates two costs. The deep indexed *read* grows from 124 MIR instructions and
797 selected `main` values at depth 4 to 240 MIR instructions and 7,657 values
at depth 8. `place_address` lowers each array owner by recursively re-lowering
its entire projection prefix, duplicating LIR. At depth 8, selection takes
about 1.2 seconds and placement checking about 5.4 seconds. Of the latter,
about 4.3 seconds are spent in `State::forget`, which scans all active
locations for each defined token. Depth 10 already spends 13 seconds in
selection alone and does not finish placement before a 30-second timeout.
Array construction without the deep indexed read compiles in 0.25 seconds.

The [post-fix checkpoint](../../tests/measurements/low_level_compiler/deep_array_prefix_fix_c8ffdbd2/README.md)
retains the same depth-16 witness. A sequential prefix walk reduces depth-8
selected `main` values to 1,420 and checked compilation to 0.57 seconds;
depth 16 now finishes in 2.40 seconds. The independent placement checker is
unchanged. Its depth-8 time falls to 294 ms because it receives a smaller
program. The isolated cutover's deep-array determinism test now passes in the
full generative suite. Keep its coverage intact. Revisit `State::forget` only
if post-lowering measurements of the broader corpus justify a separate change;
preserve independent checking, exact closure and observable phase boundaries.

### Post-allocation checkpoint (2026-09-26)

An exploratory same-host comparison compiled the four maintained `compile/*`
workloads to assembly three times per compiler, after building current
`8c05125e` with the `golden` profile. It used the preserved pre-migration
`9e3cebb1` `golden` binary, the same current source inputs, and
`--report-level off`; the table reports median wall time and peak RSS. Runs were not CPU-pinned or controlled
against host load, and the old compiler was built from an earlier source
revision. These numbers locate work; they are not a qualified performance
regression threshold.

| Workload | Pre-migration wall / RSS | Current wall / RSS |
| --- | ---: | ---: |
| Small source | 1.98 ms / 8.4 MiB | 2.94 ms / 11.2 MiB |
| Many modules, large CFG | 1.41 s / 70.1 MiB | 6.42 s / 130.3 MiB |
| Many generic applications | 5.25 ms / 10.0 MiB | 19.44 ms / 13.0 MiB |
| Nested ownership | 0.78 s / 58.1 MiB | 1.58 s / 62.3 MiB |

The current compiler's detailed phase report for the large-CFG workload
attributes about 6.16 s to backend emission across 530 selected callables.
Within that nested phase, instruction selection and closure totals 3.01 s,
independent placement/checking 1.23 s, and register allocation 0.88 s. These
figures overlap with the enclosing lowering/publication phase and must not be
added to it. Nested ownership spends about 0.55 s in the MIR pipeline and
0.90 s in backend emission, including 0.28 s selection, 0.23 s allocation,
and 0.14 s placement/checking. The old deep-array witness is no longer a
dominant case: current depth 8 and 16 compile to assembly in median 53 ms
and 136 ms, with peak RSS 17.6 and 25.5 MiB.

A focused profile of that same current large-CFG compile used `perf record
-F 499 -g --call-graph dwarf` (about 3,000 samples), 5 ms `/proc` RSS samples
aligned with `--report-level phases`, and Valgrind Massif. The local `perf`
build could not unwind DWARF stacks, so its flat symbol percentages cannot
be assigned to an enclosing phase. These profiling runs are diagnostic and
were not used for the wall-time comparison above.

Selection is concentrated in large callables: the ten slowest account for
2.45 of its 3.01 seconds. The largest takes 1.38 seconds for 14,366 values
and 16,999 instructions; two approximately half-sized callables take 0.36
and 0.32 seconds. The flat CPU profile places 7.3% of all sampled cycles in
the `OwnedArena::iter().find` instantiation used by
`SelectedBuilder::map_origin`. That method searches every lowered value for
each selected value, giving it quadratic work within a callable. This is a
specific first candidate, not proof that removing it will recover the entire
compile-time gap. A selected-object B-tree lookup also has a large flat
sample share, but the unavailable call stacks prevent attributing that cost
safely to one owner.

RSS is about 63 MiB when the MIR pipeline completes; it peaks near 129 MiB
during backend emission and is about 113 MiB when that phase completes.
Massif's peak snapshot contains 124.2 MB of useful live heap, including
19.4 MB of selected-instruction vector storage and 12.4 MB of MIR-instruction
vector storage, alongside lowered-IR and planning structures. These are
allocation-site totals at one peak, not exclusive per-phase costs. Their
simultaneous lifetime suggests a later product-lifetime review, but does not
justify discarding verified products or weakening independent checking.

### Indexed-origin lookup checkpoint (2026-09-26)

The selected builder now looks up source value, block and object IDs through
the callable's checked dense arenas. It preserves snapshot matching and the
existing `OutOfBounds` result for missing or foreign source IDs. The owning
selected-graph test covers those cases for all three mappings.

An interleaved before/after run used the same current source inputs, `golden`
binaries, three `--report-level off` compilations per variant and workload,
and byte-identical assembly in all four maintained compile workloads. The
large-CFG median fell from 6.54 to 6.00 seconds (about 8%); detailed phase
runs put selection at 3.22 versus 2.78 seconds (about 13%) and placement at
1.24 versus 1.26 seconds. Peak RSS was 130.5 versus 127.8 MiB. The other
three workload medians changed little relative to their scale; this is a
large-callable selection improvement, not a general compile-time resolution.
These diagnostic runs were not CPU-pinned, so small differences should not be
read as wins. The larger selection reduction matches the profiled linear-scan
owner and justifies retaining the change. `make check` passes, including the
bounded deep-array determinism test and 650 golden cases.

Further D01 work should measure placement/checking internally before changing
`State::forget`; its roughly 1.2-second large-CFG phase did not improve here.
Review overlapping live phase products separately if peak RSS remains a
priority. Preserve independent checking, deep-array determinism and checked
phase boundaries in either follow-up.

## D02 — Baseline placement code, frame and runtime cost

**Status:** resolved by the archived LA05R recovery and adopted LA06 allocation.

Baseline placement assigns every selected value a stack home and realizes
explicit transfers. AD06R therefore measures larger native text, slower native
execution, larger frames and more direct frame traffic. The independent frame
review found no frame-limit failure, but its maximum candidate frame is 167,160
bytes versus 10,472 bytes for the legacy compiler.

Static inspection found four narrower costs before allocation. The archived
baseline-emission cleanup now corrects unconditional callee preservation,
prologue-last trampolines, and unreferenced private data emission. Its retained
checkpoint proves those three costs are absent. Checked [x86 address-mode formation](../archive/X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md)
now removes eligible frame-object address values. Its AM07 checkpoint forms all
13 u64 and 1,072 scalar/call eligible accesses, reducing scalar address `lea`
from 1,011 at BE04 to 44. The remaining 44 are named static/unknown fallback
paths with corresponding address homes.

The scalar witness still has 2,406 selected values and 2,406 whole-callable
homes, 7,397 moves, 6,304 direct frame accesses, a 3,752-byte maximum frame,
1.808x text, and 1.819–1.821x runtime. The bounded LA05R stop condition is
therefore met: no additional local target shape is promoted.

The archived [LA06 checked register-allocation design](../archive/REGISTER_ALLOCATION_DESIGN_PROPOSAL.md)
and [implementation roadmap](../archive/REGISTER_ALLOCATION_ROADMAP.md) replaced
the general whole-callable-home policy through the existing checked placement
boundary. RA13 removed the superseded baseline producer; retained RA09 and RA11
evidence records correctness, cost, and the adoption decision. The production
path continues through selection, independent placement checking, symbolic
frames, physical verification, and exact artifact closure.

## D03 — AD07 cutover coverage gaps

**Status:** resolved by the archived cutover correction and validated AD07
production adoption.

The first unconditional production cutover was attempted from committed AD06R
baseline `0b1230af` on 2026-09-20. Focused public-shaped backend and inspection
tests passed, but `cargo test -p skald-compiler --lib` completed with 3,401
passes and 146 failures. The failures span 101 direct-backend test names, 18
driver tests, 17 MIR tests, six resolver tests, two pass tests and two type
checker tests.

At least 20 failures are structured checked-pipeline errors rather than stale
assembly expectations: 11 lowering failures, six selection failures and three
planning failures. Reproduced examples include invalid planning domains for
qualified/selective module imports and selected-reference publication failures
in initializer control-flow fixtures. Other failures include native ownership,
optional, static-lifecycle and trace witnesses. Many remaining failures assert
direct-emitter labels, register choices, offsets or instruction spellings and
need deliberate AD08-oriented disposition, but their presence does not explain
the structured or native failures.

The roadmap-required rollback restored every attempted source and test change;
the direct backend remains the only production default and no runtime selector
or fallback was introduced. AD07C must create a stable failure manifest,
separate real checked-pipeline defects from obsolete direct-emitter shape
contracts, repair defects with phase-owned regressions, and prove the complete
suite under the same isolated cutover before AD07 is retried. Because the
failures cross planning, lowering, selection, native behavior and several test
owners, begin AD07C with a focused design proposal and implementation roadmap
rather than treating all 146 results as one PR.

The retained
[no-go bundle](../../tests/measurements/low_level_compiler/adoption_ad07_cutover_no_go_0b1230af/README.md)
now names and classifies all 146 witnesses. The accepted
[correction design](../archive/LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_DESIGN_PROPOSAL.md)
and [archived implementation roadmap](../archive/LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_ROADMAP.md)
own the multi-PR correction. Every original and supplemental witness passes
under the isolated cutover. The
[intermediate checkpoint](../../tests/measurements/low_level_compiler/deep_array_prefix_fix_c8ffdbd2/README.md)
exposed three later cross-process fixture failures. Their phase-owned and
contract-test corrections, along with further golden-corpus planning and
lowering corrections, are verified by the
[complete CC07 proof](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md):
`make check` passes under the same unconditional cutover, including 3,562
compiler-library tests and 650 golden cases. The isolated patch was reversed
after capture, leaving production on direct lowering. The cumulative review
closed AD07C; AD07 can retry the minimal unconditional cutover.

## Target-neutral retained-resource error mapping

**Status:** deferred until the shared planner is used by another target.
**Priority and owner:** medium for a second backend; backend planning/error
boundary. `BackendInput::retained_resources` lives in shared backend code but
constructs an `X86_64SysV` `BackendError` when dependency extraction fails.
That was already true of its predecessor static-field projection and does not
affect the current single target. Before an AArch64 implementation reuses this
projection, return a target-neutral planning/extraction error and attach the
actual target at the target facade. Keep extraction failures structured; do not
add target selection to `BackendInput` solely for error wording.
