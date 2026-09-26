use crate::{
    backend::{
        allocation::AllocationPilotError,
        frame::FrameError,
        lir::ProgramError as InventoryError,
        lowering::LowerError,
        plan::{ArtifactId, LirCallableId},
        planning::PlanningError,
        BackendError, BackendFailureKind, BackendPhase, Target,
    },
    identity::CallableId,
    source::Span,
};

use super::super::{
    physical::{PhysicalError, ProgramError as PhysicalProgramError, RealizeError},
    selected::SelectionError,
    AbiError,
};

#[derive(Debug)]
pub(in crate::backend) enum NativeCompilationError {
    Planning(PlanningError),
    Discovery(InventoryError),
    Abi(AbiError),
    Lowering(LowerError),
    Selection(SelectionError),
    SelectedClosure(InventoryError),
    RegisterAllocation(AllocationPilotError),
    FramePlanning(FrameError),
    PhysicalRealization(RealizeError),
    PhysicalVerification(PhysicalError),
    ProgramClosure(PhysicalProgramError),
}

impl NativeCompilationError {
    fn phase(&self) -> BackendPhase {
        match self {
            Self::Planning(_) => BackendPhase::Planning,
            Self::Discovery(_) => BackendPhase::Discovery,
            Self::Abi(_) => BackendPhase::AbiConstruction,
            Self::Lowering(_) => BackendPhase::Lowering,
            Self::Selection(_) => BackendPhase::Selection,
            Self::SelectedClosure(_) => BackendPhase::SelectedClosure,
            Self::RegisterAllocation(_) => BackendPhase::RegisterAllocation,
            Self::FramePlanning(_) => BackendPhase::FramePlanning,
            Self::PhysicalRealization(_) => BackendPhase::PhysicalRealization,
            Self::PhysicalVerification(_) => BackendPhase::PhysicalVerification,
            Self::ProgramClosure(_) => BackendPhase::ProgramClosure,
        }
    }

    fn inferred_artifact(&self) -> Option<ArtifactId> {
        match self {
            Self::Discovery(InventoryError::MissingDefinition(artifact))
            | Self::SelectedClosure(InventoryError::MissingDefinition(artifact))
            | Self::ProgramClosure(PhysicalProgramError::MissingDefinition(artifact)) => {
                Some(*artifact)
            }
            Self::PhysicalVerification(error) => Some(ArtifactId::Callable(error.callable)),
            Self::Lowering(LowerError::MissingBody(callable)) => {
                Some(ArtifactId::Callable(LirCallableId::Source(*callable)))
            }
            _ => None,
        }
    }

    fn inferred_source_span(&self) -> Option<Span> {
        match self {
            Self::RegisterAllocation(AllocationPilotError::Check(error)) => error.origin,
            Self::PhysicalVerification(error) => error.source_origin,
            Self::Lowering(LowerError::Verification(errors)) => {
                errors.iter().find_map(|error| error.origin)
            }
            _ => None,
        }
    }
}

impl std::fmt::Display for NativeCompilationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Planning(error) => write!(f, "planning failed: {error}"),
            Self::Discovery(error) => write!(f, "discovery failed: {error:?}"),
            Self::Abi(error) => write!(f, "ABI construction failed: {error:?}"),
            Self::Lowering(error) => write!(f, "lowering failed: {error}"),
            Self::Selection(error) => write!(f, "selection failed: {error}"),
            Self::SelectedClosure(error) => {
                write!(f, "selected-program closure failed: {error:?}")
            }
            Self::RegisterAllocation(error) => {
                write!(
                    f,
                    "register allocation failed ({:?}): {error}",
                    error.kind()
                )
            }
            Self::FramePlanning(error) => write!(f, "frame planning failed: {error:?}"),
            Self::PhysicalRealization(error) => {
                write!(f, "physical realization failed: {error:?}")
            }
            Self::PhysicalVerification(error) => {
                write!(f, "physical verification failed: {error:?}")
            }
            Self::ProgramClosure(error) => write!(f, "program closure failed: {error}"),
        }
    }
}

impl std::error::Error for NativeCompilationError {}

#[derive(Debug)]
pub(in crate::backend) struct NativeObservationError(std::fmt::Error);

impl std::fmt::Display for NativeObservationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("observation sink rejected a requested checkpoint")
    }
}

impl std::error::Error for NativeObservationError {}

