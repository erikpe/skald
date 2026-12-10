# Archived Implementation Roadmaps

This directory contains completed implementation plans. They preserve the
reasoning, task breakdown, and acceptance criteria used while building the
current compiler, but they are historical records rather than descriptions of
the current architecture or language surface.

For current information, use:

- [the language overview](../language/README.md);
- [language and compiler status](../language/STATUS.md);
- [the implemented grammar](../language/GRAMMAR.md);
- [the module-system language contract](../language/MODULES_AND_INTEROP.md);
- [the compiler architecture](../compiler/README.md);
- [compiler phases and IR](../compiler/PHASES_AND_IR.md);
- [the module-system compiler contract](../compiler/MODULE_SYSTEM.md);
- [the backend and target contract](../compiler/BACKEND.md);
- [the runtime ABI](../compiler/RUNTIME_ABI.md);
- [driver and artifacts](../compiler/DRIVER_AND_ARTIFACTS.md);
- [structured compiler reporting](../compiler/REPORTING.md);
- [the development workflow](../development/README.md);
- [testing](../development/TESTING.md);
- [debugging the compiler](../development/DEBUGGING.md);
- [active and planned roadmaps](../roadmaps/README.md).

Archived plans:

- [Standard scalar math frozen design](STANDARD_MATH_DESIGN_PROPOSAL.md)
- [Standard scalar math library delivery](STANDARD_MATH_ROADMAP.md)
- [Arbitrary-precision integer standard library](BIGINT_STANDARD_LIBRARY_ROADMAP.md)
- [BigInt standard library resolved discoveries](BIGINT_STANDARD_LIBRARY_DISCOVERIES.md)
- [x86 integer compare-to-branch fusion eligibility audit](X86_INTEGER_COMPARE_BRANCH_FUSION_INVESTIGATION.md)
- [x86 integer compare-to-branch fusion frozen design](X86_INTEGER_COMPARE_BRANCH_FUSION_DESIGN_PROPOSAL.md)
- [x86 integer compare-to-branch fusion measured delivery](X86_INTEGER_COMPARE_BRANCH_FUSION_ROADMAP.md)
- [x86 integer-immediate formation frozen design](X86_INTEGER_IMMEDIATE_FORMATION_DESIGN_PROPOSAL.md)
- [x86 integer-immediate formation measured no-go](X86_INTEGER_IMMEDIATE_FORMATION_ROADMAP.md)
- [Compact native trace emission](COMPACT_NATIVE_TRACE_EMISSION_ROADMAP.md)
- [Native assembly readability frozen design](NATIVE_ASSEMBLY_READABILITY_DESIGN_PROPOSAL.md)
- [Native assembly readability](NATIVE_ASSEMBLY_READABILITY_ROADMAP.md)
- [Native assembly readability resolved discovery](NATIVE_ASSEMBLY_READABILITY_DISCOVERIES.md)
- [Checked register allocation frozen design](REGISTER_ALLOCATION_DESIGN_PROPOSAL.md)
- [Register-allocation compatibility review](REGISTER_ALLOCATION_COMPATIBILITY_REVIEW.md)
- [Checked register allocation](REGISTER_ALLOCATION_ROADMAP.md)
- [Register-allocation resolved discoveries](REGISTER_ALLOCATION_DISCOVERIES.md)
- [Low-level native baseline recovery investigation](LOW_LEVEL_NATIVE_BASELINE_RECOVERY_INVESTIGATION.md)
- [Baseline native emission cleanup frozen design](BASELINE_NATIVE_EMISSION_CLEANUP_DESIGN_PROPOSAL.md)
- [Baseline native emission cleanup](BASELINE_NATIVE_EMISSION_CLEANUP_ROADMAP.md)
- [x86 address-mode formation frozen design](X86_ADDRESS_MODE_FORMATION_DESIGN_PROPOSAL.md)
- [x86 address-mode formation](X86_ADDRESS_MODE_FORMATION_ROADMAP.md)
- [Low-level compiler cutover correction frozen design](LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_DESIGN_PROPOSAL.md)
- [Low-level compiler cutover correction](LOW_LEVEL_COMPILER_CUTOVER_CORRECTION_ROADMAP.md)
- [Low-level compiler consolidation and adoption frozen design](LOW_LEVEL_COMPILER_ADOPTION_DESIGN_PROPOSAL.md)
- [Low-level compiler consolidation and adoption](LOW_LEVEL_COMPILER_ADOPTION_ROADMAP.md)
- [Low-level compiler migration coverage](LOW_LEVEL_COMPILER_MIGRATION_COVERAGE.md)
- [Low-level compiler adoption inventory](LOW_LEVEL_COMPILER_ADOPTION_INVENTORY.md)
- [Low-level compiler public-adapter readiness](LOW_LEVEL_COMPILER_ADOPTION_READINESS.md)
- [Low-level compiler direct-backend retirement](LOW_LEVEL_COMPILER_ADOPTION_RETIREMENT.md)
- [Placement checking scalability frozen design](PLACEMENT_CHECKING_SCALABILITY_DESIGN_PROPOSAL.md)
- [Placement checking scalability](PLACEMENT_CHECKING_SCALABILITY_ROADMAP.md)
- [Complete low-level lowering migration resolved discoveries](COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_DISCOVERIES.md)
- [Complete low-level lowering migration frozen design](COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_DESIGN_PROPOSAL.md)
- [Complete low-level lowering migration](COMPLETE_LOW_LEVEL_LOWERING_MIGRATION_ROADMAP.md)
- [Low-level compiler architecture resolved discoveries](LOW_LEVEL_COMPILER_ARCHITECTURE_DISCOVERIES.md)
- [Target selection, checked placement and physical realization frozen design](TARGET_SELECTION_PHYSICAL_REALIZATION_DESIGN_PROPOSAL.md)
- [Target selection, checked placement and physical realization](TARGET_SELECTION_PHYSICAL_REALIZATION_ROADMAP.md)
- [Low-level IR model, construction and verification frozen design](LOW_LEVEL_IR_MODEL_DESIGN_PROPOSAL.md)
- [Low-level IR model, construction and verification](LOW_LEVEL_IR_MODEL_ROADMAP.md)
- [Low-level phase architecture and backend ownership frozen design](LOW_LEVEL_PHASE_ARCHITECTURE_DESIGN_PROPOSAL.md)
- [Low-level phase architecture and backend ownership](LOW_LEVEL_PHASE_ARCHITECTURE_ROADMAP.md)
- [Cleanup architecture retrospective](CLEANUP_RETROSPECTIVE_ROADMAP.md)
- [Cleanup retrospective evidence and acceptance review](CLEANUP_RETROSPECTIVE_REVIEW.md)
- [Cleanup retrospective resolved discoveries](CLEANUP_RETROSPECTIVE_DISCOVERIES.md)
- [Resolver publication ownership](PUBLICATION_OWNERSHIP_ROADMAP.md)
- [MIR structural CFG analysis](MIR_STRUCTURAL_CFG_ANALYSIS_ROADMAP.md)
- [MIR snapshot analysis reuse design proposal](MIR_SNAPSHOT_ANALYSIS_REUSE_DESIGN_PROPOSAL.md)
- [MIR snapshot analysis reuse](MIR_SNAPSHOT_ANALYSIS_REUSE_ROADMAP.md)
- [MIR pipeline observation bookkeeping](MIR_PIPELINE_OBSERVATION_BOOKKEEPING_ROADMAP.md)
- [MIR identity traversal navigation](MIR_IDENTITY_TRAVERSAL_NAVIGATION_ROADMAP.md)
- [Phase dump renderer ownership](PHASE_DUMP_RENDERER_OWNERSHIP_ROADMAP.md)
- [Object-view planning design proposal](OBJECT_VIEW_PLANNING_DESIGN_PROPOSAL.md)
- [Object-view planning](OBJECT_VIEW_PLANNING_ROADMAP.md)
- [Compiler facade ownership](COMPILER_FACADE_OWNERSHIP_ROADMAP.md)
- [Raw compiler stderr observation](GOLDEN_COMPILER_STDERR_OBSERVATION_ROADMAP.md)
- [Test plumbing ownership design proposal](TEST_PLUMBING_OWNERSHIP_DESIGN_PROPOSAL.md)
- [Test plumbing ownership](TEST_PLUMBING_OWNERSHIP_ROADMAP.md)
- [Structural AST walking design proposal](STRUCTURAL_AST_WALKING_DESIGN_PROPOSAL.md)
- [Structural AST walking](STRUCTURAL_AST_WALKING_ROADMAP.md)
- [Copy-capability materialization design proposal](COPY_CAPABILITY_MATERIALIZATION_DESIGN_PROPOSAL.md)
- [Copy-capability materialization](COPY_CAPABILITY_MATERIALIZATION_ROADMAP.md)

