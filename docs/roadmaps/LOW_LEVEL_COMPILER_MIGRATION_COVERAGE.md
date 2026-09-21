# Low-Level Compiler Migration Coverage

Status: historical migration and adoption evidence, awaiting archival after
the cumulative adoption review. The focused
[complete lowering migration design](../archive/COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_DESIGN_PROPOSAL.md)
and [roadmap](../archive/COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_ROADMAP.md) are
implemented and archived, 2026-09-20.
Model cumulative review covers `f1053782..495df6b9` plus the closing static-effect
receipt fix and payload-contract/documentation changes. Production full-language
migration and AD07 production cutover are complete; public readiness and
foundation cost are accepted. AD08 retired the direct backend; allocation
remains pending. Historical direct-test paths below are frozen evidence from
`f7e9bb29`, not current test owners. The current owner and witness map below
reconciles their obligations.
Archived child roadmaps own validation history; this record owns the LA05 handoff.
Program implementation baseline: `495debd3`.

This is the dated migration/handoff record for the
[architecture program](LOW_LEVEL_COMPILER_ARCHITECTURE_DESIGN_PROPOSAL.md).
The [frozen phase design](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_DESIGN_PROPOSAL.md) owns
architectural decisions; the [preparation roadmap](../archive/LOW_LEVEL_PHASE_ARCHITECTURE_ROADMAP.md)
owns current-boundary tests and baseline evidence. Update this inventory when
schemas or helpers change, retain it through the cumulative foundation review,
and archive after its recorded obligations have a final disposition.

## Adopted owner and witness map

The operation, place, terminator, suboperation, helper, artifact and
configuration tables below are the **migration-era inventory**. Their
`Current owner` columns name the direct implementation at `f7e9bb29`; they
are not paths to edit now. Every supported row enters the checked pipeline via
[whole-program planning](../../crates/skald-compiler/src/backend/planning/mod.rs)
and [shared lowering](../../crates/skald-compiler/src/backend/lowering/mod.rs),
then crosses [target selection](../../crates/skald-compiler/src/backend/x86_64_sysv/native/selected/mod.rs),
[checked baseline placement](../../crates/skald-compiler/src/backend/x86_64_sysv/native/placement.rs),
[frame planning](../../crates/skald-compiler/src/backend/x86_64_sysv/native/frame.rs),
and [physical verification and closure](../../crates/skald-compiler/src/backend/x86_64_sysv/native/physical/mod.rs).
`PathCondition` remains proof-rich-only. The two policy/schedule matrices in
[native pipeline tests](../../crates/skald-compiler/src/backend/x86_64_sysv/native/pipeline/tests.rs)
exercise complete/reachable emission, enabled/omitted trace and both MIR
schedules; feature goldens exercise the ordinary public entry.

| Migration rows and obligations | Adopted source owner | Durable checked/public witness |
| --- | --- | --- |
| Instruction storage, assignment, scalar rvalues, guarded division/shift/casts, ordinary CFG and failure terminators (E01–E04; scalar/guard rows) | `backend/lowering/{scalar,numeric,control,memory}.rs` and `native/selected` | Native `primitive_integer_float_byte_boolean_and_cast_cells_execute`, `adversarial_numeric_boundaries_execute_through_the_verified_path`, `full_width_shift_count_reports_before_native_cl_narrowing`, failure tests; operator goldens. |
| Places, origins, aggregate results, receiver components, calls, initializer and function addresses (E02/E05/E13/E19; call/place rows) | `backend/lowering/{place,calls,dispatch}.rs`, x86 `native/abi.rs` and `native/selected/calls.rs` | Native `scalar_c_calls_return_through_c_and_cross_register_pressure_boundaries`, object/function execution matrices; call pressure goldens. |
| Copy, cleanup, class destruction and finalizer helpers (E06; lifecycle/helper rows) | `backend/lowering/{lifecycle,generated}.rs` | Native `class_copy_cleanup_and_nested_finalizers_execute_through_the_verified_path`, failure trace tests; class lifecycle goldens. |
| Shared allocation, retain/release, casts, dynamic finalization and original-header free (E07/E20/E21; shared/helper rows) | `backend/lowering/{ownership,generated_ownership}.rs` | Native `shared_owners_execute_allocation_transfer_fields_casts_and_finalization`, `last_shared_owner_finalizes_once_before_releasing_the_original_allocation`; ownership goldens and ABI probes. |
| Primitive, aggregate, class, shared and boxed optionals, presence, views, guards and cleanup (E08; optional rows) | `backend/lowering/{optional,optional_access,optional_aggregate}.rs` | Native optional execution, nested-copy, box-finalization and guarded-mutation tests; optional goldens. |
| All 29 array suboperations, positions, anchors, indexed construction, element lists, slices and generated lifecycle helpers (E09/E10; array/helper rows) | `backend/lowering/array.rs`, `backend/lowering/array/{indexed,slices}.rs`, `backend/lowering/generated.rs` | Native allocation/length, generated lifecycle, indexed/alias, copied-slice, shared-array and slice-assignment tests; array goldens. |
| Strings, literal data, source panic and all five standard I/O operations (E11; I/O/data rows) | `backend/lowering/{strings,io,data}.rs` | Native `literal_strings_and_standard_io_execute_through_the_verified_path`, I/O error and source-panic tests; string/I/O goldens. |
| Object tests/casts, virtual/interface dispatch and dynamic metadata (E12; dispatch/data rows) | `backend/lowering/{dispatch,place}.rs`, x86 `dispatch.rs` and `fact_projection.rs` | Native `object_initialization_dispatch_and_checked_views_execute_through_the_verified_path`, checked-cast failure test; interface goldens. |
| Static active/inactive slots, initializer/finalizer coordinators and process entry (E14; static/helper rows) | `backend/lowering/{static_lifecycle,entry}.rs`, checked planning and data closure | Native `static_lifecycle_executes_through_both_artifact_and_trace_policies` and source-frame failure test; public static driver tests. |
| Sparse bodies, complete/reachable roots, typed dependencies, data, external links and closure (E15/E17; artifact rows) | `backend/planning`, `backend/lir/program`, `backend/x86_64_sysv/native/physical/program` | Native policy/schedule matrix and cross-process deterministic artifact test; final-MIR seal and phase-boundary tests. |
| Enabled/omitted trace, TLS, metadata and attribution; reporting and requested inspection (E16/E18; trace/observation rows) | `backend/lowering/trace.rs`, x86 `trace_projection.rs`, native pipeline observation, driver adapters | Native trace-policy/failure and terminal writer-failure tests; driver reporting/runtime-trace and pipeline-determinism tests. |

The supported configuration space is checked against the same owner map:
`MirMode` schedules, artifact policies, trace policies, C/internal ABI pressure,
generated versus source bodies, sparse versus complete programs and synthetic
second-target facts. Retired E01–E16/E20–E21 direct tests remain a historical
oracle only; E17–E19 and E22 plus the current phase and golden tests are the
maintained witnesses. No direct-backend test or fallback is required for any
row. The [retirement record](LOW_LEVEL_COMPILER_ADOPTION_RETIREMENT.md)
accounts for retained phase-model allowances; the adoption roadmap ledger
accounts for transition artifacts. This record can move to the archive after
the cumulative review confirms those dispositions and repairs its links.

## Review scope and inventory rules

The reviewed public input remains sealed final MIR. Reconciliation covered:

- [Instruction definitions](../../crates/skald-compiler/src/mir/model/instruction.rs):
  42 `MirInstruction` variants, including nested array and I/O operations.
- [Control flow](../../crates/skald-compiler/src/mir/model/control_flow.rs):
  20 `MirTerminator` variants and all 12 `MirTerminationReason` variants.
- [Array operations](../../crates/skald-compiler/src/mir/model/array.rs):
  29 `MirArrayInstruction` variants.
- [Value/place definitions](../../crates/skald-compiler/src/mir/model/value.rs):
  19 `MirRvalueKind` variants, nine place bases and six projections.
  `PathCondition` is proof-rich-only and must remain unavailable at this boundary.
- [I/O](../../crates/skald-compiler/src/mir/model/io.rs): five `MirIoOperation` variants.
- Exhaustive instruction dispatch in
  `crates/skald-compiler/src/backend/x86_64_sysv/lower.rs` (retired in AD08; source at `f7e9bb29`),
  assignment dispatch and every `select_*_terminator` owner, helper constructors,
  `crates/skald-compiler/src/backend/x86_64_sysv/symbol.rs` (retired in AD08; source at `f7e9bb29`),
  planning/trace/data/retention owners, and named tests linked below.
- The [current backend contract](../compiler/BACKEND.md), runtime/lifecycle
  documents linked by the frozen design, [reporting](../compiler/REPORTING.md),
  [test ownership](../development/TESTING.md), and measurement implementation.
  The sibling Niflheim backend transition/specification informed review of
  explicit CFG and migration parity; its GC and non-SSA choices are not Skald contracts.

To repeat review, search `pub enum MirInstruction`, `pub enum MirTerminator`,
`pub enum MirArrayInstruction`, `pub enum MirRvalueKind`, and `pub enum
MirIoOperation` in the model; reconcile their members with the tables and with
`MirInstruction::`, `MirRvalueKind::`, `MirArrayInstruction::`, and
`MirTerminator::` matches throughout the target. Search `AssemblyFunction`,
`lower_helpers`, `lower_all`, `lower_finalizers`, and symbol constructors for
work not represented by a MIR body. Follow typed instruction/data references
through `artifacts::dependency_graph`, not emitted assembly strings.

Variant names in tables are exact within their stated enum. Each variant is
listed once in its enum's inventory. Test references use the evidence registry;
they establish the named behavior, not exhaustive new-pipeline coverage. A dash
in the gap column means no additional *current-behavior* witness was identified
for that family; downstream verifier/native parity work remains mandatory.

Delivery notation: `LA03` is the complete scalar/CFG/call pipeline, `LA04` is full
language/helper migration, and `LA05` is consolidation/default adoption. After
the LM04 complete-fact checkpoint, a pending delivery names executable lowering,
selection and realization only: its planning inputs already have checked owners.
The shared owner expands semantic work into explicit operations; target selection
realizes those operations using checked layout/ABI facts.

## Current evidence registry

The E01–E16 names below refer to the retired direct implementation at
`f7e9bb29`. Checked and public replacement owners are recorded in the
[CC07 witness reconciliation](../../tests/measurements/low_level_compiler/cutover_correction_cc07_2b7cb17a/README.md); AD09 will publish a current-owner matrix.