#[derive(Debug)]
pub(in crate::backend) enum NativePipelineError {
    Compilation {
        error: Box<NativeCompilationError>,
        artifact: Option<ArtifactId>,
    },
    Observation(NativeObservationError),
}

impl NativePipelineError {
    fn compilation(error: NativeCompilationError) -> Self {
        Self::Compilation {
            error: Box::new(error),
            artifact: None,
        }
    }

    fn compilation_for(error: NativeCompilationError, artifact: LirCallableId) -> Self {
        Self::Compilation {
            error: Box::new(error),
            artifact: Some(ArtifactId::Callable(artifact)),
        }
    }

    pub(super) fn planning(error: PlanningError) -> Self {
        Self::compilation(NativeCompilationError::Planning(error))
    }

    pub(super) fn discovery(error: InventoryError) -> Self {
        Self::compilation(NativeCompilationError::Discovery(error))
    }

    pub(super) fn abi(error: AbiError) -> Self {
        Self::compilation(NativeCompilationError::Abi(error))
    }

    pub(super) fn selection_for(error: SelectionError, callable: LirCallableId) -> Self {
        Self::compilation_for(NativeCompilationError::Selection(error), callable)
    }

    pub(super) fn selected_closure(error: InventoryError) -> Self {
        Self::compilation(NativeCompilationError::SelectedClosure(error))
    }

    pub(super) fn selected_closure_for(error: InventoryError, callable: LirCallableId) -> Self {
        Self::compilation_for(NativeCompilationError::SelectedClosure(error), callable)
    }

    pub(super) fn allocation_for(error: AllocationPilotError, callable: LirCallableId) -> Self {
        Self::compilation_for(NativeCompilationError::RegisterAllocation(error), callable)
    }

    pub(super) fn frame_for(error: FrameError, callable: LirCallableId) -> Self {
        Self::compilation_for(NativeCompilationError::FramePlanning(error), callable)
    }

    pub(super) fn realization_for(error: RealizeError, callable: LirCallableId) -> Self {
        Self::compilation_for(NativeCompilationError::PhysicalRealization(error), callable)
    }

    pub(super) fn physical(error: PhysicalError) -> Self {
        Self::compilation(NativeCompilationError::PhysicalVerification(error))
    }

    pub(super) fn program_closure(error: PhysicalProgramError) -> Self {
        Self::compilation(NativeCompilationError::ProgramClosure(error))
    }

    pub(super) fn program_closure_for(
        error: PhysicalProgramError,
        callable: LirCallableId,
    ) -> Self {
        Self::compilation_for(NativeCompilationError::ProgramClosure(error), callable)
    }

    pub(super) fn observation(error: std::fmt::Error) -> Self {
        Self::Observation(NativeObservationError(error))
    }

    pub(in crate::backend) fn backend_error(self) -> BackendError {
        match self {
            Self::Compilation { error, artifact } => {
                let artifact = artifact.or_else(|| error.inferred_artifact());
                let callable = artifact.and_then(source_callable);
                let context = artifact.map(|artifact| format!("{artifact:?}"));
                let source_span = error.inferred_source_span();
                BackendError::pipeline(
                    Target::X86_64SysV,
                    BackendFailureKind::Compilation,
                    error.phase(),
                    callable,
                    context,
                    source_span,
                    format!("native pipeline {error}"),
                )
            }
            Self::Observation(error) => BackendError::pipeline(
                Target::X86_64SysV,
                BackendFailureKind::Observation,
                BackendPhase::Observation,
                None,
                None,
                None,
                format!("native pipeline observation failed: {error}"),
            ),
        }
    }
}

impl From<LowerError> for NativePipelineError {
    fn from(error: LowerError) -> Self {
        Self::compilation(NativeCompilationError::Lowering(error))
    }
}

impl std::fmt::Display for NativePipelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Compilation {
                error,
                artifact: Some(artifact),
            } => write!(f, "native pipeline {error} for {artifact:?}"),
            Self::Compilation {
                error,
                artifact: None,
            } => write!(f, "native pipeline {error}"),
            Self::Observation(error) => write!(f, "native pipeline observation failed: {error}"),
        }
    }
}

impl std::error::Error for NativePipelineError {}

