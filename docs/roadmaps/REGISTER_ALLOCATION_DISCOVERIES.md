# Register Allocation Discoveries

This file records work discovered while implementing the
[checked register allocation roadmap](REGISTER_ALLOCATION_ROADMAP.md) that is
larger than the active task. The active roadmap remains authoritative for
accepted scope and ordering.

## D01 — Restore adapter reverse postorder after critical-edge splitting

**Status:** complete (2026-09-26).

The initial complete-suite evidence appeared to show Ion losing long-lived
callable inputs at generated CFG merges. A minimized owning-optional forwarding
callable disproved that diagnosis: Ion's allocations were valid, but Skald
appended synthetic critical-edge blocks after their successors. The resulting
adapter remained valid SSA but was no longer in reverse postorder.

`regalloc2` 0.15.2's checker initializes every block once in input order. When
it visited an appended critical-edge predecessor after its successor, the
predecessor's initially empty state was irreversibly met into the successor.
That erased otherwise preserved input identities and produced
`UnknownValueInAllocation` and `IncorrectValuesInAllocation` reports.

The adapter now restores deterministic reverse postorder after critical-edge
splitting, remaps every adapter edge and selected-block coordinate, and rejects
any unexpected disconnected component. A focused owning-optional regression
retains the original multi-merge shape. No alternate allocator, checker bypass,
value home, or retry was introduced.

Complete private inventory evidence:

- before the correction: 522 of 650 leaves passed with 71 compiler failures;
- after the correction: 648 of 650 leaves passed with two compiler failures;
- dependency-checker failures fell from 12 unique failing builds to zero;
- stable successor-slot order within the restored reverse postorder also removed
  59 placement failures that depended on the same malformed traversal order;
- the two remaining failures are independent placement failures owned by D02.

## D02 — Allocator edits still expose independent placement gaps

**Status:** open; sole remaining blocker for RA10 completion.

The post-D01 complete private inventory retains two independent entry-transfer
failures: `objects/values::parameters` reports `Scratch`, while
`standard_map/maps::generic_values` reports `MissingValue`. These failures are
terminal and prove there is no baseline retry, but they prevent RA10 completion.
Minimize both witnesses, add the smallest owning regressions, and correct edit
ordering or residence selection without weakening `check_placement`.
