# Active and Planned Roadmaps

This directory contains implementation roadmaps and discovery records that are
planned, active, or still actionable. Completed roadmaps and resolved discovery
records are listed in the [archive](../archive/README.md). Current language and
compiler behavior is documented by the [living documentation](../README.md),
not by roadmap history.

## Implementation roadmaps

There are currently no active implementation roadmaps. The completed
[x86 address-mode formation roadmap](../archive/X86_ADDRESS_MODE_FORMATION_ROADMAP.md)
and its [frozen design](../archive/X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md)
close bounded native baseline recovery and hand the remaining general
value-home cost to LA06 register-allocation design.

## Pending discovery and planning records

| Record | Status | Purpose | Next step | Dependencies |
| --- | --- | --- | --- | --- |
| [Checked register allocation](REGISTER_ALLOCATION_DESIGN_PROPOSAL.md) | LA06 compatibility review complete; amended design ready for freeze | Replace general whole-callable value homes with independently checked allocation, spilling, coalescing, and measured adoption | Freeze and promote the amended design, then create its implementation roadmap | [compatibility review](REGISTER_ALLOCATION_COMPATIBILITY_REVIEW.md); [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md); existing selected/placement/frame contracts |
| [Low-level compiler architecture](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md) | Accepted direction; LA05R closed and LA06 compatibility-reviewed | Maintain explicit LIR phases and shared/target ownership; bounded native recovery precedes allocation | Freeze and promote the focused LA06 design | [checked register-allocation proposal](REGISTER_ALLOCATION_DESIGN_PROPOSAL.md); [compatibility review](REGISTER_ALLOCATION_COMPATIBILITY_REVIEW.md); [baseline recovery investigation](LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md) |
| [Low-level native baseline recovery investigation](LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md) | Complete; general allocation residual identified | Attribute generated-code regressions and distinguish local backend costs from general allocation costs | Retain the frozen evidence through LA06 implementation and adoption | [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md); preserved legacy compiler |
| [Low-level compiler adoption discoveries](LOW_LEVEL_COMPILER_ADOPTION_DISCOVERIES.md) | Bounded LA05R recovery complete; LA06 and one diagnostic follow-up remain | Retain measured costs and deferred error-boundary ownership with concrete evidence | Carry the reviewed LA06 placement/allocation boundary into its implementation roadmap | Indexed [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md) and [complete cutover proof](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md) |
| [Auric port feasibility](AURIC_PORT_FEASIBILITY.md) | Actionable investigation | Assess a silent Oric emulator in Skald, including CPU/VIA/AY keyboard behavior, video, tape loading, and comparison with Doom | Select firmware/game images and validate CPU/bus throughput plus the shared framebuffer bridge | Existing byte arithmetic, arrays and aliases; proposed shared-array native bridge; external firmware and game images |
| [Doom port feasibility](DOOM_PORT_FEASIBILITY.md) | Actionable investigation | Assess a Skald engine port with a small native platform library, including scope, language gaps, and division-helper evidence | Settle a minimal shared-array handle bridge and numerical helpers, then build the host/framebuffer spike | Existing arrays, I/O, primitive interop; optional 32-bit integer support |
| [Codebase cleanup audit](CODEBASE_CLEANUP_AUDIT.md) | Actionable audit | Rank repository-wide robustness, ownership, maintainability, and efficiency improvements | Select work using the accepted retrospective readiness table and per-finding prerequisites | Dependencies are recorded per finding; publication ownership is complete |
| [Copy-capability materialization discoveries](COPY_CAPABILITY_MATERIALIZATION_DISCOVERIES.md) | One deferred candidate | Preserve the narrower borrowed-provisional-view option after A17's measured no-go outcome | Gather representative evidence that capability-set cloning is material before promotion | [Archived experiment](../archive/COPY_CAPABILITY_MATERIALIZATION_ROADMAP.md); [measurements](../development/COPY_CAPABILITY_MATERIALIZATION_MEASUREMENTS.md) |
| [Optimization candidate catalog](OPTIMIZATION_CANDIDATE_CATALOG.md) | Living inventory | Track implemented and plausible optimizations, placement, effort, value, prerequisites, and risks | Use measurements and architecture evidence to promote a candidate into a design or roadmap | [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) and candidate-specific measurements or contracts |
| [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) | Checked LIR adopted; AM07 selects allocation | Record architectural limits on modular target-independent and target-specific optimization and their sequencing | Implement LA06 after design promotion | Existing pipeline and measured general value-home residual |

The status matrix and focused language documents own feature maturity and open
language questions. The optimization catalog owns candidate lifecycle status.
The archive preserves completed decisions and delivery history without
duplicating them here.