fn source_callable(artifact: ArtifactId) -> Option<CallableId> {
    match artifact {
        ArtifactId::Callable(LirCallableId::Source(callable)) => Some(callable),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::{
        placement::{CheckFailure, CheckLocation, CheckReason},
        plan::PlanError,
    };
    use crate::identity::FunctionId;

    #[test]
    fn compilation_failures_retain_stable_phase_identity() {
        let callable = CallableId::Function(FunctionId::new(3));
        let cases = [
            (
                NativeCompilationError::Planning(PlanningError::Plan(PlanError::InvalidProfile)),
                BackendPhase::Planning,
            ),
            (
                NativeCompilationError::Discovery(InventoryError::AlreadyBuilding),
                BackendPhase::Discovery,
            ),
            (
                NativeCompilationError::Abi(AbiError::UnsupportedExternal),
                BackendPhase::AbiConstruction,
            ),
            (
                NativeCompilationError::Lowering(LowerError::MissingBody(callable)),
                BackendPhase::Lowering,
            ),
            (
                NativeCompilationError::Selection(SelectionError::Unsupported("fixture")),
                BackendPhase::Selection,
            ),
            (
                NativeCompilationError::SelectedClosure(InventoryError::AlreadyBuilding),
                BackendPhase::SelectedClosure,
            ),
            (
                NativeCompilationError::RegisterAllocation(AllocationPilotError::InvalidAllocation),
                BackendPhase::RegisterAllocation,
            ),
            (
                NativeCompilationError::FramePlanning(FrameError::InvalidPolicy),
                BackendPhase::FramePlanning,
            ),
            (
                NativeCompilationError::PhysicalRealization(RealizeError::WrongSelected),
                BackendPhase::PhysicalRealization,
            ),
            (
                NativeCompilationError::ProgramClosure(PhysicalProgramError::DuplicateDefinition),
                BackendPhase::ProgramClosure,
            ),
        ];

        for (error, expected) in cases {
            assert_eq!(error.phase(), expected, "{error:?}");
        }
    }

    #[test]
    fn allocation_and_independent_check_failures_are_terminal_and_typed() {
        let callable = CallableId::Function(FunctionId::new(5));
        for cause in [
            AllocationPilotError::InvalidAllocation,
            AllocationPilotError::Check(CheckFailure {
                location: CheckLocation::Entry,
                reason: CheckReason::WrongTarget,
                origin: None,
                structure: None,
            }),
        ] {
            let error = NativePipelineError::allocation_for(cause, LirCallableId::Source(callable))
                .backend_error();

            assert_eq!(error.kind(), BackendFailureKind::Compilation);
            assert_eq!(error.phase(), Some(BackendPhase::RegisterAllocation));
            assert_eq!(error.callable(), Some(callable));
            assert!(error.message().contains("register allocation failed"));
        }
    }

    #[test]
    fn facade_mapping_preserves_phase_and_source_callable_identity() {
        let callable = CallableId::Function(FunctionId::new(7));
        let error = NativePipelineError::program_closure(PhysicalProgramError::MissingDefinition(
            ArtifactId::Callable(LirCallableId::Source(callable)),
        ))
        .backend_error();

        assert_eq!(error.kind(), BackendFailureKind::Compilation);
        assert_eq!(error.phase(), Some(BackendPhase::ProgramClosure));
        assert_eq!(error.callable(), Some(callable));
        assert!(error.context().unwrap().contains("Source(Function"));
        assert_eq!(error.source_span(), None);
    }

    #[test]
    fn selection_failure_retains_source_callable_attribution() {
        let callable = CallableId::Function(FunctionId::new(11));
        let error = NativePipelineError::selection_for(
            SelectionError::Unsupported("malformed target fact fixture"),
            LirCallableId::Source(callable),
        )
        .backend_error();

        assert_eq!(error.kind(), BackendFailureKind::Compilation);
        assert_eq!(error.phase(), Some(BackendPhase::Selection));
        assert_eq!(error.callable(), Some(callable));
        assert!(error.context().unwrap().contains("Source(Function"));
        assert_eq!(error.source_span(), None);
        assert!(error.message().contains("malformed target fact fixture"));
    }

    #[test]
    fn observation_failure_has_a_distinct_facade_kind() {
        let error = NativePipelineError::observation(std::fmt::Error).backend_error();

        assert_eq!(error.kind(), BackendFailureKind::Observation);
        assert_eq!(error.phase(), Some(BackendPhase::Observation));
        assert_eq!(error.callable(), None);
        assert_eq!(error.context(), None);
    }
}
