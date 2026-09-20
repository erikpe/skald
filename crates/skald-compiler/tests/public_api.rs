//! Compile-time coverage for the intentional repository-internal API paths.

use std::{ffi::OsString, path::Path};

use skald_compiler::{
    backend::{emit_assembly, target_by_name, BackendInput, RuntimeTracePolicy, Target},
    diagnostics::{render_diagnostics, Diagnostics},
    driver::{
        compile_request_to_assembly, compile_request_to_assembly_observed,
        compile_source_to_assembly, compile_source_to_assembly_observed,
        compile_source_to_assembly_observed_inspected, run_cli, ArtifactKind, ArtifactOptions,
        AssemblyArtifact, CompilationEnvironment, CompilationError, CompilationInspectors,
        CompilationRequest, EntrySelectionError as DriverEntrySelectionError,
        EntrySelector as DriverEntrySelector, LowLevelCheckpoint, LowLevelCheckpointLabel,
        LowLevelInspectionSelection, LowLevelInspectionStage, MirOptimizationOptions,
        MirOptimizationProfile, StandardLibrarySelection, Toolchain,
    },
    external::{ExternalLink, ExternalLinkTable},
    hir::{
        dump_hir, HirBinaryOperation, HirComparisonOperand, HirComparisonPredicate,
        HirIntegerBitwiseOperation, HirIntegerType, HirInterfaceCallTarget,
        HirInterfaceConformance, HirInterfaceDeclaration, HirObjectReceiver, HirObjectSlice,
        HirObjectView, HirPrimitiveCast, HirPrimitiveCastKind, HirPrimitiveComparison,
        HirPrimitiveType, HirProgram, HirUnaryOperation, HirViewTarget, ObjectProjection, Type,
    },
    identity::{
        ArrayTypeId, CallableId, ExternalLinkId, GenericTemplateId, InterfaceId,
        InterfaceRequirementId, InterfaceTemplateId, InterfaceTemplateRequirementId, ModuleId,
        OptionalTypeId, PackageId, ProviderId, TypeParameterId,
    },
    lexer::{dump_tokens, lex, LexOutput},
    literal::{IntegerRadix, NumericLiteralKind},
    mir::{
        dump_mir, dump_preliminary_mir, lower_hir, lower_preliminary_hir, verify_mir,
        verify_preliminary_mir, MirArrayInstruction, MirArrayLifecycle, MirArrayType,
        MirArrayTypeTable, MirBaseCopy, MirBinaryOperation, MirCallReceiver, MirCallableAddress,
        MirComparisonOperand, MirComparisonPredicate, MirDirectBase, MirFunctionType,
        MirFunctionTypeTable, MirIndirectCallTarget, MirIntegerBitwiseOperation, MirIntegerType,
        MirInterfaceCallTarget, MirInterfaceConformance, MirInterfaceDeclaration, MirObjectView,
        MirPlaceProjection, MirPlannedLifecycle, MirPrimitiveCast, MirPrimitiveCastKind,
        MirPrimitiveComparison, MirPrimitiveType, MirProgram, MirStaticLifecycleProof, MirType,
        MirUnaryOperation, MirViewTarget, StaticActivationAuthority, StaticLifecycleAuthority,
        StaticLifecycleEffectFact, StaticLifecycleRootAuthority, VerifiedPreliminaryMirProgram,
    },
    module::{
        dump_module_graph, load_module_graph, normalize_provider_roots, CandidateResolution,
        EntrySelectionError, EntrySelector, LoadedModule, ModuleCandidate, ModuleGraph,
        ModuleGraphLoadFailure, ModuleImportEdge, ModulePath, ModulePathErrorKind,
        ModuleProvenance, ModuleSourceLocation, NormalizedProvider, ProgramModuleTable,
        ProgramModuleTableError, ProviderNormalizationError, ProviderRootConfiguration,
        ProviderSet,
    },
    passes::{
        analyze_dead_normalized_path_activations, analyze_local_primitive_common_subexpressions,
        analyze_redundant_primitive_casts, analyze_scalar_spill_provenance, available_mir_passes,
        run_mir_pipeline, run_mir_pipeline_inspected,
        static_lifecycle::{
            dump_planned_mir, dump_static_effects, plan_static_lifetimes,
            synthesize_static_lifecycle, verify_planned_mir, verify_synthesized_mir,
            PlannedMirProgram, StaticActivationInspection, StaticActivationInspectionLabel,
            StaticActivationStatistics, StaticEffectAnalysis, StaticLifecyclePlan,
            StaticLifecyclePlanningReport, StaticLifetimeDependency, VerifiedPlannedMirProgram,
        },
        DeadPathActivationBlocker, DeadPathActivationInstructionKind, LocalCseBlocker,
        LocalCseConsumer, LocalCseExcludedFamily, LocalCseOperationFamily, LocalCseOutcome,
        MirFinalPipelineCheckpoint, MirPassDescriptor, MirPassStage, MirPipelineCheckpoint,
        MirPipelineCheckpointLabel, MirPipelineError, MirPipelineFailureStage,
        MirProofPipelineCheckpoint, PrimitiveCastBlocker, PrimitiveCastConsumer,
        PrimitiveCastDisposition, RedundancySiteClassification, RedundancySiteExample,
        RedundancyStorageExample, ScalarSpillBlocker, ScalarSpillConsumer, ScalarSpillDepth,
        ScalarSpillUnlock, VerifiedFinalMirProgram, REDUNDANCY_SITE_EXAMPLES_PER_CLASSIFICATION,
    },
    resolve::{
        dump_resolved, resolve, resolve_module_graph, ResolveOutput, ResolvedClassHierarchy,
        ResolvedClassMember, ResolvedInterfaceTemplate, ResolvedInterfaceTemplateBound,
        ResolvedInterfaceTemplateParameter, ResolvedInterfaceTemplateRequirement,
        ResolvedInterfaceTemplateRequirementSignature, ResolvedInterfaceTemplateSemanticTable,
        ResolvedInterfaceTemplateSemantics, ResolvedInterfaceTemplateTable,
        ResolvedInterfaceTemplateTypeUse, ResolvedInterfaceTemplateTypeUseContext,
        ResolvedModuleBinding, ResolvedModuleBindingTable, ResolvedModuleBindings,
        ResolvedModuleDeclaration, ResolvedModuleDeclarationTable, ResolvedModuleDeclarations,
        ResolvedOrdinaryBinding, ResolvedOrdinaryBindingTable, ResolvedOrdinaryBindings,
        ResolvedPrimitiveCastExpr, ResolvedPrimitiveType, ResolvedProgram,
        ResolvedTemplateFunctionTypeParameter, ResolvedTemplateType, ResolvedTemplateTypeKind,
        ResolvedTopLevelId, ResolvedTypeParameter, ResolvedTypeParameterTable,
        ResolvedTypeParameters, ResolvedVisibility,
    },
    source::SourceDatabase,
    syntax::{dump_ast, parse, CompilationUnit, ParseOutput, PrimitiveCastExpr, PrimitiveType},
    typeck::{type_check, TypeCheckOutput},
};