- [First vertical slice](FIRST_VERTICAL_SLICE_ROADMAP.md)
- [`i64` output and golden-test observability](I64_OUTPUT_ROADMAP.md)
- [`bool` and conditional control flow](BOOL_CONDITIONALS_ROADMAP.md)
- [Remaining primitive types](PRIMITIVE_TYPES_ROADMAP.md)
- [Compiler implementation cleanup](IMPLEMENTATION_CLEANUP_ROADMAP.md)
- [First inline objects](INLINE_OBJECTS_ROADMAP.md)
- [Alias parameters](ALIAS_PARAMETERS_ROADMAP.md)
- [Class-typed inline object fields](INLINE_OBJECT_FIELDS_ROADMAP.md)
- [Deterministic destruction](DETERMINISTIC_DESTRUCTION_ROADMAP.md)
- [Object value semantics](OBJECT_VALUE_SEMANTICS_ROADMAP.md)
- [Compiler maintainability cleanup](MAINTAINABILITY_ROADMAP.md)
- [Documentation overhaul](DOCUMENTATION_OVERHAUL_ROADMAP.md)
- [Restricted polymorphism](POLYMORPHISM_ROADMAP.md)
- [Object casts](OBJECT_CASTS_ROADMAP.md)
- [Constructor overloads and explicit copy construction](CONSTRUCTOR_SEMANTICS_ROADMAP.md)
- [Shared ownership and heap allocation](SHARED_OWNERSHIP_ROADMAP.md)
- [Explicit shared dereference](EXPLICIT_SHARED_DEREFERENCE_ROADMAP.md)
- [Intel-syntax x86-64 assembly](INTEL_ASSEMBLY_SYNTAX_ROADMAP.md)
- [Explicit optional values](OPTIONAL_VALUES_ROADMAP.md)
- [Arrays](ARRAYS_ROADMAP.md)
- [Initial whole-program module system](MODULE_SYSTEM_ROADMAP.md)
- [Private members and static methods](PRIVATE_AND_STATIC_MEMBERS_ROADMAP.md)
- [Primitive integer casts and comparisons](PRIMITIVE_INTEGER_OPERATIONS_ROADMAP.md)
- [String types](STRINGS_ROADMAP.md)
- [Private ordinary initializers](PRIVATE_INITIALIZERS_ROADMAP.md)
- [Primitive local reassignment](PRIMITIVE_LOCAL_REASSIGNMENT_ROADMAP.md)
- [Panic and unrecoverable failure reporting](PANIC_ROADMAP.md)
- [Panic runtime traces](PANIC_RUNTIME_TRACE_ROADMAP.md)
- [While loops and loop exits](WHILE_LOOPS_ROADMAP.md)
- [Cyclic module imports](CYCLIC_IMPORTS_ROADMAP.md)
- [Eager boolean operators](EAGER_BOOLEAN_OPERATORS_ROADMAP.md)
- [Short-circuit boolean expressions](SHORT_CIRCUIT_BOOLEAN_EXPRESSIONS_ROADMAP.md)
- [Equivalent path-state compaction](PATH_STATE_COMPACTION_ROADMAP.md)
- [Optional initialization responsibility split](OPTIONAL_INITIALIZATION_RESPONSIBILITY_ROADMAP.md)
- [Shared ownership verifier responsibility split](SHARED_OWNERSHIP_VERIFIER_RESPONSIBILITY_ROADMAP.md)
- [Integer bitwise operators and checked shifts](INTEGER_BITWISE_AND_SHIFT_OPERATORS_ROADMAP.md)
- [Integer division and remainder](INTEGER_DIVISION_AND_REMAINDER_ROADMAP.md)
- [Remaining floating-point operators](REMAINING_FLOATING_POINT_OPERATORS_ROADMAP.md)
- [Complete primitive cast matrix](PRIMITIVE_CAST_MATRIX_ROADMAP.md)
- [Standard I/O](STANDARD_IO_ROADMAP.md)
- [Primitive string conversions](PRIMITIVE_STRING_CONVERSIONS_ROADMAP.md)
- [Zero-default static fields](STATIC_FIELDS_ROADMAP.md)
- [Static field initialization and shutdown](STATIC_FIELD_INITIALIZATION_ROADMAP.md)
- [Compact Ryū binary64 formatting](COMPACT_RYU_F64_FORMATTING_ROADMAP.md)
- [Efficient binary64 parsing](EFFICIENT_F64_PARSING_ROADMAP.md)
- [Integer string helper modules](INTEGER_STRING_HELPER_MODULES_ROADMAP.md)
- [Hexadecimal integer and byte literals](HEXADECIMAL_INTEGER_AND_BYTE_LITERALS_ROADMAP.md)
- [Produced object alias arguments](PRODUCED_OBJECT_ALIAS_ARGUMENTS_ROADMAP.md)
- [Program arguments](PROGRAM_ARGUMENTS_ROADMAP.md)
- [Spec-driven parallel golden test runner](GOLDEN_TEST_RUNNER_ROADMAP.md)
- [Golden stream matcher lists](GOLDEN_STREAM_MATCHER_LISTS_ROADMAP.md)
- [Explicit array element-list construction](ARRAY_ELEMENT_LIST_CONSTRUCTION_ROADMAP.md)
- [Indexed array construction](INDEXED_ARRAY_CONSTRUCTION_ROADMAP.md)
- [Compositional optional types](COMPOSITIONAL_OPTIONAL_TYPES_ROADMAP.md)
- [Shared optional boxes](SHARED_OPTIONAL_BOXES_ROADMAP.md)
- [Generic classes](GENERIC_CLASSES_ROADMAP.md)
- [Generic interfaces](GENERIC_INTERFACES_ROADMAP.md)
- [General iteration](GENERAL_ITERATION_ROADMAP.md)
- [Interface-based operator overloading](OPERATOR_OVERLOADING_ROADMAP.md)
- [Generic ranges and tight range loops](GENERIC_RANGES_ROADMAP.md)
- [Direct for-range syntax](DIRECT_FOR_RANGE_SYNTAX_ROADMAP.md)
- [Produced exact-class method receivers](PRODUCED_EXACT_CLASS_METHOD_RECEIVERS_ROADMAP.md)
- [Structural indexing and slicing](STRUCTURAL_INDEXING_AND_SLICING_ROADMAP.md)
- [Produced-object field reads](PRODUCED_OBJECT_FIELD_READS_ROADMAP.md)
- [Capture-free function values](FUNCTION_VALUES_ROADMAP.md)
- [Generic static-member dot syntax](GENERIC_STATIC_MEMBER_DOT_SYNTAX_ROADMAP.md)
- [Private cell fields](PRIVATE_CELL_FIELDS_ROADMAP.md)
- [`Str` cached-hash migration](STR_CACHED_HASH_MIGRATION_ROADMAP.md)
- [Primitive box classes](PRIMITIVE_BOX_CLASSES_ROADMAP.md)
- [Final fields](FINAL_FIELDS_ROADMAP.md)
- [Structured compiler reporting](STRUCTURED_REPORTING_ROADMAP.md)
- [Static-lifecycle certificate redesign](STATIC_LIFECYCLE_CERTIFICATE_ROADMAP.md)
- [Dense callable-local MIR identity rewriting](DENSE_MIR_IDENTITY_REWRITING_ROADMAP.md)
- [Function-valued fields in class arrays compiler-crash resolution](FUNCTION_FIELD_ARRAY_COMPILER_CRASH.md)
- [Selectable final-MIR optimization pipeline](SELECTABLE_FINAL_MIR_OPTIMIZATION_PIPELINE_ROADMAP.md)
- [Target-independent whole-world reachability](TARGET_INDEPENDENT_WHOLE_WORLD_REACHABILITY_ROADMAP.md)
- [Reachability-gated static lifecycle](REACHABILITY_GATED_STATIC_LIFECYCLE_ROADMAP.md)
- [Local final-MIR simplification](LOCAL_FINAL_MIR_SIMPLIFICATION_ROADMAP.md)
- [Checked integer constant protocol simplification](CHECKED_INTEGER_CONSTANT_PROTOCOL_SIMPLIFICATION_ROADMAP.md)
- [Local final-MIR redundancy measurement](LOCAL_MIR_REDUNDANCY_MEASUREMENT_ROADMAP.md)
- [Proof-provenance normalization](PROOF_PROVENANCE_NORMALIZATION_ROADMAP.md)
- [Post-proof CFG canonicalization](POST_PROOF_CFG_CANONICALIZATION_ROADMAP.md)
- [Convergent local constant propagation](CONVERGENT_LOCAL_CONSTANT_PROPAGATION_ROADMAP.md)
- [Normalization-stable path-activation provenance](NORMALIZATION_STABLE_PATH_ACTIVATION_PROVENANCE_ROADMAP.md)
- [VM benchmark correctness workload](VM_BENCHMARK_ROADMAP.md)
- [VM benchmark resolved discoveries](VM_BENCHMARK_DISCOVERIES.md)
- [Target-independent binary64 evaluation](TARGET_INDEPENDENT_BINARY64_EVALUATION_ROADMAP.md)
- [Integer cast-chain canonicalization](INTEGER_CAST_CHAIN_CANONICALIZATION_ROADMAP.md)
- [Dead normalized path-activation cleanup](DEAD_NORMALIZED_PATH_ACTIVATION_CLEANUP_ROADMAP.md)

