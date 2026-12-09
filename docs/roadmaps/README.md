# Active and Planned Roadmaps

This directory contains implementation roadmaps and discovery records that are
planned, active, or still actionable. Completed roadmaps and resolved discovery
records are listed in the [archive](../archive/README.md). Current language and
compiler behavior is documented by the [living documentation](../README.md),
not by roadmap history.

## Implementation roadmaps

| Roadmap | Status | Purpose | Next task | Dependencies |
| --- | --- | --- | --- | --- |
| [Standard math library](STANDARD_MATH_ROADMAP.md) | In progress; real roots, magnitude and floating powers complete | Deliver the complete scalar math API with efficient checked lowering, libm integration and independent qualification | Trigonometry, paired results and angle conversion | [Frozen math design](STANDARD_MATH_DESIGN_PROPOSAL.md); existing binary64 and checked compiler/runtime foundations; no Traci prerequisite |
| [Standard math discoveries](STANDARD_MATH_DISCOVERIES.md) | Deferred until after math delivery | Retain scalar-lowering costs, shared word-operation opportunities and checked-IR follow-up boundaries | Evaluate word selection, internal shift-bound proofs and shared leading-bit operations after the math roadmap | Existing checked primitive pipeline; dynamic probes and the math performance audit |

Completed work is indexed in the [archive](../archive/README.md).

## Pending discovery and planning records

| Record | Status | Purpose | Next step | Dependencies |
| --- | --- | --- | --- | --- |
| [Standard math library design](STANDARD_MATH_DESIGN_PROPOSAL.md) | Accepted and frozen; implementation in progress | Fix the general scalar API, numerical contracts, efficient lowering and independent validation requirements | Follow the [implementation roadmap](STANDARD_MATH_ROADMAP.md), next delivering trigonometry, paired results and angle conversion | Existing modules, binary64/bit operations, inline results and checked compiler phases; new math intrinsics, runtime adapters and target-owned libm linkage |
| [Traci port feasibility](TRACI_PORT_FEASIBILITY.md) | Actionable investigation | Assess a Skald raytracer using the Java renderer and Niflheim scene frontend, with language/library gaps, ownership adaptation and capability probes | Settle scalar math/link support, then port numeric types and a tiny headless renderer alongside the frontend | Existing inline values, polymorphism and collections; [math design](STANDARD_MATH_DESIGN_PROPOSAL.md) and proposed recoverable/file-output I/O; codecs and concurrency deferred |
| [x86 integer-immediate formation discoveries](X86_INTEGER_IMMEDIATE_FORMATION_DISCOVERIES.md) | One deferred candidate after measured no-go | Investigate pressure-aware formation with a new design boundary | Attribute allocator and frame compensation before a new proposal | [Paired capture](../../tests/measurements/low_level_compiler/integer_immediate_xi06_49738332/README.md) |
| [Low-level compiler architecture](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md) | Accepted direction; LA01–LA06 complete | Maintain explicit LIR phases and shared/target ownership while choosing subsequent architecture work from measured evidence | Select the next focused architectural or optimization workstream | [archived register-allocation design](../archive/REGISTER_ALLOCATION_DESIGN_PROPOSAL.md); [archived roadmap](../archive/REGISTER_ALLOCATION_ROADMAP.md); [archived baseline recovery investigation](../archive/LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md) |
| [Low-level compiler adoption discoveries](LOW_LEVEL_COMPILER_ADOPTION_DISCOVERIES.md) | LA05R and LA06 obligations resolved; broader compiler-cost and one diagnostic follow-up remain | Retain measured compile-time/RSS costs and deferred error-boundary ownership with concrete evidence | Reassess the broader compiler-cost evidence or implement the target-neutral diagnostic boundary | Indexed [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md) and [complete cutover proof](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md) |
| [Auric port feasibility](AURIC_PORT_FEASIBILITY.md) | Actionable investigation | Assess a silent Oric emulator in Skald, including CPU/VIA/AY keyboard behavior, video, tape loading, and comparison with Doom | Select firmware/game images and validate CPU/bus throughput plus the shared framebuffer bridge | Existing byte arithmetic, arrays and aliases; proposed shared-array native bridge; external firmware and game images |
| [Doom port feasibility](DOOM_PORT_FEASIBILITY.md) | Actionable investigation | Assess a Skald engine port with a small native platform library, including scope, language gaps, and division-helper evidence | Settle a minimal shared-array handle bridge and numerical helpers, then build the host/framebuffer spike | Existing arrays, I/O, primitive interop; optional 32-bit integer support |
| [Codebase cleanup audit](CODEBASE_CLEANUP_AUDIT.md) | Actionable audit | Rank repository-wide robustness, ownership, maintainability, and efficiency improvements | Select work using the accepted retrospective readiness table and per-finding prerequisites | Dependencies are recorded per finding; publication ownership is complete |
| [Copy-capability materialization discoveries](COPY_CAPABILITY_MATERIALIZATION_DISCOVERIES.md) | One deferred candidate | Preserve the narrower borrowed-provisional-view option after A17's measured no-go outcome | Gather representative evidence that capability-set cloning is material before promotion | [Archived experiment](../archive/COPY_CAPABILITY_MATERIALIZATION_ROADMAP.md); [measurements](../development/COPY_CAPABILITY_MATERIALIZATION_MEASUREMENTS.md) |
| [Optimization candidate catalog](OPTIMIZATION_CANDIDATE_CATALOG.md) | Living inventory | Track implemented and plausible optimizations, placement, effort, value, prerequisites, and risks | Use measurements and architecture evidence to promote a candidate into a design or roadmap | [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) and candidate-specific measurements or contracts |
| [Bounded backend optimization investigation](BOUNDED_BACKEND_OPTIMIZATION_INVESTIGATION.md) | Measured investigation | Rank x86 immediate, branch, compare, transfer, and frame opportunities using typed metrics and emitted patterns | Compare-branch fusion is adopted; any immediate revisit needs allocator-cost evidence | Checked selected/physical pipeline and current post-allocation corpus |
| [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) | Checked LIR and allocation adopted and reviewed | Record architectural limits on modular target-independent and target-specific optimization and their sequencing | Reassess deferred candidates using retained post-allocation evidence | [archived register-allocation roadmap](../archive/REGISTER_ALLOCATION_ROADMAP.md) and retained allocation measurements |

The status matrix and focused language documents own feature maturity and open
language questions. The optimization catalog owns candidate lifecycle status.
The archive preserves completed decisions and delivery history without
duplicating them here.