| Key | Current test owner and exact witness identifiers |
| --- | --- |
| E01 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/instruction_selection.rs` (retired in AD08; source at `f7e9bb29`): `storage_lifetime_markers_emit_no_machine_instructions`, `selects_every_supported_arithmetic_operation_and_storage_copy`, `selects_every_integer_comparison_with_exact_signedness_and_canonical_results`, `selects_every_integer_bitwise_operation_and_canonicalizes_u8_results` |
| E02 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/calls.rs` (retired in AD08; source at `f7e9bb29`): `canonicalizes_u8_arithmetic_parameters_calls_and_returns`, `mixed_scalar_layout_independently_exhausts_register_classes`, `lowers_register_and_stack_arguments_at_the_abi_boundary`, `unit_calls_and_returns_do_not_move_a_fictitious_result`, `external_calls_use_the_declared_symbol_without_emitting_a_body` |
| E03 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/integer_division.rs` (retired in AD08; source at `f7e9bb29`): `native_signed_division_and_remainder_follow_floor_semantics_without_traps`, `native_signed_property_samples_match_the_floor_model`, `zero_divisors_report_the_exact_operation_specific_panic`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/shifts.rs` (retired in AD08; source at `f7e9bb29`) and `crates/skald-compiler/src/backend/x86_64_sysv/tests/primitive_casts.rs` (retired in AD08; source at `f7e9bb29`): `checked_float_to_integer_successes_cover_every_target_boundary`, `checked_float_to_integer_failures_report_the_exact_frozen_message` |
| E04 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/control_flow.rs` (retired in AD08; source at `f7e9bb29`): `lowers_a_diamond_with_branch_local_calls_and_a_storage_join`, `jumps_to_a_non_first_entry_before_emitting_blocks_in_id_order`, `normalized_path_activation_is_a_representation_only_backend_refinement` |
| E05 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/objects.rs` (retired in AD08; source at `f7e9bb29`): `lays_out_and_addresses_deep_source_subobjects_from_every_storage_base`, `lowers_exhausted_receiver_alias_and_sse_arguments_through_ordered_stack_slots`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/object_results.rs` (retired in AD08; source at `f7e9bb29`): `return_destination_precedes_receiver_and_explicit_arguments`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/produced_receivers.rs` (retired in AD08; source at `f7e9bb29`): `every_call_result_producer_survives_recursion_and_register_stack_pressure` |
| E06 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/copy.rs` (retired in AD08; source at `f7e9bb29`): `lowers_user_and_synthesized_copy_in_mir_defined_field_order`, `preserves_live_aliases_and_scalar_homes_across_copy_calls`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/destruction.rs` (retired in AD08; source at `f7e9bb29`): `cleanup_preserves_the_precomputed_return_value_without_aggregate_runtime_operations`, `floating_return_values_reload_into_xmm0_after_cleanup_calls` |
| E07 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/shared_ownership.rs` (retired in AD08; source at `f7e9bb29`): `generated_dynamic_finalizer_executes_derived_then_base_and_frees_once`, `checked_retain_reports_exhaustion_but_invalid_state_is_a_silent_hard_trap`, `synthesized_shared_field_copy_and_self_assignment_lower_to_balanced_owners`, `shared_call_anchor_survives_later_argument_replacement_until_call_completion` |
| E08 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/optional_values.rs` (retired in AD08; source at `f7e9bb29`): `nested_optional_class_and_shared_payload_lifecycles_execute_recursively`, `optional_container_alias_cannot_clear_a_checked_payload`, `nested_optionals_cross_dispatch_recursion_initializers_and_abi_pressure`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/shared_optional_boxes.rs` (retired in AD08; source at `f7e9bb29`): `owner_replacement_keeps_the_old_box_alive_and_frees_exact_bases_once`, `optional_box_array_inner_allocation_failure_does_not_publish_the_next_slot` |
| E09 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/arrays.rs` (retired in AD08; source at `f7e9bb29`): `primitive_inline_array_helpers_are_deterministic_and_layout_specialized`, `nontrivial_and_nested_inline_array_lifecycle_reaches_native_lowering`, `detached_element_alias_keeps_old_backing_while_descriptor_alias_observes_replacement`, `copied_slices_and_checked_slice_assignment_execute_with_snapshot_semantics`, `invalid_slice_bounds_and_length_mismatch_terminate_before_writes` |
| E10 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/array_element_lists.rs` (retired in AD08; source at `f7e9bb29`): `primitive_element_list_expressions_run_once_in_left_to_right_order`, `exact_class_element_lists_preserve_lifecycle_order_and_reverse_destruction`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/indexed_array_construction.rs` (retired in AD08; source at `f7e9bb29`): `zero_length_skips_the_element_expression`, `shared_owner_indexed_arrays_release_every_allocation_after_normal_cleanup` |
| E11 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/strings.rs` (retired in AD08; source at `f7e9bb29`): `emits_pooled_aligned_immutable_literal_backings_with_exact_bytes`, `repeated_literals_copy_assign_pass_and_return_with_immortal_backing`, `panic_extracts_the_exact_descriptor_slice_and_uses_the_common_reporter`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/io.rs` (retired in AD08; source at `f7e9bb29`): `verified_io_selects_each_exact_runtime_symbol_and_assembles`, `io_calls_preserve_alignment_result_homes_and_backing_anchor_lifetimes` |
| E12 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/type_operations.rs` (retired in AD08; source at `f7e9bb29`): `shared_cast_terminator_owns_runtime_trace_attribution_in_an_empty_block`, `checked_cast_places_execute_through_owning_copy_operations`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/virtual_dispatch.rs` (retired in AD08; source at `f7e9bb29`): `permits_an_absent_body_in_an_unused_virtual_table_slot`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/interface_dispatch.rs` (retired in AD08; source at `f7e9bb29`): `interface_object_results_reuse_the_hidden_destination_path` |
| E13 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/function_values.rs` (retired in AD08; source at `f7e9bb29`): `preserves_mixed_register_classes_stack_pressure_and_function_results`, `reuses_alias_aggregate_optional_shared_and_function_result_conventions`, `emits_address_taken_bodies_without_a_direct_or_indirect_call_edge` |
| E14 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/static_initialization.rs` (retired in AD08; source at `f7e9bb29`): `coordinator_uses_dependency_order_and_wrapper_runs_it_before_entry`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/static_shutdown.rs` (retired in AD08; source at `f7e9bb29`): `lowers_exact_reverse_shutdown_and_preserves_the_entry_result`, `entry_panic_does_not_attempt_static_unwinding`; `crates/skald-compiler/src/backend/x86_64_sysv/tests/static_planning.rs` (retired in AD08; source at `f7e9bb29`): `backend_storage_planning_distinguishes_active_and_dead_body_fallback_slots` |
| E15 | `crates/skald-compiler/src/backend/x86_64_sysv/tests/retained_domain.rs` (retired in AD08; source at `f7e9bb29`): `sparse_backend_planning_visits_only_physically_retained_definitions`, `sparse_complete_and_artifact_retained_emission_never_resurrect_absent_bodies`, `equal_retained_closures_emit_identical_runtime_trace_metadata`; `crates/skald-compiler/src/backend/x86_64_sysv/artifacts.rs` (retired in AD08; source at `f7e9bb29`): `prunes_unreachable_artifacts_from_every_section`, `retains_transitive_function_and_data_dependencies` |
| E16 | `crates/skald-compiler/src/backend/x86_64_sysv/runtime_trace/tests.rs` (retired in AD08; source at `f7e9bb29`): `runtime_trace_metadata_omission_never_requests_or_emits_trace_data`, `runtime_trace_frame_mixed_returns_preserve_results_and_restore_null`; `crates/skald-compiler/src/backend/x86_64_sysv/runtime_trace/location_tests.rs` (retired in AD08; source at `f7e9bb29`): `runtime_trace_location_precedes_every_explicit_call_target_after_marshalling`, `runtime_trace_location_is_failure_only_and_immediately_precedes_reporters`; `crates/skald-compiler/src/backend/x86_64_sysv/runtime_trace/attribution_tests.rs` (retired in AD08; source at `f7e9bb29`): `runtime_trace_attribution_native_generated_copy_and_finalizer_chains_omit_helpers` |
| E17 | [Facade](../../crates/skald-compiler/src/backend/mod.rs): raw/proof-rich input, private edit authority and attaching omitted sources compile-fail examples, `backend_input_exposes_sources_only_for_enabled_tracing`; [final seal](../../crates/skald-compiler/src/passes/pipeline/seal.rs): seal forgery, read-only program and private invalidation compile-fail examples; [phase guards](../../crates/skald-compiler/tests/phase_boundaries.rs): `production_compiler_dependencies_follow_owned_boundaries`, `policy_rejects_reverse_edges_and_accepts_lowering_inputs`, `backend_policy_rejects_frontend_state_and_accepts_verified_input_services` |
| E18 | [Reporting observers](../../crates/skald-compiler/src/driver/tests/reporting/observers.rs): `observation_preserves_success_artifacts_and_failure_diagnostics`, `independent_observers_do_not_share_events_across_repeated_or_parallel_calls`; [cross-process pipeline tests](../../crates/skald-compiler/tests/pipeline_determinism.rs); golden determinism/release Make targets |
| E19 | [Live integers](../../tests/golden/operators/live_integer_inputs.ska), `operators/arithmetic::live_integer_inputs`; [aggregate pressure](../../tests/golden/calls/aggregate_pressure.ska), `calls/functions::aggregate_pressure`; exact variants/runs below |
| E20 | `crates/skald-compiler/src/backend/x86_64_sysv/lower/ownership/count/tests.rs` (retired in AD08; source at `f7e9bb29`): `release_frees_original_header_after_finalizer_changes_owner_and_clobbers_callers` |
| E21 | `crates/skald-compiler/src/backend/x86_64_sysv/lower/ownership/helpers/tests.rs` (retired in AD08; source at `f7e9bb29`): `generated_retain_helper_aligns_the_stack_before_reporting_exhaustion`; demonstrated the unaligned overflow reporter call before its correction |
| E22 | [Private native pipeline](../../crates/skald-compiler/src/backend/x86_64_sysv/native/pipeline/tests.rs): the two complete policy/schedule matrices; primitive/numeric/failure tests; aggregate, object, dispatch and C ABI pressure tests; class/shared/optional/box/array lifecycle tests; string/I/O/static lifecycle tests; requested-checkpoint and cross-process determinism tests. Exact matrix ownership is recorded in the private parity checkpoint below. |

Feature-owned native/failure goldens additionally protect
[calls](../../tests/golden/calls/functions.golden.toml),
[shared graphs](../../tests/golden/shared_ownership/graphs.golden.toml),
[optional lifecycle](../../tests/golden/optionals/lifecycle.golden.toml),
[static fields](../../tests/golden/static_fields/fields.golden.toml), and
[panic reporting](../../tests/golden/runtime/panic.golden.toml).
Exact selected leaves and their mode coverage are recorded below.

Inventory references G01–G05 identify the original readiness gaps, now all
closed by E17/E19/E20 and the selected mode table. Retain those references to
connect the audited families to their added protection; they do not mark
pending current-behavior work. E22 supplies full-language private-pipeline
delivery; production adoption remains LA05.

## MIR instruction inventory

Former direct owners below are relative to
`crates/skald-compiler/src/backend/x86_64_sysv/` at `f7e9bb29`; they are
source-at-commit paths, not current module declarations. `lower.rs` dispatched
all 42 variants in that implementation.

