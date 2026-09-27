# Debugging the Compiler

Status: authoritative for compiler inspection workflows. Phase contracts and
MIR invariants belong to [Phases and IR](../compiler/PHASES_AND_IR.md); target
behavior belongs to the [Backend and Target Contract](../compiler/BACKEND.md).
The frozen operational-observation design belongs to
[Structured Compiler Reporting](../compiler/REPORTING.md). Its typed model and
renderer, observed library compilation APIs, and CLI selection are implemented.

## Inspect the nearest phase product

Start at the earliest incorrect product and move one boundary at a time.

| Product | Public renderer or command | Primary owner |
|---|---|---|
| Tokens | `lexer::dump_tokens` | lexer |
| Source AST | `syntax::dump_ast` | parser |
| Reachable module graph | `module::dump_module_graph` | entry selection and module loader |
| Resolved program | `resolve::dump_resolved` | resolver and stable identities |
| Typed HIR | `hir::dump_hir` | type checker and semantic operation selection |
| Preliminary MIR | `mir::dump_preliminary_mir` | unplanned static initializer bodies and publication boundaries |
| Static effects | `passes::static_lifecycle::dump_static_effects` | closed-world static access summaries and call/lifecycle witnesses |
| Static activation | driver `CompilationInspectors` with `StaticActivationInspector::activation_dump` | exact preliminary execution/field closure, triggers, witnesses, target counts, and lifecycle order |
| Planned MIR | `passes::static_lifecycle::dump_planned_mir` | static activation/destruction regions and selected lifecycle certificates |
| MIR | `mir::dump_mir` | target-independent lowering, storage, control flow, and cleanup |
| Whole-world reachability | checkpoint `reachability_dump` | roots, execution dependencies, retained targets, and witnesses for verified final MIR |
| Scalar-spill redundancy | `passes::analyze_proof_scalar_spill_provenance` on a proof-rich checkpoint; `analyze_scalar_spill_provenance` on normalized final MIR | direct and chained constant provenance, blockers, consumers, and one-step downstream unlocks without rewriting |
| Primitive-cast redundancy | `passes::analyze_proof_redundant_primitive_casts` on a proof-rich checkpoint; `analyze_redundant_primitive_casts` on normalized final MIR | exact cast shapes, safe complete-domain compositions, excluded checked protocols, consumers, and blockers without rewriting |
| Local primitive CSE | `passes::analyze_proof_local_primitive_common_subexpressions` on a proof-rich checkpoint; `analyze_local_primitive_common_subexpressions` on normalized final MIR; repository workflow in [Local final-MIR redundancy measurement](MIR_REDUNDANCY_MEASUREMENT.md) | exact same-block integer/boolean repetitions or reproducible whole-corpus aggregation without rewriting |
| Dead normalized path activations | `passes::analyze_dead_normalized_path_activations` on normalized final MIR; repository workflow in [Local final-MIR redundancy measurement](MIR_REDUNDANCY_MEASUREMENT.md) | exact removable carrier protocols, owned declarations/instructions/load results, blockers, and conservative removal bounds without rewriting |
| Diagnostics | `diagnostics::render_diagnostics` | diagnostic model, wording, spans, and source lookup |
| GNU assembly in Intel syntax | `backend::emit_assembly`, or `skac --emit asm` | selected backend |

