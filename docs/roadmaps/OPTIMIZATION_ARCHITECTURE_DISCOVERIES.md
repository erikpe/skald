# Optimization Architecture Discoveries

Status: checked low-level architecture is adopted. The measured
[native baseline recovery tranche](LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md)
has reached its bounded stop condition and selects register allocation; other
optimization opportunities remain.
Proof-provenance normalization
is implemented and archived. The native backend direction has an accepted
[overarching design proposal](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md)
for explicit LIR phases, backend ownership, migration, and consolidation,
followed by the frozen
[checked register-allocation design](REGISTER_ALLOCATION_DESIGN_PROPOSAL.md)
and active [implementation roadmap](REGISTER_ALLOCATION_ROADMAP.md). The
overarching workstream's first focused
[phase architecture design](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_DESIGN_PROPOSAL.md)
is frozen, with a completed
[preparation roadmap](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_ROADMAP.md) and maintained
[migration handoff](../archive/LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md#preparation-handoff-and-next-designs).
The reachability constraint is resolved by the completed
[target-independent whole-world reachability design](../archive/TARGET_INDEPENDENT_WHOLE_WORLD_REACHABILITY_DESIGN_PROPOSAL.md),
[implementation roadmap](../archive/TARGET_INDEPENDENT_WHOLE_WORLD_REACHABILITY_ROADMAP.md),
and resolved follow-up
[discoveries record](../archive/TARGET_INDEPENDENT_WHOLE_WORLD_REACHABILITY_DISCOVERIES.md).
Its dependency vocabulary, shared target/lifecycle extraction, roots, closure,
queries, seal binding, sparse verification, stable-identity retention, backend
consumption, selectable pass, and default activation are implemented.
Preliminary MIR remains definition-complete; default final MIR now removes
unreachable executable bodies before target lowering.
The static-lifecycle
and dense callable-local identity constraints are resolved by their completed
[static-lifecycle certificate](../archive/STATIC_LIFECYCLE_CERTIFICATE_ROADMAP.md)
and
[MIR identity rewriting](../archive/DENSE_MIR_IDENTITY_REWRITING_ROADMAP.md)
roadmaps. The completed
[reachability-gated static lifecycle roadmap](../archive/REACHABILITY_GATED_STATIC_LIFECYCLE_ROADMAP.md)
now derives one exact mandatory active-field set before planning, so unused
loaded declarations no longer create runtime lifecycle roots. The next
enabling layer is also resolved by the completed
[selectable final-MIR optimization pipeline roadmap](../archive/SELECTABLE_FINAL_MIR_OPTIMIZATION_PIPELINE_ROADMAP.md)
and its frozen
[design record](../archive/SELECTABLE_FINAL_MIR_OPTIMIZATION_PIPELINE_DESIGN_PROPOSAL.md).
The pipeline now includes typed selection, deterministic verified execution,
reporting and inspection, shared value-use analysis, dead-pure-definition
elimination, primitive constant/algebraic simplification, checked-integer
constant protocol folding, conservative proof-aware CFG cleanup, and final
whole-world definition retention.
The proof/executable layering constraint is resolved by the completed
[normalization design](../archive/PROOF_PROVENANCE_NORMALIZATION_DESIGN_PROPOSAL.md)
and
[implementation roadmap](../archive/PROOF_PROVENANCE_NORMALIZATION_ROADMAP.md).
Every profile now crosses the mandatory proof-rich-to-final boundary, and the
default schedule removes post-proof unreachable blocks before whole-world
definition retention.
The completed convergent local-constant broadening follows the frozen
[convergent local constant propagation design](../archive/CONVERGENT_LOCAL_CONSTANT_PROPAGATION_DESIGN_PROPOSAL.md)
and archived
[implementation roadmap](../archive/CONVERGENT_LOCAL_CONSTANT_PROPAGATION_ROADMAP.md).
Checked and logical structural observations are separated from constant
eligibility, exact checked-protocol scalar carriers have exhaustive semantic
certificates, and the read-only dense dependency graph converges iteratively
with conditional logical selection and stable provenance. Primitive constant
folding now consumes that solution atomically, while algebraic and CFG passes
use a bounded same-block view instead of a duplicate arithmetic engine. The
checked consumer plans all dependent successful protocols from one solved
snapshot and commits them atomically. Constant-left logical selection is also
implemented without a pipeline fixed-point loop or general memory analysis.
Before any final-stage storage mutation, the frozen
[normalization-stable path-activation provenance design](../archive/NORMALIZATION_STABLE_PATH_ACTIVATION_PROVENANCE_DESIGN_PROPOSAL.md)
and completed
[implementation roadmap](../archive/NORMALIZATION_STABLE_PATH_ACTIVATION_PROVENANCE_ROADMAP.md)
replace the broad normalized scalar-spill exception with one exact final-only
activation role. Same-snapshot analysis classification, the fail-closed final-
CFG mutation boundary, target observation, and broad source/profile/malformed
evidence are implemented. This is a
representation and verification prerequisite, not the FMM-13 dead-carrier
optimization itself.

This document records the compiler-architecture constraints that currently
limit target-independent and target-specific optimization in Skald. It
separates foundational changes from later high-effort opportunities so that a
future implementation roadmap can settle contracts and representation
boundaries before scheduling individual optimization passes.

Implemented optimizations and concrete future pass and analysis ideas are
maintained in the living
[optimization candidate catalog](OPTIMIZATION_CANDIDATE_CATALOG.md). This
document owns the architectural constraints and sequencing rationale; the
catalog owns the intentionally changeable optimization inventory, lifecycle
status, placement, effort, value, and pitfalls.

## Scope and fixed assumptions

- Every Skald program is compiled as one closed world. There is no separate or
  incremental compilation boundary whose unknown future definitions must be
  preserved.
- The resulting Skald program is single-threaded. Optimizations need not account
  for concurrent source-level mutation, data races, atomic memory ordering, or
  synchronization. This does not constrain whether the compiler implementation
  performs independent work in parallel, provided its phase products remain
  deterministic.
- Current source evaluation order, checked failures, panic behavior,
  deterministic destruction, non-exclusive aliases, and mutable access through
  shared pointees remain language semantics. Potential language-contract
  relaxations are explicitly deferred.
- Compiler correctness, source acceptance, and source diagnostics must not
  depend on optimization being enabled.
- Target-independent optimization belongs after semantic correctness has been
  established. Target-specific optimization remains behind the backend
  boundary.

The implemented pipeline lowers typed HIR to preliminary MIR, plans and
synthesizes static lifecycle work, runs the selected final-MIR pass schedule,
and then enters target legality and emission. `none` is the empty unoptimized
schedule and `default` runs the repeated local-simplification schedule ending
in whole-world reachability. The
authoritative current sequence is documented in
[Compiler Phases and Intermediate Representations](../compiler/PHASES_AND_IR.md#pipeline-contract).

## Assessment scale

Impact describes the optimization capability unlocked rather than promising a
particular benchmark result:

- **Very high:** removes a broad architectural ceiling or enables an entire
  optimization level.
- **High:** enables several important transformations or whole-program
  analyses.
- **Medium:** materially improves a narrower class of transformations.

Effort is a relative planning estimate that must be refined by a future
roadmap:

- **Medium:** likely two to four focused pull requests.
- **Large:** a staged change likely requiring several coordinated pull
  requests across representation, verification, tests, dumps, and
  documentation.
- **Extra large:** a new maintained compiler layer or a multi-milestone
  architectural program.
- **Large to extra large:** useful baseline results can arrive at large effort,
  while increasing precision remains open-ended.

## Summary

| Area | Limitation | Nature | Potential impact | Estimated effort | Recommended timing |
|---|---|---|---|---|---|
| Static-lifecycle optimization boundary | Resolved: exact verified baseline authority now permits monotone final-MIR realization | Implemented compiler proof and sealed phase-product contract | Very high architectural unlock delivered | Completed (large) | Foundation available |
| Dense index-coupled MIR identities | Resolved: private sparse transactions support coordinated deletion, replacement, CFG rewriting, import, and deterministic dense commit | Implemented editing and verification infrastructure | Very high architectural unlock delivered | Completed (large) | Foundation available |
| Block-local non-SSA values | Limits global scalar propagation, value numbering, code motion, and loop optimization | Deliberate initial representation with an eventual optimization ceiling | High for advanced portable optimization | Extra large | Defer until simpler MIR passes demonstrate the need |
| Proof provenance mixed with executable MIR | Resolved: mandatory normalization consumes path/logical proof and seals backend-ready final MIR | Implemented two-stage verifier, pass, inspection, reachability, and backend contract | High architectural unlock delivered | Completed (large) | Foundation available |
| Baseline low-level placement and emission | Checked placement gives every selected value a whole-callable stack home; [x86 address-mode formation](../archive/X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md) now removes eligible object-address homes | Deliberate bootstrap placement after completed bounded emission/address recovery | Very high remaining allocation ceiling | Extra-large allocation | AM07 selects LA06 from measured general value-home traffic |
| Reachability after machine lowering | Resolved: default final MIR removes unreachable executable bodies before target legality, frame planning, and instruction selection | Implemented target-independent whole-world analysis, sparse verification, retention, and selectable pass | High architectural and code-size unlock delivered | Completed (large) | Foundation available |
| Conservative alias, effect, and ownership knowledge | Prevents memory and ownership optimizations unless each pass proves safety independently | Analysis-infrastructure gap under intentionally permissive language semantics | High, with precision improving incrementally | Large to extra large | Build a conservative shared analysis after the first MIR passes |

The static-lifecycle, dense-identity rewriting, selectable-pipeline, local
simplification, checked-integer folding, whole-world reachability, and
proof-provenance normalization foundations are implemented. The pipeline
provides a typed static registry, profiles, deterministic schedule resolution,
a verified atomic multi-pass runner, scalar/checked simplification,
proof-aware and post-proof CFG cleanup, dead-pure elimination, and semantic
definition pruning. The adopted virtual-register backend provides the required
optimization boundary. Exact preservation, reachable data closure, and
entry/fallthrough encoding are implemented and archived. The accepted
[x86 address-mode formation](../archive/X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md) is
implemented and its [AM07 evidence](../../tests/measurements/low_level_compiler/address_mode_formation_am07_a6caf3e6/README.md)
passes the bounded LA05R checkpoint. Baseline placement remains the largest
generated-code ceiling: the scalar/call witness retains 2,406 selected values
and homes after all 1,072 eligible object accesses form. Register allocation is
now the selected owner.

## 1. Implemented static-lifecycle optimization boundary

### Implemented state

Static-lifecycle planning selects diagnostics and deterministic lifecycle order
from the exact active-field closure computed over verified, definition-complete
preliminary MIR. Inactive declarations remain checked, but do not enter the
lifecycle graph. Planning issues compact activation and baseline authority over
normalized lifecycle-root facts instead of retaining exact cross-phase graph
shape. Planned verification consumes draft
`PlannedMirProgram`, independently proves exact authority issuance, and returns
an opaque `VerifiedPlannedMirProgram`; synthesis accepts only that sealed
product.

Final ordinary-MIR and lifecycle-realization verification re-extracts effects
from the actual final program and enforces:

```text
effects(final MIR, lifecycle root)
    subset-of
baseline authority[lifecycle root]
```

Fact identity retains target field, access kind, root phase, and
lifecycle-owned status while excluding direct call-graph shape, spans, and
witnesses. Analysis evidence is planning-only; final executable MIR retains the
canonical lifecycle plan, structured coordinator, and immutable compact
authority.

`passes::verify_final_mir` is the central invalidation target and constructs a
read-only `VerifiedFinalMirProgram`. `BackendInput` accepts only this sealed
product, so no backend path can consume unchecked MIR or repeat
target-independent verification. The measured pipeline reports honest
verification executions around the selected dead-pure-definition-elimination
and whole-world-reachability transformations.

Future passes are classified by their lifecycle effect behavior. A pass proven
to preserve static accesses, reachability, lifecycle operations, and possible
callees may use a preserving API when one is justified. Effect removal,
target narrowing, inlining, and other call-graph or CFG reshaping invalidate the
seal and must return raw MIR to `verify_final_mir`. Test-only transformations
exercise removal, narrowing, and inlining-shaped rewriting through this same
checker before backend emission. Compile-fail public API tests prove that draft
planned MIR cannot enter synthesis and raw final MIR cannot construct backend
input.

The authoritative current contract is documented in
[Compiler Phases and Intermediate Representations](../compiler/PHASES_AND_IR.md#frozen-static-lifecycle-certificate-direction).
The rationale and implementation history are preserved in the
[frozen design proposal](../archive/STATIC_LIFECYCLE_CERTIFICATE_DESIGN_PROPOSAL.md)
and
[completed roadmap](../archive/STATIC_LIFECYCLE_CERTIFICATE_ROADMAP.md).
The later activation-set contract and delivery history are preserved in the
[reachability-gated design](../archive/REACHABILITY_GATED_STATIC_LIFECYCLE_DESIGN_PROPOSAL.md)
and
[completed roadmap](../archive/REACHABILITY_GATED_STATIC_LIFECYCLE_ROADMAP.md).

### Optimization possibilities enabled

- dead call and unreachable-block elimination;
- target-set narrowing and devirtualization;
- inlining and its subsequent cleanup;
- target-independent whole-program reachability pruning;
- removal of effect-free or no-longer-reachable function-value targets; and
- more aggressive CFG simplification without making lifecycle diagnostics
  optimization-dependent.

### Effort

**Completed (large).** Delivery included the proof representation, independent
issuance and realization checkers, canonical planned and coordinator schemas,
sealed public phase products, driver/reporting integration, malformed-product
coverage, transformed-shape tests, documentation, and full repository,
determinism, and MSRV validation.

## 2. Implemented dense callable-local MIR identity rewriting

### Implemented state

Callable-local `StorageId`, `ValueId`, and `BlockId` values contain vector
indices. Definitions look them up by indexing `storage`, `values`, and `blocks`,
and verification requires IDs to occupy their matching positions. Every
declared transient value must retain exactly one definition, and unreachable
blocks are still structurally verified. Committed MIR therefore retains its
compact, deterministic, directly indexed representation.

Transformations now open a private callable-owned sparse transaction with
stable slots, tombstones, and explicit block order. One exhaustive mapper owns
every storage, value, block, path-condition, and optional-guard occurrence in
instructions, terminators, places, callable headers, proof metadata, and static
publication attachments. Commit validates all retained references, compacts in
canonical order, returns complete typed maps and measured change counts, and
publishes no partial program on failure.

The supported crate-private facade provides typed lookup, allocation,
substitution, instruction rewriting, edge redirection, explicit deletion, and
cross-callable rehoming. Function, member, and static-initializer bodies use the
same atomic program coordinator. A pipeline-private capability exposes only
borrowed verified MIR and consumes its seal through that coordinator. The
runner immediately invokes central ordinary and static-lifecycle realization
verification for every changed result. Backends accept only the resealed
product, and structured failures stop without exposing raw or partial MIR. The
production pass sequence remains empty.

The authoritative implemented contract is documented in
[Compiler Phases and Intermediate Representations](../compiler/PHASES_AND_IR.md#dense-callable-local-mir-identity-rewriting).
The rationale and delivery history are preserved in the archived
[design proposal](../archive/DENSE_MIR_IDENTITY_REWRITING_DESIGN_PROPOSAL.md)
and
[completed roadmap](../archive/DENSE_MIR_IDENTITY_REWRITING_ROADMAP.md).

### Optimization possibilities unlocked

- dead definition and dead storage removal;
- copy propagation followed by actual copy deletion;
- branch folding, empty-block forwarding, and unreachable-block removal;
- callable inlining and specialization;
- removal of obsolete proof metadata; and
- deterministic optimized MIR dumps with compact rewritten identities.

### Effort

**Completed (large).** Delivery included exhaustive identity traversal, sparse
editing, deterministic dense commit, all-definition ownership transfer,
supported structural operations, cross-callable import, verified pipeline
invalidation and resealing, adversarial malformed coverage, corpus parity, and
independent-process determinism. The same exhaustive structural kernel now
also supplies immutable identity observation, allowing analyses such as the
value-use census to borrow dense or sparse MIR without callable snapshots.

## 3. Block-local non-SSA values

### Current constraint

MIR transient values are deliberately block-local. State crossing a control-flow
edge uses addressable storage rather than phi nodes or block parameters. This
keeps ownership, object places, cleanup, and initial lowering explicit, but it
also inserts storage boundaries between scalar computations in different
blocks.

Local constant folding and algebraic simplification remain straightforward.
Global scalar reasoning must instead analyze loads and stores, initialization,
aliasing, and path state.

### Nature and impact

This was a reasonable initial representation decision, not an immediate defect.
It becomes a ceiling for sparse conditional constant propagation, global value
numbering, common-subexpression elimination, loop-invariant code motion,
induction-variable simplification, and scalar promotion.

Whole-world compilation improves interprocedural knowledge but does not by
itself turn mutable storage into values. Single-threaded execution removes
concurrent interference, making promotion easier once ordinary aliasing and
calls have been accounted for.

### Available foundation and deferred direction

The completed
[proof-provenance normalization design](../archive/PROOF_PROVENANCE_NORMALIZATION_DESIGN_PROPOSAL.md)
and
[roadmap](../archive/PROOF_PROVENANCE_NORMALIZATION_ROADMAP.md) remove the
former single-seal constraint. Proof-rich and normalized final products are
distinct, every production pipeline crosses the mandatory boundary, and the
first post-proof CFG cleanup runs before final whole-world reachability.

Do not convert all MIR ownership and aggregate state to SSA. First implement
the useful transformations supported by current MIR. If measurements then show
that mutable scalar storage is the limiting factor, introduce either:

- scalar promotion and block parameters within MIR; or
- a normalized target-independent optimization IR with SSA scalar values and
  explicit places for addressable aggregates, aliases, ownership, and
  lifecycle operations.

Construction of the SSA form would use dominance frontiers or an equivalent
algorithm, with a verifier for dominance, phi/block-argument agreement, types,
and effect ordering. Lowering to the target backend need not reconstruct
source-shaped MIR provenance.

### Optimization possibilities unlocked

- sparse conditional constant propagation;
- global value numbering and common-subexpression elimination;
- scalar load/store promotion;
- stronger dead-code elimination;
- loop-invariant code motion and induction analysis; and
- cleaner inputs for inlining and target lowering.

### Effort

**Extra large.** This adds or substantially changes a maintained IR contract,
its verifier, dumps, analyses, lowering, and test fixtures. It should be driven
by demonstrated limitations in the initial MIR optimizer rather than treated
as prerequisite work.

## 4. Implemented proof-provenance normalization boundary

### Implemented state

Proof-rich MIR retains path conditions and structured logical-expression
records while the path-sensitive verifiers consume them. A mandatory one-way
normalizer then lowers condition reads to ordinary loads, reclassifies their
carrier storage, removes the consumed records atomically, and seals normalized
backend-ready final MIR with freshly computed reachability facts.

Pass descriptors and callbacks are stage typed. Proof-rich transformations
must preserve lowering provenance and rerun complete proof verification;
final-stage transformations consume only normalized seals and rerun normalized
verification plus reachability. Inspection, failures, metrics, dumps, and the
`none` profile expose the boundary explicitly without making normalization a
selectable pass.

### Nature and impact

The former awkward layering is no longer a permanent optimization constraint.
The default final-stage canary deletes blocks and transient values unreachable
from executable and permanent roots after proof consumption, then whole-world
retention can observe call sites removed with that CFG. Backend input cannot
observe proof-rich MIR.

The boundary deliberately does not normalize checked-operation, optional,
ownership, storage-lifetime, or lifecycle protocols. Those remain executable
semantic state and require candidate-specific proof before broader CFG or
storage transformations rewrite them.

### Implemented resolution

The archived
[design](../archive/PROOF_PROVENANCE_NORMALIZATION_DESIGN_PROPOSAL.md) and
[implementation roadmap](../archive/PROOF_PROVENANCE_NORMALIZATION_ROADMAP.md)
own the completed classification, transaction, seals, verifier split,
stage-aware pipeline, backend migration, and initial post-proof unreachable
cleanup. The storage-provenance limitation and its implemented resolution are
preserved in the archived
[follow-up discovery](../archive/PROOF_PROVENANCE_NORMALIZATION_DISCOVERIES.md).
The completed
[post-proof CFG canonicalization design](../archive/POST_PROOF_CFG_CANONICALIZATION_DESIGN_PROPOSAL.md)
and
[implementation roadmap](../archive/POST_PROOF_CFG_CANONICALIZATION_ROADMAP.md)
deliver the first reusable expansion of that final-stage capability:
independently selectable empty-block forwarding and basic-block merging with
permanent-root and verifier-significant protocol barriers, deterministic
composition and observation, and source-to-native equivalence coverage.

### Optimization possibilities unlocked

- branch folding across previously canonical checked shapes;
- block merging and jump threading;
- unreachable-region deletion;
- simplification of short-circuit and checked-operation CFG;
- loop canonicalization; and
- a smaller invariant surface for later optimization passes.

### Effort

**Completed (large).** A complete separate optimization IR would still move
toward extra-large effort and should be coordinated with, rather than
duplicated by, any later SSA work.

## 5. Baseline stack placement after checked low-level lowering

### Current constraint

The checked x86-64 backend now has shared LIR, selected target operations,
explicit CFG/value/resource facts, independent placement checking, frame
planning and physical verification. Baseline placement intentionally gives
selected values unique stack homes. The current ordering is specified in
[Backend input and legality](../compiler/BACKEND.md#input-and-legality-boundary).

The selected representation preserves the information needed for a future
allocator, but the current placement policy still creates repeated frame
traffic and larger frames. Local assembly cleanup alone cannot substitute for
allocating values to physical registers.

### Nature and impact

This is an intentional bootstrap placement policy. It is now the clearest hard ceiling
on generated scalar code and likely the largest eventual source of runtime
improvement. It is independent of the source program being single-threaded,
although single-threaded semantics simplify motion around ordinary memory. The
whole-world call graph can improve inlining and calling decisions, but register
allocation remains primarily callable-local target work.

### Resolution direction

The checked LIR and selected target representation provide the phase boundary.
The separate allocation workstream should add:

- liveness and live intervals or interference information over selected values;
- register allocation, coalescing, and spilling;
- stack homes only for addressable values and actual spills; and
- post-allocation peepholes and branch cleanup.

Runtime-trace updates, failure attribution, ABI constraints, ownership calls,
and hard-trap behavior should be represented as ordered pseudo-instructions or
explicit effects so target passes cannot move across them accidentally.

The accepted
[low-level compiler architecture proposal](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md)
develops this direction into separate design workstreams. It proposes explicit
LIR phases, shared structural contracts with target-specific instructions, and
early AArch64 review. Complete migration and consolidation use baseline stack
placement; register allocation follows through the same placement boundary.
Scalar-storage promotion and semantic MIR SSA remain separate follow-ups.
The first [phase architecture design](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_DESIGN_PROPOSAL.md)
freezes the shared lowering and target ownership contracts. Its
[archived roadmap](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_ROADMAP.md) records qualified
coverage, regressions and durable baseline inputs. The
[handoff](../archive/LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md#preparation-handoff-and-next-designs)
informs the accepted, frozen and promoted
[LIR model design](../archive/LOW_LEVEL_IR_MODEL_DESIGN_PROPOSAL.md).
The [model implementation roadmap](../archive/LOW_LEVEL_IR_MODEL_ROADMAP.md) is complete.
Checked lowered/selected models, independent verification and immutable
publication, inventories/receipts, consuming edits, snapshot-bound analyses and
deterministic inspection are delivered. The active
[migration handoff](../archive/LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md#common-model-readiness)
records executable-model evidence and retained-artifact removal obligations.
The [archived native target design](../archive/TARGET_SELECTION_PHYSICAL_REALIZATION_DESIGN_PROPOSAL.md)
and [completed roadmap](../archive/TARGET_SELECTION_PHYSICAL_REALIZATION_ROADMAP.md)
deliver concrete native selection, ABI handling, checked baseline placement,
symbolic frames, independently verified physical realization and a private
whole-program pipeline. The implemented
[complete lowering migration design](../archive/COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_DESIGN_PROPOSAL.md)
and [archived roadmap](../archive/COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_ROADMAP.md)
deliver full-language checked parity. Public readiness and foundation cost are
accepted through AD06R; production cutover and direct-backend retirement are
complete. Cumulative adoption review is complete; allocation is active
through the
frozen [LA06 design](REGISTER_ALLOCATION_DESIGN_PROPOSAL.md) and its
[implementation roadmap](REGISTER_ALLOCATION_ROADMAP.md). The accepted
baseline-placement costs transfer directly to that workstream rather than
claiming optimized native code.
### Optimization possibilities unlocked

- register allocation and copy coalescing;
- elimination of most transient stack traffic;
- target-aware instruction combining and addressing-mode selection;
- instruction scheduling;
- better call argument/result placement;
- spill-cost decisions informed by loops; and
- effective machine-level peepholes after allocation.

### Effort

**Extra large.** This is a new maintained backend layer with lowering,
verification, analyses, allocation, ABI integration, tracing integration,
dumps, and native tests. It likely offers the largest eventual runtime payoff,
but it should build on a stable target-independent optimization contract.

## 6. Implemented target-independent reachability

### Implemented state

The default final-MIR schedule now removes unreachable executable definitions
before backend legality, trace activation, frame planning, and instruction
selection. Dense semantic declarations and global identities remain stable;
central final verification independently requires a body for every reachable
internal target. The backend still retains only artifacts reachable from
exported machine symbols, as described in
[closed-world artifact retention](../compiler/BACKEND.md#assembly-emission-and-artifact-retention).

### Nature and impact

The former phase-placement debt is resolved for executable definitions.
Permanent whole-world compilation gives Skald a finite root and target set,
while single-threaded generated execution requires no concurrent source roots.
Later work may use the same analysis to narrow call-target sets or compact
semantic metadata.

### Implemented resolution

Target-independent reachability uses the monotone lifecycle certificate and
final invalidation boundary. Its root and dependency model conservatively
includes:

- the program entry and every contract-required exported artifact;
- static activation and shutdown work;
- exact callable addresses and indirect-call candidate sets;
- virtual and interface dispatch targets;
- copy, assignment, destruction, array, optional, and shared lifecycle work;
- static data and literal dependencies; and
- any opaque external boundary that can make a definition reachable.

Target-private artifact retention remains after lowering. It still owns
generated helpers, target symbols, trace metadata, panic messages, and data
that do not have target-independent identities.

The completed
[whole-world reachability design](../archive/TARGET_INDEPENDENT_WHOLE_WORLD_REACHABILITY_DESIGN_PROPOSAL.md)
develops this direction as reusable seal-bound dependency and reachability
infrastructure. Its first pruning client removes executable definitions while
preserving dense semantic declarations and global identities; later passes may
reuse the same possible-target and closure queries for devirtualization,
inlining, effect analysis, specialization, and metadata pruning.
Delivery is recorded by the completed
[whole-world reachability roadmap](../archive/TARGET_INDEPENDENT_WHOLE_WORLD_REACHABILITY_ROADMAP.md).

### Optimization possibilities unlocked

- whole-program dead-function and dead-method elimination;
- smaller dispatch and metadata inventories;
- reduced backend legality and layout work;
- fewer runtime-trace records and emitted symbols;
- stronger devirtualization after unused implementations disappear; and
- lower compilation time and output size.

### Effort

**Completed (large).** The graph traversal itself was moderate. The difficult
part was specifying complete roots across function values, dispatch, static
lifecycle, ownership, arrays, and generated operations, plus coordinating the
result with stable semantic declarations, sparse executable definition tables,
lifecycle certification, final verification, and backend planning.

## 7. Conservative alias, effect, and ownership knowledge

### Current constraint

Skald aliases are intentionally non-exclusive, and mutable access through
shared pointees is legal. A transformation may not assume that two mutable
parameters designate different places. Retains and releases are individually
unobservable, but changing their last-owner point can change observable
destructor timing.

Without shared analysis infrastructure, each pass must either treat calls and
mutable places as broad barriers or independently reconstruct the facts needed
to prove a narrower transformation safe.

### Whole-world and single-thread consequences

This area benefits especially from Skald's fixed execution model:

- no other source thread can mutate storage between two operations;
- aliases are call-scoped and cannot escape into stored program state;
- the complete set of direct, virtual, interface, and function-value targets
  is available for fixed-point analysis;
- every internal callable body is available unless it is an external
  declaration; and
- call sites may be specialized for their actual alias relationships even
  though the general callable must accept overlapping aliases.

An external call or otherwise opaque operation must remain a conservative
barrier according to its ABI contract. Parallelizing the compiler itself would
not change these source-program facts; parallel analyses would merely need
deterministic joins and publication.

### Nature and impact

The permissive alias rules and observable destruction are language semantics,
but the broad loss of optimization is primarily an analysis-infrastructure gap.
The compiler can prove non-aliasing, non-escape, non-mutation, or non-last-owner
facts at particular program points without changing the language.

### Resolution direction

Build a reusable, conservative whole-program analysis service in stages:

1. Represent abstract regions for local storage, statics, allocation sites,
   fields and projections, array backings, and unknown external memory.
2. Compute callable summaries for reads, writes, captures, allocation,
   ownership operations, possible destruction, failure, and call targets.
3. Propagate summaries to a fixed point over the complete call graph, expanding
   dynamic and indirect calls through their finite target sets.
4. Track flow-sensitive points-to and escape facts where profitable, widening
   conservatively at joins and recursive components.
5. Expose common queries such as `may_alias`, `may_read`, `may_write`,
   `may_escape`, `may_destroy`, and `owner_must_remain_live`.
6. Let the pipeline invalidate or recompute summaries explicitly when a pass
   changes calls, storage, or control flow.

Later precision can include context-sensitive call-site specialization and
runtime alias versioning, selecting an optimized path after an internal overlap
check while retaining the general overlapping-alias path. Neither technique
requires a source-visible address or exclusive-reference contract.

### Optimization possibilities unlocked

- load forwarding and redundant-load elimination;
- dead-store elimination through calls proven not to observe the destination;
- loop-invariant load motion;
- scalar replacement of eligible addressable state where required allocation,
  failure, and destruction behavior remains unchanged;
- call-site specialization for proven-distinct actual arguments;
- redundant anchor and retain/release elimination when last-owner timing is
  unchanged; and
- stronger inlining, devirtualization, and interprocedural constant
  propagation.

### Effort

**Large to extra large.** A conservative mod/ref summary and region model are a
large but bounded first milestone. Precise points-to, escape, context-sensitive
specialization, and ownership-count reasoning are independently valuable later
milestones rather than prerequisites for the first optimizer.

Escape analysis may identify shared allocations that could otherwise be placed
on the stack or eliminated. Performing that transformation when it removes a
required heap-allocation failure would change the current language contract, so
allocation elision is not included in this assessment.

## Recommended starting sequence

### Foundation

1. Settle the lifecycle proof relation for effect-removing transformations.
2. Introduce exhaustive MIR traversal, rewriting, and deterministic compaction.
3. Add the named pass registry, selection profiles, per-pass verification, and
   optimized MIR dumps around those contracts. This is implemented by the
   [selectable final-MIR optimization pipeline](../archive/SELECTABLE_FINAL_MIR_OPTIMIZATION_PIPELINE_ROADMAP.md).

These steps should be proven by one deliberately small transformation, such as
local constant folding or dead pure definition elimination. Building a large
pass manager without a safe rewrite and verification contract would not remove
the actual architectural constraints.

### Whole-world foundation and first broader optimization layer

4. The target-independent whole-world reachability design is implemented, with
   machine-artifact pruning retained as the final target safety net.
5. Extend the implemented dead-pure-definition elimination layer with
   conservative constant folding, algebraic simplification, copy propagation,
   and CFG cleanup in final MIR.

   The completed
   [local final-MIR simplification roadmap](../archive/LOCAL_FINAL_MIR_SIMPLIFICATION_ROADMAP.md)
   implements this layer from its
   [frozen design](../archive/LOCAL_FINAL_MIR_SIMPLIFICATION_DESIGN_PROPOSAL.md).
   Because Skald MIR has no copy rvalue, guarded atomic value forwarding lives
   inside algebraic simplification instead of an empty standalone copy pass.
   CFG cleanup is limited to ordinary branch folding and deletion of
   unreachable blocks not protected by proof or lifecycle metadata.

This layer offers the best balance of moderate-to-large effort, broad coverage,
and low semantic risk. It also creates measurements that can justify the later
architectural investments.

6. The proof-provenance normalization boundary and its
   [post-proof CFG canonicalization layer](../archive/POST_PROOF_CFG_CANONICALIZATION_ROADMAP.md)
   are implemented. Independently selectable empty-block forwarding and
   basic-block merging run before whole-world reachability.

7. The convergent callable-local constant work is implemented, including the
   proof-transition logical consumer. This completes the expected local
   constant-folding semantics before new operation families or broader memory
   reasoning are added.
8. Use the implemented normalization-stable path-activation provenance
   foundation before any final-stage storage mutation. It restores ordinary
   scalar-spill verification and gives later storage passes an exact semantic
   classification without retaining consumed proof identities. The role,
   verifier authority, rewrite barriers, ownership, documentation, byte-
   identical target/observation parity, and broad source/profile/malformed-
   input evidence are complete.
9. After the bounded CFG and convergent constant layers provide more evidence
   about remaining barriers, generalize callable effects and alias queries
   where conservative answers demonstrably block useful transformations.

### Larger performance investments

10. Implement the frozen
   [checked register-allocation design](REGISTER_ALLOCATION_DESIGN_PROPOSAL.md)
   through the active [roadmap](REGISTER_ALLOCATION_ROADMAP.md) and the adopted
   selected-LIR placement boundary. This is likely the
   largest eventual improvement because baseline placement
   still gives every selected value a stack home.
11. Introduce scalar SSA or a separate optimization IR only when global scalar
   and loop optimization benefits justify the extra maintained boundary.

The last two decisions should be coordinated around their data-flow boundary:
a target LIR should own target allocation concerns, while any later scalar SSA
layer should remain target independent and justify its additional maintained
representation with measured optimization value.

## Expected return on effort

The likely qualitative ranking is:

1. **Largest architectural unlock:** lifecycle-certificate relaxation plus the
   MIR rewrite boundary. These do not directly make programs faster, but nearly
   every safe final-MIR optimization depends on them.
2. **Best early delivered value:** earlier whole-world reachability followed by
   simple final-MIR passes. They improve code quality and size while exercising
   the complete framework at manageable risk.
3. **Largest eventual runtime impact:** a virtual-register backend with
   register allocation, because it removes the systematic stack traffic in the
   current bootstrap target.
4. **Largest advanced whole-world opportunity:** shared alias, effect, escape,
   and ownership analysis. Closed-world, single-threaded execution makes this
   substantially more tractable than in an open-world concurrent language.
5. **Most deferrable high-cost change:** SSA. It enables powerful global and
   loop transformations, but is unnecessary for validating the initial pass
   framework and basic MIR optimizer.

These rankings are architectural expectations, not benchmark results. A future
roadmap should establish representative compile-time, assembly-size, stack-use,
and native-runtime measurements before committing to the extra-large backend or
SSA programs.

## Dependencies and open design decisions

- The lifecycle certificate relation is resolved and available for
  effect-removing reachability, devirtualization, and later inlining.
- MIR rewriting covers callable-local reference-bearing operations and
  metadata; whole-definition retention deliberately adds a separate
  stable-identity program-level boundary.
- The boundary between metadata-aware proof-rich MIR and normalized final MIR
  is implemented. Broader CFG normalization and any SSA work must consume its
  stage contract rather than reintroduce a parallel proof-consumption path.
- Whole-program roots are frozen by the target-independent reachability design
  and must remain explicit as the roadmap moves retention ahead of the backend.
- The target LIR must retain explicit ABI, runtime-trace, failure, and ownership
  barriers before register allocation or instruction scheduling is implemented.
- Alias and effect analysis should preserve current permissive language
  semantics and infer facts at program points; source annotations and language
  restrictions are out of scope for this discovery record.