| `MirInstruction` members | Former direct owner | Shared lowering obligation / invariant | Evidence | Gap | Delivery |
| --- | --- | --- | --- | --- | --- |
| `StorageLive`, `StorageDead` | `lower.rs`, `frame.rs` | Preserve lifetime information for addressable objects; current emission is a no-op, not machine liveness or permission to reuse storage | E01 | — | LA03 |
| `Assign` | `lower/assignment.rs` and scalar/type/optional/array selectors | See exhaustive rvalue inventory; widths and canonical forms survive home removal | E01, E03, E22 | G01, G02 | Delivered by LA03 and LM05–LM15 |
| `Store` | `lower/value.rs` | Explicit place address and width-correct store; final-MIR authorization is not rechecked as source policy | E05 | — | LA03 scalar; LM05 checked complex places |
| `Call` | `lower/call.rs`, `lower/call/*` | Stabilized target and ordered role-based components; ordinary/direct/static/indirect/method/interface forms; see call inventory | E02, E05, E13 | G03 | Delivered: LA03 direct/indirect scalar, LM05 aggregate/direct-member boundary, LM06 dynamic dispatch |
| `Initialize` | `lower/call.rs` | Call the selected initializer into its final destination; receiver origin preserved | E05 | — | Delivered by LM06 |
| `CopyConstruct`, `CopyAssign` | `lower/copy.rs` | User/synthesized selection, base/field order, shared retain-before-release and alias-safe self-assignment | E06, E07 | — | Delivered by LM07 for scalar/class fields and LM08 for shared fields |
| `Cleanup`, `EndFullExpression` | `lower/cleanup.rs`, `lower/copy.rs` | Destruction plan and recorded reverse completion order; preserve already-computed result | E06 | — | Delivered by LM07 for complete classes; wrapper/container cleanup remains with its owning family |
| `BindCheckedView`, `EndCheckedView` | `lower/type_operations.rs`, `lower.rs` | Materialize static/complete/metadata components; current end is a verified lifetime no-op | E12 | — | Delivered by LM06 |
| `SharedAllocate`, `SharedInitialize`, `SharedPublish` | `lower/ownership.rs`, `lower/call.rs` | Checked allocation, unpublished payload, selected constructor/copy and publish after completion | E07, E08 | — | Delivered by LM08 for class allocations and LM11 for optional boxes |
| `SharedStatic` | `lower/strings.rs` | Static/immortal provenance and backing reference; no dynamic retain/free of immortal data | E11 | — | Delivered by LM08; string descriptor publication delivered by LM15 |
| `SharedAdopt`, `SharedMove` | `lower/ownership.rs` | Transfer owner exactly once; no extra retain; source disposition preserved | E07 | — | Delivered by LM08 |
| `SharedCopy`, `SharedFieldCopy` | `lower/ownership.rs`, `lower/ownership/count.rs` | Null/zero invalid-state hard trap, immortal no-op, checked count overflow | E07 | — | Delivered by LM08 |
| `SharedCast` | `lower/ownership.rs`, `lower/type_operations.rs` | Preserve named-retain versus produced-transfer semantics and selected view metadata | E07, E12 | — | Delivered by LM08 for class/interface/object targets, LM11 for optional-box owners and LM14 for exact array-owner transfers |
| `SharedRelease` | `lower/ownership.rs`, `lower/ownership/count.rs` | Last-owner graph, finalizer call and free original header; calls/clobbers visible before placement | E07, E08 | G04 closed | Delivered by LM08 |
| `SharedFieldInitialize`, `SharedFieldReplace` | `lower/ownership.rs` | Initialize or replace edge; retain secured replacement before old-owner release | E07 | — | Delivered by LM08 |
| `StringInitialize` | `lower/strings.rs`, `literal_data.rs` | Exact byte slice/descriptor with pooled immutable backing and planned initializer shape | E11 | — | Delivered by LM15 |
| `OptionalInitialize`, `OptionalAssign` | `lower/optional/scalar.rs` | Exact primitive presence/payload representation; assignment preserves absence semantics | E08 | — | Delivered by LM10 for primitive tagged optionals |
| `AggregateOptionalInitialize`, `AggregateOptionalAssign`, `AggregateOptionalPublish`, `AggregateOptionalCleanup` | `lower/optional/aggregate.rs` | Recursive state/payload layout, publish after initialization, conditional cleanup and pin checks | E08 | — | Delivered by LM11 and LM13, including inline-array payload execution |
| `ClassOptionalInitialize`, `ClassOptionalAssign`, `ClassOptionalPublish`, `ClassOptionalCleanup` | `lower/optional/inline_class.rs` | Aligned inline payload, copy/destruction order, explicit publication state and pinned-mutation behavior | E08 | — | Delivered by LM11 |
| `EndOptionalView`, `EndOptionalBoxView` | `lower/optional/access.rs` | Real guard decrement under verified guard ownership; not equivalent to `EndCheckedView` | E08 | — | Delivered by LM11 |
| `OptionalSharedInitialize`, `OptionalSharedAssign`, `OptionalSharedCleanup` | `lower/optional/shared_owner.rs` | Zero-niche absent owner, conditional retain/release and balanced self-assignment | E08 | G04 closed | Delivered by LM10 |
| `Array` | `lower/array.rs` and siblings | All 29 members below; explicit lifecycle, checks, backing anchors and loops | E09, E10 | — | All storage, lifecycle, indexed construction, slice and alias forms delivered by LM12–LM14 |
| `Io` | `lower/io.rs` | All five runtime operations below; raw buffer pointers/lengths with anchored owner | E11 | — | Delivered by LM15 |

## Rvalues, operations and places

| `MirRvalueKind` members | Former direct owner | Disposition / invariant | Evidence | Gap | Delivery |
| --- | --- | --- | --- | --- | --- |
| `ConstantI64`, `ConstantU64`, `ConstantU8`, `ConstantF64Bits`, `ConstantBool` | `lower/assignment.rs` | Explicit scalar width/raw float bits; canonical bytes/booleans | E01, E02 | — | LA03 |
| `CallableAddress` | `lower/assignment.rs`, `symbol.rs` | Typed code reference to exact eligible callable, not string resolution | E13, E15 | — | LA03 |
| `PathCondition` | `mir/verify/contract.rs`; rejected at selector boundary | Proof-rich-only: normalized to executable storage/load before final MIR; absent from the closed lowered schema | E04, E17; maintained core dependency guards | No lowered opcode or unchecked escape hatch | Schema complete; production lowering remains sealed-final-MIR only |
| `Load` | `lower/assignment.rs`, `lower/value.rs` | Address plus aligned scalar read; alias/heap/static objects remain memory | E05 | — | LA03 scalar; LM05 checked complex places |
| `Unary`, `Binary` | `lower/assignment.rs` | Exact operation inventory below; preserve wrapping/float meaning and live inputs | E01 | G01 | LA03 |
| `IntegerDivision` | `lower/integer_division.rs` | Quotient/remainder, signed floor rounding and defined minimum pair; selected correction CFG explicit | E03 | G02 | LA03 |
| `Shift` | `lower/shift.rs` | Left/right, arithmetic/logical right by integer kind; checked width, no host masking semantics | E03 | — | LA03 |
| `PrimitiveComparison` | `lower/assignment.rs` | Six shared predicates, integer signedness, floating unordered behavior and canonical bool | E01, E03 | — | LA03 |
| `PrimitiveCast`, `CheckedF64ToInteger` | `lower/primitive_cast.rs` | Exact source/target cells; checked finite post-truncation range; preserve bits/canonical forms | E03 | — | LA03 |
| `TypeTest` | `lower/type_operations.rs` | Runtime membership against planned metadata; exact static outcome already realized in MIR | E12 | — | Delivered by LM06 |
| `OptionalPresence`, `OptionalBoxPresence` | `lower/optional/scalar.rs`, `lower/optional/access.rs` | Exact layer/kind, planned tag or niche, secured box owner | E08 | — | `OptionalPresence` delivered by LM10 and expanded by LM11; boxed presence delivered by LM11 |
| `ArrayLength` | `lower/array.rs` | Length from exact planned descriptor/header representation | E09, E22 | — | Delivered by LM12 |

Scalar operation members are not additional opaque lifecycle operations:

- Unary: `NegateI64`, `NegateF64`, `LogicalNotBool`, `BitwiseComplement`.
- Binary: `AddI64`, `SubtractI64`, `MultiplyI64`, `AddU64`, `SubtractU64`,
  `MultiplyU64`, `AddU8`, `SubtractU8`, `MultiplyU8`, `AddF64`, `SubtractF64`,
  `MultiplyF64`, `DivideF64`, `IntegerBitwise`; bitwise `And`, `Or`, `Xor`.
- Division: `Quotient`, `Remainder`; shift directions `Left`, `Right` and right
  flavors `Arithmetic`, `Logical`. Comparison predicates: `Equal`, `NotEqual`,
  `LessThan`, `LessEqual`, `GreaterThan`, `GreaterEqual` for the verified operand kind.
  LA02 freezes concrete lowered operations; LA03 owns target recipes/constraints.
- Primitive cast kinds: `Identity`, `IntegerBits`, `ToBool`, `ToF64`,
  `FromBool`, `BitReinterpretation`, `CheckedF64ToInteger`. Legal source/target
  cells remain owned by the primitive cast contract, not backend inference.

Place bases: `StaticField`, `StaticLifecycleDestination`, `Storage`,
`AliasParameter`, `CheckedView`, `ArrayAlias`, `SharedPointee`,
`SharedAllocationPayload`, `OptionalBoxPayload`. Projections: `Base`, `Field`,
`OptionalPayload`, `AggregateOptionalPayload`, `CheckedOptionalPayload`,
`ArrayElement`. Current owners are `lower/value.rs`, `lower/object_abi.rs`,
`lower/array.rs`, and optional access helpers. Shared lowering materializes
their addresses and origin components using checked plan facts; target selection
must not follow nominal IDs back into MIR. E05/E08/E09/E12 cover these families;
all complex-place forms are delivered by LM05, LM06, LM11 and LM14, with scalar
storage/static addressing from the LA03 pipeline. Zero-size/metadata-only types
have explicit checked dispositions; `Obj`/interface views and `unit` do not
imply owning object slots.

## Terminators and failures

Former owner paths are again relative to the x86 target at `f7e9bb29`.
Specialized selectors handled checked terminators before the basic
`lower/terminator.rs` fallback.

| `MirTerminator` members | Former direct owner | Shared lowering obligation / invariant | Evidence | Gap | Delivery |
| --- | --- | --- | --- | --- | --- |
| `Return` | `lower/terminator.rs`, `lower/call/*` | Unit/scalar or previously materialized aggregate destination; result survives cleanup and trace pop | E02, E05, E06, E16, E22 | G03 | Delivered by LA03 and LM05 |
| `ReturnShared`, `ReturnOptionalShared` | `lower/terminator.rs` | Transfer live owner or zero niche to caller, no hidden aggregate destination | E07, E08 | — | `ReturnShared` delivered by LM08; `ReturnOptionalShared` delivered by LM10 |
| `Goto`, `Branch` | `lower/terminator.rs` | Explicit target CFG and canonical condition; stable entry/block ordering | E04 | G02 | LA03 |
| `ShiftCountCheck` | `lower/shift.rs` | Success/failure edges before operation; reject count at selected width | E03 | — | LA03 |
| `IntegerDivisorCheck` | `lower/integer_division.rs` | Matching divisor check and operation-specific failure attribution | E03 | G02 | LA03 |
| `PrimitiveCastRangeCheck` | `lower/primitive_cast.rs` | Matching finite/range relation with success-only conversion | E03 | — | LA03 |
| `CheckedCast` | `lower/type_operations.rs` | Runtime membership and success-only carrier, exact failure edge | E12 | — | Delivered by LM06 |
| `SharedCast` | `lower/type_operations.rs` | Runtime membership plus success-only owner transfer/retain semantics | E07, E12 | — | Delivered by LM08 |
| `OptionalUnwrap`, `OptionalSharedUnwrap` | `lower/optional/access.rs` | Success-only payload/owner transfer, absent failure with exact layer | E08 | — | Delivered by LM10 for primitive tagged and nullable shared-owner representations |
| `BeginOptionalView`, `BeginOptionalBoxView` | `lower/optional/access.rs` | Success, absence and overflow are separate edges; pin exact state/owner | E08 | — | LM11 |
| `CheckOptionalMutation` | `lower/optional/access.rs` | Pinned mutation reports; invalid internal pin state hard-traps | E08 | — | LM11 |
| `ArrayPositionCheck`, `ArrayOperationCheck`, `ArrayLoop` | `lower/array.rs` | Valid position/failure relation, selected failure result, forward/reverse counted loop with explicit index state | E09, E10, E22 | — | Delivered by LM12–LM14 |
| `Panic`, `Terminate` | `lower/terminator.rs` | Exact message/reason/location; ordered reporter, no unwind/extra cleanup | E03, E11, E16 | G05 mode handoff | Scalar failures delivered by LA03; source-string panic delivered by LM15 |

All `MirTerminationReason` members are migration obligations:
`ObjectCastFailure`, `OptionalAccessFailure`, `OptionalGuardOverflow`,
`OptionalPinnedMutation`, `ArrayAllocationFailure`, `ArrayIndexOutOfBounds`,
`ArrayInvalidSliceBounds`, `ArraySliceLengthMismatch`, `ShiftCountOutOfRange`,
`IntegerDivisionByZero`, `IntegerRemainderByZero`, `PrimitiveCastOutOfRange`.
Preserve current canonical messages and operation spans. Ownership-count
exhaustion and shared allocation failure are also generated reporter paths;
they are not additional `MirTerminationReason` variants. Invalid owner/header,
guard underflow and violated verified helper preconditions remain hard defects.
LA03 and LM05–LM17 implement every failure path; E22 checks complete private
parity. LA05 owns production integration and public error/reporting adapters.

## Array and I/O suboperations

LM12 delivers checked storage, allocation, publication, release, length,
positions, ordinary loops, aliases and anchors for inline and shared arrays.
LM13 delivers every selected element lifecycle shape and the initial generated
helper closure. LM14 completes indexed construction and slices, including the
generated range-clone helper used by snapshot construction.
`backend/lowering/array.rs` dispatches the source protocol, while
`backend/lowering/generated_array/` owns generated loop and element-lifecycle
bodies. E09/E10 remain the legacy parity oracle until production adoption.