Resolved string-design inputs:

- [String types design proposal](STRINGS_DESIGN_PROPOSAL.md)

Resolved loop-design inputs:

- [While loops design proposal](WHILE_LOOPS_DESIGN_PROPOSAL.md)
- [General iteration design proposal](GENERAL_ITERATION_DESIGN_PROPOSAL.md)

Resolved range-design inputs:

- [Generic ranges and tight range loops design proposal](GENERIC_RANGES_DESIGN_PROPOSAL.md)

Resolved operator-design inputs:

- [Primitive operator semantics design proposal](OPERATORS_DESIGN_PROPOSAL.md)
- [Interface-based operator overloading design proposal](OPERATOR_OVERLOADING_DESIGN_PROPOSAL.md)

Resolved array-design inputs:

- [Explicit array element-list construction design proposal](ARRAY_ELEMENT_LIST_CONSTRUCTION_DESIGN_PROPOSAL.md)
- [Indexed array construction design proposal](INDEXED_ARRAY_CONSTRUCTION_DESIGN_PROPOSAL.md)
- [Structural indexing and slicing design proposal](STRUCTURAL_INDEXING_AND_SLICING_DESIGN_PROPOSAL.md)

Resolved module-system design inputs:

- [Niflheim module-system audit](MODULE_SYSTEM_NIFLHEIM_AUDIT.md)
- [Initial Skald module-system design record](SKALD_INITIAL_MODULE_SYSTEM_PROPOSAL.md)