#[test]
fn intentional_module_and_request_paths_compose() {
    let entry: ModulePath = "app::main".parse().unwrap();
    let request = CompilationRequest::new(
        EntrySelector::Module(entry.clone()),
        vec!["project/modules".into(), "deps/modules".into()],
        StandardLibrarySelection::Replacement("sdk/modules".into()),
        Target::X86_64SysV,
        ArtifactOptions::new(ArtifactKind::Assembly, Some("main.s".into())),
        CompilationEnvironment::new("project".into(), "install/std".into()),
    )
    .with_mir_optimization(MirOptimizationOptions::new(MirOptimizationProfile::Default));

    assert_eq!(entry.to_string(), "app::main");
    assert_eq!(request.entry(), &EntrySelector::Module(entry));
    let driver_compatibility: DriverEntrySelector = request.entry().clone();
    assert_eq!(&driver_compatibility, request.entry());
    let module_error = EntrySelectionError::Missing;
    let driver_error: DriverEntrySelectionError = module_error;
    assert_eq!(driver_error, module_error);
    assert_eq!(request.module_roots().len(), 2);
    assert_eq!(request.artifact().output(), Some(Path::new("main.s")));
    assert_eq!(request.runtime_trace(), RuntimeTracePolicy::Enabled);
    assert_eq!(request.mir_optimization().profile().name(), "default");
    let passes: Vec<MirPassDescriptor> = available_mir_passes();
    assert_eq!(passes.len(), 13);
    assert_eq!(passes[0].name(), "checked-f64-to-integer-constant-folding");
    assert_eq!(passes[0].stage(), MirPassStage::ProofRich);
    assert_eq!(passes[1].name(), "checked-integer-constant-folding");
    assert_eq!(passes[2].name(), "conservative-cfg-cleanup");
    assert_eq!(passes[3].name(), "constant-short-circuit-folding");
    assert_eq!(passes[3].stage(), MirPassStage::ProofTransition);
    assert_eq!(passes[4].name(), "dead-normalized-path-activation-cleanup");
    assert_eq!(passes[4].stage(), MirPassStage::Final);
    assert_eq!(passes[5].name(), "dead-pure-definition-elimination");
    assert_eq!(passes[6].name(), "integer-cast-chain-canonicalization");
    assert_eq!(passes[6].stage(), MirPassStage::ProofRich);
    assert_eq!(passes[7].name(), "post-proof-basic-block-merging");
    assert_eq!(passes[7].stage(), MirPassStage::Final);
    assert_eq!(
        passes[7].description(),
        "Fuses maximal eligible single-incoming goto chains while preserving operation order."
    );
    assert_eq!(passes[8].name(), "post-proof-empty-block-forwarding");
    assert_eq!(passes[8].stage(), MirPassStage::Final);
    assert_eq!(
        passes[8].description(),
        "Forwards normalized MIR edges through instruction-free goto blocks."
    );
    assert_eq!(passes[9].name(), "post-proof-unreachable-block-elimination");
    assert_eq!(passes[9].stage(), MirPassStage::Final);
    assert_eq!(passes[10].name(), "primitive-algebraic-simplification");
    assert_eq!(passes[11].name(), "primitive-constant-folding");
    assert_eq!(passes[12].name(), "whole-world-reachability");
    assert_eq!(passes[12].stage(), MirPassStage::Final);
    assert_eq!(
        "not-valid".parse::<ModulePath>().unwrap_err().kind(),
        ModulePathErrorKind::InvalidComponent
    );

    let _module_identity: Option<ModuleId> = None;
    let _external_link_identity: Option<ExternalLinkId> = None;
    let _external_link: Option<ExternalLink> = None;
    let _external_links: Option<ExternalLinkTable> = None;
    let _provider_identity: Option<ProviderId> = None;
    let _package_identity: Option<PackageId> = None;
    let _provenance: Option<ModuleProvenance> = None;
    let _source_location: Option<ModuleSourceLocation> = None;
    let _provider_set: Option<ProviderSet> = None;
    let _provider: Option<NormalizedProvider> = None;
    let _candidate: Option<ModuleCandidate> = None;
    let _resolution: Option<CandidateResolution> = None;
    let _graph: Option<ModuleGraph> = None;
    let _loaded_module: Option<LoadedModule> = None;
    let _import_edge: Option<ModuleImportEdge> = None;
    let _normalizer: fn(
        &Path,
        &[ProviderRootConfiguration],
    ) -> Result<ProviderSet, Vec<ProviderNormalizationError>> = normalize_provider_roots;
    let _loader: fn(
        &EntrySelector,
        &Path,
        &ProviderSet,
    ) -> Result<ModuleGraph, ModuleGraphLoadFailure> = load_module_graph;
    let _graph_dumper: fn(&ModuleGraph) -> String = dump_module_graph;
    let _module_table: Option<ProgramModuleTable> = None;
    let _module_table_error: Option<ProgramModuleTableError> = None;
    let _graph_resolver: fn(&ModuleGraph) -> ResolveOutput = resolve_module_graph;
    let _module_declaration: Option<ResolvedModuleDeclaration> = None;
    let _module_declarations: Option<ResolvedModuleDeclarations> = None;
    let _module_declaration_table: Option<ResolvedModuleDeclarationTable> = None;
    let _module_binding: Option<ResolvedModuleBinding> = None;
    let _module_bindings: Option<ResolvedModuleBindings> = None;
    let _module_binding_table: Option<ResolvedModuleBindingTable> = None;
    let _ordinary_binding: Option<ResolvedOrdinaryBinding> = None;
    let _ordinary_bindings: Option<ResolvedOrdinaryBindings> = None;
    let _ordinary_binding_table: Option<ResolvedOrdinaryBindingTable> = None;
    let _top_level_id: Option<ResolvedTopLevelId> = None;
    let _generic_template: Option<GenericTemplateId> = None;
    let _interface_template_id: Option<InterfaceTemplateId> = None;
    let _interface_template_requirement_id: Option<InterfaceTemplateRequirementId> = None;
    let _type_parameter_id: Option<TypeParameterId> = None;
    let _interface_template: Option<ResolvedInterfaceTemplate> = None;
    let _interface_template_requirement: Option<ResolvedInterfaceTemplateRequirement> = None;
    let _interface_template_table: Option<ResolvedInterfaceTemplateTable> = None;
    let _interface_template_semantics: Option<ResolvedInterfaceTemplateSemantics> = None;
    let _interface_template_semantic_table: Option<ResolvedInterfaceTemplateSemanticTable> = None;
    let _interface_template_signature: Option<ResolvedInterfaceTemplateRequirementSignature> = None;
    let _interface_template_parameter: Option<ResolvedInterfaceTemplateParameter> = None;
    let _interface_template_bound: Option<ResolvedInterfaceTemplateBound> = None;
    let _interface_template_type_use: Option<ResolvedInterfaceTemplateTypeUse> = None;
    let _interface_template_type_use_context: Option<ResolvedInterfaceTemplateTypeUseContext> =
        None;
    let _template_type: Option<ResolvedTemplateType> = None;
    let _template_type_kind: Option<ResolvedTemplateTypeKind> = None;
    let _template_function_parameter: Option<ResolvedTemplateFunctionTypeParameter> = None;
    let _type_parameter: Option<ResolvedTypeParameter> = None;
    let _type_parameters: Option<ResolvedTypeParameters> = None;
    let _type_parameter_table: Option<ResolvedTypeParameterTable> = None;
    assert!(ResolvedVisibility::Public.is_public());
    assert!(!ResolvedVisibility::Private.is_public());
}