| `MirArrayInstruction` members | Former direct specialized owner | Shared expansion invariant |
| --- | --- | --- |
| `Allocate`, `AllocateElements` | `lower/array.rs` | Overflow/allocation check before construction; inline/shared backing representation and prefix zero |
| `BeginIndexed`, `BindIndexed`, `InitializeIndexedElement`, `AdvanceIndexedElement` | `lower/array.rs` | Explicit prefix/length/binding state; element epoch evaluates once; advance only after completion |
| `EndIndexedElement`, `CompleteIndexed` | `lower/array.rs` | Verified cleanup/backedge/publication markers currently no-op; preserve disposition rather than invent executable effects |
| `InitializeElement`, `CompleteElement` | `lower/array.rs` | Ordered element-list evaluation and exact initialized-prefix advancement |
| `InitializeNext`, `CopyNext` | `lower/array.rs`, `lower/generated_array/lifecycle.rs` | Delivered for every selected primitive/class/nested array/shared/optional element operation; recursive helpers explicit |
| `Publish`, `PublishShared` | `lower/array.rs` | Publish descriptor or shared owner after completed initialization; planned header/metadata |
| `Adopt`, `Replace` | `lower/array.rs` | Transfer produced backing; release old backing safely; no unintended extra clone |
| `ElementAssign`, `DestroyNext`, `Release` | `lower/array.rs`, `lower/generated_array/lifecycle.rs` | Delivered exact element assignment/destruction plans, reverse cleanup and balanced count/free |
| `AnchorBegin`, `AnchorEnd`, `AliasBind` | `lower/array/anchors.rs`, `lower/array.rs` | Secure backing across replacement; distinguish descriptor alias from detached element alias |
| `Normalize`, `Offset`, `Boundary` | `lower/array.rs`, `lower/array/slices.rs` | Signed/unsigned position normalization and boundary semantics; no unchecked element address before guard |
| `SliceCopy`, `SliceAssignNext` | `lower/array/slices.rs`, `lower/array.rs` | Snapshot/overlap semantics, selected element lifecycle, ordered source/destination indices |
| `SliceLengthCheck`, `SliceBoundsCheck` | `lower/array/slices.rs`, `lower/array.rs` | Exact failure reason before mutation or result publication |

Array element plan members delivered by LM13 are:

- Default: `Primitive`, `OptionalAbsent`, `Class`, `ArrayEmpty`, `SharedClass`,
  `SharedArrayEmpty`, `SharedOptionalBoxAbsent`.
- Copy and assignment each: `Primitive`, `OptionalPrimitive`, `Class`,
  `OptionalClass`, `Array`, `Shared`, `OptionalShared`, `Optional`.
- Destruction: `Trivial`, `Class`, `OptionalClass`, `Array`, `Shared`,
  `OptionalShared`, `Optional`.
- Ownership: `Inline`, `Shared`; loop kinds: `Ordinary`, `Indexed`;
  anchor kinds: `InlineOwner`, `InlineBacking`, `StableSharedOwner`,
  `CopiedSharedOwner`, `AdoptedSharedOwner`, `SecuredOptionalSharedOwner`.
- Positions: `Element`, `SliceBound`, `RangeOffset`; boundaries: `Start`, `End`;
  failure results: `AllocationSize`, `IndexOutOfBounds`, `InvalidSliceBounds`,
  `SliceLengthMismatch`.

The generated helpers cover recursive class/array graphs through typed callable
dependencies and ordinary worklist completion; no helper body is constructed by
recursive host calls or replaced with an opaque legacy assembly snippet.

I/O members `StandardHandle`, `Open`, `Read`, `Write`, `Close` are dispatched in
`lower/io.rs`. Shared lowering forms anchored buffers and ordered runtime calls;
target selection assigns physical scalar/address arguments. E11 covers every
exact runtime symbol, pointer/length handling and alignment. LM15 delivers all
five operations; E22 exercises native success and error behavior.

## Calls, generated bodies, runtime services and data

Call targets are `Direct`, `Static`, `Indirect`, `Method`, `Interface`;
method selection is `Direct` or `Virtual`. Receiver forms are `Method` and
`Interface`; arguments are `Value`, `Place`, `View`, `OwnedPlace`, `SharedOwner`.
Object origins are `Exact`, `Forwarded`, `Shared`, preserving static view,
complete-object address and dynamic metadata. These are logical components,
not a universal ABI register list. Current `abi.rs`/`lower/call/marshal.rs`
spill/marshal them alongside hidden result storage; future target planning
classifies shapes, shared lowering materializes values, selection assigns ABI
locations, and realization moves them. E02/E05/E07/E12/E13 are evidence;
E19 closes G03's combined call witness gap. LA03, LM05, LM06 and LM08–LM15
deliver the complete call/value surface; E22 crosses it with native pressure.

| Generated/external family | Current construction/domain | Owner and invariant | Evidence / gap | Delivery |
| --- | --- | --- | --- | --- |
| Ordinary source callable bodies | `lower.rs::lower_definition`; `executable_definitions()` includes function, static initializer, initializer, copy constructor, copy assignment, destructor, method bodies | Shared lowered callable; never recreate physically absent bodies from dense declarations | E15, E22; — | Delivered by LA03 and LM05–LM16 |
| Seven helpers per array ID plus primitive slice assignment where applicable: element initializer, element copier, clone, slice clone, element destroyer, release, shared finalizer | `backend/lowering/generated_array/`; retained array types | Shared helper LIR/worklist, explicit recursive calls and retain/free effects; one owner per symbol | E09, E10; — | Six lifecycle families delivered by LM12–LM13; slice clone and primitive slice assignment delivered by LM14 |
| Raw-address complete class copy wrappers | `backend/lowering/generated_array/lifecycle.rs`; retained class dependency closure from array element shapes | Shared helper construction with checked component shapes; recursion broken by ordinary calls | E06, E09; — | Delivered by LM13 |
| Shared handle retain/release helpers | `lower/ownership/helpers.rs`; array element and static shutdown needs | Shared lowered graphs, inherited attribution and visible call clobbers; no source trace frame | E07, E16; G04 closed | Delivered by LM08 |
| Complete class finalizers | `lower/finalize.rs::lower_all`; currently all classes | Shared expansion of destruction plan: `UserBody`, `Field`, `SharedField`, `OptionalSharedField`, `OptionalClassField`, `OptionalField`, `ArrayField`, `Base`; free remains with releasing caller | E06, E07; — | Delivered by LM07–LM08, LM11 and LM13 |
| Exact optional-box finalizers | `lower/optional_box.rs`, `lower/finalize/optional.rs`; `exact_optional` box types | Shared recursive optional payload cleanup; same ordinary lifecycle/call pipeline | E08; G04 for caller | Delivered by LM11 and LM13, including inline-array payload cleanup |
| Program initializer/finalizer | `backend/lowering/static_lifecycle.rs`; verified activation/shutdown coordinator | Shared lowered callables; `ZeroDefault` versus `Explicit` activation, exact reverse shutdown; transitions require no target runtime state | E14 plus shared lowering/native lifecycle tests; — | Delivered by LM16 |
| Static cleanup shapes | `lower/static_lifecycle.rs`; `None`, `CompleteObject`, `OptionalClass`, `Shared`, `OptionalShared`, `AggregateOptional`, `Array` | Shared lowering realizes certified plan only; no backend activation discovery | E08, E14, E15, E22; — | Delivered by LM16 |
| Exported `main` entry wrapper | `backend/lowering/entry.rs` | Target entry ABI plus explicit runtime-marker/initializer/entry/finalizer calls; preserve entry result across shutdown; no synthetic trace frame | E02, E14 plus LM16 failure/trace evidence; — | LA03 minimal; complete lifecycle delivered by LM16 |
| External declared callees | `symbol.rs`, `lower/call.rs`; external link inventory | Symbol reference/signature only, no body; existing scalar C ABI and runtime marker preserved | E02, E11, E22; — | Delivered by LA03 and LM15 |

Runtime call inventory is `ska_rt_alloc`, `ska_rt_free`, `ska_rt_panic`,
`ska_rt_io_standard_handle`, `ska_rt_io_open`, `ska_rt_io_read`,
`ska_rt_io_write`, `ska_rt_io_close`, and the facade's current
`ska_rt_abi_v9` link guard. `ska_rt_trace_top` is TLS data, not a callable.
Allocation failure reporting belongs to shared lowering; free/invalid helper
preconditions retain hard-defect handling; I/O returns status to ordinary
checked library code. User external symbols remain their own reviewed C ABI.
No new runtime service or marker revision is implied by this migration.

| Artifact family/root | Former direct owner | Responsibility / invariant | Evidence | Delivery |
| --- | --- | --- | --- | --- |
| Required runtime entities: `ClassDispatch`, `VirtualFamily`, `InterfaceRequirement`, `FunctionType`, `ArrayLifecycle`, `OptionalLifecycle`, `OptionalBoxLayout`, `StaticStorage`, `LiteralBacking` | `backend/retained_domain.rs`, `planning.rs` | Checked plan consumes narrow certified queries, never analysis internals or mutable certificates | E15, E17, E22 | Delivered by LM04–LM17 |
| Class dispatch/interface witnesses, shared-array and optional-box descriptors | `dispatch.rs`, `layout.rs` | Shared plan identities/dependencies, target encoding; stable dense slots with null only for verified-unused selections | E08, E12, E15 | Class dispatch/interface data delivered by LM06; optional-box and array descriptors delivered by LM11–LM14 |
| Writable static slots, including complete-mode inactive-field fallback | `static_fields.rs` | Certified active domain; fallback only for references in present complete-mode bodies; closure removes dead body/slot together | E14, E15 | Delivered by LM16/LM17 |
| Immutable literal backings, including empty backing | `literal_data.rs`, `lower/strings.rs` | Canonical byte pooling/provenance and explicit metadata references | E11 | Delivered by LM15 |
| Panic-message constants | `lower/terminator.rs::PanicMessagePool` | Exact reason byte strings and reference inventory; source panic also uses ordinary string slice | E03, E11 | Canonical failures delivered by LA03; source panic slices delivered by LM15 |
| Trace strings, contexts, locations | `runtime_trace/{metadata,names}.rs` | Enabled-only source lookup; canonical retained ordering and pooling | E15, E16 | Delivered by LM17 |
| Callable/data references and artifact closure | `artifacts.rs`, `machine.rs` | Typed policy roots and verified callable/data edges determine exact closure after body release; rendered symbols are never graph inputs | E15 | Delivered privately by LM17; LA05 adoption remains |

Dense declarations/layout planning are not executable-body authority. The current
backend deliberately constructs some helper/table families from complete type
inventories, then reachable mode removes unused artifacts. Migrating those
families must not accidentally change complete-mode observability or semantic
retention. Future demand-driven construction needs an explicit disposition and
equivalence evidence; it is not a hidden prerequisite for LA01.

## Trace, observation and error handoffs

| Migration responsibility | Former owner/evidence | Handoff and required check | Delivery |
| --- | --- | --- | --- |
| Source visibility, frame eligibility and initial location | `runtime_trace/activation.rs`, E16 | Shared checked plan/lowering; only eligible source bodies push; helpers inherit outer attribution | Delivered by LM17 |
| Push/pop, call-site replacement, reporting-edge replacement | `runtime_trace/instrumentation.rs`, E16 | Shared ordered trace actions; selection expands explicit TLS/address operations, temporaries and clobbers before placement | Delivered by LA02/LA03 and completed by LM17 |
| Omitted tracing | Facade sources isolation and metadata early omission, E17/E16 | No action/record/lookup/metadata/TLS references; report selection cannot alter policy | Delivered by LM17 |
| Call attribution: `SourceOperation`, `InheritedSourceOperation`, `SourceBodyFromOmittedHelper`, `NonReporting`, `HardDefectOnly`, `ProcessBoundary` | `lower/call/emission.rs`, E16 | Preserve all six meanings through lowered and selected calls; generated source-body entries remain distinct from helper inheritance | Delivered by LM17 |
| Backend planning visits | `planning.rs`, E15/E14 | Current callable phases: `ArrayLegality`, `Legality`, `RuntimeTraceActivation`, `Frame`, `InstructionSelection`; static phases: `Declared`, `Active`, `Initializer`, `Finalizer`, `ConservativeFallback`, `Retained`, `Emitted`. Future phase-local observers preserve exact domains without driving semantics | LA02/LA03 interfaces, LA05 observations |
| Request-local reporting and dump inspection | `reporting`, driver orchestration, E18; borrowed verified checkpoint adapters, E22 and the [AD05 readiness record](LOW_LEVEL_COMPILER_ADOPTION_READINESS.md) | Phase-owned lowered/selected/physical/placement/frame dumps stream only when requested; quiet mode has no renderer and observation failure prevents publication. Typed events and requested metrics cross the public-shaped candidate driver without fabricated deterministic timings | LA05 adapter readiness complete; AD07 production cutover |
| Source diagnostics and driver failure categories | Driver/reporting contract, E18 | Source errors remain frontend-owned; checked phase errors retain their owning context; no error is hidden by filtering or fallback | Private parity complete; LA05 public integration |
| Invalid generated product, target mismatch, stale placement | No current LIR equivalent | Private stage/origin/local-location invariant failure; verifier-owned seals; not a new source error or emitted runtime trap | LA02 virtual verification, LA03 placement/physical checks |

