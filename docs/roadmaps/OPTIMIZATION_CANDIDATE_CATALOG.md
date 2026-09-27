# Optimization Candidate Catalog

Status: living current-and-future optimization register. This document is
intentionally expected to gain, change, merge, and lose entries as
measurements, designs, roadmaps, implementation, and language decisions
change.

This catalog records implemented and plausible future Skald optimizations, the
representation or graph on which each belongs, its pipeline placement,
approximate implementation effort, potential value, and principal correctness
risks. It is not a roadmap, promise, priority queue, or authoritative
specification of implemented behavior.

The
[optimization architecture discoveries](OPTIMIZATION_ARCHITECTURE_DISCOVERIES.md)
remain authoritative for broad architectural constraints. Confirmed designs
and implementation roadmaps remain authoritative for work that has entered a
delivery sequence. This file is the lightweight inventory spanning observed
opportunities, reviewed designs, active delivery, and implemented
optimizations.

Every Skald compilation is whole-world and every resulting program is
single-threaded. Candidates may use those guarantees, but must still preserve
sequential mutation, permissive aliases, checked failure, allocation behavior,
observable destructor timing, static activation, diagnostics, and runtime
traces unless a separate language decision changes the relevant contract.

## How to maintain this catalog

### Entry lifecycle

Add a future entry when its likely owner and semantic boundary can be stated,
even if it still needs enabling architecture. Add an implemented entry when it
forms part of the baseline needed to understand placement or composition.
Keep the entry concise and link to a focused discovery, design, roadmap, or
living contract when detailed evidence exists.

Advance an entry's status when:

- a draft design first gives it a concrete semantic boundary;
- a frozen design or concrete roadmap commits to its delivery;
- implementation starts; or
- implementation and living documentation become authoritative.

Remove an entry only when it is rejected, superseded, merged into a better
entry, or determined not to be an optimization Skald intends to track.
Implemented entries remain as the compact baseline against which future work
is placed. They link to living or archived authoritative documentation rather
than duplicating its full contract.

When an entry is removed because of a durable rejection or language decision,
record that reasoning in the relevant design, discovery, or language contract
before removing the row. Git history owns incidental catalog chronology.

Entry identifiers are local handles for discussion. Gaps are expected and
identifiers must not appear in production code, tests, or living semantic
contracts.

### Status vocabulary

| Status | Meaning |
|---|---|
| **Implemented** | Current compiler behavior; the entry links to its authoritative living contract or completed delivery record |
| **In progress** | A concrete roadmap is actively being implemented |
| **Proposed** | A frozen design or concrete planned roadmap defines the optimization, but implementation is not complete |
| **Draft design** | An unfrozen design proposal gives the candidate a concrete boundary that may still change |
| **Follow-up** | Can be designed against implemented MIR or checked low-level architecture without a new prerequisite IR |
| **Foundation needed** | Valuable, but a named analysis or representation must land first |
| **Contract decision** | Sound implementation depends on a language or observable-runtime decision |
| **Research** | Placement or benefit remains uncertain enough to require measurement or prototyping |

### Effort vocabulary

| Effort | Typical scope |
|---|---|
| **Small** | One focused pass or local extension using existing analyses and rewriting |
| **Medium** | A pass plus shared support, verifier changes, or several semantic families |
| **Large** | Multiple compiler owners, a reusable analysis, or proof/lifecycle restructuring |
| **Extra large** | A new maintained IR layer or a broad interprocedural optimization system |

Potential value uses **low**, **medium**, **high**, or **very high** and names
the expected dimension: runtime, code size, compile time, or architecture.
These are hypotheses until measurements exist.

The completed
[local final-MIR redundancy measurement roadmap](../archive/LOCAL_MIR_REDUNDANCY_MEASUREMENT_ROADMAP.md)
compared the former narrow FMV-15 carrier-provenance candidate, FMV-02, and
FMV-03 without committing to implement any of them. Its
[frozen measurement contract](../archive/LOCAL_MIR_REDUNDANCY_MEASUREMENT_CONTRACT.md)
defines comparable opportunity accounting, reachability-adjusted checkpoints,
corpus ownership, and recommendation thresholds. The version-one
[measurement report](../archive/LOCAL_MIR_REDUNDANCY_MEASUREMENT_REPORT.md)
selects no candidate-specific optimization: none crossed the frozen breadth
and material-consumer threshold. The later frozen FMV-16 design deliberately promotes
a broader completeness and architecture goal; it does not reinterpret that
historical performance evidence.

## Current baseline and design boundary

The implemented local final-MIR simplification layer follows its
[frozen design](../archive/LOCAL_FINAL_MIR_SIMPLIFICATION_DESIGN_PROPOSAL.md)
and [completed roadmap](../archive/LOCAL_FINAL_MIR_SIMPLIFICATION_ROADMAP.md).
It owns conservative integer/boolean/binary64 constant folding, primitive
algebraic simplification with guarded value forwarding, ordinary constant
branch folding, and unprotected unreachable-block removal. Its concrete
entries appear below as **Implemented** and link to their authoritative living
contracts.

The implemented proof-provenance normalization boundary follows its archived
[design](../archive/PROOF_PROVENANCE_NORMALIZATION_DESIGN_PROPOSAL.md) and
[completed roadmap](../archive/PROOF_PROVENANCE_NORMALIZATION_ROADMAP.md).
It makes proof-rich and normalized final MIR distinct sealed products,
consumes path/logical proof under every profile, and provides the final-stage
CFG capability used by the first post-proof cleanup pass.

Production now continues from verified final MIR through shared lowered LIR,
x86 selected LIR, checked register allocation and placement, frame planning,
independently verified physical instructions, and artifact closure. The
[low-level contract](../compiler/LOW_LEVEL_IR.md),
[placement contract](../compiler/PLACEMENT_CHECKING.md), and
[register-allocation review](../archive/REGISTER_ALLOCATION_ROADMAP.md)
are the current baseline. General per-value stack homes are gone. Remaining
semantic storage, allocator edits/spills, ABI preservation, frame layout, and
instruction choices have distinct owners; future passes should measure the
relevant one rather than treating all stack traffic as an allocation failure.

