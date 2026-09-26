# Register Allocation Discoveries

This file records work discovered while implementing the
[checked register allocation roadmap](REGISTER_ALLOCATION_ROADMAP.md) that is
larger than the active task. The active roadmap remains authoritative for
accepted scope and ordering.

## D01 — Ion loses long-lived input state on some generated CFG merges

**Status:** open; blocks completion of RA10.

The complete private golden inventory exercises generated destruction,
optional, array, alias, and class callables whose entry values remain live
through large control-flow graphs. `regalloc2` 0.15.2 Ion accepts these views
with SSA validation, but its checker later reports `UnknownValueInAllocation`
or `IncorrectValuesInAllocation` for the long-lived entry vreg at a merge.
Fastalloc passes the dependency checker for the first isolated witness, which
narrows the failure to Ion's allocation of this CFG shape rather than selected
SSA validation. Fastalloc is not an accepted replacement: the frozen design
keeps it measurement-only until it passes every correctness and quality gate.

RA10 must resolve this without skipping the dependency checker, retrying a
callable with another producer, or weakening whole-program failure. The next
focused investigation should minimize one generated failing callable, retain
its exact adapter CFG, and decide between an adapter normalization and an
upstream allocator correction. If neither is bounded, amend the frozen design
before resuming complete private coverage.

Evidence from the 2026-09-26 private inventory:

- before RA10 correction: 511 of 650 leaves passed; 82 compiler failures;
- after checked fixed-copy materialization: 522 of 650 leaves passed; 71
  compiler failures;
- remaining failure records include 22 dependency-checker records with
  incorrect values and 5 with unknown values (nested cancellation records make
  record counts larger than compiler-failure counts).

## D02 — Allocator edits still expose independent placement gaps

**Status:** open; evaluate after D01 because one compiler failure cancels later
coverage in the same golden specification.

The same complete private inventory retains independent-check failures for
entry, instruction, and edge transfers, predominantly `MissingValue`, plus one
entry transfer rejected for `Scratch`. These failures are terminal and prove
there is no baseline retry, but they prevent RA10 completion. Once D01 no
longer masks callables, group these failures by transfer point and value origin,
add the smallest owning regressions, and correct edit ordering or residence
selection without weakening `check_placement`.