The new observation schema must distinguish checked planning, shared lowering,
selection, placement, realization, verification and closure. The driver currently
observes backend assembly emission as one phase; detailed LIR events do not yet
exist. Do not add public mutable products just for inspection.

## Phase publication and authority handoff

This table records responsibilities; names are conceptual, not new Rust types.
Private checked construction and full lowered callable publication are implemented.
Complete lowered-program closure and parent-bound target declarations are implemented.
Selected authority, checked placement/frame/physical publication and private
native consumption are implemented for the complete private language surface.

| Product | Producer and permitted inputs | Publication obligations | Consumer authority | Observation/error obligation | Implementation owner |
| --- | --- | --- | --- | --- | --- |
| Checked target plan | Backend planning from `BackendInput` and immutable target facts | Valid runtime obligations/layout/component signatures; exact target/profile; fixed layout/signatures; generated inventories have explicit finalization owners | Narrow shared-lowering/selection views, no mutable MIR/certificate access | Planning domains and structured target/layout rejection | Delivered by LA02/LA03 and LM02–LM04 |
| Verified lowered LIR | Shared MIR/lifecycle/helper lowering plus checked plan | Closed callable CFG, single definitions/dominance/edge signatures, memory/effects/trace/artifact references; no opaque lifecycle operation or physical resource; final helper worklist before complete-program publication | Selection consumes immutable executable meaning without reading MIR; edits consume seal and reverify | Canonical dump, requested metrics, stage/origin verifier failure | Delivered by LA02/LA03 and LM05–LM17 |
| Verified selected LIR | Target selector plus lowered product and plan | All introduced CFG/calls/temporaries/clobbers/fixed/tied/resource constraints explicit; target/context bound; target-specific thunks equally verified | Placement consumes graph/operands/resources, no nominal source semantics | Canonical selected dump and target-selection/verification context | LA02 structural APIs; LA03 target schema/verifier |
| Checked placement result | Baseline placer from exact selected callable and target resource descriptions | Independent legality/value-flow/transfer checking, exact snapshot binding, legal scratch/object/save requirements | Realization consumes placements and declared recipes; no reinterpretation of semantic operations | Placement dump, counts and stage/local-location defects | LA03 |
| Verified physical code | Target realization from checked placement, frame requirements and target facts | No remaining virtual/frame references; legal instructions/offsets/edges, alignment/balance/saves and artifact references | Closure/rendering consume code/data references only; no selection, allocation or MIR queries | Independently requested frame/code/placement checkpoints, encoding limits and physical verifier defects | Public-shaped readiness delivered; AD07 production cutover |

## Full private parity checkpoint

The feature admission classifier has been removed. Checked planning projects
the complete verified final-MIR program, and errors now come from the checked
owner that detects an invalid layout, signature, graph, selection, placement,
frame, recipe or closure. Exhaustive matches in shared lowering cover all 42
`MirInstruction` variants, all 19 rvalues, all 20 terminators, all 29 array
instructions and all five I/O operations listed above. Generated source,
lifecycle/helper, entry/coordinator and data definitions close through one typed
worklist and exact publication pipeline.

The following E22 witnesses jointly form the required parity matrix. The first
two cross both MIR schedules, both trace policies and both artifact policies;
the remaining rows supply behavior and value-family dimensions that should not
be multiplied into one excessively slow fixture.

| Required dimension | Exact durable private-pipeline witnesses |
| --- | --- |
| Default/minimal MIR, enabled/omitted tracing, complete/reachable artifacts | `source_execution_matrix_covers_mir_trace_and_artifact_policies`, `aggregate_lifecycle_checkpoint_crosses_every_policy_and_schedule` |
| Source, generated helper, entry and static coordinators | `class_copy_cleanup_and_nested_finalizers_execute_through_the_verified_path`, `nontrivial_array_element_lifecycle_executes_through_generated_helpers`, `static_lifecycle_executes_through_both_artifact_and_trace_policies` |
| Scalar, aggregate result, receiver/origin, alias/place and indirect target | `primitive_integer_float_byte_boolean_and_cast_cells_execute`, `object_initialization_dispatch_and_checked_views_execute_through_the_verified_path`, `scalar_c_calls_return_through_c_and_cross_register_pressure_boundaries` |
| Shared owners, recursive cleanup and container lifecycle | `shared_owners_execute_allocation_transfer_fields_casts_and_finalization`, `aggregate_and_class_optional_lifecycle_executes_through_the_verified_path`, `optional_boxes_publish_access_and_finalize_through_the_verified_path`, `nontrivial_array_element_lifecycle_executes_through_generated_helpers`, `indexed_arrays_and_array_aliases_execute_through_the_verified_path`, `copied_array_slices_execute_through_the_verified_path`, `primitive_slice_assignment_executes_through_the_verified_path` |
| String, I/O, runtime and C boundaries | `literal_strings_and_standard_io_execute_through_the_verified_path`, `standard_io_open_read_and_close_errors_execute_through_the_verified_path`, `source_panic_string_bytes_execute_with_both_trace_policies`, `scalar_c_calls_return_through_c_and_cross_register_pressure_boundaries` |
| Success, reported failure, attribution and pressure | `adversarial_numeric_boundaries_execute_through_the_verified_path`, `checked_division_failure_preserves_runtime_reporting_and_trace_policy`, `failed_checked_cast_reports_at_its_source_operation`, `absent_optional_unwrap_preserves_runtime_reporting_and_trace_policy`, `guarded_optional_mutation_reports_the_language_failure`, `shared_finalizer_failure_preserves_source_attribution_and_stops_before_free`, `destructor_failure_keeps_the_user_body_and_cleanup_site_in_the_trace`, `static_lifecycle_failures_keep_source_frames_and_exclude_coordinators`, the two policy matrices and the C pressure witness |
| Hard-defect negatives and deterministic publication | `independent_native_verification_rejects_corrupt_fields_effects_flags_and_reference_caches`, `invalid_encodings_recipes_dependencies_and_provenance_reject`, `selected_closure_rejects_a_locally_valid_body_pruned_by_its_lower_parent`, `requested_checkpoints_are_independent_deterministic_and_quiet_by_default`, `private_pipeline_artifact_and_checkpoints_are_deterministic_across_processes` |

Structural observations are the checked lowered/selected/placement/frame/physical
inventories asserted by these fixtures, including nonzero outgoing areas,
aggregate destination/receiver roles, trace TLS presence by policy, recursive
helper closure and exact data/callable reconciliation. The retained
[foundation measurement record](../development/LOW_LEVEL_COMPILER_MEASUREMENTS.md)
still supplies the 21-configuration compile/RSS/text/frame/native baseline and
its eleven inconclusive short compile timings. The
[AD05 public-adapter readiness review](LOW_LEVEL_COMPILER_ADOPTION_READINESS.md)
reconciles this matrix with normal driver services and the synthetic target
contracts. AD07 now routes production `skac` through the checked pipeline. The
indexed AD06R pairs accept its measured transitional costs, while
the rolled-back first AD07 attempt showed that this matrix did not cover the
complete repository transition surface. The
[cutover correction](../archive/LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_ROADMAP.md)
covered that gap and passed the full isolated repository gate. The AD07 retry
passed ordinary and long repository gates on the actual default.

Analyses borrow exact immutable products or belong to phase-local sessions;
mutation invalidates them. IDs alone do not certify freshness. Shared immutable
context and streaming observations avoid retaining all intermediate bodies.
These are accepted constraints for LA02 storage/ID decisions, not an instruction
to introduce global caches or a general pass manager.

## Acceptance witnesses and bounded follow-up

| Frozen walkthrough | Current evidence and readiness disposition | Downstream acceptance obligation |
| --- | --- | --- |
| Live arithmetic input with x86 tie versus AArch64 three-address form | E01/E19 plus selected tie, independent placement corruption/value-flow and synthetic three-address/resource tests; G01 closed | Delivered by LA03; no AArch64 execution claim |
| Loop, join and checked signed division | E03/E19 plus dominance, correction-CFG, loop epoch and checked-transfer negatives; G02 closed | Delivered by LA02/LA03 and retained in E22 |
| Object result, receiver triple, integer/float pressure and indirect target | E05/E19 plus checked role assembly, dynamic dispatch selection and native realization; G03 closed | Delivered by LM05–LM06 and E22; AArch64 `x8` remains a synthetic contract witness |
| Original allocation across finalizer and free | E07/E08/E20 plus owner-helper and failing-destructor private-pipeline tests; G04 closed | Delivered by LM08 with metadata/helper hard defects and source destructor attribution retained |
| Width overlap, preserved resources and platform reservations | E02/E05 plus shared/native overlap, partial-preservation, link-register and real x86 assembler/C ABI probes | Delivered by LA03; full AArch64 remains separate |

Phase preparation closed G01–G05 as current-behavior readiness obligations. No wrong-code
defect was found. Fixed homes still hide the future destructive-tie hazard;
native parity does not replace downstream constraint/placement verification.
Canonical byte/boolean coverage remains E01/E02; division property/zero-failure
coverage remains E03. Existing ABI-position/encoding assertions remain owned by
LA03; new semantic witnesses do not depend on temporary registers or offsets.

The live-integer spec has six runs: `negative_dividend`, `negative_divisor`,
`both_negative`, `both_positive`, `minimum_over_negative_one`, and
`maximum_over_two`. Operands and independent expected results come from process
arguments, preventing compile-time folding of the operations under test.
The aggregate spec has one run, `hidden_result_receiver_and_mixed_argument_pressure`;
weighted integer and exact floating results detect lost/permuted components.
Native lifecycle probes use ABI header identity and order, not assembly-text
matches. The count probe invokes the real current release selector; synthetic
finalizer/free bodies are enduring test doubles, never production scaffolding.

### Selected mode coverage (G05 closed)

| Witness / exact selection | Established dimension | Deliberate scope |
| --- | --- | --- |
| `operators/arithmetic::live_integer_inputs::{default,optimization-none,omit-runtime-trace}::<six runs above>` | Default/minimum MIR profiles, enabled/omitted tracing; native arithmetic, signed floor correction, minimum/-1 and maximum/2, joins/loops | Three builds, 18 executions; production reachable artifacts, reporting off |
| `calls/functions::aggregate_pressure::{default,optimization-none,omit-runtime-trace}::hidden_result_receiver_and_mixed_argument_pressure` | Same profile/trace variants; hidden result, receiver triple, integer/SIMD register and stack pressure, direct/indirect calls | Three builds/executions; production reachable artifacts, reporting off |
| E20 count probe; E07 `generated_dynamic_finalizer_executes_derived_then_base_and_frees_once` | Original header across destructive finalizer; ordinary generated dynamic-finalizer integration | Count probe bypasses MIR/traces deliberately to isolate the call-clobber obligation; E16 owns source/helper attribution |
| E17 `backend_input_exposes_sources_only_for_enabled_tracing`, facade/final-seal doctests, `backend_policy_rejects_frontend_state_and_accepts_verified_input_services` | Enabled-only source access; caller cannot attach omitted sources; raw/proof-rich input and mutation authority rejected; frontend phase roots forbidden, source/MIR/seals allowed | Current public visibility and direct source-reference policy only; no internal LIR phase isolation claim |
| E15 `sparse_backend_planning_visits_only_physically_retained_definitions`, `equal_retained_closures_emit_identical_runtime_trace_metadata` | Complete versus sparse bodies with tracing enabled; full/sparse reachable artifact closures identical | Reuses current target planning/trace witnesses rather than duplicating native fixtures |
| E15 `sparse_complete_and_artifact_retained_emission_never_resurrect_absent_bodies` | Complete/reachable artifact modes on sparse MIR with tracing omitted; deterministic repeated emission | Assembler acceptance and absent-body guards; no claim every native case is crossed with both artifact modes |
| E16 `runtime_trace_metadata_omission_never_requests_or_emits_trace_data`, `runtime_trace_frame_mixed_returns_preserve_results_and_restore_null`, `runtime_trace_attribution_native_generated_copy_and_finalizer_chains_omit_helpers` | Enabled/omitted metadata isolation; native trace push/pop and helper/finalizer attribution | Complements the new goldens' result parity without copying their scenarios |
| E18 `observation_preserves_success_artifacts_and_failure_diagnostics` | Quiet, reporting Off and reporting Trace emit identical success artifacts; quiet/Trace failures preserve diagnostics | Existing driver witness; native pressure cases need not also multiply reporting variants |

