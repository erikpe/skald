# Active and Planned Roadmaps

This directory contains implementation roadmaps and discovery records that are
planned, active, or still actionable. Completed roadmaps and resolved discovery
records are listed in the [archive](../archive/README.md). Current language and
compiler behavior is documented by the [living documentation](../README.md),
not by roadmap history.

## Implementation roadmaps

| Roadmap | Status | Purpose | Next task | Dependencies |
| --- | --- | --- | --- | --- |
| [Low-level compiler consolidation and adoption](LOW_LEVEL_COMPILER_ADOPTION_ROADMAP.md) | In progress; AD01–AD08 complete, direct backend retired | Adopt one checked production pipeline, expose requested observations, accept foundation cost, retire direct lowering, and close the cumulative foundation review | AD09 living-contract reconciliation | Accepted [frozen design](../archive/LOW_LEVEL_COMPILER_ADOPTION_DESIGN_PROPOSAL.md), [public-adapter readiness](LOW_LEVEL_COMPILER_ADOPTION_READINESS.md), and [AD08 retirement record](LOW_LEVEL_COMPILER_ADOPTION_RETIREMENT.md) |

## Pending discovery and planning records

| Record | Status | Purpose | Next step | Dependencies |
| --- | --- | --- | --- | --- |
| [Low-level compiler adoption inventory](LOW_LEVEL_COMPILER_ADOPTION_INVENTORY.md) | Frozen transition inventory | Record direct/checked owners, preserved baseline inputs, temporary seams and removal owners for LA05 | Reconcile entries during AD07C–AD10 and archive at closure | Active [adoption roadmap](LOW_LEVEL_COMPILER_ADOPTION_ROADMAP.md) |
| [Low-level compiler public-adapter readiness](LOW_LEVEL_COMPILER_ADOPTION_READINESS.md) | Accepted public readiness, AD06R cost decision, full-suite correction and AD07 cutover | Reconcile checked emission with driver, host, language, ABI, failure, determinism, target-portability and cost evidence | Preserve corrected witnesses through AD08 | Active [adoption roadmap](LOW_LEVEL_COMPILER_ADOPTION_ROADMAP.md), E22 migration coverage and indexed AD06R evidence |
| [Low-level compiler direct-backend retirement](LOW_LEVEL_COMPILER_ADOPTION_RETIREMENT.md) | AD08 go decision and source/test/allowance evidence | Record exact removal and retained target-fact ownership after the checked cutover | Feed AD09 documentation and AD10 cumulative review | [Adoption roadmap](LOW_LEVEL_COMPILER_ADOPTION_ROADMAP.md) and [CC07 witness reconciliation](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md) |
| [Low-level compiler architecture](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md) | Accepted direction; LA01–LA04 and placement scalability complete; LA05 adoption in progress | Establish explicit LIR phases and shared/target backend ownership, then implement register allocation as a separate final workstream | Retire the direct path at AD08 | Accepted [LA05 design](../archive/LOW_LEVEL_COMPILER_ADOPTION_DESIGN_PROPOSAL.md); allocation remains separate |
| [Low-level compiler migration coverage](LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md) | Public-shaped readiness, AD06R cost acceptance, full-suite correction and AD07 cutover complete | Maintain operation/helper coverage, phase authority, witnesses and baseline handoff through full migration and adoption | Reconcile direct-only witnesses in AD08 | Frozen model, complete private pipeline, accepted adapter readiness, durable no-go/corrective history and qualifying go evidence |
| [Low-level compiler adoption discoveries](LOW_LEVEL_COMPILER_ADOPTION_DISCOVERIES.md) | Deep-array compile pathology and cutover gaps corrected; baseline-placement and target-neutral diagnostic follow-ups remain | Retain measured costs and deferred error-boundary ownership with concrete evidence | Preserve cost obligations through AD07; address stack placement in LA06 and error mapping before a second target | Indexed [AD06R go evidence](../../tests/measurements/low_level_compiler/adoption_ad06r_go_7c837d6e/README.md) and [complete cutover proof](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md) |
| [Auric port feasibility](AURIC_PORT_FEASIBILITY.md) | Actionable investigation | Assess a silent Oric emulator in Skald, including CPU/VIA/AY keyboard behavior, video, tape loading, and comparison with Doom | Select firmware/game images and validate CPU/bus throughput plus the shared framebuffer bridge | Existing byte arithmetic, arrays and aliases; proposed shared-array native bridge; external firmware and game images |
| [Doom port feasibility](DOOM_PORT_FEASIBILITY.md) | Actionable investigation | Assess a Skald engine port with a small native platform library, including scope, language gaps, and division-helper evidence | Settle a minimal shared-array handle bridge and numerical helpers, then build the host/framebuffer spike | Existing arrays, I/O, primitive interop; optional 32-bit integer support |
| [Codebase cleanup audit](CODEBASE_CLEANUP_AUDIT.md) | Actionable audit | Rank repository-wide robustness, ownership, maintainability, and efficiency improvements | Select work using the accepted retrospective readiness table and per-finding prerequisites | Dependencies are recorded per finding; publication ownership is complete |
| [Copy-capability materialization discoveries](COPY_CAPABILITY_MATERIALIZATION_DISCOVERIES.md) | One deferred candidate | Preserve the narrower borrowed-provisional-view option after A17's measured no-go outcome | Gather representative evidence that capability-set cloning is material before promotion | [Archived experiment](../archive/COPY_CAPABILITY_MATERIALIZATION_ROADMAP.md); [measurements](../development/COPY_CAPABILITY_MATERIALIZATION_MEASUREMENTS.md) |
| [Optimization candidate catalog](OPTIMIZATION_CANDIDATE_CATALOG.md) | Living inventory | Track implemented and plausible optimizations, placement, effort, value, prerequisites, and risks | Use measurements and architecture evidence to promote a candidate into a design or roadmap | [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) and candidate-specific measurements or contracts |
| [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) | Three constraints remain; complete private LIR pipeline delivered | Record architectural limits on modular target-independent and target-specific optimization and their sequencing | Preserve separate foundation cost evidence through the active LA05 roadmap | Existing pipeline, reachability, normalization, MIR identity and checked native foundations |

The status matrix and focused language documents own feature maturity and open
language questions. The optimization catalog owns candidate lifecycle status.
The archive preserves completed decisions and delivery history without
duplicating them here.