The production low-level pipeline also exposes requested lowered, selected, allocation,
placement, frame and physical checkpoints through the request-local driver
inspection service. See [low-level inspection](../compiler/LOW_LEVEL_IR.md#immutable-inspection-and-text-dumps).
Their headers distinguish verified checkpoints from unverified construction
drafts. Inventory dumps report completion and dependencies without
reconstructing released bodies. Select only the needed streams; an inspection
writer failure stops compilation before assembly publication.

Stable low-level labels are `lowered-callable`, `lowered-program`,
`selected-callable`, `selected-program`, `allocation`, `placement`, `frame`, and `physical`.
Use `CompilationInspectors::with_low_level` with a
`LowLevelInspectionSelection` built from the stage needed; there is no CLI
low-level dump switch. For a native mismatch, compare the first incorrect
verified checkpoint before reading the final assembly. Request-local phase
reports can locate a planning, lowering, selection, allocation, placement, frame,
realization or closure failure without granting the observer edit authority.

The phase renderers are repository-internal Rust APIs. There are no CLI modes
for token, AST, resolved, HIR, preliminary MIR, static-effect, or MIR dumps.
Their text is a deterministic
debugging and regression format, not a stable interchange format.

`diagnostics::render_diagnostics` preserves diagnostic order and separates
entries with one blank line. Batch rendering and the CLI's severity-filtered
presentation append directly into one output buffer; single-diagnostic callers
can use `diagnostics::render_diagnostic` with the same byte-stable format.

The request-local `CompilationInspectors` service exposes the focused result after
preliminary MIR and planned-MIR verification. Its `activation_dump` shows
declared, active, and inactive fields; canonical first triggers and witnesses;
coupled execution/static edges; conservative target counts; and the resulting
activation and reverse-shutdown order. The ordinary compile paths construct no
checkpoint or dump. Use an observed-inspected driver adapter with a
`NoopObserver` when only activation inspection is needed. Add a
`MirPipelineInspector` to the same service when both lifecycle planning and
MIR checkpoints are needed in one compilation. Match its `ProofRich` and
`Final` variants before selecting the corresponding verified product; only
the final view provides `reachability_dump`. The pipeline return remains the
normalized `VerifiedFinalMirProgram`.

For a missing or unexpected field lifetime, take the shortest path through the
products:

1. Find the exact source field and access span in preliminary MIR and the
   activation dump's field entry.
2. Follow that entry's canonical trigger and `Via` witness back to the selected
   entry, checking conservative call or lifecycle targets along the way.
3. Confirm the same `StaticFieldId` appears in the planned activation
   certificate and coordinator activation order; shutdown must be its exact
   reverse position.
4. At the final-MIR checkpoint, use `reachability_dump` to confirm the active
   storage and coordinator obligations remain execution-reachable.
5. Inspect backend static-planning observations or assembly for the private
   slot, then use a native golden/runtime trace for startup, use, and shutdown
   behavior.

Use `skac -v` for phase progress, `skac -vv` for timings and phase-owned
statistics, and `skac -vvv` for discovery/final module parse records. The
explicit equivalents are `--report-level phases|details|trace`; operational
text goes to stderr. Use `--diagnostic-level error` to hide warnings during a
focused investigation without deleting them from the compilation report.

Use `driver::compile_request_to_assembly_observed` or
`driver::compile_source_to_assembly_observed` with a `RecordingObserver` to
inspect request progress, phase outcomes, and elapsed durations as typed data.
At `Details`, finish events also expose deterministic phase-owned metrics. At
`Trace`, request compilation identifies every discovery and final parser
execution by canonical logical module path. The CLI additionally observes host
linking, atomic artifact publication, artifact notices, and a separate driver
total. Reports do not replace deterministic dumps or structured source
diagnostics.

Use the corresponding `*_observed_inspected` adapter with a
`CompilationInspectors` service containing a `StaticActivationInspector` for
the detailed activation checkpoint. This is
separate from report detail: neither `-vv` nor `trace` embeds witnesses in
events, and the compiler has no CLI activation-dump destination.

Use `--mir-optimization none` to inspect the complete normalized reference
final MIR. Disable `post-proof-unreachable-block-elimination` to retain
proof-only dead CFG after normalization; uses in that CFG may conservatively
keep normalized activation carriers live. Disable
`dead-normalized-path-activation-cleanup` to retain removable activation
protocols while still deleting unreachable blocks and running later CFG
canonicalization. Disable
`post-proof-empty-block-forwarding` to preserve empty goto chains while still
running unreachable-block elimination and activation cleanup. Disable
`post-proof-basic-block-merging` to retain linear goto boundaries after
forwarding, or disable
`whole-world-reachability` to keep the post-proof CFG passes while retaining
every executable definition. The request-local MIR pipeline
inspector can compare `proof-rich-input`, stage-qualified after-pass,
`after-proof-normalization`, and `final` verified products. Match the closed
checkpoint view before selecting a seal; final checkpoints provide the
deterministic reachability dump separately from report events and ordinary MIR
text.

When hand-built or future lowered MIR uses path-dependent state, the MIR dump
prints a `PathConditions` table before the block list. Each row identifies the
condition, optional parent, canonical activation storage, active and inactive
predecessors, and exact merge. A `path-condition` rvalue names both the
condition and activation storage. This makes an explicitly represented join
distinguishable from an ordinary join whose lifetime states disagree.

At a conditional full-expression boundary, follow each `path-condition`
value into its ordinary `branch`. The true successor contains the selected
cleanup or `storage-dead`, the false successor bypasses it, and both jump to a
small local merge before later cleanup continues. Nested cleanup tests parents
before children. After reverse cleanup and storage death have made every
alternative compatible, child activation storage ends inside its active
parent and root activation storage ends last. Assembly contains the same
ordinary loads, tests, branches, cleanup calls, and jumps; there is no runtime
conditional-cleanup operation.

Exact dump tests live with each phase. A focused search is usually enough:

```text
cargo test --locked -p skald-compiler token_dump
cargo test --locked -p skald-compiler ast_dump
cargo test --locked -p skald-compiler identities_and_dump_follow_canonical_module_order
cargo test --locked -p skald-compiler resolved_dump
cargo test --locked -p skald-compiler hir_dump
cargo test --locked -p skald-compiler mir_dump
cargo test --locked -p skald-compiler passes::static_lifecycle
cargo test --locked -p skald-compiler specialization
cargo test --locked -p skald-compiler low_level_inspection
cargo test --locked -p skald-compiler production_adoption
cargo test --locked -p skald-compiler --test pipeline_determinism generic_module_phase_products
```

These tests normally assert rather than print. While investigating, call the
public renderer from a nearby test, print with `eprintln!`, and add
`-- --nocapture`. Keep the final regression as an exact or focused structural
assertion and remove temporary output.

For a difference that appears only between compiler processes, select the
cross-process registry by semantic leaf name. The suite keeps generators in
private responsibility modules, so these root filters remain stable when its
internal layout changes:

```text
cargo test --locked -p skald-compiler --test pipeline_determinism primitive_cast
cargo test --locked -p skald-compiler --test pipeline_determinism eager_boolean
cargo test --locked -p skald-compiler --test pipeline_determinism io_
cargo test --locked -p skald-compiler --test pipeline_determinism mir_pipeline_checkpoints
```

Each selected parent launches two independent child processes. String, I/O,
module, generic, range, and iteration permutation cases also vary source or
provider order. Compare the first divergent phase product before following the
difference into later MIR or assembly.

## Follow the pipeline

The intentional public phase paths are exercised by
[`public_api.rs`](../../crates/skald-compiler/tests/public_api.rs). For a source
failure, inspect lexing, parsing, resolution, and type checking in that order;
later products are not created after diagnostics from an earlier source phase.
For successful typed HIR, inspect MIR before assembly so semantic lowering and
target realization remain distinguishable.

For a suspected frontend abort, stack overflow, or nontermination, keep the
reproducer outside the compiler process and use the bounded integration owner:

```text
cargo test --locked -p skald-compiler --test expression_depth_robustness
cargo test --locked -p skald-compiler --test test_plumbing
```

For generic classes, inspect the products in this order: AST parameter and
application structure; resolved `ClassTemplates` and `TemplateSemantics`;
`GenericSpecializations` keys, transitions, origins, and recursion paths;
generated `ClassDeclarations`/`ClassDefinitions`; typed HIR; then preliminary,
planned, and final MIR. In a module graph, source-facing specialization names
use canonical module paths, so `model::Cache<model::Item>` should remain the
same across selective imports, aliases, provider-root spellings, and process
runs. Numeric IDs remain beside those names wherever identity relationships
matter.

Explicit closed-application discovery observes the shared source-order syntax
walk, while the specialization request owner retains template pruning, lookup,
type closing, diagnostics, provenance, and identity allocation. When a request
is missing or reordered, compare the opaque type-event contract with the
request-owner regressions before following the generated declaration:

```text
cargo test --locked -p skald-compiler syntax::walk
cargo test --locked -p skald-compiler specialization::requests::tests
```

For generic interfaces, first inspect `Interface` AST nodes for
`TypeParameters` and `WhereClause`, then inspect resolved
`ModuleDeclarations`, `InterfaceTemplates`, `InterfaceTemplateSemantics`, and
`GenericInterfaceApplications`. These expose stable template and requirement
identities, owner-correct parameters, structural claims and bounds, deduplicated
closed requests, every ordered source origin, generated ordinary `Interface`
declarations, and template-to-closed requirement mappings. Selective and
qualified imports retain the same `InterfaceTemplateId`. A complete successful
application receives an ordinary `InterfaceId`. Inspect resolved class
`Implements` entries and HIR `Conformances` to follow each exact claim through
its requirement-to-method mappings. For bound calls, compare template
`Selection bound-member` entries with generated `ClosedBoundSelection` entries
and the resulting resolved or HIR `InterfaceCall` identity.

Use the focused generic-interface inspection commands to keep the failure at
its owning boundary:

```text
cargo test --locked -p skald-compiler generic_interface
cargo test --locked -p skald-compiler --test pipeline_determinism generic_interface
make golden-filter GOLDEN_FILTER='generic_interfaces/**'
```

The pipeline-determinism test renders tokens and AST for the cached-failure
case and renders the module graph, resolved program, HIR, preliminary/planned/
final MIR, assembly, and runtime trace metadata for a successful mixed generic
class/interface graph. It permutes source discovery and provider-root order in
separate compiler processes. If those products differ, compare the first
divergent phase before inspecting later text. Exact diagnostic goldens pin one
primary application span plus template, requirement, candidate, or nested
obligation context; repeated requests for a failed closed key must extend that
single diagnostic rather than emit another primary cause.

For the implemented explicit-range foundation, inspect resolved output for one
`RangeLanguageItem` containing the exact successor and range-template slots,
plus three `PrimitiveSuccessorEvidence` rows. A specialized
class bound call should show either a `ClosedBoundSelection` class witness or
an `AddOneU8`, `AddOneU64`, or `AddOneI64` primitive intrinsic. The latter must
already be an ordinary `Add*` expression in typed HIR; no successor operation
may reach MIR or the backend. Explicit ranges should appear as ordinary closed
`Range<T>` classes, construction, `Iterable<T, T>` calls, optional results,
and general `ForIn` control flow.

For implemented direct `for (item in lower .. upper)`, follow the
`ForIn`/`RangeSource` syntax node to its exact structural resolved range
source, initializer, ordering, successor, iterable, endpoint provenance, and
primitive-intrinsic or class-witness identities. Ordinary resolved and HIR
constructions carry no concise-range classification. Explicit stored ranges and direct
class ranges retain ordinary construction, interface calls, and
optional-result flow. An eligible direct primitive source prints a
`PrimitiveRange` `HirForIn` plan followed by `RangeLoopEvidence`; a `Protocol`
plan identifies every ordinary boundary. MIR and assembly never look up a
range by name or contain a range-specific runtime operation: the fused plan is visible only as
`range-current`/`range-end` scalar storage, comparison, increment, and cyclic
control flow.

For bracket syntax, first distinguish an intrinsic array receiver from a
class or interface receiver. The AST always prints `BracketProjection` and
retains index/slice shape, omitted bounds, punctuation, and ordinary versus
shared-arrow spelling. A true array remains an array projection after
resolution. An eligible class or interface bracket must instead print a
canonical `MethodCall` or `InterfaceCall`; HIR and MIR continue to print only
that ordinary direct, virtual, or witness target and must contain no structural
node or protocol string. For failures, start with `RES049` for missing or
malformed protocols, `RES031` for privacy, `RES021` for raw shared brackets,
`TYP018` for mutable calls through read-only receivers, and ordinary call
argument diagnostics after selection.

`RES037` through `RES046` normally identify a template-definition or direct
application error. `RES047` reports an expanding recursive application, and
`RES048` reports a failed bound or inferred contextual requirement. For
`RES048`, start at the primary application, follow the requirement-origin
secondary label into the generic class, then follow any field/base lifecycle
path. Repeated uses of the same failed closed key appear as secondary labels
on one diagnostic. A valid application continues through the public MIR and
backend path; an unexpected later-phase failure should be debugged as an
ordinary closed class/type identity or lifecycle problem.

For `std::error::panic`, the AST dump prints `IntrinsicFunction` and the
resolved dump prints `intrinsic Panic` beside its stable `FunctionId`.
Direct, selective, renamed-selective, aliased-module, and qualified uses must
all select that same ID. An unused declaration may appear as intrinsic
metadata in HIR and MIR without a definition or external link. An attempted
call statement should appear as `Panic` in HIR and `panic` in MIR, never as an
ordinary intrinsic call. `TYP041` indicates an invalid expression-position
use. Native assembly extracts the verified descriptor slice and calls
`ska_rt_panic` once.

For primitive comparisons, AST and resolved dumps retain the source predicate,
HIR records the exact integer or boolean operand kind, and MIR prints an
operation such as `lt.u64` or `eq.bool` with a `bool` result. Prefix logical
negation remains `LogicalNot` until type checking selects `LogicalNotBool`;
MIR prints `not.bool`. Signed versus unsigned target conditions first appear
in backend selection. For `(T) source` primitive casts, HIR and MIR record both
source and target types; pure MIR prints forms such as `cast.u64.i64`. A
checked `f64`-to-integer cast instead prints
`primitive-cast-range-check f64.T`, a success-only `checked-cast.f64.T`, one
result join, and a failure block ending in `primitive-cast-out-of-range`. When
a total cast feeds a signed array position, inspect the preceding source-level
unsigned comparison and its control-flow branch rather than looking for a
hidden checked conversion.

For `~`, `&`, `^`, and `|`, AST and resolved dumps retain source operator
identity and grouping. HIR prints exact forms such as
`BitwiseComplement.u8` and `BitwiseXor.u64`; MIR prints `not.u8` and
`xor.u64`. Each is an ordinary scalar rvalue with no operator-owned branch or
failure edge. A scalar spill around control-affecting right-operand lowering is
the existing eager binary evaluation rule, not a bitwise control effect. When
the right operand contains a call, inspect the complete argument preparation:
a named by-value array copy or checked array-element object copy can introduce
blocks even when its source place is otherwise pure.

For source `<<` and `>>`, AST and resolved dumps retain direction, grouping,
and spans. HIR prints `CheckedShift` with
`shl`, `sar`, or `shr`, the exact left type, `u64` count, width, and failure
capability. MIR must show secured left and count scalar spills, then a
`shift-count-check`; only its success block may contain the matching shift,
and its failure block must terminate with `shift-count-out-of-range`. In
assembly, the unsigned compare and valid-count branch must precede both the
first `rcx` count load and the `..., cl` instruction.

For source `/` and `%`, AST and resolved dumps retain operation identity,
grouping, and spans. HIR prints a checked integer-division operation with its
exact integer kind and operation-specific zero failure. MIR must show secured
dividend and divisor spills followed by an explicit zero check; only the
success block may perform `div` or `rem`, initialize the result carrier, and
join the enclosing expression. The failure block must terminate with
`integer-division-by-zero` or `integer-remainder-by-zero`. In signed assembly,
the zero and `i64::MIN / -1` guards must precede `idiv`; ordinary non-exact
results then pass through the floor-quotient correction.

For exact source `f64 / f64`, HIR and MIR print the portable `div.f64`
operation. There is no divisor check, failure block, or panic reason; assembly
uses scalar binary64 division. A floating zero divisor is therefore an
ordinary input whose infinity or NaN result can be inspected through canonical
standard-library formatting; backend-native fixtures remain available when a
test requires exact representation identity.

Source floating-comparison fixtures print `eq.f64`, `ne.f64`, `lt.f64`,
`le.f64`, `gt.f64`, or `ge.f64` in MIR. Their assembly must contain
`ucomisd`, a relation `setcc`, an explicit `setp` or `setnp` parity gate, byte
combination, and canonical zero extension. Mixed or otherwise unsupported
operand pairs diagnose before HIR; exact `f64` pairs appear throughout the
ordinary source phase dumps.

For `left && right` or `left || right`, AST and resolved dumps retain a
distinct logical node and HIR prints `Logical And` or `Logical Or`. MIR should
contain a `LogicalExpressions` row, a split branch, separate short and right
paths, one result carrier, and a join reload. Follow the row's path condition
into conditional cleanup: resources from a skipped right operand must never
become live, while selected resources remain live until reverse
full-expression cleanup. If a side effect or failure appears on a skipped
path, inspect logical lowering before the backend; assembly only realizes the
already verified CFG.

For `while`, the AST must retain the keyword, condition, body, and complete
statement span. The resolved dump assigns source-ordered callable-local
`LoopId`s, and HIR retains the structured loop plus its conservative
fallthrough effect. MIR then expands the statement into generic preheader,
condition, body, reachable latch, and exit blocks. Inspect condition
full-expression cleanup before the header branch, body-local `storage-live`
and `storage-dead` operations before the latch, and the ordinary backward
`goto` from latch to header. `break` and `continue` appear in resolved and HIR
dumps with their selected `LoopId`; MIR must clean each scope above that
loop's retained depth before an ordinary `goto` to the exit or latch,
respectively. A body with no latch-reaching path omits the unreachable latch.
Assembly should contain only the corresponding generic branches and jumps.

For `T(copy source)`, the AST and resolved dumps must retain a distinct copy
mode rather than an ordinary argument. HIR must show one selected copy
operation and checked exact-`T` source. MIR then shows any `checked_cast`
success/failure edge before one `copy_construct`, followed by the checked-view
and produced-temporary full-expression cleanup.

For `new T(copy source)`, that same source and checked-view sequence must
precede `shared-allocate`. MIR then names the unpublished allocation payload as
the destination of exactly one `copy-construct`, followed by
`shared-publish`, `shared-adopt`, checked-view end, and reverse
full-expression cleanup. Allocation before a required check or publication
before copy completion is malformed MIR.

For a produced read-only object alias argument, HIR records a `Produced` view
source rather than an existing place. MIR must create one exact-class
`Temporary` at the argument's source position, complete the producer into it,
and pass an ordinary `MirArgument::View` with exact complete-object origin.
The temporary remains live through later arguments and the call, then enters
reverse full-expression cleanup exactly once. Assembly should use the normal
three-component object-alias convention with no produced-source branch. A
corresponding `mut ref` argument must fail with `TYP020` before HIR. Compare
the `produced_alias_arguments` and `produced_alias_invalid_sources` goldens
when the failure crosses more than one phase.

For class member receivers, inspect the single `HirObjectReceiver` carrier in
typed HIR. `Place`, `Checked`, `View`, and `ArrayElement` are mutually
exclusive. Shared-backed and optional-backed receivers both use `View`; their
`HirViewSource` distinguishes anchoring from presence guarding. HIR dump labels
remain `SharedMethodReceiver`, `OptionalMethodReceiver`, and their field
counterparts. If lowering behavior diverges, first check the exhaustive
carrier matches in control-effect discovery and MIR field/call lowering; there
are no parallel shared-view and optional-view receiver fields to reconcile.
Produced receivers also use `View`, with `HirViewSource::Produced`, read-only
access, and no inspection place. Their MIR should show one caller-owned
`temporary`, production before explicit arguments, the ordinary receiver
components, and full-expression cleanup after the call result is secured. A
direct or virtual MIR call prints `readonly produced origin exact(...)`; the
backing temporary remains internally mutable only so production and
destruction can write it. If a produced call instead prints mutable access,
loses the exact complete root, is used after its `end-full-expression`, or
cleans on a skipped path, MIR verification must reject it before backend
lowering.

Direct field selection from a produced exact-class receiver now crosses
resolution as one `ProducedReceiver` plus canonical base and intermediate
field projections; the final field remains on `FieldAccess`. A produced field
assignment crosses the same representation and must fail through the ordinary
read-only access diagnostic. The
[field-read representation](../compiler/PHASES_AND_IR.md#produced-object-field-read-representation)
reuses the same produced `View`: HIR contains an ordinary field place with
read-only produced provenance and no inspection binding, nested beneath the
existing optional, array, shared-owner, optional-box, alias, or copy carrier
when required. MIR materializes one `temporary`, projects the field, and
secures the consumer before `end-full-expression`. A second producer
evaluation, fake source binding, mutable view, field use after cleanup, or
field-specific backend instruction indicates a compiler defect. For owning
edges, confirm that the ordinary copy, retain, array anchor, optional view, or
optional-box guard completes before root cleanup.

When diagnosing a control-flow-only failure, inspect the path condition and
the temporary's lifetime epoch together. Cleanup belongs only to the selected
logical or conditional path and to each completed loop epoch. A producer-side
failure occurs before ownership publication; a later consumer failure remains
non-unwinding, so its terminating block intentionally has no synthesized
`end-full-expression`. Moving cleanup onto a skipped or terminating path is a
verifier error, not a recovery strategy.

For an explicitly dereferenced shared receiver or alias argument, HIR
distinguishes a stable `SharedPointee` from an `AnchoredSharedPointee` and
retains the copied field or adopted producer source. MIR declares each hidden
owner as `shared-anchor`; the corresponding `shared-copy`,
`shared-field-copy`, call result, allocation adopt, or shared cast must precede
the consuming call, and `shared-release`
must follow it. Nested shared fields produce one anchor per owning edge.
Inline base and field projections remain beneath the same shared-pointee root.

For `(T) *source`, inspect both lifetimes. HIR shows the
`SelectedView` under a static or runtime `CheckedSource` or checked consumer.
MIR first creates any `shared-anchor`, then binds or checks a distinct
`checked-view` carrier. On a normal success path, the consumer must complete,
`end-checked-view` must appear, and only then may `shared-release` end the
anchor. A produced allocation may appear as an `exact` shared origin and fold
the target selection to a static binding even when an intervening shared view
has a broader static target.

For arrays, first distinguish the source-visible owner from its selected
backing. HIR records inline versus shared ownership, exact `ArrayTypeId`,
named-copy versus produced-adoption provenance, checked bounds, and anchor
kind. MIR then makes allocation, initialized prefixes, publication, loops,
projection checks, replacement, slice checks, and release explicit. A whole
inline alias follows the descriptor and observes replacement; an element or
nested-array alias follows a hidden backing anchor and keeps the old backing
live. Shared array access should show a stable, copied, adopted, or secured
owner anchor before the checked projection. MIR contains no header offsets or
strides; those first appear in x86-64 layout and instruction selection.

For indexed construction, token and syntax dumps must retain `;` and `=>`, and
the resolved dump must show one expression-local binding identity distinct
from any shadowed outer binding. The length resolves before that scope opens;
the binding must not resolve after the element expression. HIR must show an
exact `u64` length, a read-only `i64` local with the resolved identity, and one
typed repeated destination plan rather than a default array plus assignment.
Every supported stored element plan proceeds to MIR. In MIR, dynamic requested
length and initialized prefix must remain separate, and publication occurs only on
the verified `prefix == length` exit. Primitive dumps fuse current-slot store
and advance. Exact-class dumps must show an ordinary initializer, result, or
copy destination at `backing[prefix]`, followed by
`array-indexed-advance-complete` before per-element cleanup and the backedge.
Optional dumps must complete payload publication before that transition.
Nested dumps must show distinct inner and outer requested-length, prefix, and
publication state followed by ordinary backing adoption into the outer slot.
Shared-owner dumps must show the ordinary copy, call, allocation, or cast into
a temporary owner, consumption by `shared-field-initialize`, prefix advance,
and epoch cleanup. Optional shared-owner initialization must likewise precede
advance, and shared outer publication must not be mistaken for element-owner
transfer.

The driver has four explicit target-independent verification products:

1. preliminary MIR is checked before lifecycle planning;
2. `verify_planned_mir` consumes draft planned MIR and seals exact authority
   issuance for synthesis; and
3. the current pass runner calls crate-private `verify_proof_mir` initially and
   after every changed proof-rich transformation; and
4. mandatory finalization consumes proof provenance, runs normalized
   verification, recomputes reachability, and constructs the only
   `VerifiedFinalMirProgram` accepted by backend input.

A preliminary or planned failure points to its producer. A final failure after
a pass points to the transformation or its input. Backend construction cannot
accept raw MIR, so a structured backend error means already verified MIR
violates a target-specific legality, layout, or lowering contract. When
experimenting with a proof-rich transformation, clone the read-only program
into a raw test product, mutate it, and submit it to `verify_final_mir`; that
public convenience performs complete proof verification and normalization
before emission.

## Inspect function values

Start with resolved output for an incorrect reference. `FunctionTypes` should
contain one canonical signature, `FunctionReference` should name the exact
eligible `CallableId`, and `AddressTaken` should contain the target even when
no direct call reaches it. For a closed generic static method, verify the
specialized method identity separately from the possibly shared function type.

HIR should show trivial scalar storage and an explicit receiverless indirect
call. Preliminary and final MIR should then show `callable-address`, a
function-typed stabilized callee value before argument work, and `call
indirect`. Planned MIR exposes exact-signature candidate sets, induced
`IndirectCall` static-effect edges, and retained targets. Assembly should
materialize the exact symbol with a position-independent address and load the
stabilized target into `r11` immediately before `call r11`.

Useful focused checks are:

```text
cargo test --locked -p skald-compiler function_value
cargo test --locked -p skald-compiler passes::static_lifecycle::analysis::tests::function_values
cargo test --locked -p skald-compiler --test pipeline_determinism function_value_composition
make golden-filter GOLDEN_FILTER='function_values/**'
```

If a native panic crosses an indirect call, the newest frame must name the
selected target and the next frame the indirect caller at the call expression.
A callee-expression failure must omit argument and target frames; an argument
failure must omit the target frame.

## Inspect runtime traces

The version-9 runtime renderer, x86-64 requested metadata planner, inline
activation-frame maintenance, source-call replacement, central reporter
failure replacement, and generated-helper/runtime attribution are implemented.
A directly constructed chain can isolate runtime formatting from backend
faults.

For metadata faults, run the focused `runtime_trace_metadata` tests and begin
with the existing MIR span at the reported operation; MIR deliberately
contains no trace instruction or
metadata identity. Then inspect backend planning for the source-callable
context, escaped provider-relative path, span-start line and column, frame
eligibility, and whether the operation requires a replacement.

Enabled x86-64 assembly gives an eligible source callable one linked 16-byte
record. The checked pipeline accesses the record's previous and location words
through direct, verified frame operands. TLS-head loads and stores use one
checked local-exec `fs:...@tpoff` instruction each. The focused fixtures now
meet the six/two/two push/pop/location instruction budget; other callables may
need allocator transfers. The compiler's structured
physical-phase observation, exercised by focused compiler tests, counts push,
pop, and location events, selected-recipe instructions, and adjacent
allocator-transfer instructions by checked origin. The human
`--report-level details` output summarizes backend stages rather than printing
these per-callable metrics. Compare enabled and
`--omit-runtime-trace` builds using the
[trace-performance procedure](PANIC_RUNTIME_TRACE_PERFORMANCE.md). Location
replacement remains immediately before each attributed source call,
panic-capable generated/runtime path, or taken failure edge. Generated helpers
and wrappers have no frame and inherit the initiating source operation. A
persistent trace register or a C maintenance call is a lowering defect.
Indirect calls must replace the location before loading their target into
`r11`.

Use ELF relocation and section inspection to distinguish a textual assembly
mistake from a link-model mistake. TLS access must use local-exec
`R_X86_64_TPOFF32` relocations to the hidden `ska_rt_trace_top`; context and
location records must be deterministic relocation-read-only data. A build
with `--omit-runtime-trace` must contain no trace symbol reference, metadata,
frame home, or maintenance instruction.

For incorrect output, reproduce first with the direct runtime harness using a
hand-built valid frame chain, then with the smallest native golden. The former
owns empty, nested, replaced, capped, and failed-write rendering; the latter
owns source-frame selection and operation attribution. A missing caller row
usually indicates an omitted push or premature pop. A correct caller with the
wrong line usually indicates replacement placement or span selection. A
generated helper name indicates a frame-eligibility defect. A crash while
walking a non-null link indicates compiler/runtime corruption rather than a
source panic.

Verifier tests use crate-visible `cfg(test)` fixture constructors and mutation
accessors such as `entries_mut_for_test`, `get_mut_for_test`, and
`remove_for_test`. They are intentionally unavailable to integration tests and
production callers. Use them to corrupt one invariant at a time rather than
constructing an accidentally invalid program with unrelated failures.

## Private initializer inspection

For `T(arguments)`, `new T(arguments)`, or `super(arguments)`, inspect the
resolved class declaration first. Each overload has its own visibility and
source-ordered `InitializerId`. Type checking determines applicability and a
unique most-specific identity before checking whether the current callable is
lexically owned by that initializer's exact declaring class. Consequently,
`TYP040` on a private overload does not mean the checker should retry a less
specific public overload.

An authorized HIR construction names the selected initializer but contains no
visibility metadata. An access failure produces no HIR. If changing only
resolved visibility changes successful HIR shape, or if private visibility
reappears in MIR or assembly, the phase boundary has been violated.

A derived initializer's `super(...)` is owned by the derived class, so it
cannot call a private base initializer. For `T[](length)` and
`shared T[](length)`, inspect the resolved type's stable zero-argument default
plan and then the array expression's type-check site: that consumer performs
the same exact-class authorization. Empty arrays and explicit-copy arrays do
not consult ordinary initializer visibility.

The focused checks are:

```text
cargo test --locked -p skald-compiler private_initializer
cargo test --locked -p skald-compiler --test pipeline_determinism private_initializer
make golden-filter GOLDEN_FILTER='**private_initializer**'
```

## Inspect assembly and native behavior

Emit assembly without linking:

```text
cargo run --locked -p skac -- input.ska --emit asm -o build/input.s
```

Compare the MIR operation, target legality/layout expectations, and emitted
instruction sequence. Internal labels and compiler-generated symbol spellings
are useful for comparison but are not an ABI promise. The
[driver guide](../compiler/DRIVER_AND_ARTIFACTS.md) owns toolchain selection,
runtime selection, artifact publication, diagnostics, and process status.

For complete behavior, use the golden runner. It keeps compiler observations
separate from link and execution observations and reports stdout, stderr, and
exit-status mismatches independently. Ordinary execution observes each stage
once; `--determinism compile` or `full` enables repeated compiler or complete
native checks. Use `--jobs 1` to remove process overlap while diagnosing a
case. Expectations may use exact or reviewed partial byte matches. Build
artifacts are under `build/golden/`; they are disposable debugging output.

Use `make golden-filter GOLDEN_FILTER='<glob>'` or
`make golden-exact GOLDEN_ID='<canonical-id>'` for common focused runs. Use
`scripts/golden.sh` when combining multiple filters, exclusions, report
formats, or debugging options. `scripts/golden.sh --explain '<canonical-id>'`
shows each resolved matcher name or index, policy, and inline or external
source. Add `--show-output` to a focused run to inspect the shared captured
stream and every passing matcher result. The
[golden fixture guide](../../tests/golden/README.md) is the authoritative
schema and matching reference.

## Symptom to owner

| Symptom | Inspect first |
|---|---|
| Wrong token boundary or literal spelling | token dump, then lexer |
| Wrong tree shape or recovery diagnostic | AST dump, then parser |
| Unknown, duplicate, or misbound name | resolved dump, then resolver |
| Wrong type, access, operation, or destination selection | HIR dump, then type checker |
| Wrong evaluation order, storage, branch, temporary, or cleanup | MIR dump, then MIR lowering/verifier |
| Correct MIR but rejected target operation or layout | checked planning, then target layout/ABI facts |
| Correct LIR but wrong target operation or ABI | selected checkpoint and selection verifier |
| Correct selection but wrong location or transfer | placement checkpoint and independent checker |
| Correct placement but wrong offset or instruction | frame and physical checkpoints, then assembly |
| Correct executable but wrong output or runtime failure | runtime ABI and direct runtime harness |
| Wrong CLI status, stream, path, tool invocation, or preserved output | driver and artifact tests |
| Output changes only across processes | identity allocation, unordered traversal, path rendering, or label generation |

For an exact diagnostic mismatch, compare the structured diagnostic before its
rendered text. For a native-only failure, reproduce at the narrowest available
layer: backend native unit test, golden executable, or direct C runtime harness.
The [testing guide](TESTING.md) explains where the resulting regression belongs.

For private standard-I/O intrinsics, inspect the MIR range-offset check and
backing anchor before reading assembly. On x86-64, open passes pointer and
length in `rdi`/`rsi`; read and write pass handle, pointer, and remaining length
in `rdi`/`rsi`/`rdx`. A larger offset must branch to array-bounds termination
before any `ska_rt_io_*` call. If those are correct, reproduce host-result
behavior with a public standard-I/O golden, focused native probe, or direct
runtime I/O harness.

## String pipeline inspection

For a string literal, start with the token and AST dumps to confirm decoded
bytes and the complete literal span. In a provider-aware request, the module
graph must contain one synthetic edge to `std::str` for each requiring module;
an explicit import coalesces with that edge but remains distinguishable in the
graph dump.

The resolved dump names one exact `StringLanguageItem` class and its four
field identities, including the private-cell optional hash cache, followed by
source-ordered literal-data identities. HIR
retains those identities on produced exact-class values and contains no
initializer, factory, or method-name lookup. MIR then shows immutable literal
data, `shared-static`, and `string-initialize` with `hash-code absent` before
ordinary copy, assignment, argument/result, and cleanup operations.

In assembly, literal backing appears in immutable or relocation-read-only data
with the shared `u8[]` metadata relocation, `u64::MAX` strong-count sentinel,
exact decoded length, and bytes. Literal materialization must not call the
allocator or copy helper. Dynamic strings created by `std::str::Str` methods
instead use ordinary shared-array allocation and an exact-class call to the
private descriptor initializer. Slices call the same initializer with existing
backing and a checked subrange, followed by ordinary retain/release and
last-owner reclamation. For byte or slice-bound failures, inspect the
array-compatible one-time negative normalization relative to the descriptor
length, then the normalized signed ordering/bounds checks. Conversion to the
internal `u64` descriptor range occurs only after the normalized position is
known to be non-negative. The failing branch should end in `Panic` HIR and a
`panic` MIR terminator selected through the imported
`std::error::panic` identity; an array projection used only to provoke failure
indicates stale standard-library source.

Use the string-focused tests for the nearest reproduction:

```text
cargo test --locked -p skald-compiler strings
cargo test --locked -p skald-compiler --test pipeline_determinism string
make golden-filter GOLDEN_FILTER='**string**'
```

## Private cell field inspection

Start with syntax and resolved dumps to confirm one ordinary private field
identity plus its `cell` marker and exact modifier span. The HIR assignment
must retain a read-only receiver and name an explicit cell-write authorization;
it must not rewrite the receiver or an intermediate projection as mutable. MIR
must carry `cell-write <FieldId>` on the ordinary assignment operation, and
both preliminary and final verification must independently match that evidence
to the endpoint field and lexical class owner.

For ownership-sensitive failures, inspect the ordinary optional guard,
shared-owner anchor, or detached-array backing anchor around the assignment.
Cell authorization never replaces those protocols. For dispatch or generic
failures, compare the canonical declaring field identity through specialization
and the selected direct, virtual, interface, or indirect call; authorization
belongs to the method body rather than the call site.

Use the focused tests for the nearest reproduction:

```text
cargo test --locked -p skald-compiler private_cell
make golden-filter GOLDEN_FILTER='**private_cell**'
cargo test --locked -p skald-compiler --test pipeline_determinism private_cell
```

## Final field inspection

Final fields are inspected from declaration evidence to write reason.
Syntax, resolved, HIR, and MIR dumps now retain the exact `final` span
without changing ordinary `FieldId` or `StaticFieldId` identity. HIR and MIR
additionally distinguish constructor initialization, ordinary mutable assignment,
private-cell replacement, and exact declaring-class copy-assignment
authorization; clearing final metadata or broadly upgrading receiver access is
a bug.

For user copy assignment, compare the callable's exact lifecycle owner with
the selected direct field and confirm that helpers, inherited fields, and
nested fields receive no leaked permission. For synthesized assignment,
inspect the selected base-first, declaration-order field plan and its explicit
final-step evidence. For final statics, follow the required explicit
initializer through preliminary lifecycle MIR, effect analysis, plan,
certificate, generated publication, and reverse shutdown; any zero-default or
later source root write is invalid.

Use the implemented declaration suite and the nearest write owners:

```text
cargo test --locked -p skald-compiler final_fields
cargo test --locked -p skald-compiler private_cell
cargo test --locked -p skald-compiler capabilities
cargo test --locked -p skald-compiler static_fields
cargo test --locked -p skald-compiler mir::verify
```

## Optional-value frontend inspection

Inspect optional frontend behavior at the narrowest owner defined by the
[compiler contract](../compiler/OPTIONAL_VALUES.md#dumps-and-diagnostics):

- token and AST dumps currently expose `?`, `!`, reserved `none`, contextual
  `some`, type-marker spans, presence tests, and unwrap nodes;
- resolved dumps expose canonical recursive optional identities, including
  optional and array payloads, plus absence, presence-test, and unwrap nodes;
- inline-optional HIR dumps expose absent/present initialization, field places,
  arguments/results, produced calls, copy, assignment, presence tests, and
  checked primitive extraction or bounded class payload views;
- inline-optional MIR dumps expose initialized optional places, caller-owned
  argument/result aggregates, explicit operations, unwrap success/failure
  blocks, checked-view begin/end operations, guarded-mutation branches, and
  exact non-returning failure reasons;
- assembly uses the documented state/payload offsets, recursive field layout,
  hidden destination ABI, inline guard counts, static failure reporting, and
  defensive traps for impossible verified state; and
- optional-container alias dumps use indirect optional places without object
  origin metadata; checked optional-array payload aliases additionally show a
  guarded payload projection and array anchor. Exact shared optional-box
  consumers additionally expose `SharedPointee(owner)` roots, hidden
  `SharedAnchor` storage for produced or replaceable owners, and optional
  guards that must end before those anchors are released. Polymorphic box
  views retain a static class/interface/`Obj` target beside the exact box
  descriptor; presence and unwrap must not synthesize a bare interface
  optional; and
- static-field HIR/MIR dumps expose optional shared owners through canonical
  identity-based static places, with no function-local storage carrier; final
  MIR also exposes planned activation, publication, and reverse-destruction
  regions.

For a static-field issue, first compare the declaration identity in the
resolved, HIR, and MIR dumps. In assembly, its target-private object should
appear once in `.bss` with `.zero`, declared alignment, and RIP-relative
address formation. An inherited class spelling, module alias, or second use
must not create another object symbol. The generated wrapper should call the
runtime-v8 marker, the private program initializer, and Skald entry in that
order, then preserve the entry result across the private program finalizer.
Neither lifecycle function nor a field initializer may be exported with
`.globl`, and ordinary field access should contain no lifecycle-state guard.
