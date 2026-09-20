# Low-Level Compiler Adoption Discoveries

Status: two measured optimization obligations retained from AD06R and one
blocking correctness/coverage discovery from the first AD07 cutover attempt.
None may be addressed by weakening phase authority, independent checking, or
correctness gates.

## D01 — Checked-pipeline compile cost and resident phase state

**Status:** open; high-value measured follow-up after adoption.

The AD06R full pairs reproduce increased compile wall time and peak RSS across
the foundation corpus. The checked pipeline constructs and validates planning,
lowered LIR, selected LIR, placement, frame, physical and closure products. The
maintained large-CFG workload now completes in roughly 14.8 seconds and 206 MiB
after the placement-checking scalability repair, but remains substantially more
expensive than direct lowering.

Profile the adopted pipeline with phase-owned counters before proposing work.
Prefer removing repeated traversal, shortening product lifetimes, or reducing
sparse-state overhead. Preserve independent placement checking, immutable
receipts, exact closure, diagnostic context and observable phase boundaries.
Promote this discovery only when measurements isolate a bounded owner and the
change can retain the AD06R correctness corpus.

## D02 — Baseline placement code, frame and runtime cost

**Status:** accepted transition cost; primary owner LA06.

Baseline placement assigns every selected value a stack home and realizes
explicit transfers. AD06R therefore measures larger native text, slower native
execution, larger frames and more direct frame traffic. The independent frame
review found no frame-limit failure, but its maximum candidate frame is 167,160
bytes versus 10,472 bytes for the legacy compiler.

LA06 register allocation and copy coalescing should replace this policy through
the existing checked placement boundary. Preserve baseline placement as the
comparison and recovery implementation until allocator adoption has its own
correctness and cost evidence. Target-local cleanup may follow measured
allocation work; it should not bypass selection, placement checking, symbolic
frames or physical verification.

## D03 — AD07 cutover coverage gaps

**Status:** blocking; owner AD07C before production adoption can be retried.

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
now names and classifies all 146 witnesses. The proposed
[correction design](LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_DESIGN_PROPOSAL.md)
and [implementation roadmap](LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_ROADMAP.md)
own the multi-PR correction; this discovery remains open until their isolated
cutover proof closes parent AD07C.
