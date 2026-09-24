# Active and Planned Roadmaps

This directory contains implementation roadmaps and discovery records that are
planned, active, or still actionable. Completed roadmaps and resolved discovery
records are listed in the [archive](../archive/README.md). Current language and
compiler behavior is documented by the [living documentation](../README.md),
not by roadmap history.

## Implementation roadmaps

The [x86 address-mode formation roadmap](X86_ADDRESS_MODE_FORMATION_ROADMAP.md)
is planned and AM01 is next. It implements the accepted
[address-mode design](X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md) before the
combined LA05R recovery decision. The preceding baseline-emission cleanup is
[archived](../archive/BASELINE_NATIVE_EMISSION_CLEANUP_ROADMAP.md).

| Roadmap | Status | Purpose | Next task | Dependencies |
| --- | --- | --- | --- | --- |
| [x86 address-mode formation](X86_ADDRESS_MODE_FORMATION_ROADMAP.md) | Planned | Form verified direct frame-object memory operands, remove dead address chains, and measure the bounded recovery | AM01 — establish ordered symbolic frame-access descriptors | [Accepted design](X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md); completed baseline-emission cleanup; verified selected/placement/frame/physical boundaries |

## Pending discovery and planning records

| Record | Status | Purpose | Next step | Dependencies |
| --- | --- | --- | --- | --- |
| [Low-level compiler architecture](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md) | Accepted direction; checked foundation and baseline-emission cleanup complete | Maintain explicit LIR phases and shared/target ownership; bounded native recovery now precedes allocation | Implement the [x86 address-mode roadmap](X86_ADDRESS_MODE_FORMATION_ROADMAP.md) | [Archived cleanup roadmap](../archive/BASELINE_NATIVE_EMISSION_CLEANUP_ROADMAP.md); [baseline recovery investigation](LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md) |
| [Low-level native baseline recovery investigation](LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md) | Baseline-emission cleanup complete; address-mode implementation planned | Attribute generated-code regressions and distinguish local backend costs from general allocation costs | Complete the [address-mode roadmap](X86_ADDRESS_MODE_FORMATION_ROADMAP.md), then measure before LA06 | Reviewed cleanup endpoint `a46d1869`; [BE04 evidence](../../tests/measurements/low_level_compiler/baseline_emission_cleanup_be04_3c3484e8/README.md); preserved legacy compiler |
| [x86 address-mode formation design](X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md) | Accepted, frozen, and promoted | Form checked symbolic object memory operands without turning placement into an x86 address owner | Implement [AM01](X86_ADDRESS_MODE_FORMATION_ROADMAP.md#am01--establish-ordered-symbolic-frame-access-descriptors) | Verified LIR provenance; checked selected/placement/frame/physical boundaries; retained LA05R evidence |
| [Low-level compiler adoption discoveries](LOW_LEVEL_COMPILER_ADOPTION_DISCOVERIES.md) | Deep-array compile pathology and cutover gaps corrected; LA05R/LA06 and target-neutral diagnostic follow-ups remain | Retain measured costs and deferred error-boundary ownership with concrete evidence | Complete address-mode recovery and its checkpoint, then address general placement in LA06 | Indexed [AD06R go evidence](../../tests/measurements/low_level_compiler/adoption_ad06r_go_7c837d6e/README.md) and [complete cutover proof](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md) |
| [Auric port feasibility](AURIC_PORT_FEASIBILITY.md) | Actionable investigation | Assess a silent Oric emulator in Skald, including CPU/VIA/AY keyboard behavior, video, tape loading, and comparison with Doom | Select firmware/game images and validate CPU/bus throughput plus the shared framebuffer bridge | Existing byte arithmetic, arrays and aliases; proposed shared-array native bridge; external firmware and game images |
| [Doom port feasibility](DOOM_PORT_FEASIBILITY.md) | Actionable investigation | Assess a Skald engine port with a small native platform library, including scope, language gaps, and division-helper evidence | Settle a minimal shared-array handle bridge and numerical helpers, then build the host/framebuffer spike | Existing arrays, I/O, primitive interop; optional 32-bit integer support |
| [Codebase cleanup audit](CODEBASE_CLEANUP_AUDIT.md) | Actionable audit | Rank repository-wide robustness, ownership, maintainability, and efficiency improvements | Select work using the accepted retrospective readiness table and per-finding prerequisites | Dependencies are recorded per finding; publication ownership is complete |
| [Copy-capability materialization discoveries](COPY_CAPABILITY_MATERIALIZATION_DISCOVERIES.md) | One deferred candidate | Preserve the narrower borrowed-provisional-view option after A17's measured no-go outcome | Gather representative evidence that capability-set cloning is material before promotion | [Archived experiment](../archive/COPY_CAPABILITY_MATERIALIZATION_ROADMAP.md); [measurements](../development/COPY_CAPABILITY_MATERIALIZATION_MEASUREMENTS.md) |
| [Optimization candidate catalog](OPTIMIZATION_CANDIDATE_CATALOG.md) | Living inventory | Track implemented and plausible optimizations, placement, effort, value, prerequisites, and risks | Use measurements and architecture evidence to promote a candidate into a design or roadmap | [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) and candidate-specific measurements or contracts |
| [Optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md) | Checked LIR pipeline adopted; bounded native recovery and allocation remain | Record architectural limits on modular target-independent and target-specific optimization and their sequencing | Complete LA05R recovery checkpoint before LA06 design | Existing pipeline, reachability, normalization, MIR identity and checked native foundations |

The status matrix and focused language documents own feature maturity and open
language questions. The optimization catalog owns candidate lifecycle status.
The archive preserves completed decisions and delivery history without
duplicating them here.