Resolved golden-test-runner design inputs:

- [Spec-driven parallel golden test runner design](GOLDEN_TEST_RUNNER_DESIGN_PROPOSAL.md)

Resolved panic runtime-trace inputs:

- [Panic runtime trace design record](PANIC_RUNTIME_TRACE_DESIGN_PROPOSAL.md)
- [Panic runtime trace investigation](PANIC_RUNTIME_TRACE_INVESTIGATION.md)

Resolved compiler-reporting design inputs:

- [Structured compiler reporting design proposal](STRUCTURED_REPORTING_DESIGN_PROPOSAL.md)

Resolved static-lifecycle optimization inputs:

- [Static-lifecycle certificate redesign proposal](STATIC_LIFECYCLE_CERTIFICATE_DESIGN_PROPOSAL.md)
- [Static-lifecycle certificate redesign roadmap](STATIC_LIFECYCLE_CERTIFICATE_ROADMAP.md)
- [Static-lifecycle certificate follow-up discoveries](STATIC_LIFECYCLE_CERTIFICATE_DISCOVERIES.md)

Resolved dense-MIR identity rewriting inputs:

- [Dense callable-local MIR identity rewriting design proposal](DENSE_MIR_IDENTITY_REWRITING_DESIGN_PROPOSAL.md)
- [Dense callable-local MIR identity rewriting roadmap](DENSE_MIR_IDENTITY_REWRITING_ROADMAP.md)

