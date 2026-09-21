//! Source-to-assembly orchestration over explicit compiler phase boundaries.

use std::path::Path;

use crate::{
    backend::{
        emit_assembly, BackendError, BackendInput, LowLevelInspectionRequest, RuntimeTracePolicy,
        Target,
    },
    diagnostics::Diagnostics,
    lexer::lex,
    mir::{lower_preliminary_hir, verify_preliminary_mir},
    module::{
        load_module_graph_measured, normalize_provider_roots, ModuleGraph,
        ModuleLoadMeasurementOptions, ProviderNormalizationError,
    },
    passes::{
        static_lifecycle::{
            plan_static_lifetimes, synthesize_static_lifecycle, verify_planned_mir,
            StaticActivationInspection,
        },
        MirPassSchedule, MirPipelineError,
    },
    reporting::{
        NoopObserver, ReportDetail, ReportObserver, ReportOutcome, ReportPhase, ReportScope,
    },
    resolve::{resolve_module_graph, resolve_with_source_path, ResolvedProgram},
    source::SourceDatabase,
    syntax::parse,
    typeck::type_check,
};

#[cfg(test)]
use crate::backend::emit_candidate_assembly_observed;

use super::{
    inspection::CompilationInspectors,
    observation::{
        observe_mir_pipeline, observe_phase, observe_phase_with_metrics,
        observe_phase_with_observer, observe_run,
    },
    statistics, CompilationRequest, MirOptimizationConfigurationError, MirOptimizationOptions,
};

#[cfg(test)]
use super::observation::BackendReportAdapter;

#[derive(Debug)]
pub struct CompilationReport {
    pub sources: SourceDatabase,
    pub diagnostics: Diagnostics,
}

#[derive(Debug)]
pub struct AssemblyArtifact {
    pub assembly: String,
    pub report: CompilationReport,
}

#[derive(Debug)]
pub enum CompilationError {
    MirOptimizationConfiguration(MirOptimizationConfigurationError),
    ProviderConfiguration(Vec<ProviderNormalizationError>),
    Diagnostics(CompilationReport),
    MirVerification(crate::mir::MirVerificationErrors),
    MirPipeline(MirPipelineError),
    Backend(BackendError),
}

#[derive(Clone, Copy)]
struct BackendSelection {
    target: Target,
    runtime_trace: RuntimeTracePolicy,
    implementation: BackendImplementation,
}

#[derive(Clone, Copy)]
enum BackendImplementation {
    Production,
    #[cfg(test)]
    CheckedCandidate(CandidateArtifactPolicy),
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CandidateArtifactPolicy {
    Complete,
    Reachable,
}

impl BackendImplementation {
    fn emit(
        self,
        target: Target,
        input: BackendInput<'_>,
        _observer: &mut dyn ReportObserver,
        _inspection: Option<LowLevelInspectionRequest<'_>>,
    ) -> Result<String, BackendError> {
        match self {
            Self::Production => emit_assembly(target, input),
            #[cfg(test)]
            Self::CheckedCandidate(_) => {
                let mut observer = BackendReportAdapter::new(_observer);
                emit_candidate_assembly_observed(target, input, &mut observer, _inspection)
            }
        }
    }

    fn retains_reachable_artifacts_only(self) -> bool {
        match self {
            Self::Production => true,
            #[cfg(test)]
            Self::CheckedCandidate(policy) => policy == CandidateArtifactPolicy::Reachable,
        }
    }
}

impl BackendSelection {
    fn production(target: Target, runtime_trace: RuntimeTracePolicy) -> Self {
        Self {
            target,
            runtime_trace,
            implementation: BackendImplementation::Production,
        }
    }