## HIR and MIR-lowering boundary

HIR should not become a second general optimizer. It is the right owner only
when a transformation depends on resolved language constructs that final MIR
intentionally erases, or when it prevents unnecessary proof-heavy lowering
without changing diagnostics or evaluation.

| ID | Candidate | Placement | Status / effort | Potential value | Main pitfalls |
|---|---|---|---|---|---|
| HIR-03 | [Statically selected type tests and cast outcomes](../compiler/PHASES_AND_IR.md#mir) | During typed HIR-to-MIR lowering, after resolution has established exact type relations | Implemented / **Medium** | Medium runtime and avoids unnecessary checked CFG | Applies only to statically proven relations; dynamic tests, checked carriers, access views, and failure behavior remain explicit |
| HIR-01 | Compile-time evaluation of explicitly guaranteed pure language intrinsics | After type checking and overload resolution; before MIR lowering | Foundation needed / **Large** | Medium runtime and code size; medium compile-time reduction for generated MIR | Requires a stable intrinsic-purity and failure contract; must preserve diagnostics, evaluation order, allocation, and target-independent results |
| HIR-02 | Avoid constructing proof-heavy lowering for statically selected optional, cast, or pattern outcomes | After type relations and definite-state checks; before checked MIR diamonds are emitted | Research / **Medium to large** | Medium compile time and MIR size | HIR must retain enough exact path, cleanup, and ownership information; doing this before diagnostic owners run could change accepted programs or error ordering |

Primitive arithmetic should normally remain a final-MIR concern. Source- or
HIR-level folding would duplicate typed MIR semantics and risk making source
diagnostics optimization-dependent.

## Final-MIR local value graph

These candidates consume transient `ValueId` definitions and uses inside one
callable. Unless stated otherwise, they belong after final-MIR verification
and before CFG cleanup, dead-pure cleanup, and whole-world retention.

| ID | Candidate | Placement and ordering | Status / effort | Potential value | Main pitfalls |
|---|---|---|---|---|---|
| FMV-12 | [Dead-pure-definition elimination](../compiler/PHASES_AND_IR.md#selectable-final-mir-optimization-pipeline) | First pass in the current default final-MIR schedule; before whole-world retention | Implemented / **Medium** | Medium MIR/code-size reduction and cleanup foundation | Intentionally limited to unused non-failing scalar definitions; loads, calls, checked operations, ownership, and semantic queries remain |
| FMV-13 | [Primitive integer/boolean/binary64 constant folding](../compiler/PHASES_AND_IR.md#local-final-mir-simplification) | After an initial dead-pure cleanup; before algebraic simplification, and repeated afterward | Implemented; the assignment consumer uses convergent local facts ([delivery](../archive/CONVERGENT_LOCAL_CONSTANT_PROPAGATION_ROADMAP.md), [binary64 extension](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_ROADMAP.md)) / **Medium** | Medium runtime and code size; high enabling value for CFG cleanup | Exact wrapping/width and binary64-bit behavior, unsupported-operation barriers, stable spans/identities, and retained NaN-producing arithmetic; checked/logical structure remains under separate rewrite ownership |
| FMV-14 | [Primitive algebraic simplification with guarded value forwarding](../compiler/PHASES_AND_IR.md#local-final-mir-simplification) | After primitive constant folding; before repeated folding and dead-pure cleanup | Implemented / **Medium to large** | Medium runtime and code size | Every forwarded use must be an allowed ordinary role; operand evaluation, proof metadata, checked protocols, and floating identities are barriers |
| FMV-16 | [Convergent callable-local constant propagation](../archive/CONVERGENT_LOCAL_CONSTANT_PROPAGATION_DESIGN_PROPOSAL.md) | Proof-rich final MIR plus one narrow proof-consuming transition at mandatory normalization; shared by primitive, checked-integer, and constant-left logical consumers | Implemented; structural observers, checked-carrier certification, the convergent solver, all three production consumers, bounded algebraic/CFG views, atomic proof-transition composition, public selection, metrics, native evidence, and closure hardening are complete ([delivery](../archive/CONVERGENT_LOCAL_CONSTANT_PROPAGATION_ROADMAP.md)) / **Large** | Low demonstrated direct value in corpus version 1, but high semantic-completeness and enabling value for arbitrarily deep supported expressions and exact short-circuit selection | Conditional logical dependencies do not require a skipped RHS, selected failures/effects and independent pass selection are retained, and storage propagation remains limited to exhaustively certified protocol-owned private carriers |
| FMV-01 | Raw-bit primitive cast folding | After basic constant folding; before algebraic simplification | Implemented for exact `u64`/`f64` reinterpretation; [design](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_DESIGN_PROPOSAL.md), [roadmap](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_ROADMAP.md) / **Small** | Low to medium runtime and code size | Retains raw NaN payloads and result type exactly |
| FMV-02 | Redundant primitive cast and cast-chain elimination | After constant folding; before dead-pure cleanup | Integer-only algebra, arbitrary-length same-block analysis, guarded rewrite, and one default-profile occurrence implemented ([roadmap](../archive/INTEGER_CAST_CHAIN_CANONICALIZATION_ROADMAP.md)); broader primitive families remain follow-up; originally measured but not selected ([study result](../archive/LOCAL_MIR_REDUNDANCY_MEASUREMENT_REPORT.md#candidate-comparison)) / **Medium** | Low demonstrated value in corpus version 1; bounded optimizer-completeness value for dynamic integer chains; possible medium runtime and MIR-size value if broader evidence appears | Integer chains use exact width-aware composition; nonadjacent instructions and shared intermediates are supported, while boolean, floating, checked, raw-bit, cross-block, malformed, and cyclic provenance remain barriers |
| FMV-03 | Local common-subexpression elimination for non-failing primitive rvalues | After constant/algebraic simplification; before dead-pure cleanup | Follow-up; measured but not selected ([study result](../archive/LOCAL_MIR_REDUNDANCY_MEASUREMENT_REPORT.md#candidate-comparison)) / **Medium** | No demonstrated value for the exact local form in corpus version 1; broader CSE remains unmeasured | Restrict to exact same-block pure operations; source values must dominate; floating equivalence, spans, runtime traces, and checked operations need exclusions |
| FMV-04 | Wrapping-integer reassociation and constant aggregation | After primitive constant folding; before local CSE | Follow-up / **Medium** | Medium runtime, especially generated arithmetic | Reassociate only exact wrapping integer operations; do not move or suppress operand producers; exclude floating arithmetic and checked protocols |
| FMV-05 | Deterministic constant floating comparison | After an exact IEEE constant model; before branch folding | Implemented through the target-independent four-way comparison authority; [design](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_DESIGN_PROPOSAL.md), [roadmap](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_ROADMAP.md) / **Medium** | Low to medium runtime and CFG value | Preserves explicit NaN/unordered predicates, signed-zero equality, and separation from raw-bit identity |
| FMV-06 | Deterministic constant floating arithmetic | After an exact target-independent IEEE evaluator; before algebraic simplification | Implemented for non-NaN add/subtract/multiply/divide; [design](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_DESIGN_PROPOSAL.md), [roadmap](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_ROADMAP.md) / **Large** | Medium runtime and code size in numeric programs | Retains NaN-producing operations while preserving infinities, subnormals, signed zero, host independence, and compile-time cost |
| FMV-07 | Exact constant integer-to-floating conversion | With the IEEE evaluator; before floating arithmetic folding | Implemented for `i64`, `u64`, `u8`, and `bool`; [design](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_DESIGN_PROPOSAL.md), [roadmap](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_ROADMAP.md) / **Medium to large** | Low to medium runtime | Preserves source signedness and exact target bits without inheriting host or target quirks |
| FMV-08 | Stronger dead-definition elimination using callable effect facts | After effect summaries; repeated after inlining and CFG cleanup | Foundation needed / **Large** | High code size and medium runtime | Calls, queries, loads, allocation, failure, cleanup, destruction, and ownership cannot be classified by result use alone |
| FMV-09 | Scalar promotion of eligible local storage to transient values or block parameters | Before global scalar optimization; after alias and lifetime facts | Foundation needed / **Large to extra large** | Potential high runtime where semantic storage is hot; large architectural unlock, distinct from the completed register allocator | Mutable aliases, address-taken storage, initialization, joins, loops, storage epochs, proof records, and debug/runtime identity |
| FMV-10 | Sparse conditional constant propagation | On an SSA-capable MIR or normalized optimization IR; before CFG cleanup | Foundation needed / **Large** after SSA, **extra large** including it | High runtime and code size | Current values are block-local and cross-block state is storage; lattice must include executable edges, checked failure, and semantic barriers |
| FMV-11 | Global value numbering and global common-subexpression elimination | After scalar SSA/promotion and effect analysis; before loop passes | Foundation needed / **Large** after foundations | High runtime | Memory versions, calls, failure, dominance, floating semantics, ownership, and proof-bearing operations |

## Final-MIR checked-operation and control-flow graph

These candidates change `BlockId` edges or exact checked shapes. They belong
after scalar facts have exposed constant conditions and before dead-pure
cleanup and final whole-world retention. Broader candidates consume the
implemented normalized final-MIR boundary and may require deliberate expansion
of its narrow CFG capability.

| ID | Candidate | Placement and ordering | Status / effort | Potential value | Main pitfalls |
|---|---|---|---|---|---|
| FMC-16 | [Ordinary branch folding and unprotected unreachable-block cleanup](../compiler/PHASES_AND_IR.md#local-final-mir-simplification) | After repeated scalar simplification; before final dead-pure cleanup and whole-world retention | Implemented / **Large** | Medium runtime/code size and high proof of CFG-rewrite architecture | Dedicated checked terminators remain unchanged; body entry, static publication, lifecycle, and proof-metadata blocks are protected roots |
| FMC-17 | [Post-proof unreachable block/value elimination](../compiler/PHASES_AND_IR.md#proof-provenance-normalization-boundary) | Immediately after mandatory proof normalization; before whole-world reachability | Implemented ([delivery](../archive/PROOF_PROVENANCE_NORMALIZATION_ROADMAP.md)) / **Medium** | Medium MIR/code-size value and high validation value for the normalized boundary | Retains body entry, static-publication endpoints, lifecycle authority, checked failure reachable from executable edges, and every other permanent semantic root; storage deletion remains excluded |
| FMC-01 | [Constant integer division and remainder protocol folding](../compiler/PHASES_AND_IR.md#checked-integer-constant-protocol-simplification) | After primitive constant folding; before dead-pure and general CFG cleanup | Implemented ([driver](../compiler/DRIVER_AND_ARTIFACTS.md#final-mir-optimization-selection), [reporting](../compiler/REPORTING.md#checked-integer-constant-protocol-simplification-observation), [testing](../development/TESTING.md#checked-integer-constant-protocol-simplification-coverage), [delivery](../archive/CHECKED_INTEGER_CONSTANT_PROTOCOL_SIMPLIFICATION_ROADMAP.md)) / **Medium to large** | Medium runtime and code size | Exact Skald floor-division/divisor-sign remainder includes `i64::MIN / -1`; the pass atomically rewrites only fully constant successful verified diamonds and preserves spans and operand evaluation |
| FMC-02 | [Constant integer shift protocol folding](../compiler/PHASES_AND_IR.md#checked-integer-constant-protocol-simplification) | After primitive constant folding; before dead-pure and general CFG cleanup | Implemented ([driver](../compiler/DRIVER_AND_ARTIFACTS.md#final-mir-optimization-selection), [reporting](../compiler/REPORTING.md#checked-integer-constant-protocol-simplification-observation), [testing](../development/TESTING.md#checked-integer-constant-protocol-simplification-coverage), [delivery](../archive/CHECKED_INTEGER_CONSTANT_PROTOCOL_SIMPLIFICATION_ROADMAP.md)) / **Medium to large** | Medium runtime and code size | Exact wrapping/arithmetic/logical shift flavor, count width, and `u8` canonicalization are preserved while the verified shift-count diamond is rewritten atomically |
| FMC-03 | Eliminate an always-successful divisor or shift check when only the checked RHS is constant | After checked constant protocol folding; before instruction selection once an unchecked/proven operation representation exists | Foundation needed / **Large** | Medium to high runtime in guarded dynamic arithmetic | The operation remains dynamic, so MIR needs an accepted proof for an unchecked operation or a normalized post-proof representation; simply removing the terminator violates current verification |
| FMC-04 | [Fold constant checked `f64`-to-integer conversions](../compiler/PHASES_AND_IR.md#target-independent-binary64-evaluation) | After exact primitive and checked-integer folding; before repeated primitive/dead/CFG cleanup | Implemented ([driver](../compiler/DRIVER_AND_ARTIFACTS.md#final-mir-optimization-selection), [reporting](../compiler/REPORTING.md#checked-floating-to-integer-protocol-simplification-observation), [testing](../development/TESTING.md#checked-floating-to-integer-protocol-simplification-coverage), [design](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_DESIGN_PROPOSAL.md), [roadmap](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_ROADMAP.md)) / **Large** | Low to medium runtime and size | The pass atomically rewrites only fully proven successful `i64`/`u64`/`u8` diamonds, preserves source evaluation and result storage/lifetimes, and retains NaN, infinity, finite range failures, malformed, protected, and insufficiently proven protocols |
| FMC-05 | Simplify statically decidable checked casts and type tests missed by lowering | After whole-world type/dispatch facts; before CFG cleanup | Foundation needed / **Medium to large** | Medium runtime and code size | Dynamic class sets, access views, checked carriers, failure blocks, ownership, and complete-object provenance |
| FMC-06 | Simplify statically decidable optional presence and unwrap diamonds | After optional-state analysis; before CFG cleanup | Foundation needed / **Large** | Medium runtime and code size | Optional representation, guard counts, pinned mutation, payload lifetime, cleanup, and exact absence/overflow failure behavior |
| FMC-07 | [Delete obsolete path-condition and logical-expression proof records](../compiler/PHASES_AND_IR.md#proof-provenance-normalization-boundary) | In a mandatory normalization stage after their final semantic verifier; before post-proof CFG passes | Implemented and mandatory under every profile ([delivery](../archive/PROOF_PROVENANCE_NORMALIZATION_ROADMAP.md)) / **Large** | High architectural value; medium MIR/compile-time reduction | The implemented boundary uses a one-way proof-rich-to-final seal transition, exact carrier-load lowering, and a distinct normalized verifier |
| FMC-08 | [Empty-block forwarding](../compiler/PHASES_AND_IR.md#proof-provenance-normalization-boundary) | After post-proof unreachable deletion; before block merging | Implemented ([delivery](../archive/POST_PROOF_CFG_CANONICALIZATION_ROADMAP.md)) / **Medium** | Medium code size and compile time | Uses exact predecessor occurrences, transitive cycle-safe resolution, permanent-attachment and array-loop-body barriers, preserved incoming terminator roles/spans, and a narrow final-stage CFG capability |
| FMC-09 | [Basic-block merging](../compiler/PHASES_AND_IR.md#proof-provenance-normalization-boundary) | After proof normalization and empty-block forwarding; before whole-world reachability | Implemented ([delivery](../archive/POST_PROOF_CFG_CANONICALIZATION_ROADMAP.md)) / **Medium** | Medium code size and target input quality | Uses one total incoming goto edge, block-local value preservation, exact instruction/terminator order, permanent and verifier-significant protocol attachments, deterministic local convergence, and a narrow final-stage CFG capability |
| FMC-10 | Jump threading and branch-to-branch folding | After proof normalization and scalar propagation; before unreachable-region deletion | Foundation needed / **Large** | Medium to high runtime and code size | Path predicates, duplicated predecessors, cleanup/ownership joins, loop edges, and code-size growth |
| FMC-11 | [Constant-left short-circuit logical CFG simplification](../archive/CONVERGENT_LOCAL_CONSTANT_PROPAGATION_DESIGN_PROPOSAL.md) | At a narrow proof-consuming transition composed atomically with mandatory proof normalization; before final CFG cleanup | Implemented; exact planning, atomic transition composition, production registration, public selection, stable metrics, native evidence, and closure hardening are complete ([delivery](../archive/CONVERGENT_LOCAL_CONSTANT_PROPAGATION_ROADMAP.md)); broader identities remain follow-up / **Large** | Medium runtime and code size, plus high completeness value for boolean constant propagation | Preserves left evaluation; skips an unselected RHS without requiring purity; executes a selected RHS exactly once; retains selected failures/effects; avoids persistent logical provenance; keeps mandatory normalization profile-independent |
| FMC-13 | Loop canonicalization and natural-loop discovery | After proof normalization and preferably scalar promotion; before loop optimizations | Follow-up / **Large** | High architectural value | Irreducible CFG, array-generated loops, cleanup edges, failure exits, ownership joins, and stable loop identity |
| FMC-14 | Loop-invariant scalar code motion | After FMC-13 plus effect/alias facts; before induction simplification | Foundation needed / **Large** | High runtime in numeric and array code | Hoisting may change failure timing, destructor timing, loads through aliases, runtime traces, and zero-iteration behavior |
| FMC-15 | Induction-variable simplification and bounds-check reduction | After loop canonicalization, scalar SSA, and range analysis | Foundation needed / **Large to extra large** | High runtime for arrays and ranges | Wrapping induction, negative indices, array length mutation/aliasing, exact bounds failures, and proof of every loop exit |

## Final-MIR storage, alias, effect, and ownership graph

These candidates reason about `StorageId`, places, calls, ownership operations,
and observable lifecycle. Whole-world and single-threaded execution improve
precision, but do not themselves prove two aliases distinct or a load stable.

| ID | Candidate | Placement and ordering | Status / effort | Potential value | Main pitfalls |
|---|---|---|---|---|---|
| FMM-01 | Whole-program callable effect summaries | Seal-scoped analysis after reachability target resolution; before memory and call transformations | Foundation needed / **Large** | Very high architectural value | Must conservatively summarize reads, writes, capture, failure, allocation, ownership, destruction, external calls, recursion, and dynamic targets |
| FMM-02 | Abstract memory-region and `may_alias` queries | After basic effect summaries; consumed by memory optimizations | Foundation needed / **Large** | Very high architectural value | Local, static, field, array, allocation-site, shared-pointee, and unknown regions; projections and call-scoped aliases; deterministic widening |
| FMM-03 | Store-to-load forwarding | After FMM-01/FMM-02; before redundant-load elimination | Foundation needed / **Medium to large** | Potential high runtime and semantic-storage traffic reduction; general value homes have already been removed | Intervening aliases, calls, mutable shared pointees, initialization, type/view projections, and failure paths |
| FMM-04 | Redundant-load elimination | After region/effect facts; before local CSE | Foundation needed / **Medium to large** | Potential high runtime where repeated semantic loads remain after allocation | Same barriers as forwarding plus storage epochs and path joins |
| FMM-05 | Dead-store elimination | After region/effect and liveness facts; repeated after inlining | Foundation needed / **Large** | High runtime and code size | Stores may be observed through aliases, calls, cleanup, destructors, statics, I/O, failure paths, or later partial projections |
| FMM-06 | Loop-invariant load motion | After loop canonicalization and effect/alias facts | Foundation needed / **Large** | High runtime | Zero-trip loops, failure timing, calls, aliases, mutable shared pointees, array backing stability, and lifetime anchors |
| FMM-07 | Scalar replacement of eligible aggregates or addressable locals | After escape, alias, initialization, and lifecycle analysis | Foundation needed / **Large to extra large** | High runtime and enables SSA | Partial initialization, projections, address exposure, copying, destruction, optional payloads, arrays, and exact object identity |
| FMM-08 | Redundant shared retain/release pair elimination | After ownership and last-owner analysis; before backend lowering | Foundation needed / **Large** | Medium to high runtime | Individual count changes are hidden, but moving the last release changes destructor timing; overflow and static immortal owners must remain correct |
| FMM-09 | Anchor lifetime shortening and redundant anchor elimination | After view/escape/ownership analysis; before frame planning | Foundation needed / **Large** | Medium runtime and frame-size reduction | Checked views, shared/array backing, calls, cleanup order, failure exits, and last-owner timing |
| FMM-10 | Copy-to-move or copy-elision transformation | After exact source-death and ownership analysis; before cleanup simplification | Foundation needed / **Large** | High runtime for class/shared values | User copy operations may be observable, moved-from state is not a general language concept, and destructor/copy failure behavior must remain identical |
| FMM-11 | Stack allocation or complete elimination of non-escaping shared allocations | After escape and ownership analysis | Contract decision / **Extra large** | Potentially very high runtime | Removing heap allocation also removes language-observable allocation failure and may change object identity, destruction, runtime traces, and ABI expectations |
| FMM-12 | Runtime alias-versioned call-site specialization | After points-to/effect facts and cloning infrastructure; before inlining | Research / **Extra large** | High runtime where actual aliases are usually distinct | Requires a sound overlap check, two equivalent paths, code-size policy, cleanup duplication, and exact handling of projected/array ranges |
| FMM-13 | [Dead normalized condition-carrier storage cleanup](../compiler/PHASES_AND_IR.md#normalization-stable-path-activation-provenance) | After post-proof block/value elimination; before empty-block forwarding, merging, and backend frame planning | **Implemented / Medium to large** — one independently selectable default pass uses exact shared analysis and narrow final storage-deletion authority; the completed [delivery roadmap](../archive/DEAD_NORMALIZED_PATH_ACTIVATION_CLEANUP_ROADMAP.md) records its verification | Measured small direct value: corpus version one removes 3 storage homes, 3 unused values, and 12 protocol instructions; focused target evidence removes 16 frame bytes and 4 frame-memory references; medium architectural value as the first final-stage storage deletion | Targets only complete dead `NormalizedPathActivation` protocols; preserves store-source evaluation and rejects material loads, attachments, aliases, projections, authorization, calls, ownership, I/O, malformed shapes, and stale plans |

## Whole-world execution and call graph

These candidates consume the implemented target-independent reachability
graph and finite possible-target queries. They should generally run before the
last local simplification/CFG cleanup cycle and before the final
whole-world-retention occurrence.

| ID | Candidate | Placement and ordering | Status / effort | Potential value | Main pitfalls |
|---|---|---|---|---|---|
| WWE-12 | [Whole-world unreachable executable-definition elimination](../compiler/PHASES_AND_IR.md#target-independent-whole-world-reachability) | Final pass in the current default target-independent schedule; before backend legality and lowering | Implemented / **Large** | High code size and compile-time reduction; strong whole-world foundation | Roots and finite targets must include static lifecycle, dispatch, function values, copies, destruction, arrays, shared ownership, and external boundaries |
| WWE-01 | More precise reachable-type and dispatch-target analysis | After conservative reachability; before devirtualization | Foundation needed / **Large** | High runtime, code size, and enabling value | Object construction, static/shared storage, casts, external boundaries, recursion, and function-value targets require conservative closure |
| WWE-02 | Monomorphic virtual and interface call devirtualization | After WWE-01; before inlining and local simplification | Foundation needed / **Medium to large** | High runtime and enables inlining | Receiver adjustment, selected declarations, witness/family metadata, class initialization, visibility, and exact target availability |
| WWE-03 | Exact indirect function-value call resolution | After flow-sensitive function-value target analysis; before inlining | Foundation needed / **Large** | Medium to high runtime | Function values in storage, joins, arguments, returns, external calls, recursion, and exact signature/ABI identity |
| WWE-04 | Conservative callable inlining | After target resolution and effect summaries; before local scalar/CFG passes | Foundation needed / **Extra large** for the first robust implementation | Very high runtime and broad enabling value | Cross-callable identity import exists, but returns, storage, cleanup, ownership, failure spans, runtime traces, recursion, code-size policy, and static effects must compose |
| WWE-05 | Interprocedural constant propagation and constant-argument specialization | After precise target resolution; before or together with inlining | Foundation needed / **Large to extra large** | High runtime and code size | Cloning policy, recursive SCCs, function values, dynamic targets, diagnostics/traces, code growth, and storage/alias barriers |
| WWE-06 | Call-site specialization for exact dynamic class | After reachable-type analysis; before devirtualization/inlining | Foundation needed / **Large** | High runtime in polymorphic code | Must retain the general path where class is not proven exact and preserve receiver views and failure behavior |
| WWE-07 | Eliminate calls proven total and effect-free when their result is unused | After FMM-01; before dead-pure cleanup | Foundation needed / **Medium to large** | Medium to high runtime and code size | “Pure” must exclude failure, allocation, I/O, static effects, ownership, destruction, runtime trace effects, and opaque external work |
| WWE-08 | Internal dead-parameter and dead-result elimination | After whole-world target/signature analysis; before inlining or final lowering | Foundation needed / **Large** | Medium runtime, code size, and ABI simplification | Function-type identities, indirect calls, virtual/interface slots, external ABI, ownership modes, object-result destinations, and sparse global identities |
| WWE-09 | Recursive SCC specialization and bounded unrolling | After call-graph SCC and cost analysis | Research / **Large to extra large** | Medium runtime in small recursive kernels | Code explosion, termination assumptions, stack behavior, failure spans, cleanup, and runtime traces |
| WWE-10 | Identical internal callable body folding | After final target-independent optimization; before backend lowering | Research / **Large** | Medium code size and compile time | Function identity, callable addresses, runtime traces, panic locations, static ownership, dispatch metadata, and future equality/reflection semantics |
| WWE-11 | Prune or compact unused semantic declarations and global metadata | After final reachability retention; before backend metadata planning | Foundation needed / **Large to extra large** | High compile time and output size in large programs | Global IDs are deliberately stable and dense metadata cross-references types, classes, functions, dispatch, lifecycle, traces, and dumps |

## Static-lifecycle and static-dependency graph

The reachability-gated static-lifecycle contract already removes inactive
static fields from startup and shutdown. These candidates optimize retained
active statics or their dependency schedule.

| ID | Candidate | Placement and ordering | Status / effort | Potential value | Main pitfalls |
|---|---|---|---|---|---|
| SLD-05 | [Reachability-gated static activation and shutdown](../compiler/PHASES_AND_IR.md#reachability-gated-static-lifecycle) | After preliminary-MIR verification and dependency analysis; before lifecycle planning and final-MIR optimization | Implemented / **Large** | High startup/shutdown and code-size value for loaded but unused statics | Mandatory roots must reflect non-static entry reachability, function values, dispatch, ownership, generated lifecycle work, and exact reverse shutdown |
| SLD-01 | Propagate values from provably immutable initialized static scalar fields | After active-static selection and whole-program write analysis; before local MIR folding | Foundation needed / **Large** | Medium runtime and code size | Initialization order, reads during initialization, external calls, aliases, mutable shared pointees, shutdown, and preserving the static's required initialization effects |
| SLD-02 | Remove retained static initialization whose value and all effects are dead | After effect analysis and active-static reachability; before lifecycle realization is finalized | Foundation needed / **Large** | Medium startup time and code size | Constructor/call failure, allocation, I/O, mutation of other statics, ownership, cleanup, and shutdown obligations |
| SLD-03 | Compile-time materialization of active static initializers | After a deterministic constant-evaluation contract; before final MIR | Contract decision / **Extra large** | High startup reduction for eligible programs | Allocation failure, object identity, addresses, dynamic dispatch, destruction, runtime trace, host independence, and serialized representation |
| SLD-04 | Simplify initialization/shutdown coordinator CFG after active-field gating | After lifecycle realization and final-MIR constant/CFG passes; before backend lowering | Follow-up / **Medium** | Medium code size and compile time | Shutdown is a separate entry region; publication endpoints and exact reverse-destruction order are protected |

## Low-level value and control-flow graph

Production already has checked shared lowered LIR, x86 selected LIR, one
register allocator, independent placement checking, frame planning, and typed
physical realization. Target-independent semantic transformations still belong
in final MIR unless lower LIR introduces a measured new redundancy. The
selected x86 representation is the owner for x86 instruction forms; allocator
preferences and physical spills stay in placement, and concrete frame regions
stay in frame planning. A future AArch64 target should reuse the shared
semantic and placement contracts while owning its own instruction selection,
constraints, layout, and recipes.

The [adoption evidence](../../tests/measurements/low_level_compiler/register_allocation_ra11_87351860/README.md)
reports better instruction, move, frame-traffic, and maximum-frame counts in
all 22 compared configurations, with no general value homes. It also records
139 physical spill slots and 1,532 preservation slots across each full capture;
these totals identify costs to classify, not a proved hot-path opportunity.
The current [bounded backend investigation](BOUNDED_BACKEND_OPTIMIZATION_INVESTIGATION.md)
counts emitted candidate patterns and typed per-callable metrics on eight
maintained configurations. Its integer-immediate candidate was tested and
rejected by the frozen no-compensation rule despite static text savings. The
investigation also identifies a smaller true-successor fallthrough fix and
leaves copy/frame rewrites conditional on better attribution.
The [address-mode delivery](../archive/X86_ADDRESS_MODE_FORMATION_ROADMAP.md)
already forms the first object-address subset. The
[compact trace delivery](../archive/COMPACT_NATIVE_TRACE_EMISSION_ROADMAP.md)
recovers its focused 6/2/2 recipes. These are implemented baselines, not open
proposals.

| ID | Candidate | Placement and ordering | Status / effort | Potential value | Main pitfalls |
|---|---|---|---|---|---|
| TLI-01 | [Checked shared and selected LIR with verification](../compiler/LOW_LEVEL_IR.md) | After verified optimized final MIR; before allocation and physical realization | Implemented / **Extra large** | Architectural foundation; no independent speedup claim | Keep ABI, effects, failure, tracing, identity, CFG, and target ownership explicit |
| TLI-02 | [Checked register allocation with spilling](../compiler/PLACEMENT_CHECKING.md#production-register-allocation) | After target selection; before frame and physical realization | Implemented and cumulatively reviewed ([delivery](../archive/REGISTER_ALLOCATION_ROADMAP.md)) / **Extra large** | Demonstrated broad runtime, instruction, and frame-traffic recovery | Fixed ABI operands, calls, split ranges, spills, preservation, and independent placement verification remain binding |
| TLI-03 | Residual copy and fixed-constraint transfer reduction | Around x86 selection and allocation, using allocation movement metrics before any rewrite | Follow-up / **Medium to large**; same-location edits are already omitted, and current move totals need cause/hotness attribution | Potential medium runtime and code size where moves remain hot | Distinguish useful split/spill moves from avoidable copies; respect interference, ties, calls, flags, and ABI preservation; never bypass placement checking |
| TLI-04 | [Broader target instruction combining and addressing-mode formation](../archive/X86_ADDRESS_MODE_FORMATION_ROADMAP.md) | x86 selection before allocation, with exact selected and physical checks | Object-address subset implemented; numeric integer compare-to-branch fusion measured go ([evidence](../../tests/measurements/low_level_compiler/compare_branch_cb05_058bd48c/README.md)); [closing review](X86_INTEGER_COMPARE_BRANCH_FUSION_ROADMAP.md) remains / **Medium to large** | All eight measured binaries shrink in text; two stable loops improve; broader combining remains open | Memory/alias effects, flag lifetime, widths, immediate ranges, escaping addresses, and allocator constraints |
| TLI-05 | [x86 integer-immediate formation](../archive/X86_INTEGER_IMMEDIATE_FORMATION_DESIGN_PROPOSAL.md) and later strength reduction | x86 selection before allocation, for forms not already folded in final MIR | Measured no-go for all-site formation; [adoption evidence](../../tests/measurements/low_level_compiler/integer_immediate_xi06_49738332/README.md) / **Medium** for a new bounded design | Static physical count and text improved, but allocator transfers, spills, and frame bytes grew | A future proposal needs a pressure-aware boundary and its own gate; preserve wrapping, flags, checked failure, and operand order |
| TLI-06 | Machine CFG branch inversion, fallthrough and cold-block layout | Verified physical rendering for the adjacent true-successor case; target-selected CFG for broader layout | Narrow fallthrough implemented ([measurement](../../tests/measurements/low_level_compiler/true_successor_fallthrough_62ee8ba8/README.md)); broader layout follow-up / **Medium** | Six of eight matched binaries shrink in `.text`; runtime value still unknown | Preserve edge identity, trace/failure order, loop layout, deterministic labels, and branch encodings |
| TLI-07 | Instruction scheduling | After selection, coordinated with allocation | Research / **Large** | Potential medium runtime on measured latency-bound kernels | Needs a justified target latency model and exact memory, flags, calls, failure, and trace barriers; compile-time cost may dominate |
| TLI-08 | Semantic and preservation frame-slot compaction | After checked liveness/lifetime facts; before frame finalization | Physical spill-slot reuse is implemented; broader coloring needs a foundation / **Medium to large** | Potential medium frame-size and cache benefit; no automatic runtime gain | Never overlap address-taken or live semantic objects, ABI areas, trace records, or preservation with incompatible lifetimes/alignments |
| TLI-09 | Bounded redundant machine-operation cleanup | At a reviewed selected or physical boundary, before final verified emission | Research / **Medium** | Potential medium code size and runtime if repeated patterns are measured | No unverified text peephole; retain typed effects, flags, relocations, trace operations, and independent physical checking |
| TLI-10 | SIMD/vectorization of eligible array loops | After loop, alias, alignment, and target-feature analysis | Research / **Extra large** | Potentially very high numeric runtime | Array bounds/failure semantics, aliasing, tails, floating behavior, ownership, target features, and code-size policy |
| TLI-11 | Tail-call and sibling-call lowering | After call-target selection and frame/liveness planning | Contract decision / **Large** | Medium runtime and stack use | Cleanup/destruction, static shutdown, ABI compatibility, runtime and panic traces, and tail-recursive observability |
| TLI-12 | Pure lowered-LIR redundancy cleanup | Shared lower LIR before target selection, only where lowering creates redundancy absent from optimized MIR | Research / **Medium** | Potential medium code size/compile time and cross-target benefit | First measure unique lower-LIR opportunities; preserve exact effects, failure/trace sites, origins, block arguments, and independent verification |

## Final machine-artifact dependency graph

The backend already performs closed-world retention for target-generated
symbols and data. These candidates operate after semantic MIR identities have
been lowered and should remain target-private.

| ID | Candidate | Placement and ordering | Status / effort | Potential value | Main pitfalls |
|---|---|---|---|---|---|
| ART-05 | [Closed-world target artifact retention](../compiler/BACKEND.md#assembly-emission-and-artifact-retention) | After target lowering has introduced helpers, symbols, trace metadata, and data; immediately before final assembly publication | Implemented / **Medium** | High output-size safety net | Must retain every exported or transitively referenced target artifact, including dependencies with no target-independent MIR identity |
| ART-01 | Deduplicate identical immutable literal and metadata payloads | After target metadata construction; before symbol emission | Follow-up / **Medium** | Medium output size | Address identity, alignment, relocation kind, mutability, linkage, runtime trace identity, and deterministic canonical owner |
| ART-02 | Compact dispatch and witness tables after semantic reachability | After final MIR reachability and target layout; before emission | Foundation needed / **Large** | High output size and cache locality | Stable slots and ABI consumers, external visibility, class/type metadata, receiver adjustment, and conservative dynamic target support |
| ART-03 | Identical machine-code folding | After final machine optimization; before symbol publication | Research / **Large** | Medium output size | Symbol/address identity, runtime traces, panic locations, relocations, alignment, exported symbols, and future debugging/reflection |

Cold failure-block placement is covered by TLI-06 rather than a second artifact-layout pass.

## Cross-cutting architecture candidates

These are not optimization passes. They are representation or analysis
boundaries that unlock multiple catalog entries and should receive their own
design proposals before implementation.

| Candidate | Primary consumers | Effort | Expected leverage | Main decision |
|---|---|---|---|---|
| [Proof-provenance classification and post-proof normalization](../compiler/PHASES_AND_IR.md#proof-provenance-normalization-boundary) | FMC-03 through FMC-15; some inlining | **Completed (large)** | High | Implemented: consume path/logical proof after full verification, retain executable carriers, and seal a distinct normalized product ([design](../archive/PROOF_PROVENANCE_NORMALIZATION_DESIGN_PROPOSAL.md)) |
| [Normalization-stable path-activation provenance](../archive/NORMALIZATION_STABLE_PATH_ACTIVATION_PROVENANCE_DESIGN_PROPOSAL.md) | FMM-13 and future final-stage storage transformations | **Completed (medium)** — stable role, narrow verifier authority, consumer classification, final-CFG mutation barrier, target/observation parity, source/profile/malformed evidence, ownership, and documentation are complete in the [archived roadmap](../archive/NORMALIZATION_STABLE_PATH_ACTIVATION_PROVENANCE_ROADMAP.md) | Medium now; high before storage mutation | Implemented one final-only activation storage kind and restored normalized checking for ordinary scalar spills without retaining consumed path identities |
| Conservative whole-program effect summaries | FMV-08, FMM-03 through FMM-12, WWE-04/WWE-07, SLD-01/SLD-02 | **Large** | Very high | What regions and observable effects form the first sound summary lattice? |
| Points-to, alias, escape, and ownership analysis | Memory, loop, specialization, allocation, retain/release candidates | **Large to extra large** | Very high | How much flow/context sensitivity is justified, and how are recursive/dynamic targets widened deterministically? |
| Scalar SSA or normalized optimization IR | FMV-09 through FMV-11 and advanced loops | **Extra large** | High | Extend MIR with block parameters or maintain a separate optimizer-facing scalar IR? |
| [Checked shared/selected LIR and allocation boundary](../compiler/LOW_LEVEL_IR.md) | TLI-03 through TLI-12 | **Completed (extra large)** | High | Implemented: shared semantics, target-owned selection, checked allocation/placement, frame and physical receipts; future target recipes remain target-owned |
| [Deterministic target-independent IEEE evaluator](../archive/TARGET_INDEPENDENT_BINARY64_EVALUATION_ROADMAP.md) | FMV-05 through FMV-07 and FMC-04 | **Completed (large)** | Medium | Implemented exact constant evaluation with explicit NaN and conversion boundaries |

## Suggested evaluation order

This is a decision order, not a delivery roadmap or a promise of speedup. Use
the retained allocation evidence as history, then capture a current
post-allocation baseline for representative numeric, array, object/call,
trace-enabled/omitted, and large compile workloads. Record native time,
instructions, text, frame bytes, allocator edits/spills/preservation, and
compile time/RSS. Prefer a candidate only when its own cost appears materially
in that evidence.

1. **Next bounded target work:** the all-site integer-immediate experiment
   (TLI-05) failed its frozen no-compensation rule. A narrower design needs
   new allocator-cost evidence. The narrow verified branch-rendering improvement
   (TLI-06) is implemented; broader layout still needs separate evidence.
   The [numeric integer compare-to-branch experiment](../../tests/measurements/low_level_compiler/compare_branch_cb05_058bd48c/README.md)
   passes its paired TLI-04 adoption gate; its [roadmap](X86_INTEGER_COMPARE_BRANCH_FUSION_ROADMAP.md)
   still needs cumulative closure. Broader combining needs separate evidence.
   Reassess transfer reduction (TLI-03) and frame coloring (TLI-08) only after cause, lifetime, and hotness
   measurements identify avoidable cost.
2. **Next broad semantic opportunity:** design conservative whole-program
   effect summaries and alias regions (FMM-01/02), then test store-to-load
   forwarding and redundant semantic-load elimination (FMM-03/04). Register
   allocation cannot remove loads and stores required by MIR storage semantics.
   Separately, measure virtual/interface call frequency before promoting
   reachable-type precision and devirtualization (WWE-01/02).
3. **Defer expensive speculative layers:** general inlining, scheduling,
   vectorization, broad physical peepholes, and scalar SSA need workload
   evidence and their own correctness/ownership design. Lower-LIR cleanup
   (TLI-12) is justified only by redundancy introduced after final MIR; do not
   duplicate existing MIR passes. The
   [earlier local-MIR redundancy study](../archive/LOCAL_MIR_REDUNDANCY_MEASUREMENT_REPORT.md#decision)
   did not establish a broad CSE payoff, and the implemented integer cast
   canonicalization does not change that conclusion.

Update this order when new measurements identify a different dominant cost.