Resolved final-MIR optimization pipeline inputs:

- [Selectable final-MIR optimization pipeline design proposal](SELECTABLE_FINAL_MIR_OPTIMIZATION_PIPELINE_DESIGN_PROPOSAL.md)
- [Selectable final-MIR optimization pipeline roadmap](SELECTABLE_FINAL_MIR_OPTIMIZATION_PIPELINE_ROADMAP.md)

Resolved whole-world reachability inputs:

- [Target-independent whole-world reachability design proposal](TARGET_INDEPENDENT_WHOLE_WORLD_REACHABILITY_DESIGN_PROPOSAL.md)
- [Target-independent whole-world reachability roadmap](TARGET_INDEPENDENT_WHOLE_WORLD_REACHABILITY_ROADMAP.md)
- [Target-independent whole-world reachability discoveries](TARGET_INDEPENDENT_WHOLE_WORLD_REACHABILITY_DISCOVERIES.md)

Resolved reachability-gated static lifecycle inputs:

- [Reachability-gated static lifecycle design proposal](REACHABILITY_GATED_STATIC_LIFECYCLE_DESIGN_PROPOSAL.md)
- [Reachability-gated static lifecycle roadmap](REACHABILITY_GATED_STATIC_LIFECYCLE_ROADMAP.md)
- [Reachability-gated static lifecycle follow-up discoveries](REACHABILITY_GATED_STATIC_LIFECYCLE_DISCOVERIES.md)

