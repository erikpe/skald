# Active and Planned Roadmaps

This directory contains implementation roadmaps and discovery records that are
planned, active, or still actionable. Completed roadmaps and resolved discovery
records are listed in the [archive](../archive/README.md). Current language and
compiler behavior is documented by the [living documentation](../README.md),
not by roadmap history.

## Implementation roadmaps

The [x86 address-mode formation roadmap](X86_ADDRESS_MODE_FORMATION_ROADMAP.md)
has completed implementation, hardening, and its AM07 measurement decision;
AM08 is the cumulative closure review. It implements the accepted
[address-mode design](X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md) before the
combined LA05R recovery decision. The preceding baseline-emission cleanup is
[archived](../archive/BASELINE_NATIVE_EMISSION_CLEANUP_ROADMAP.md).

| Roadmap | Status | Purpose | Next task | Dependencies |
| --- | --- | --- | --- | --- |
| [x86 address-mode formation](X86_ADDRESS_MODE_FORMATION_ROADMAP.md) | Active; AM07 checkpoint selects LA06 | Form verified direct frame-object memory operands, remove dead address chains, and measure the bounded recovery | AM08 — cumulative review, cleanup, and closure | [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md); accepted design; completed baseline-emission cleanup |

## Pending discovery and planning records

| Record | Status | Purpose | Next step | Dependencies |
| --- | --- | --- | --- | --- |
| [Low-level compiler architecture](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md) | Accepted direction; AM07 selects LA06 | Maintain explicit LIR phases and shared/target ownership; bounded native recovery precedes allocation | Close LA05R in AM08, then design LA06 register allocation | [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md); [baseline recovery investigation](LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md) |
| [Low-level native baseline recovery investigation](LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md) | Bounded checkpoint complete; general allocation residual identified | Attribute generated-code regressions and distinguish local backend costs from general allocation costs | Preserve the AM07 decision through AM08, then begin LA06 design | [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md); preserved legacy compiler |
| [x86 address-mode formation design](X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md) | Accepted, implemented, and measured | Form checked symbolic object memory operands without turning placement into an x86 address owner | Close the implementation in AM08 | Verified phase boundaries and [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md) |
| [Low-level compiler adoption discoveries](LOW_LEVEL_COMPILER_ADOPTION_DISCOVERIES.md) | Bounded LA05R recovery complete; LA06 and one diagnostic follow-up remain | Retain measured costs and deferred error-boundary ownership with concrete evidence | Design general placement/allocation in LA06 after AM08 | Indexed [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md) and [complete cutover proof](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md) |
| [Auric port feasibility](AURIC_PORT_FEASIBILITY.md) | Actionable investigation | Assess a silent Oric emulator in Skald, including CPU/VIA/AY keyboard behavior, video, tape loading, and comparison with Doom | Select firmware/game images and validate CPU/bus throughput plus the shared framebuffer bridge | Existing byte arithmetic, arrays and aliases; proposed shared-array native bridge; external firmware and game images |
| [Doom port feasibility](DOOM_PORT_FEASIBILITY.md) | Actionable investigation | Assess a Skald engine port with a small native platform library, including scope, language gaps, and division-helper evidence | Settle a minimal shared-array handle bridge and numerical helpers, then build the host/framebuffer spike | Existing arrays, I/O, primitive interop; optional 32-bit integer support |
| [Codebase cleanup audit](CODEBASE_CLEANUP_AUDIT.md) | Actionable audit | Rank repository-wide robustness, ownership, maintainability, and efficiency improvements | Select work using the accepted retrospective readiness table and per-finding prerequisites | Dependencies are recorded per finding; publication ownership is complete |
| [Copy-capability materialization discoveries](COPY_CAPABILITY_MATERIALIZATION_DISCOVERIES.md) | One deferred candidate | Preserve the narrower borrowed-provisional-view option after A17's measured no-go outcome | Gather representative evidence that capability-set cloning is material before promotion | [Archived experiment](../archive/COPY_CAPABILITY_MATERIALIZATION_ROADMAP.md); [measurements](../development/COPY_CAPABILITY_MATERIALIZATION_MEASUREMENTS.md) |
| [Optimization candidate catalog](OPTIMIZATION_CANDIDATE_CATALOG.md) | Living inventory | Track implemented and plausible optimizations, placement, effort, value, prerequisites, and risks | Use measurements and architecture evidence to promote a candidate into a design or roadmap | [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) and candidate-specific measurements or contracts |
| [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) | Checked LIR adopted; AM07 selects allocation | Record architectural limits on modular target-independent and target-specific optimization and their sequencing | Begin LA06 design after AM08 closure | Existing pipeline and measured general value-home residual |

The status matrix and focused language documents own feature maturity and open
language questions. The optimization catalog owns candidate lifecycle status.
The archive preserves completed decisions and delivery history without
duplicating them here.
