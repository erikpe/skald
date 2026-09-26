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

## D02 — Secure ABI inputs before allocator entry edits

**Status:** complete (2026-09-26).

The two retained failures had one adapter-boundary cause. Entry imports followed
source component order, so an earlier stack-backed input could be assigned to a
physical register containing a later fixed ABI input before that fixed input was
introduced to the allocator. Translation starts with every real ABI input live,
so the earlier move erased the later input and independent replay reported
`MissingValue`. Separately, fixed-copy preservation seeded a spill directly from
an incoming stack slot, producing an illegal memory-to-memory transfer without
target scratch.

The adapter now imports fixed-register inputs first, preserving their original
relative order, and then imports stack-backed inputs in their original relative
order. Their live ranges therefore prevent later imports from reusing an
unsecured ABI register. Fixed-copy spills are seeded from the allocator-assigned
register residence immediately after import, so stack-backed inputs use a legal
register-to-memory transfer. Focused tests retain both ordering and transfer
shape, with no general value home, retry, fallback, or checker exception.

The complete private inventory now passes all 650 leaves: 522 compiler
processes, 354 links, and 482 executions complete with zero failures or
cancellations. RA10 subsequently completed its policy and closure validation;
the corrections passed RA11 measurement and the RA12 production cutover. They
remain retained production inputs after RA13 removed transition artifacts.