Resolved local final-MIR simplification inputs:

- [Local final-MIR simplification design proposal](LOCAL_FINAL_MIR_SIMPLIFICATION_DESIGN_PROPOSAL.md)
- [Local final-MIR simplification roadmap](LOCAL_FINAL_MIR_SIMPLIFICATION_ROADMAP.md)
- [Local final-MIR simplification discoveries](LOCAL_FINAL_MIR_SIMPLIFICATION_DISCOVERIES.md)

Resolved proof-provenance normalization inputs:

- [Proof-provenance normalization design proposal](PROOF_PROVENANCE_NORMALIZATION_DESIGN_PROPOSAL.md)
- [Proof-provenance normalization roadmap](PROOF_PROVENANCE_NORMALIZATION_ROADMAP.md)

Resolved normalization-stable path-activation provenance inputs:

- [Normalization-stable path-activation provenance design](NORMALIZATION_STABLE_PATH_ACTIVATION_PROVENANCE_DESIGN_PROPOSAL.md)
- [Normalization-stable path-activation provenance roadmap](NORMALIZATION_STABLE_PATH_ACTIVATION_PROVENANCE_ROADMAP.md)
- [Normalization-stable path-activation provenance inventory](NORMALIZATION_STABLE_PATH_ACTIVATION_PROVENANCE_INVENTORY.md)
- [Normalization-stable path-activation provenance discoveries](NORMALIZATION_STABLE_PATH_ACTIVATION_PROVENANCE_DISCOVERIES.md)
- [Resolved proof-provenance normalization discoveries](PROOF_PROVENANCE_NORMALIZATION_DISCOVERIES.md)

Resolved post-proof CFG canonicalization inputs:

- [Post-proof CFG canonicalization design proposal](POST_PROOF_CFG_CANONICALIZATION_DESIGN_PROPOSAL.md)
- [Post-proof CFG canonicalization roadmap](POST_PROOF_CFG_CANONICALIZATION_ROADMAP.md)