#[test]
fn intentional_phase_and_dump_paths_compose() {
    let mut sources = SourceDatabase::new();
    let source_id = sources.add(
        "api.ska",
        "class Empty { init() {} } fn main() -> i64 { return 0; }",
    );
    let source = sources.get(source_id).unwrap();

    let lexed: LexOutput = lex(source);
    let _tokens = dump_tokens(source, &lexed.tokens);
    let parsed: ParseOutput = parse(source, &lexed.tokens);
    let ast: &CompilationUnit = &parsed.ast;
    let _ast_dump = dump_ast(ast);
    let resolved: ResolveOutput = resolve(ast);
    let resolved_program: &ResolvedProgram = &resolved.program;
    assert_eq!(resolved_program.modules.selected().index(), 0);
    assert_eq!(
        resolved_program.classes.iter().next().unwrap().module,
        resolved_program.modules.selected()
    );
    let hierarchy: &ResolvedClassHierarchy = &resolved_program.hierarchy;
    let class = resolved_program.classes.iter().next().unwrap().id;
    let _base_chain = hierarchy.base_chain(class);
    let _member: Option<ResolvedClassMember> = hierarchy.member(class, "member");
    let _syntax_primitive_cast: Option<PrimitiveCastExpr> = None;
    let _syntax_primitive_type: Option<PrimitiveType> = None;
    let _resolved_primitive_cast: Option<ResolvedPrimitiveCastExpr> = None;
    let _resolved_primitive_type: Option<ResolvedPrimitiveType> = None;
    let _resolved_dump = dump_resolved(resolved_program);
    let checked: TypeCheckOutput = type_check(resolved_program);
    let hir: &HirProgram = checked.hir.as_ref().unwrap();
    assert_eq!(hir.modules, resolved_program.modules);
    let _hir_dump = dump_hir(hir);
    let _base_projection: Option<ObjectProjection> = None;
    let _object_slice: Option<HirObjectSlice> = None;
    let _object_receiver: Option<HirObjectReceiver> = None;
    let _object_view: Option<HirObjectView> = None;
    let _view_target: Option<HirViewTarget> = None;
    let _interface: Option<HirInterfaceDeclaration> = None;
    let _conformance: Option<HirInterfaceConformance> = None;
    let _interface_call: Option<HirInterfaceCallTarget> = None;
    let hir_comparison = HirPrimitiveComparison {
        predicate: HirComparisonPredicate::LessThan,
        operand: HirComparisonOperand::Integer(HirIntegerType::U64),
    };
    let shared_predicate: MirComparisonPredicate = hir_comparison.predicate;
    assert_eq!(shared_predicate, MirComparisonPredicate::LessThan);
    assert_eq!(hir_comparison.operand_type(), Type::U64);
    assert_eq!(hir_comparison.result_type(), Type::Bool);
    let hir_cast = HirPrimitiveCast::new(HirPrimitiveType::U64, HirPrimitiveType::U8);
    assert_eq!(hir_cast.kind(), HirPrimitiveCastKind::IntegerBits);
    assert_eq!(HirPrimitiveType::Bool.payload_type(), Type::Bool);
    assert_eq!(hir_cast.source_type(), Type::U64);
    assert_eq!(hir_cast.result_type(), Type::U8);
    let hir_bitwise = HirBinaryOperation::IntegerBitwise {
        operation: HirIntegerBitwiseOperation::Xor,
        operand: HirIntegerType::U8,
    };
    assert_eq!(hir_bitwise.operand_type(), Type::U8);
    assert_eq!(hir_bitwise.result_type(), Type::U8);
    assert_eq!(
        HirUnaryOperation::BitwiseComplement(HirIntegerType::U64).result_type(),
        Type::U64
    );
    let preliminary = lower_preliminary_hir(hir);
    let preliminary: VerifiedPreliminaryMirProgram = verify_preliminary_mir(preliminary).unwrap();
    let _preliminary_dump = dump_preliminary_mir(&preliminary);
    assert!(!preliminary.has_static_initializers());
    let planned: PlannedMirProgram = plan_static_lifetimes(preliminary).unwrap();
    let verified_planned: VerifiedPlannedMirProgram = verify_planned_mir(planned).unwrap();
    let planned = verified_planned.program();
    let report: &StaticLifecyclePlanningReport = planned.planning_report();
    let static_effects: &StaticEffectAnalysis = report.analysis();
    let _static_effect_dump = dump_static_effects(static_effects);
    let _planned_dump = dump_planned_mir(planned);
    let authority: &StaticLifecycleAuthority = planned.authority();
    let activation: &StaticActivationAuthority = planned.activation_authority();
    let activation_statistics: StaticActivationStatistics = planned.activation_statistics();
    assert_eq!(activation.len(), 0);
    assert!(activation.is_empty());
    assert_eq!(activation_statistics.active_fields(), 0);
    for root in authority.roots() {
        let root: &StaticLifecycleRootAuthority = root;
        assert_eq!(authority.root(root.root()), Some(root));
        for fact in root.effects() {
            let fact: &StaticLifecycleEffectFact = fact;
            let _target = fact.target();
            let _access = fact.access();
            let _phase = fact.phase();
            let _lifecycle_owned = fact.is_lifecycle_owned();
        }
    }
    let _lifecycle: &StaticLifecyclePlan = planned.lifecycle();
    let _planned_lifecycle: &MirPlannedLifecycle = planned.lifecycle_mir();
    let _dependencies: Vec<StaticLifetimeDependency> = planned.dependencies();
    let synthesized = synthesize_static_lifecycle(verified_planned);
    verify_synthesized_mir(&synthesized).unwrap();
    assert!(synthesized.static_lifecycle.is_some());
    let _proof: &MirStaticLifecycleProof = synthesized
        .static_lifecycle
        .as_ref()
        .unwrap()
        .lifecycle()
        .proof();
    let mir: MirProgram = lower_hir(hir);
    assert_eq!(mir.modules, hir.modules);
    let _mir_base: Option<MirDirectBase> = None;
    let _mir_base_copy: Option<MirBaseCopy<skald_compiler::identity::CopyConstructorId>> = None;
    let _mir_projection: Option<MirPlaceProjection> = None;
    let _mir_view: Option<MirObjectView> = None;
    let _mir_view_target: Option<MirViewTarget> = None;
    let _mir_interface: Option<MirInterfaceDeclaration> = None;
    let _mir_conformance: Option<MirInterfaceConformance> = None;
    let _mir_interface_call: Option<MirInterfaceCallTarget> = None;
    let _mir_receiver: Option<MirCallReceiver> = None;
    let _mir_function_type: Option<MirFunctionType> = None;
    let _mir_function_types: Option<MirFunctionTypeTable> = None;
    let _mir_callable_address: Option<MirCallableAddress> = None;
    let _mir_indirect_target: Option<MirIndirectCallTarget> = None;
    let _mir_array_id: Option<ArrayTypeId> = None;
    let _resolved_optional_id: Option<OptionalTypeId> = None;
    let _mir_array_table: Option<MirArrayTypeTable> = None;
    let _mir_array_type: Option<MirArrayType> = None;
    let _mir_array_lifecycle: Option<MirArrayLifecycle> = None;
    let _mir_array_instruction: Option<MirArrayInstruction> = None;
    let mir_comparison = MirPrimitiveComparison {
        predicate: MirComparisonPredicate::LessThan,
        operand: MirComparisonOperand::Integer(MirIntegerType::U64),
    };
    assert_eq!(mir_comparison.operand_type(), MirType::U64);
    assert_eq!(mir_comparison.result_type(), MirType::Bool);
    let mir_cast = MirPrimitiveCast::new(MirPrimitiveType::U64, MirPrimitiveType::U8);
    assert_eq!(mir_cast.kind(), MirPrimitiveCastKind::IntegerBits);
    assert_eq!(MirPrimitiveType::Bool.payload_type(), MirType::Bool);
    assert_eq!(mir_cast.source_type(), MirType::U64);
    assert_eq!(mir_cast.result_type(), MirType::U8);
    let mir_bitwise = MirBinaryOperation::IntegerBitwise {
        operation: MirIntegerBitwiseOperation::Xor,
        operand: MirIntegerType::U8,
    };
    assert_eq!(mir_bitwise.operand_type(), MirType::U8);
    assert_eq!(mir_bitwise.result_type(), MirType::U8);
    assert_eq!(
        MirUnaryOperation::BitwiseComplement(MirIntegerType::U64).result_type(),
        MirType::U64
    );
    verify_mir(&mir).unwrap();
    let _pipeline_error: Option<MirPipelineError> = None;
    let _pipeline_error_identity = MirPipelineError::pass_identity;
    let _pipeline_stages = [
        MirPipelineFailureStage::InputVerification,
        MirPipelineFailureStage::ProofNormalization,
    ];
    let _proof_checkpoint: Option<MirProofPipelineCheckpoint<'_>> = None;
    let _final_checkpoint: Option<MirFinalPipelineCheckpoint<'_>> = None;
    let mut checkpoint_labels = Vec::new();
    let mut inspector = |checkpoint: MirPipelineCheckpoint<'_>| {
        checkpoint_labels.push(checkpoint.label());
        match checkpoint {
            MirPipelineCheckpoint::ProofRich(checkpoint) => {
                let _verified_dump = dump_mir(checkpoint.verified());
            }
            MirPipelineCheckpoint::Final(checkpoint) => {
                let _verified_dump = dump_mir(checkpoint.verified());
                assert!(checkpoint
                    .reachability_dump()
                    .starts_with("MirReachabilityAnalysis\n"));
            }
        }
    };
    run_mir_pipeline_inspected(mir.clone(), &mut inspector).unwrap();
    assert_eq!(
        checkpoint_labels,
        [
            MirPipelineCheckpointLabel::ProofRichInput,
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 0,
                pass_name: "dead-pure-definition-elimination",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 1,
                pass_name: "primitive-constant-folding",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 2,
                pass_name: "primitive-algebraic-simplification",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 3,
                pass_name: "primitive-constant-folding",
                occurrence: 1,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 4,
                pass_name: "integer-cast-chain-canonicalization",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 5,
                pass_name: "checked-integer-constant-folding",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 6,
                pass_name: "checked-f64-to-integer-constant-folding",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 7,
                pass_name: "primitive-constant-folding",
                occurrence: 2,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 8,
                pass_name: "dead-pure-definition-elimination",
                occurrence: 1,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 9,
                pass_name: "conservative-cfg-cleanup",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterProofRichPass {
                position: 10,
                pass_name: "dead-pure-definition-elimination",
                occurrence: 2,
            },
            MirPipelineCheckpointLabel::AfterProofTransitionPass {
                position: 11,
                pass_name: "constant-short-circuit-folding",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterProofNormalization,
            MirPipelineCheckpointLabel::AfterFinalPass {
                position: 12,
                pass_name: "post-proof-unreachable-block-elimination",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterFinalPass {
                position: 13,
                pass_name: "dead-normalized-path-activation-cleanup",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterFinalPass {
                position: 14,
                pass_name: "post-proof-empty-block-forwarding",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterFinalPass {
                position: 15,
                pass_name: "post-proof-basic-block-merging",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::AfterFinalPass {
                position: 16,
                pass_name: "whole-world-reachability",
                occurrence: 0,
            },
            MirPipelineCheckpointLabel::Final,
        ]
    );
    let mir: VerifiedFinalMirProgram = run_mir_pipeline(mir).unwrap();
    let _mir_dump = dump_mir(&mir);
    let scalar_spills = analyze_scalar_spill_provenance(&mir);
    let _counts = scalar_spills.counts();
    let _callables = scalar_spills.callables();
    let _examples = scalar_spills.examples();
    let _example_type: Option<RedundancySiteExample<ScalarSpillBlocker>> = None;
    let _classification = RedundancySiteClassification::Proven;
    assert_eq!(REDUNDANCY_SITE_EXAMPLES_PER_CLASSIFICATION, 8);
    let _depth = ScalarSpillDepth::Direct;
    let _blocker = ScalarSpillBlocker::AmbiguousWrites;
    let _consumer = ScalarSpillConsumer::TotalPrimitive;
    let _unlock = ScalarSpillUnlock::PrimitiveFolding;
    let casts = analyze_redundant_primitive_casts(&mir);
    let cast_counts = casts.counts();
    let _eliminated_cast_steps = cast_counts.eliminated_cast_steps_upper_bound();
    let _maximum_cast_chain_depth = cast_counts.maximum_chain_depth();
    let _cast_callables = casts.callables();
    let _cast_disposition = PrimitiveCastDisposition::Identity;
    let _cast_blocker = PrimitiveCastBlocker::MissingValueDomainFact;
    let _cast_provenance_blocker = PrimitiveCastBlocker::NonPrecedingProvenance;
    let _cast_consumer = PrimitiveCastConsumer::PrimitiveCast;
    let common_subexpressions = analyze_local_primitive_common_subexpressions(&mir);
    let _cse_counts = common_subexpressions.counts();
    let _cse_callables = common_subexpressions.callables();
    let _cse_family = LocalCseOperationFamily::IntegerBinary;
    let _cse_outcome = LocalCseOutcome::Replaceable;
    let _cse_blocker = LocalCseBlocker::ProtectedMetadataOrUse;
    let _cse_consumer = LocalCseConsumer::TotalPrimitive;
    let _cse_exclusion = LocalCseExcludedFamily::FloatingOperation;
    let activations = analyze_dead_normalized_path_activations(&mir);
    let activation_counts = activations.counts();
    let _removable_storages = activation_counts.removable_storages_upper_bound();
    let _activation_callables = activations.callables();
    let _activation_blocker = DeadPathActivationBlocker::MaterialLoadResult;
    let _activation_instruction = DeadPathActivationInstructionKind::Load;
    let _activation_example: Option<RedundancyStorageExample<DeadPathActivationBlocker>> = None;
    let target = target_by_name("x86_64-sysv").unwrap();
    let omitted = emit_assembly(target, BackendInput::without_runtime_trace(&mir)).unwrap();
    let enabled = emit_assembly(target, BackendInput::with_runtime_trace(&mir, &sources)).unwrap();
    assert!(!omitted.contains(".Lska.trace."));
    assert!(!omitted.contains("ska_rt_trace_top"));
    assert!(enabled.contains(".Lska.trace."));
    assert!(enabled.contains("ska_rt_trace_top@tpoff"));
    let diagnostics: &Diagnostics = &checked.diagnostics;
    let _diagnostics = render_diagnostics(&sources, diagnostics);
    let _identity_path: Option<CallableId> = None;
    let _interface_identity: Option<InterfaceId> = None;
    let _requirement_identity: Option<InterfaceRequirementId> = None;
    let _literal_path: Option<NumericLiteralKind> = None;
    let _integer_radix_path: Option<IntegerRadix> = None;
}

#[test]
fn intentional_driver_paths_compile() {
    use skald_compiler::reporting::ReportObserver;

    let _cli_entry: fn(Vec<OsString>) -> i32 = run_cli::<Vec<OsString>>;
    let _request_pipeline: fn(&CompilationRequest) -> Result<AssemblyArtifact, CompilationError> =
        compile_request_to_assembly;
    let _observed_request_pipeline: fn(
        &CompilationRequest,
        &mut dyn ReportObserver,
    ) -> Result<AssemblyArtifact, CompilationError> = compile_request_to_assembly_observed;
    let _toolchain = Toolchain::new("cc", "runtime.a");
    let selection = LowLevelInspectionSelection::new()
        .with_lowered()
        .with_selected()
        .with_placement()
        .with_frame()
        .with_physical();
    assert_eq!(selection, LowLevelInspectionSelection::all());
    assert!(selection.contains(LowLevelInspectionStage::Lowered));
    assert_eq!(
        LowLevelCheckpointLabel::SelectedProgram.stage(),
        LowLevelInspectionStage::Selected
    );
    let mut inspector = |checkpoint: LowLevelCheckpoint<'_>| {
        let _label = checkpoint.label();
        let mut text = String::new();
        checkpoint.write_to(&mut text)
    };
    let _inspectors = CompilationInspectors::new().with_low_level(selection, &mut inspector);
    let artifact = compile_source_to_assembly(
        "api.ska",
        "fn main() -> i64 { return 0; }",
        Target::X86_64SysV,
    )
    .unwrap();

    assert!(artifact.assembly.contains("ska_rt_trace_top@tpoff"));

    let arrays = compile_source_to_assembly(
        "arrays-api.ska",
        concat!(
            "fn duplicate(values: bool[]) -> bool[] { return values; }\n",
            "fn main() -> i64 {\n",
            "  var values: bool[] = bool[](3u);\n",
            "  var empty: u8[] = u8[]();\n",
            "  values[-1] = true;\n",
            "  var copied: bool[] = duplicate(values);\n",
            "  var selected: bool = copied[2];\n",
            "  return 0;\n",
            "}\n",
        ),
        Target::X86_64SysV,
    )
    .unwrap();
    assert!(!arrays.assembly.contains("_initialize_element"));
    assert!(!arrays.assembly.contains("_copy_element"));
    assert!(arrays.assembly.contains("[r11 + r10*1 + 16]"));
    assert!(arrays.assembly.contains("call ska_rt_free"));

    let optional_boxes = compile_source_to_assembly(
        "optional-boxes-api.ska",
        concat!(
            "interface Marker { fn mark() -> i64; }\n",
            "class Base { value: i64; init(value: i64) { self.value = value; } ",
            "virtual fn mark() -> i64 { return self.value; } }\n",
            "class Derived extends Base implements Marker { init(value: i64) { super(value); } ",
            "override fn mark() -> i64 { return self.value + 1; } }\n",
            "fn main() -> i64 {\n",
            "  var exact: shared Derived? = new Derived?(Derived(41));\n",
            "  var marker: shared Marker? = exact;\n",
            "  var values: (shared Marker?)[] = (shared Marker?)[]{marker};\n",
            "  var selected: shared Marker? = values[0];\n",
            "  return (*selected)!.mark();\n",
            "}\n",
        ),
        Target::X86_64SysV,
    )
    .unwrap();
    assert!(optional_boxes
        .assembly
        .contains(".Lska_optional_box_0_metadata"));
    assert!(optional_boxes
        .assembly
        .contains(".Lska_optional_box_0_finalize"));
}

#[test]
fn intentional_reporting_paths_compose() {
    use std::{path::PathBuf, time::Duration};

    use skald_compiler::reporting::{
        render_event, MetricValue, NoopObserver, RecordingObserver, ReportArtifactKind,
        ReportDetail, ReportEvent, ReportMetric, ReportModuleStage, ReportObserver, ReportOutcome,
        ReportPhase, ReportScope, TextObserver,
    };

    let metric = ReportMetric::new("source bytes", MetricValue::Bytes(512));
    assert_eq!(metric.name(), "source bytes");
    assert_eq!(metric.value(), MetricValue::Bytes(512));

    let finished = ReportEvent::PhaseFinished {
        phase: ReportPhase::ModuleLoading,
        elapsed: Duration::from_millis(2),
        outcome: ReportOutcome::Completed,
        metrics: vec![metric, ReportMetric::count("modules", 1)],
    };
    let mut recording = RecordingObserver::new(ReportDetail::Trace);
    assert!(recording.enabled(ReportDetail::Details));
    recording.observe(finished.clone());
    assert_eq!(recording.events(), std::slice::from_ref(&finished));
    assert_eq!(recording.into_events(), vec![finished.clone()]);

    let mut rendered = TextObserver::new(Vec::new(), ReportDetail::Details);
    rendered.observe(finished.clone());
    assert!(rendered.error().is_none());
    assert_eq!(rendered.detail(), ReportDetail::Details);
    let (bytes, error) = rendered.into_parts();
    assert!(error.is_none());
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        render_event(&finished, ReportDetail::Details)
    );

    let mut noop = NoopObserver;
    let observer: &mut dyn ReportObserver = &mut noop;
    observer.observe(ReportEvent::PhaseStarted {
        phase: ReportPhase::ProviderNormalization,
    });

    let mut observed = RecordingObserver::new(ReportDetail::Phases);
    let artifact = compile_source_to_assembly_observed(
        "observed-api.ska",
        "fn main() -> i64 { return 0; }",
        Target::X86_64SysV,
        &mut observed,
    )
    .unwrap();
    assert!(artifact.report.diagnostics.is_empty());
    assert!(matches!(
        observed.events().last(),
        Some(ReportEvent::RunFinished {
            scope: ReportScope::Compilation,
            outcome: ReportOutcome::Completed,
            ..
        })
    ));

    let mut inspection_labels = Vec::new();
    let mut inspector = |inspection: StaticActivationInspection<'_>| {
        inspection_labels.push(inspection.label());
        let _planned = inspection.planned();
        let _dump = inspection.activation_dump();
    };
    let mut mir_inspection_labels = Vec::new();
    let mut mir_inspector = |checkpoint: MirPipelineCheckpoint<'_>| {
        mir_inspection_labels.push(checkpoint.label());
        let _dump = match checkpoint {
            MirPipelineCheckpoint::ProofRich(checkpoint) => dump_mir(checkpoint.verified()),
            MirPipelineCheckpoint::Final(checkpoint) => dump_mir(checkpoint.verified()),
        };
    };
    let mut quiet = NoopObserver;
    compile_source_to_assembly_observed_inspected(
        "inspected-api.ska",
        "fn main() -> i64 { return 0; }",
        Target::X86_64SysV,
        &mut quiet,
        CompilationInspectors::new()
            .with_static_activation(&mut inspector)
            .with_mir_pipeline(&mut mir_inspector),
    )
    .unwrap();
    assert_eq!(
        inspection_labels,
        [StaticActivationInspectionLabel::VerifiedPlanning]
    );
    assert_eq!(mir_inspection_labels.len(), 20);
    assert_eq!(
        mir_inspection_labels.first(),
        Some(&MirPipelineCheckpointLabel::ProofRichInput)
    );
    assert_eq!(
        mir_inspection_labels.last(),
        Some(&MirPipelineCheckpointLabel::Final)
    );

    let _artifact = ReportEvent::ArtifactPublished {
        kind: ReportArtifactKind::Assembly,
        path: PathBuf::from("program.s"),
    };
    let _module = ReportEvent::ModuleParsed {
        module: "app".to_owned(),
        stage: ReportModuleStage::Discovery,
        tokens: 1,
        outcome: ReportOutcome::Completed,
    };
    let _run = ReportEvent::RunFinished {
        scope: ReportScope::Compilation,
        elapsed: Duration::ZERO,
        outcome: ReportOutcome::Failed,
    };
    let _remaining_details = [ReportDetail::Off, ReportDetail::Phases];
    let _remaining_scopes = [ReportScope::Driver];
    let _remaining_artifacts = [ReportArtifactKind::Executable];
}
