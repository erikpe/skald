# Low-Level Compiler Cutover Correction Design Proposal

Status: accepted, frozen, and promoted, 2026-09-20. The implementation roadmap
was committed as `412b8813`, and CC01 began from that boundary. This is the
focused correction design required by AD07C after the first production cutover
attempt exposed failures across independent phase and test owners. Source
baseline: `0b1230af`. Evidence:
[AD07 cutover no-go bundle](../../tests/measurements/low_level_compiler/adoption_ad07_cutover_no_go_0b1230af/README.md).

## Purpose and completion boundary

Make the complete compiler test surface truthful for the checked low-level
pipeline before production adoption is retried. The correction must fix actual
planning, lowering, and selection defects; move durable public behavior onto
checked-path assertions; and isolate direct-emitter shape tests as explicit
AD08 deletion input. It must not change the accepted architecture or introduce
a selector, fallback, eligibility rule, or weaker verification.

This correction is complete when the same minimal unconditional cutover passes
the complete compiler library suite and every originally failed witness has a
durable owner or an explicit direct-only deletion disposition.

## Evidence and diagnosis

The first run produced 3,401 passes and 146 failures. Stable first-failure
classification records 3 planning defects, 11 lowering defects, 6 selection
defects, 6 durable public/cross-phase contracts, and 120 direct-emitter shape
barriers. No independent native execution mismatch was reached: native checks
inside some of the 120 tests occur after symbol or instruction assertions and
must be rerun after those concerns are separated.

The result exposes two gaps. Checked-path parity tests did not cover every
supported final-MIR shape used by the wider repository, while many repository
tests accidentally used the public production backend as a stable interface to
the direct emitter. Fixing only the facade or updating expected assembly would
hide both problems.

## Decisions

### Preserve one production boundary

Production remains on direct lowering until the corrected cutover is proven in
one isolated diff. Correction tasks exercise the checked pipeline through the
existing private test seam or phase-owned APIs. They add no production switch,
fallback, retry, or partial rollout.

### Repair defects at their phase owner

Each structured pipeline error gets a minimized regression at planning,
lowering, or selection ownership before its repository witness is updated.
The regression must demonstrate the supported input and retain the independent
publication or verification check that caught it.

### Separate semantic behavior from direct assembly shape

Direct x86 tests may keep using a narrow test-only direct-emitter helper until
AD08 deletes that implementation. Tests that also prove execution, ABI,
ownership, trace, artifact, or deterministic public behavior are split: direct
shape stays with the legacy owner, while durable behavior runs through the
checked pipeline or public compiler path. A passing direct-only test never
counts as checked parity.

### Assert checked products at the right layer

Frontend, MIR, resolver, type-checker, and pass tests do not assert target
registers, private symbol spellings, stack offsets, or instruction sequences.
They assert their own product and, where end-to-end coverage is material, a
public compilation or native behavior. Target-specific checked instruction and
frame properties belong to selection, placement, realization, or emitter tests.

### Treat reporting and publication policy as contracts

The three reporting failures update the expected production phase sequence to
the checked pipeline only with the cutover diff. Artifact mode and trace tests
assert externally meaningful output without direct symbol names. The cyclic
module witness receives an explicit artifact-retention expectation rather than
comparing complete assembly strings whose entry reachability differs.

### Keep the final cutover minimal and reversible

After all correction slices pass through the private checked seam, an isolated
cutover changes only the target facade, driver observation adapter, and obsolete
private candidate plumbing. The complete compiler suite must pass before AD07
is retried. The isolated proof diff is rolled back afterward; AD07 remains the
review boundary that lands the production selection change.

## Rejected approaches

- Updating all 146 assertions to the new assembly text would preserve accidental
  coupling and miss unsupported checked inputs.
- Keeping both backends selectable in production would violate the accepted
  single-path architecture and conceal defects.
- Adding per-program fallback or eligibility would turn verification failures
  into silent behavior differences.
- Deleting the direct test suites before the checked behavior is reassigned
  would discard useful semantic, ABI, ownership, and trace witnesses.
- Fixing cross-phase errors in the orchestration layer would blur phase
  authority and weaken diagnostics.

## Validation

Every defect slice runs focused phase regressions and the originating witness
through the private checked path. Test-migration slices run their owning module
or public integration suite. The final isolated cutover runs the complete
`skald-compiler` library suite, followed by `make check` and `git diff --check`.
AD07 still owns long, MSRV, native, ABI, trace, observation, and nonqualifying
foundation-smoke adoption gates after this correction proves the compiler
suite.

## Handoff

Implementation is divided by owner in the companion
[cutover correction roadmap](LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_ROADMAP.md).
The failure manifest is immutable evidence; later runs append disposition and
validation records rather than rewriting the original classifications.