Resolved convergent local constant propagation inputs:

- [Convergent local constant propagation design proposal](CONVERGENT_LOCAL_CONSTANT_PROPAGATION_DESIGN_PROPOSAL.md)
- [Convergent local constant propagation roadmap](CONVERGENT_LOCAL_CONSTANT_PROPAGATION_ROADMAP.md)
- [Convergent local constant propagation discoveries](CONVERGENT_LOCAL_CONSTANT_PROPAGATION_DISCOVERIES.md)

Resolved checked integer constant protocol simplification inputs:

- [Checked integer constant protocol simplification roadmap](CHECKED_INTEGER_CONSTANT_PROTOCOL_SIMPLIFICATION_ROADMAP.md)
- [Checked integer constant protocol simplification discoveries](CHECKED_INTEGER_CONSTANT_PROTOCOL_SIMPLIFICATION_DISCOVERIES.md)

Resolved target-independent binary64 evaluation inputs:

- [Target-independent binary64 evaluation design proposal](TARGET_INDEPENDENT_BINARY64_EVALUATION_DESIGN_PROPOSAL.md)
- [Target-independent binary64 evaluation roadmap](TARGET_INDEPENDENT_BINARY64_EVALUATION_ROADMAP.md)

Resolved local final-MIR redundancy measurement inputs:

- [Local final-MIR redundancy measurement contract](LOCAL_MIR_REDUNDANCY_MEASUREMENT_CONTRACT.md)
- [Local final-MIR redundancy measurement roadmap](LOCAL_MIR_REDUNDANCY_MEASUREMENT_ROADMAP.md)
- [Local final-MIR redundancy measurement report](LOCAL_MIR_REDUNDANCY_MEASUREMENT_REPORT.md)

Supporting records for the documentation overhaul:

- [migration inventory](DOCUMENTATION_OVERHAUL_INVENTORY.md)
- [resolved discoveries](DOCUMENTATION_OVERHAUL_DISCOVERIES.md)

Resolved compiler-maintainability follow-ups:

- [maintainability discoveries](MAINTAINABILITY_DISCOVERIES.md)
- [polymorphism maintainability discoveries](POLYMORPHISM_DISCOVERIES.md)

Resolved object-cast follow-ups:

- [object-cast discoveries](OBJECT_CASTS_DISCOVERIES.md)

Resolved shared-ownership follow-ups:

- [shared-ownership maintainability discoveries](SHARED_OWNERSHIP_DISCOVERIES.md)

Resolved optional-values follow-ups:

- [optional-values maintainability discoveries](OPTIONAL_VALUES_DISCOVERIES.md)
- [compositional optional type discoveries](COMPOSITIONAL_OPTIONAL_TYPES_DISCOVERIES.md)

Resolved shared-optional-box design inputs:

- [shared optional boxes design record](SHARED_OPTIONAL_BOXES_DESIGN_PROPOSAL.md)

Resolved generic-class design inputs:

- [generic classes design record](GENERIC_CLASSES_DESIGN_PROPOSAL.md)

Resolved generic-interface design inputs:

- [generic interfaces design record](GENERIC_INTERFACES_DESIGN_PROPOSAL.md)

Resolved generic-class follow-ups:

- [generic classes discoveries](GENERIC_CLASSES_DISCOVERIES.md)
- [generic array copy lifecycle discovery](GENERIC_ARRAY_COPY_LIFECYCLE_DISCOVERY.md)

Resolved function-value design inputs:

- [capture-free function values design record](FUNCTION_VALUES_DESIGN_PROPOSAL.md)

Resolved private-cell design inputs:

- [private cell fields design record](PRIVATE_CELL_FIELDS_DESIGN_PROPOSAL.md)

Resolved final-field design inputs:

- [final fields design record](FINAL_FIELDS_DESIGN_PROPOSAL.md)

Resolved string cached-hash follow-ups:

- [`Str` cached-hash migration discovery](STR_CACHED_HASH_MIGRATION_DISCOVERY.md)

Resolved shared-optional-box follow-ups:

- [shared optional boxes discoveries](SHARED_OPTIONAL_BOXES_DISCOVERIES.md)
