# Low-Level Compiler Adoption Discoveries

Status: two measured optimization obligations retained from AD06R. These do
not block the accepted AD07 cutover and must not be addressed by weakening
phase authority, independent checking, or correctness gates.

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