Run the new native witnesses with `scripts/golden.sh --filter
'**live_integer_inputs**' --filter '**aggregate_pressure**'`. The ordinary
repository gate includes all selected/reused witnesses. No scanner or policy
implementation change, target API extraction or orchestration change was needed.

Negative-test ownership: model regressions cover unfinished CFG, duplicate
definitions, dominance, edge argument type/arity, forbidden payloads/effects,
context/snapshot binding and seal privacy. Native target work owns actual opcode
clobber completeness, illegal physical fixed/tied/overlap assignments, edge
cycles, insufficient scratch, corrupt/stale placement, large offsets and physical
stack/save violations. Complete migration owns production helper recursion,
trace omission/attribution, sparse bodies and full artifact closure parity.
Foundation adoption owns reporting/determinism/default behavior and fallback
removal.

## Joint design questions and measurement readiness

The [frozen model design](../archive/LOW_LEVEL_IR_MODEL_DESIGN_PROPOSAL.md#joint-review-and-promotion-checkpoint)
settles the common LA02 contracts. The archived roadmap records passed readiness checks; concrete
LA03 counterparts below must be resolved before dependent native implementation.
They refine accepted boundaries; they do not reopen shared lowering or
single-definition values:

### Common model readiness

The frozen common contracts are implemented and exercised with private lowered
and synthetic selected consumers. Checked supplied facts are not a production
final-MIR projection. Both stages compile in ordinary builds; synthetic opcodes,
fault injection and malformed storage support remain test-only.

| Contract / actual API | Acceptance evidence | Native counterpart still required |
| --- | --- | --- |
| `plan::CheckedPlan`, `PlanView`, typed declaration IDs and `graph::OwnedArena` | Foreign live contexts/owners, checked bounds, sparse body dispositions, component roles, zero-size layouts and trace-policy rejection | Production fact projection and target capability checking |
| `lir::DraftBuilder`, closed `Operation`/`Terminator` and borrowed `DraftChecks` | Complete scalar/cast cells, calls and indirect targets, object/memory/lifetime forms, all attribution forms, enabled/omitted trace and expanded shared release | Actual MIR/lifecycle/helper construction preserving source evaluation and destruction order |
| Shared `check_graph` and `verify_callable` | Definition/result/type agreement, dominance, unreachable-region rules, simultaneous loop swaps and parallel critical edges; exact constant and success-edge evidence; extent/provenance/effects and trace associations | Native arithmetic recipes, dynamic safety, source initialization and full trace-path parity |
| `lir::VerifiedCallable`, `CompletionReceipt`, `ProgramBuilder`, `VerifiedProgram`, `TargetDeclarations` and `TargetCatalog` | Exact snapshot/context reconciliation, recursive worklist closure, missing/conflicting bodies and data, active statics, typed dependencies, plan-bound catalog freeze and exact parent reconciliation | Concrete native discovery/freeze orchestration and relocations; publication APIs permit callable release before closure |
| `selected::SelectionContext`, `SelectedBuilder`, `Payload`, `ResourceCatalog`, `AbiBindings` and `AbiAreas` | Destructive tie with distinct value IDs, three-address form, overlapping/reserved/partially preserved resources, mixed integer/float ABI pressure, hidden destination and receiver roles, explicit correction CFG and atomic bundles | Real opcode/resource/ABI schema, complete clobbers/effects, canonicalization and indirect-target timing |
| `verify_selected`, mandatory `TargetVerifier`, `VerifiedSelectedCallable`, `SelectedReceipt` and `SelectedProgramBuilder` | Shared and target checks required before authority; malformed descriptions, omitted references and effects, stale derivations, foreign contexts and verified target thunks rejected/covered | A real target verifier plus adversarial assembler/ABI/recipe tests independent of descriptions |
| Stage `LoweredEditor`/`SelectedEditor`, `IdMap`, `LoweredRemap`/`SelectedRemap`, consuming program edits and borrowed `analysis()` | Guard/trace/definition/object/origin relocation, removed-ID rejection, full republication, stale receipt rejection and consuming/non-clone signatures | Native transformations and independently checked transfers/placement bound to the exact selected snapshot |
| Stage `visit`/`dump`, `InspectPayload`, draft and inventory renderers | Worked cases, float bits, malformed drafts, writer failures, varied construction order and independent-process deterministic text | Actual native checkpoints, target formatting, public adapters and requested metrics when phases execute |

The final review additionally covers static read/write effects without explicit
opcode artifact operands: they must contribute typed static dependencies to the
selected receipt. Active statics are valid under either artifact policy;
retained-inactive references are accepted only in complete mode with declared
all-zero physical storage and no lifecycle work. Public compile-fail tests
and maintained phase-boundary guards protect private APIs and dependency owners.
The [living IR guide](../compiler/LOW_LEVEL_IR.md) owns detailed API contracts;
the [archived implementation record](../archive/LOW_LEVEL_IR_MODEL_ROADMAP.md) owns task
history and final gate evidence. Maintained evidence lives with the
[lowered owner](../../crates/skald-compiler/src/backend/lir/tests/mod.rs),
[program owner](../../crates/skald-compiler/src/backend/lir/program/tests/mod.rs)
and [selected publication owner](../../crates/skald-compiler/src/backend/selected/tests/verification/mod.rs),
including the six worked cases, malformed mutations, edits and inspection.

### Target implementation obligations

Freeze actual opcodes, resource footprints, ABI locations and operand timing
before native implementation. Target payloads are trusted private implementations:
`Payload::describe` must be total for malformed drafts and derived from immutable
opcode state. Shared borrows cannot mutate facts or query MIR/source state;
clones used during edits cannot share mutable opcode storage with predecessors.
Rust's generic trait bound does not mechanically enforce these properties. Review
concrete payload types and test descriptor completeness with independent native
recipes; a structural seal is not semantic or physical equivalence proof.

Specify target request discovery and declaration freeze relative to lowered-body
release. Receipts retain authority/dependencies, not executable bodies; streaming
bookkeeping does not reconstruct discarded input. Thunks reference existing
checked signature/layout pools and pass the same target verification as sources.

Baseline stack placement must expose and independently check operand-point
locations, simultaneous edge transfers/cycles, live tied inputs and indirect
targets, scratch/save/ABI requirements, large-offset legalization, frame balance
and physical instructions. It must work without allocation. Atomic bundles admit
no inserted transfers or hidden CFG. Native pipelines must require the new path,
with explicit eligibility and no silent legacy fallback. Preserve sparse bodies,
trace omission, complete/reachable artifacts and public error categories.

The existing [measurement harness](../../scripts/measure_cleanup_baseline.py)
already records compiler/runtime/source identities, three compile samples by
default, native warmups/repeats, compiler wall/RSS summaries, repeated assembly
hashes, assembly byte size, total executable bytes, pass/analysis observations,
and native result digests. Native enabled/omitted workload pairs alternate order.
The complete pre-migration baseline at `9e3cebb1` is now
[durably retained](../development/LOW_LEVEL_COMPILER_MEASUREMENTS.md#reviewed-pre-migration-baseline).
Its equivalent-build cost comparison remains inconclusive for eleven short
compile timings; all required metrics and correctness/identity evidence are
complete. AD06R recaptured both roles with one compatible current harness and
accepted the repeated candidate costs explicitly.

Phase preparation closed the six collection/comparison gaps identified by its initial review. The
[foundation protocol](../development/LOW_LEVEL_COMPILER_MEASUREMENTS.md) is the
authoritative procedure; collection extends the same cleanup entry point.

| Original capability gap | Implemented disposition |
| --- | --- |
| Frozen corpus and historical-binary identity | Version-1 manifest, hashed source/stdlib/expected bytes; explicit binary commit/dirty/profile/toolchain/flags attestations and hashes, separate collecting-checkout identity |
| Paired compiler measurements | Compile and native warmups/repetitions alternate baseline/candidate order; raw ordered events retained |
| Required counts and repeat protocol | Defaults/minima five compile/nine native, warmups; comparison requires distinct paired captures; explicit smoke/subset captures cannot qualify adoption |
| Target code/frame metrics | ELF text-section sizes, fixed frame bytes, peak explicit stack reservations and direct static frame-memory operands; supported recipes have small fixtures, unknown shapes are unsupported |
| Raw samples/provenance/reporting and retention | Full reports, copied manifest, repeated assembly, untimed reporting equivalence/observations, tool/host/input/harness identities; checked-in raw reports/manifest/build record/untimed output/comparison plus hashes and untimed verification |
| Classification | Per-workload incompatibility, semantic/report/determinism invalidity, missing/noisy evidence, repeated 10% timing/15% RSS/text review gates and strict twice-larger-MAD rule; frame changes separately visible |

An additional runtime-input scalar/call/division kernel covers the material
pipeline gap left by the existing recursion/range/trace workloads. Inputs
`17 1000000` and independent checksum `-993156` are frozen in the manifest.
No standard-library refactoring is required. E21 fixes the generated retain
helper's exhaustion-call alignment defect found while checking frame recipes;
The measured revision `9e3cebb1` includes that correction. Two independent full
captures use the same preserved binary with 15 compile/31 native samples per
role/workload, warmups and reversed alternating order. All 21 configurations'
artifact/static metrics agree across roles/captures; native digests match the
manifest and reporting emits equivalent assembly. No metrics or semantic evidence
are absent. Noisy compile classifications are retained without changing policy;
they remain an adoption obligation. The measurement guide owns exact results,
retention, host limits and requalification instructions.


## Contract reconciliation and transition disposition

The frozen design is a future contract. Current fixed homes, physical scratch
choices, target-owned lifecycle expansion, discarded call-attribution enum and
helper generation outside ordinary body lowering are expected migration work,
not discrepancies requiring a silent design amendment. The current artifact
graph uses symbol strings inside typed machine variants; typed artifact identity
is a later representation improvement, and assembly parsing is not introduced.

Preparation required no frozen-contract amendment, Rust extraction, production
bridge, rollout gate, scanner exception or exploratory phase product. The retain
helper's exhaustion-call alignment correction and private native probe are
enduring ABI protection. Boundary/privacy tests, live-input/aggregate goldens,
the opt-in measurement protocol and retained raw evidence have continuing owners.
The original cleanup workload definitions are unchanged. Existing lowering
remains production code until LA05 retires it; baseline stack placement is a
future implementation, not a bridge due for removal now.

Future changes must record their introducing commit and removal/transfer owner
in the child and program ledgers, even after local commits. This record is
maintained through LA05, which reconciles its obligations and archives it.

### Retained model artifacts and removal owners

The table below preserves the **pre-adoption removal plan**. Its pending
allowance language is historical: production consumes the checked phases, and
the AD08 [retirement ledger](LOW_LEVEL_COMPILER_ADOPTION_RETIREMENT.md)
records the final per-owner annotation counts and continuing test/portability
reasons. The AD10 cumulative review will recheck those retained surfaces. No
model item remains solely to bridge to a removed direct emitter.

Cumulative review found no provisional seals, placeholder placement, production
switch, compatibility alias or abandoned emitter. LM04 removed the unused
`DataKey::TraceRecord` identity rather than carrying it into executable work;
callable-local trace records remain LIR objects. Draft adapters are independent
verifier inputs; synthetic targets and malformed fixtures are durable regression
machinery. The exact shared failure bytes remain production-used; the legacy
MIR-to-message mapping retires with legacy lowering.

Private delivered APIs presently have test consumers and compile in ordinary
builds. Item-scoped `cfg_attr(not(test), allow(dead_code))` and private facade
`allow(unused_imports)` remain justified until native consumers land. Test builds
retain those lint checks. Remove each allowance as its API is consumed; trim
unused exports rather than widen visibility or gate the model under `cfg(test)`.

| Exact owner / principal symbols | Removal owner / retention criterion |
| --- | --- |
| `backend/effects.rs`: `MemoryRegion`, `Effect`, `Effects` and their checked set/remapping methods | First native effect/verification consumers; conservative barriers remain durable |
| `backend/plan/{facts,identities,check,view,services,semantic,resources}.rs`, `plan/mod.rs`: `PlanFacts`, `CheckedPlan`, `PlanView`, typed IDs/declarations, checked services/semantic/resource catalogs and explicit re-export groups | LM04 confirmed every remaining fact has an LM05–LM17 executable consumer; retire item allowances as those consumers land and the residual facade allowance at LA05 |
| `backend/graph/{arena,edit}.rs`, `graph/verify/{model,check,analysis}.rs`, `graph/mod.rs`: `OwnedArena`, `IdMap`, `GraphView`, `check_graph`, `GraphSession` and explicit re-export groups | First native graph/analysis/edit consumers; shared algorithm stays durable |
| `backend/lir/{model,scalar,builder,schema,read,call,trace,observable}.rs`, `lir/graph/{storage,operands}.rs`: draft records, `DraftBuilder`, `DraftChecks` and graph adapter impls | First native lowered construction/checking consumers; remaining vocabulary with complete migration |
| `backend/lir/verify/{check,domains,memory,trace,lift,failure,publication}.rs`: full checking helpers, structured failures, `VerifiedCallable` and `CompletionReceipt` | First native lowered verification/publication consumer; no replacement with builder trust |
| `backend/lir/program/{inventory,data,target}.rs`: `ProgramBuilder`, `VerifiedProgram`, data validation, `TargetDeclarations`, `TargetCatalog` | First native inventory/discovery consumer; preserve streaming receipts, plan freeze and exact parent reconciliation |
| `backend/selected/{storage,context,builder,graph,abi,resources,description}.rs`: `SelectedDraft`, `SelectionContext`, `SelectedBuilder`, `Payload`, ABI/resource records and descriptions | Real target schema/selection consumer; retain immutable opcode-derived descriptions |
| `backend/selected/verify/{check,descriptors,failure,publication,program}.rs`: shared checking helpers, `TargetVerifier`, `VerifiedSelectedCallable`, `SelectedReceipt`, `SelectedProgramBuilder` | First native selected verification consumer; both shared and target checks remain mandatory |
| `backend/{lir,selected}/edit/{mod,editor,rebuild}.rs`, `lir/edit/split.rs`: `LoweredEditor`, `SelectedEditor`, `LoweredRemap`, `SelectedRemap`, remapping/rebuilding and split helpers | Native edits/analysis consumers; retain consuming authority and full reverification |
| `backend/{inspection,lir/inspect,selected/inspect}.rs`, `backend/{placement,frame}/inspect.rs`, physical publication, and their explicit facade groups: visitors/renderers, immutable enumeration, and borrowed checkpoint presentation | Consumed by the request-local driver low-level inspection service; retain render-only borrowed authority and trim remaining unrelated allowances during adoption cleanup |

These rows transfer all scoped allowances in the named files, not just their
principal APIs. Locate individual annotated items with `rg -n 'cfg_attr\(not\(test\), allow' crates/skald-compiler/src/backend` and inspect the item immediately
following each annotation. The archived child ledger records introducing commits;
subsequent native roadmaps must ledger any allowances still pending at closure.

## Preparation handoff and next designs

The [model/construction/verification design](../archive/LOW_LEVEL_IR_MODEL_DESIGN_PROPOSAL.md)
is accepted, frozen and implemented. Its [archived roadmap](../archive/LOW_LEVEL_IR_MODEL_ROADMAP.md)
records cumulative review and artifact-free validation. The
[common readiness record](#common-model-readiness) and
[retained artifacts](#retained-model-artifacts-and-removal-owners) remain the
handoff through adoption. The architecture program and cleanup audit's A22
remain in progress: full private parity does not deliver production adoption or
allocation.
The [accepted, frozen native target design](../archive/TARGET_SELECTION_PHYSICAL_REALIZATION_DESIGN_PROPOSAL.md)
and [completed roadmap](../archive/TARGET_SELECTION_PHYSICAL_REALIZATION_ROADMAP.md)
define and implement the private pipeline. The
[owning model amendment](../archive/LOW_LEVEL_IR_MODEL_DESIGN_PROPOSAL.md#accepted-streaming-publication-amendment)
accepts plan-bound target catalogs and final exact-receipt reconciliation. The
amendment is implemented in publication APIs: catalogs bind the checked plan,
source selection requires genuine verified callables, and selected closure
reconciles exact executable receipts against its borrowed finalized lower parent.
Owner regressions cover body release before closure, discarded discovery authority,
stale replacement, missing thunks and bound-parent edits. Native orchestration,
checked placement/frame/physical publication and exact final closure are complete
for the full private language surface.

The pipeline hardening matrix crosses default/minimal MIR, enabled/omitted tracing
and complete/reachable artifacts. Focused native cases cover all unordered NaN
predicates, both upper-half unsigned float conversion directions, signed minimum
division, negative floor quotient/remainder, original full-width shift counts,
destructive live ties and values preserved across a seven-integer call; the C
boundary also covers nine floating arguments and a nonzero outgoing frame area.
Independent synthetic-target tests keep shared placement/frame contracts based on
resource units, overlapping widths, partial preservation and link-role policy
rather than x86 register names or frame layout.

Requested lowered, selected, physical, placement and frame checkpoints are
verified-owner output and deterministic both within and across processes. Quiet
mode supplies no writer or renderer, and a writer failure prevents publication.
A small all-checkpoint shift/call fixture produced 217,376 bytes of checkpoint
text and 5,476 bytes of assembly (222,852 bytes combined), with 256-, 64- and
48-byte frames. This is exploratory structural evidence only: it sets no format,
size or performance threshold. LA05 should assess stage selection, streaming and
possible presentation-layer deduplication when designing public adapters.

Carry these accepted constraints into the native design:

- Layout-specialized shared lowering expands lifecycle work before publication.
  Checked planning, lowered LIR, selected LIR, placement and physical realization
  have separate payloads and verification authority bound to one context/target
  and exact input snapshot.
- Machine values have one definition, dominance and simultaneous block-edge
  arguments. Semantic MIR locals remain memory; SSA conversion and scalar
  promotion are separate work. Lowered LIR contains no physical registers,
  target instructions or concrete frame offsets.
- Selection exposes complete CFG, ABI components, effects, clobbers and trace
  requirements. Target realization owns physical ABI assignment, frames,
  declared scratch and bounded legalization. Baseline stack placement needs an
  independent checker and must be complete without register allocation.
- Final-MIR authority, sparse executable bodies, certified statics, stable
  dispatch, trace omission and typed artifact dependencies remain explicit.
  There is no second semantic reachability calculation or assembly dependency
  inference. AArch64 witnesses guide contracts without claiming a second backend.

| Owner | Remaining deliverable / exit obligation |
| --- | --- |
| LA02 | Complete: checked declarations, full lowered vocabulary/verification/publication, program inventories/target extensions, selected structural and mandatory target verification, consuming edits, snapshot analysis and deterministic inspection; native obligations transferred above |
| LA03 | Complete private scalar/control-flow/call pipeline: target resources, selection, checked baseline placement, symbolic frames, physical verification/closure, hardened x86 execution and synthetic target contract witnesses. Its private gate and observation adapters transfer to LA05 |
| LA04 | Complete: the [accepted design](../archive/COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_DESIGN_PROPOSAL.md) and [archived roadmap](../archive/COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_ROADMAP.md) deliver full operation/helper migration and native parity for lifecycle, objects, optionals, arrays, strings, I/O, aggregate calls/results, dispatch, generated helpers, entry/static initialization/shutdown and complete-mode inactive statics |
| LA05 | In progress: public observations, reporting/determinism parity, foundation cost acceptance, full-suite correction, and AD07 production cutover are complete; AD08–AD10 own direct-path removal, living contracts, and cumulative review |
| LA06 | Separate allocation design, implementation/checking and measured adoption after foundation consolidation |

Use the existing named witnesses, acceptance walkthroughs and future negative-test
ownership above when scheduling tests; current-backend success is not evidence
that native recipes, transfers or a placement checker pass.

The [pre-migration record](../development/LOW_LEVEL_COMPILER_MEASUREMENTS.md#reviewed-pre-migration-baseline)
at `9e3cebb1` retains all 21 supported configurations, exact observations,
deterministic artifacts and two full equivalent-build captures. Eleven compile
timings remain inconclusive under the frozen policy. AD06R retains new
compatible full legacy/candidate pairs, resolves its one noisy native metric,
and explicitly accepts every repeated review cost for production cutover.

Closing review made stack-register writes in the second operand of `xchg`/`xadd`
and unsupported `loop` control flow conservatively unsupported. Untimed review
of all 4,396 role/capture callable observations found no change to retained
metrics. Original evidence and its historical harness identity remain untouched.
The guard changes the current harness fingerprint: future paired comparisons
must recapture the preserved baseline and candidate with one compatible harness,
as the measurement procedure requires. No timing recapture is needed for this
preparation closure.

### Native target fact readiness

[Native x86 resource/ABI contracts](../compiler/X86_NATIVE_CONTRACTS.md) now provide
immutable checked register banks/views, conservative overlap/preservation,
reservations, complete caller clobbers and component-role classification over
checked signatures. Owner tests cross-check the legacy classifier at argument
pressure and hidden-destination/receiver/alias boundaries. Numeric/call/trace
opcode/event walkthroughs were frozen for downstream target consumers before
native execution evidence. Public/default production emission was unchanged at
that checkpoint; AD07 later adopted the checked pipeline.

[Signature-boundary slot validation](../archive/LOW_LEVEL_COMPILER_ARCHITECTURE_DISCOVERIES.md#abi-slot-shapes-must-be-local-to-the-signature-boundary)
is resolved: one selection context now validates per-signature shapes. Shared
publication tests cover heterogeneous outgoing slot zero in one graph; native
publication tests cover heterogeneous incoming slot zero and strict negatives.

## Private planning and lowering readiness

Whole-program checked planning now projects the physically retained final-MIR
domain, including uncalled bodies, signatures, every payload, storage and place.
Complete emission declares every generated family; reachable emission uses
certified runtime obligations. Sparse declarations remain absent rather than
being resurrected. There is no feature allowlist or structured unsupported
program result.

`backend::planning` freezes checked semantic layout identities, canonical higher-order
code signatures, source/entry declarations, C/runtime declarations, failure data
and enabled-only owned trace metadata. It borrows the inspected MIR snapshot only
for `backend::lowering`; later phases consume immutable views. Public emission remains
legacy. This is planning/projection evidence; E22 owns executable native parity.
The semantic catalog now includes exact/complete class and shared-allocation
layouts, base/field offsets, destruction order, recursive optional/optional-box
and array layouts, element lifecycle plans, object-view component shapes and
runtime membership, virtual/interface/conformance identities, method slots and
per-class dispatch selections. Independent supplied-fact checks cover foreign
identities, recursive and overflowing layouts, missing dynamic metadata and
membership/layout disagreement. Aggregate, alias and receiver signatures bind
caller-provided addresses and object origins directly at shared-lowering entry;
dynamic dispatch and nontrivial lifecycle retain later executable owners.
Ordinary scalar memory/control-flow bodies now publish genuine lower receipts
through the shared builder, full callable checker and lower inventory worklist.
[Owner tests](../../crates/skald-compiler/src/backend/lowering/tests/mod.rs) cover
loops/joins, typed primitive predicates and memory, canonical code addresses,
raw float bits, sparse identities, duplicate successors and retained unreachable
blocks. Malformed construction and foreign contexts cannot acquire a receipt.
This proves the source-to-lowered boundary, not executable native equivalence or
native program realization. Guarded numeric operations and all primitive
cast cells now publish with exact secured-value evidence; reporting preserves
failure messages, effects and source origins. Numeric owner regressions execute
constant lowered fixtures with an independent small oracle, reject forged/bypassed
guards, exercise loop definitions, and cover float range/NaN/infinity boundaries
and exact bit payloads. Real normalized bit-intrinsic bodies and their wrapper callers now publish through
the complete lower worklist. Direct, indirect, scalar C extern and sparse static
method calls use exact canonical signatures. Enabled source frames freeze their
initial location, associate updates immediately with calls/reporters, preserve
results before return pop and keep failure updates off successful guard paths.
Omitted lowering needs no source database or trace/TLS facts. Generated entry
calls the runtime ABI marker then language main, without a source frame or
invented statics coordinators. Frozen failure and enabled trace data materialize
with checked relocations. A streaming consumer receives each verified body;
complete shared lower closure retains exact receipts, not all callable drafts.
Consumer failure cannot publish a complete inventory witness.

LM05 added checked complex-place formation from semantic base, field, optional,
array, static and shared-allocation facts. Object origins remain explicit
static/complete/metadata values, including forwarded alias and shared-header
forms. Direct calls assemble hidden destinations, aggregate values, aliases,
shared owners and receiver triples from logical roles before selection. Existing
mixed-bank pressure, verifier-corruption and physical-realization witnesses
cover that common boundary; a source-derived regression covers projected fields,
aggregate parameters, aliases and forwarded direct receivers. Trivial class
cleanup is a semantic no-op; LM07–LM14 later completed every nontrivial
lifecycle body.

LM06 adds checked direct, virtual and interface dispatch, runtime membership,
success-only checked views and initializer calls into final destinations.
Typed metadata edges retain the exact dispatch data and generated finalizer
needed by reachable object code.

LM07 expands user and synthesized class copy through certified base/field plans,
including alias-safe self assignment for scalar and nested class fields. Cleanup
calls generated complete-class finalizers in the MIR-recorded reverse completion
order after return values have been secured. Finalizers execute user bodies,
nested class fields and bases in certified order through ordinary verified LIR;
their reserved worklist dependencies close nested and inheritance graphs without
recursive body construction. User destructors keep source trace frames, while
generated wrapper calls use inherited operation attribution. At that checkpoint,
shared, optional and array lifecycle steps remained assigned to LM08, LM11 and
LM13 respectively.

LM08 gives shared class owners a complete checked lowering path. Owner storage
uses the common handle layout across locals, parameters and scalar returns;
allocation and publication keep construction unpublished until the selected
initializer completes. Copies, owner-producing casts and synthesized shared
field copies call one generated retain helper, while cleanup and shared-field
destruction call one generated release helper. Their verified graphs make null,
zero, immortal and exhausted counts explicit. Last release stores zero before
loading the dynamic finalizer, passes the payload address, and preserves the
original entry handle across the visible call for the subsequent runtime free.
Generated attribution and exact dependency receipts close through the ordinary
worklist. Native tests exercise transfers, self replacement, dynamic views,
one-time finalization and failing destructors through the real runtime.

The aggregate/lifecycle checkpoint reconciles the LM05–LM08 inventory as one
executable slice. A mixed class hierarchy combines aggregate results, inline
copy and cleanup, shared fields, owner casts, interface dispatch and argument
pressure across both MIR schedules, trace policies and artifact policies. Its
lowered and selected observations retain result/receiver/runtime call roles,
allocation and free effects, hard and reported failure paths, and inherited
generated attribution. Complete artifact emission now retains the implemented
class and shared-owner families without eagerly inventing raw class-copy
wrappers; those wrappers remain owned by array-element lifecycle. No object or
shared-core exception remains before optional and array lowering begins.

LM10 delivers the scalar optional slice. Primitive optionals keep their checked
tagged layout and branch before reading an absent payload. Nullable shared-owner
optionals use the null niche at call boundaries and expand conditional retain,
release, return and unwrap into ordinary checked LIR. Synthesized class copy and
finalization apply the same rules to optional shared fields. These forms have no
view counter or pinned mutation state; their guard operations remain absent,
while aggregate, class and boxed optional guards stay explicitly owned by LM11.
Native evidence covers all primitive payload kinds, absent and present values,
shared self-assignment and lifetime, ABI pressure, exact access failure and both
artifact policies without adding an optional-specific selected or physical
operation.

LM03 adds the complete immutable resource catalog. Planning now owns active and
retained-inactive static dispositions, activation/reverse-shutdown records,
literal and failure backing, trace/TLS records, dispatch/container descriptors,
all runtime service declarations, generated helper identities/dependencies and
complete/reachable roots. Reachable projection filters helper/metadata families
through the certified runtime-entity set and rejects retained inactive accesses;
complete projection preserves only typed all-zero inactive storage. Independent
checking rejects missing storage, lifecycle promotion, forged data identities,
relocation categories/addends and invalid roots. Shared data lowering consumes
these exact recipes, and completion receipts reconcile generated dependencies
without retaining executable drafts. LM05–LM16 now execute the planned helpers,
descriptors and static lifecycle; LM17 owns the remaining cross-cutting trace
and artifact-closure reconciliation.

### Complete-fact checkpoint

LM04 reconciled every operation, generated-body and data row above against the
checked plan. The plan now contains all information that later tasks may consume;
the remaining owners below are executable owners only. No LM05–LM17 task may
call a legacy layout, dispatch, retention, trace or static planner.

| Coverage rows | Checked input available at LM04 | Remaining executable owner |
| --- | --- | --- |
| Scalar operations, guarded numeric cells, primitive casts and ordinary CFG | Typed signatures/layouts, failure data and guard associations | Delivered pipeline retained as the common base; family-specific terminators complete with LM05–LM15 |
| Complex places, object origins, aggregate results, aliases and receiver components | Exact/complete layouts, field/base offsets, object-view components and role-based signatures | Delivered by LM05, LM06 checked-view binding and LM14 array-alias binding |
| Direct/virtual/interface dispatch, checked views, object casts and object initialization | Membership, conformance, method slots, dispatch targets and descriptor recipes | Delivered by LM06; owner-producing shared casts remain with LM08 |
| Copy, cleanup, destruction and complete-class finalizers | Selected copy operations, ordered destruction steps and generated declarations/dependencies | Delivered by LM07–LM08, LM11 and LM13 for all scalar, class, optional, shared and array steps |
| Shared allocation, transfer, reference counts and retain/release helpers | Shared header/allocation layouts, runtime services and recursive helper identities | Delivered by LM08 for class owners; wrapper/container owners reuse this core in LM10–LM14 |
| Primitive and shared-owner optional operations | Optional layout/storage facts and shared lifecycle operations | Delivered by LM10; aggregate/class/boxed guards remain LM11 |
| Aggregate/class optionals, optional views and optional boxes | Recursive optional layouts, object views, box layers/allocation and finalizer dependencies | Delivered by LM11; inline-array payload lifecycle delivered by LM13 |
| Array storage, construction, indexing, positions and anchors | Descriptor/element layouts, strides, bounds and descriptor recipes | Delivered by LM12–LM14 for inline, shared, optional-shared, indexed and slice protocols |
| Array copy/assignment/destruction, seven universal generated array helpers and the primitive slice-assignment helper | Element lifecycle facts plus canonical recursive helper declarations/dependencies | Six lifecycle families delivered by LM13; range clone and primitive slice assignment delivered by LM14 |
| Indexed construction, element lists, slices and array aliases | Array layouts, operation identities and failure-message resources | Delivered by LM14 |
| String literals, panic slices and five standard I/O operations | Literal recipes, runtime service signatures/effects and failure data | Delivered by LM15 |
| Active static initialization, reverse shutdown, retained-inactive storage and process entry | Certified dispositions, activation/shutdown records, coordinators and complete/reachable roots | Delivered by LM16 |
| Enabled/omitted tracing, TLS, metadata, all data definitions and artifact closure | Owned trace facts, exact initializers/relocations, generated receipts and typed root/dependency sets | Delivered by LM17 |

The combined plan regression exercises an aggregate hidden result, all three
receiver components, mutually recursive generated helpers and retained-inactive
all-zero storage under both x86-64/System V and AArch64/AAPCS64 profiles. This is
a portability check of the target-neutral boundary, not an AArch64 backend. The
audit removed the unused `DataKey::TraceRecord`; trace activation records are
callable-local LIR objects, while static trace resources remain bytes, contexts,
locations and TLS. No frozen-design amendment or unresolved representation
decision remains.

This qualifies shared program closure, not native execution or trace recipes.
`ReportFailure` preserves the mandatory reporter/defensive-trap contract; the
native numeric selector now declares its canonical atomic call/UD2 recipe. Trace TLS zero
storage remains a target artifact obligation. Ordinary native graphs publish through
joint shared/independent native verification, preserving lower maps and recipe
origins, declared scratch/flag bundles and distinct branch transfer forwarders.
Native tests cover unordered comparisons, malformed fields/effects/resources,
object address substitution, consuming rebuilds and stale witnesses. No selected
value has a stack home; these are schema/publication witnesses, not native
execution evidence. Numeric cells now expose RAX/RDX divide pairs, nonaliasing
divisors, tied CL shifts and explicit conversion cells. Correction CFG discharges
floor/MIN overflow, unsigned rounding and float high-range handling before
publication. Independent checking validates guards, original sources, correction
constants and result associations; consuming splits/rebuilds remap all metadata.
The test-only selected-cell interpreter checks all primitive casts, exact bit
payloads and numeric boundaries against independent references, including loops
and preceding correction joins. Reporter signature, ABI, effects and exact
message/length are checked independently. A call's trace-state barrier does not
request caller TLS; explicit trace accesses still require enabled policy and
TLS authority. Native call/trace selection now covers the complete private pipeline,
including entry, indirect targets, pressure slots, nonreturning calls, both trace
policies and selected-program closure after body release. Concrete trace sequence
and frame checks use frozen parent facts. Typed physical-program closure streams
checked fragments and reconciles exact finalized parents before assembly
publication. The private whole-program pipeline drives planned source through
projection, frozen discovery, lowering, selection, baseline placement, symbolic
frames, physical verification and exact artifact closure without fallback. Native
execution covers the explicit trace/MIR/artifact-policy matrix, primitive and
failure paths, secured indirect calls and bidirectional scalar C boundaries,
including seven-integer/nine-floating pressure. The runtime-owned ABI marker and
trace TLS spellings remain unchanged; public/default emission remains legacy.

Shared placement drafts now borrow the exact selected publication, distinguish
private value storage from semantic objects and signature-keyed ABI slots, and
name all operand/scratch/edge assignments and explicit transfer points.
Structural validation grants no availability or realization authority. The
[placement checking contract](../compiler/PLACEMENT_CHECKING.md) fixes finite
contents, definition epochs, simultaneous parameter rebinding, conservative
joins, work bounds and deterministic rejection. Independent owner-local
counterexamples exercise copy cycles, loop epochs, duplicate edges, protected
targets and partial preservation; a native-owner probe uses the canonical x86
catalog. Independent placement checking now consumes drafts into a privately
constructed immutable checked product after static legality, finite convergence
and strict replay. Hand-written register placements, genuine native call results
and deliberate transfer/event/join/scratch/preservation corruption exercise the
same interface. The semantic action oracle remains independent; bounded genuine
selected-graph tests cover deterministic convergence outcomes without retaining
a duplicate solver. Native checking supplies canonical preservation promises,
ABI footprints and explicit move recipes.
The shared baseline now assigns deterministic unique homes, descriptor-local
resources and explicit entry, operand, ABI and edge transfers. A separate shared
parallel-copy resolver uses typed point-local cycle storage and legal declared
working resources. Native baseline output passes the same independent checker
as manual register placements. Tests cover simultaneous-copy semantics, request
permutations, loop swaps, mixed banks, pressure, calls, tracing and entry.
Checked frame plans now borrow exact checked placement and combine selected
objects, explicit storage and validated signature-local ABI layouts. Native
limits, fixed outgoing areas and synthetic narrow addressing/result/link roles
are covered by owner-local tests. Typed [physical drafts](../compiler/PHYSICAL_REALIZATION.md)
now expand the exact checked inputs with concrete native operands, ordered transfers,
bounded recipes and frame actions. Independent physical checking now consumes
drafts into immutable exact-parent publications after encoding, finite recipe,
reference and CFG stack/preservation checks. Requested-only inspection and
cloneable body-free receipts are implemented. Typed program closure retains those
receipts and dependencies while storing callable text privately, then publishes
assembly only after complete selected, data and fragment reconciliation. E22
supplies full-language private execution parity; production adoption remains
separate in LA05.