    #[cfg(test)]
    fn checked_candidate(target: Target, runtime_trace: RuntimeTracePolicy) -> Self {
        Self {
            target,
            runtime_trace,
            implementation: BackendImplementation::CheckedCandidate(
                CandidateArtifactPolicy::Reachable,
            ),
        }
    }
}

/// Loads and compiles one request's complete reachable module program.
///
/// Filesystem source acquisition remains in module loading. Artifact
/// publication remains a separate driver responsibility.
pub fn compile_request_to_assembly(
    request: &CompilationRequest,
) -> Result<AssemblyArtifact, CompilationError> {
    let mut observer = NoopObserver;
    compile_request_to_assembly_observed(request, &mut observer)
}

/// Loads and compiles a request while emitting typed phase observations.
///
/// The observer is invocation-local and does not become part of the request or
/// any compiler product. Host linking and artifact publication remain outside
/// this compilation-scoped API.
pub fn compile_request_to_assembly_observed(
    request: &CompilationRequest,
    observer: &mut dyn ReportObserver,
) -> Result<AssemblyArtifact, CompilationError> {
    compile_request_to_assembly_instrumented(
        request,
        observer,
        CompilationInspectors::new(),
        BackendImplementation::Production,
    )
}

/// Loads and compiles a request with typed reporting and opt-in borrowed
/// inspection services.
///
/// Inspectors are invocation-local and separate from request identity, report
/// events, diagnostics, and artifacts. Static activation is inspected after
/// planned-MIR verification. Final MIR is inspected only at verified pipeline
/// checkpoints.
pub fn compile_request_to_assembly_observed_inspected(
    request: &CompilationRequest,
    observer: &mut dyn ReportObserver,
    inspectors: CompilationInspectors<'_>,
) -> Result<AssemblyArtifact, CompilationError> {
    compile_request_to_assembly_instrumented(
        request,
        observer,
        inspectors,
        BackendImplementation::Production,
    )
}

/// Exercise the checked candidate through the ordinary request pipeline while
/// production target selection remains unchanged.
#[cfg(test)]
pub(super) fn compile_request_to_assembly_with_candidate_backend(
    request: &CompilationRequest,
) -> Result<AssemblyArtifact, CompilationError> {
    let mut observer = NoopObserver;
    compile_request_to_assembly_with_candidate_backend_services(
        request,
        &mut observer,
        CompilationInspectors::new(),
        CandidateArtifactPolicy::Reachable,
    )
}

#[cfg(test)]
pub(super) fn compile_request_to_assembly_with_candidate_backend_observed(
    request: &CompilationRequest,
    observer: &mut dyn ReportObserver,
) -> Result<AssemblyArtifact, CompilationError> {
    compile_request_to_assembly_with_candidate_backend_services(
        request,
        observer,
        CompilationInspectors::new(),
        CandidateArtifactPolicy::Reachable,
    )
}

#[cfg(test)]
pub(super) fn compile_request_to_assembly_with_candidate_backend_observed_inspected(
    request: &CompilationRequest,
    observer: &mut dyn ReportObserver,
    inspectors: CompilationInspectors<'_>,
) -> Result<AssemblyArtifact, CompilationError> {
    compile_request_to_assembly_with_candidate_backend_services(
        request,
        observer,
        inspectors,
        CandidateArtifactPolicy::Reachable,
    )
}

#[cfg(test)]
pub(super) fn compile_request_to_assembly_with_candidate_backend_services(
    request: &CompilationRequest,
    observer: &mut dyn ReportObserver,
    inspectors: CompilationInspectors<'_>,
    artifact_policy: CandidateArtifactPolicy,
) -> Result<AssemblyArtifact, CompilationError> {
    compile_request_to_assembly_instrumented(
        request,
        observer,
        inspectors,
        BackendImplementation::CheckedCandidate(artifact_policy),
    )
}

fn compile_request_to_assembly_instrumented(
    request: &CompilationRequest,
    observer: &mut dyn ReportObserver,
    inspectors: CompilationInspectors<'_>,
    implementation: BackendImplementation,
) -> Result<AssemblyArtifact, CompilationError> {
    let mir_schedule = request
        .mir_optimization()
        .resolve_schedule()
        .map_err(CompilationError::MirOptimizationConfiguration)?;
    observe_run(
        observer,
        ReportScope::Compilation,
        |observer| {
            let providers = observe_phase(
                observer,
                ReportPhase::ProviderNormalization,
                || {
                    let configurations = request.provider_root_configurations();
                    normalize_provider_roots(
                        request.environment().working_directory(),
                        &configurations,
                    )
                },
                result_outcome,
            )
            .map_err(CompilationError::ProviderConfiguration)?;
            let measurement_options = ModuleLoadMeasurementOptions::new(
                observer.enabled(ReportDetail::Details),
                observer.enabled(ReportDetail::Trace),
            );
            let loaded = observe_phase_with_metrics(
                observer,
                ReportPhase::ModuleLoading,
                || {
                    load_module_graph_measured(
                        request.entry(),
                        request.environment().working_directory(),
                        &providers,
                        measurement_options,
                    )
                },
                |measured| result_outcome(&measured.result),
                statistics::module_loading_metrics,
            );
            let graph = loaded.result.map_err(|failure| {
                let (sources, diagnostics) = failure.into_parts();
                diagnostic_failure(sources, diagnostics)
            })?;

            compile_module_graph_to_assembly(
                graph,
                request.target(),
                request.runtime_trace(),
                &mir_schedule,
                observer,
                inspectors,
                implementation,
            )
        },
        result_outcome,
    )
}

/// Compiles one in-memory singleton source through the same semantic and
/// backend pipeline as request compilation, without filesystem discovery.
pub fn compile_source_to_assembly(
    path: impl AsRef<Path>,
    text: impl Into<String>,
    target: Target,
) -> Result<AssemblyArtifact, CompilationError> {
    let mut observer = NoopObserver;
    compile_source_to_assembly_observed(path, text, target, &mut observer)
}

/// Compiles one in-memory source while emitting typed phase observations.
///
/// Lexing and parsing are explicit phases for this adapter because no module
/// loader owns its frontend work.
pub fn compile_source_to_assembly_observed(
    path: impl AsRef<Path>,
    text: impl Into<String>,
    target: Target,
    observer: &mut dyn ReportObserver,
) -> Result<AssemblyArtifact, CompilationError> {
    compile_source_to_assembly_instrumented(
        path,
        text,
        BackendSelection::production(target, RuntimeTracePolicy::Enabled),
        observer,
        CompilationInspectors::new(),
    )
}

/// Exercises the singleton driver with checked native lowering before the
/// production cutover. This test-only seam is retired with the candidate seam.
#[cfg(test)]
pub(super) fn compile_source_to_assembly_with_candidate_backend_observed(
    path: impl AsRef<Path>,
    text: impl Into<String>,
    target: Target,
    observer: &mut dyn ReportObserver,
) -> Result<AssemblyArtifact, CompilationError> {
    compile_source_to_assembly_instrumented(
        path,
        text,
        BackendSelection::checked_candidate(target, RuntimeTracePolicy::Enabled),
        observer,
        CompilationInspectors::new(),
    )
}

#[cfg(test)]
pub(super) fn compile_source_to_assembly_with_candidate_backend(
    path: impl AsRef<Path>,
    text: impl Into<String>,
    target: Target,
) -> Result<AssemblyArtifact, CompilationError> {
    compile_source_to_assembly_with_candidate_backend_observed(
        path,
        text,
        target,
        &mut NoopObserver,
    )
}

/// Compiles one in-memory source with typed reporting and opt-in borrowed
/// inspection services.
pub fn compile_source_to_assembly_observed_inspected(
    path: impl AsRef<Path>,
    text: impl Into<String>,
    target: Target,
    observer: &mut dyn ReportObserver,
    inspectors: CompilationInspectors<'_>,
) -> Result<AssemblyArtifact, CompilationError> {
    compile_source_to_assembly_instrumented(
        path,
        text,
        BackendSelection::production(target, RuntimeTracePolicy::Enabled),
        observer,
        inspectors,
    )
}

fn compile_source_to_assembly_instrumented(
    path: impl AsRef<Path>,
    text: impl Into<String>,
    backend: BackendSelection,
    observer: &mut dyn ReportObserver,
    inspectors: CompilationInspectors<'_>,
) -> Result<AssemblyArtifact, CompilationError> {
    let path = path.as_ref();
    let mir_schedule = MirOptimizationOptions::default()
        .resolve_schedule()
        .map_err(CompilationError::MirOptimizationConfiguration)?;
    observe_run(
        observer,
        ReportScope::Compilation,
        |observer| {
            let mut sources = SourceDatabase::new();
            let source_id = sources.add(path, text);
            let mut diagnostics = Diagnostics::new();

            let source_bytes = sources
                .get(source_id)
                .expect("source was just inserted")
                .len();
            let lexed = observe_phase_with_metrics(
                observer,
                ReportPhase::Lexing,
                || lex(sources.get(source_id).expect("source was just inserted")),
                |output| diagnostics_outcome(&output.diagnostics),
                |output, _| statistics::lexing_metrics(output, source_bytes),
            );
            diagnostics.append(lexed.diagnostics);
            if diagnostics.has_errors() {
                return Err(diagnostic_failure(sources, diagnostics));
            }

            let parsed = observe_phase_with_metrics(
                observer,
                ReportPhase::Parsing,
                || {
                    parse(
                        sources.get(source_id).expect("source was just inserted"),
                        &lexed.tokens,
                    )
                },
                |output| diagnostics_outcome(&output.diagnostics),
                |output, _| statistics::parsing_metrics(output, lexed.tokens.len()),
            );
            diagnostics.append(parsed.diagnostics);
            if diagnostics.has_errors() {
                return Err(diagnostic_failure(sources, diagnostics));
            }

            let resolved = observe_phase_with_metrics(
                observer,
                ReportPhase::Resolution,
                || resolve_with_source_path(&parsed.ast, path),
                |output| diagnostics_outcome(&output.diagnostics),
                |output, _| statistics::resolution_metrics(output),
            );
            diagnostics.append(resolved.diagnostics);
            finish_compilation(
                sources,
                diagnostics,
                resolved.program,
                backend,
                &mir_schedule,
                observer,
                inspectors,
            )
        },
        result_outcome,
    )
}

fn compile_module_graph_to_assembly(
    graph: ModuleGraph,
    target: Target,
    runtime_trace: RuntimeTracePolicy,
    mir_schedule: &MirPassSchedule,
    observer: &mut dyn ReportObserver,
    inspectors: CompilationInspectors<'_>,
    implementation: BackendImplementation,
) -> Result<AssemblyArtifact, CompilationError> {
    let resolved = observe_phase_with_metrics(
        observer,
        ReportPhase::Resolution,
        || resolve_module_graph(&graph),
        |output| diagnostics_outcome(&output.diagnostics),
        |output, _| statistics::resolution_metrics(output),
    );
    let sources = graph.into_sources();
    finish_compilation(
        sources,
        resolved.diagnostics,
        resolved.program,
        BackendSelection {
            target,
            runtime_trace,
            implementation,
        },
        mir_schedule,
        observer,
        inspectors,
    )
}

fn finish_compilation(
    sources: SourceDatabase,
    mut diagnostics: Diagnostics,
    resolved: ResolvedProgram,
    backend: BackendSelection,
    mir_schedule: &MirPassSchedule,
    observer: &mut dyn ReportObserver,
    mut inspectors: CompilationInspectors<'_>,
) -> Result<AssemblyArtifact, CompilationError> {
    if diagnostics.has_errors() {
        return Err(diagnostic_failure(sources, diagnostics));
    }

    let checked = observe_phase_with_metrics(
        observer,
        ReportPhase::TypeChecking,
        || type_check(&resolved),
        |output| diagnostics_outcome(&output.diagnostics),
        |output, _| statistics::type_checking_metrics(output),
    );
    diagnostics.append(checked.diagnostics);
    if diagnostics.has_errors() {
        return Err(diagnostic_failure(sources, diagnostics));
    }
    let hir = checked
        .hir
        .expect("type checking without errors must produce typed HIR");
    let preliminary = observe_phase_with_metrics(
        observer,
        ReportPhase::PreliminaryMirLowering,
        || lower_preliminary_hir(&hir),
        |_| ReportOutcome::Completed,
        |program, _| statistics::preliminary_mir_metrics(program),
    );
    let preliminary = observe_phase_with_metrics(
        observer,
        ReportPhase::PreliminaryMirVerification,
        || verify_preliminary_mir(preliminary),
        result_outcome,
        |result, _| statistics::verification_metrics(result),
    )
    .map_err(CompilationError::MirVerification)?;
    let planned = match observe_phase_with_metrics(
        observer,
        ReportPhase::StaticLifecyclePlanning,
        || plan_static_lifetimes(preliminary),
        result_outcome,
        |result, _| statistics::lifecycle_planning_metrics(result),
    ) {
        Ok(planned) => planned,
        Err(failure) => {
            diagnostics.append(failure.into_diagnostics());
            return Err(diagnostic_failure(sources, diagnostics));
        }
    };
    let verified_planned = observe_phase_with_metrics(
        observer,
        ReportPhase::PlannedMirVerification,
        || verify_planned_mir(planned),
        result_outcome,
        |result, _| statistics::verification_metrics(result),
    )
    .map_err(CompilationError::MirVerification)?;
    if let Some(inspector) = inspectors.take_static_activation() {
        inspector.inspect(StaticActivationInspection::new(&verified_planned));
    }
    let mir = observe_phase_with_metrics(
        observer,
        ReportPhase::StaticLifecycleSynthesis,
        || synthesize_static_lifecycle(verified_planned),
        |_| ReportOutcome::Completed,
        |program, _| statistics::lifecycle_synthesis_metrics(program),
    );
    let measured_pipeline =
        observe_mir_pipeline(observer, mir, mir_schedule, inspectors.take_mir_pipeline());
    let mir = measured_pipeline
        .result
        .map_err(CompilationError::MirPipeline)?;
    let low_level_inspection = inspectors.take_low_level();
    let assembly = observe_phase_with_observer(
        observer,
        ReportPhase::BackendEmission,
        |observer| {
            let mut input = match backend.runtime_trace {
                RuntimeTracePolicy::Enabled => BackendInput::with_runtime_trace(&mir, &sources),
                RuntimeTracePolicy::Omitted => BackendInput::without_runtime_trace(&mir),
            };
            if backend.implementation.retains_reachable_artifacts_only() {
                input = input.with_reachable_artifacts_only();
            }
            backend
                .implementation
                .emit(backend.target, input, observer, low_level_inspection)
        },
        result_outcome,
        |result, _| statistics::backend_metrics(result),
    )
    .map_err(CompilationError::Backend)?;

    Ok(AssemblyArtifact {
        assembly,
        report: CompilationReport {
            sources,
            diagnostics,
        },
    })
}

fn result_outcome<T, E>(result: &Result<T, E>) -> ReportOutcome {
    if result.is_ok() {
        ReportOutcome::Completed
    } else {
        ReportOutcome::Failed
    }
}

fn diagnostics_outcome(diagnostics: &Diagnostics) -> ReportOutcome {
    if diagnostics.has_errors() {
        ReportOutcome::Failed
    } else {
        ReportOutcome::Completed
    }
}

fn diagnostic_failure(sources: SourceDatabase, diagnostics: Diagnostics) -> CompilationError {
    CompilationError::Diagnostics(CompilationReport {
        sources,
        diagnostics,
    })
}
