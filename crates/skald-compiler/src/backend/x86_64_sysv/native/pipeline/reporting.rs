//! Request-local reporting for the native pipeline's verified phase products.

use std::time::Instant;

use crate::backend::{
    frame::FramePlan,
    lir::{VerifiedCallable, VerifiedProgram},
    placement::{CheckedPlacement, PlacementCheckMetrics},
    selected::{Payload, SelectedFact, VerifiedSelectedCallable},
    BackendMetric, BackendObserver, BackendReportEvent, BackendReportOutcome, BackendReportPhase,
};

use super::super::{
    physical::{PhysicalFact, VerifiedPhysicalCallable},
    selected::Instruction,
};

/// Observe one real operation. A started event is always paired, including on
/// error; detail work runs only after successful publication and only when the
/// observer still requests it.
pub(super) fn phase<T, E>(
    observer: &mut dyn BackendObserver,
    phase: BackendReportPhase,
    operation: impl FnOnce(&mut dyn BackendObserver) -> Result<T, E>,
    metrics: impl FnOnce(&T) -> Vec<BackendMetric>,
) -> Result<T, E> {
    if !observer.phases_enabled() {
        return operation(observer);
    }

    let started = Instant::now();
    observer.observe(BackendReportEvent::PhaseStarted { phase });
    let result = operation(observer);
    let outcome = if result.is_ok() {
        BackendReportOutcome::Completed
    } else {
        BackendReportOutcome::Failed
    };
    let metrics = match &result {
        Ok(product) if observer.details_enabled() => metrics(product),
        _ => Vec::new(),
    };
    observer.observe(BackendReportEvent::PhaseFinished {
        phase,
        elapsed: started.elapsed(),
        outcome,
        metrics,
    });
    result
}

pub(super) fn planning(
    planned: &crate::backend::planning::PlannedProgram<'_>,
) -> Vec<BackendMetric> {
    let plan = planned.plan().view();
    let data = plan
        .artifacts()
        .filter(|artifact| artifact.key.category() == crate::backend::plan::ArtifactCategory::Data)
        .count();
    vec![
        count("callables", plan.callables().len()),
        count("data artifacts", data),
        count("artifacts", plan.artifacts().len()),
    ]
}

#[derive(Default)]
pub(super) struct LoweredMetrics {
    callables: usize,
    values: usize,
    objects: usize,
    blocks: usize,
    instructions: usize,
}

impl LoweredMetrics {
    pub(super) fn observe(&mut self, body: &VerifiedCallable<'_>) {
        let draft = body.draft();
        self.callables += 1;
        self.values += draft.values().len();
        self.objects += draft.objects().len();
        self.blocks += draft.blocks().len();
        self.instructions += draft
            .blocks()
            .map(|(_, block)| block.instructions.len())
            .sum::<usize>();
    }

    pub(super) fn report(&self) -> Vec<BackendMetric> {
        vec![
            count("callables", self.callables),
            count("values", self.values),
            count("objects", self.objects),
            count("blocks", self.blocks),
            count("instructions", self.instructions),
        ]
    }
}

pub(super) fn selected<P: Payload>(body: &VerifiedSelectedCallable<'_, P>) -> Vec<BackendMetric> {
    let mut values = 0;
    let mut objects = 0;
    let mut blocks = 0;
    let mut instructions = 0;
    body.visit::<()>(|fact| {
        match fact {
            SelectedFact::Value { .. } => values += 1,
            SelectedFact::Object { .. } => objects += 1,
            SelectedFact::Block { .. } => blocks += 1,
            SelectedFact::Instruction { .. } | SelectedFact::Terminal { .. } => instructions += 1,
            _ => {}
        }
        Ok(())
    })
    .expect("infallible selected metrics visitor");
    vec![
        count("values", values),
        count("objects", objects),
        count("blocks", blocks),
        count("instructions", instructions),
    ]
}

pub(super) fn placement(
    placement: &CheckedPlacement<'_, '_, Instruction>,
    check: Option<&PlacementCheckMetrics>,
) -> Vec<BackendMetric> {
    let mut metrics = vec![
        count("assignments", placement.assignments().count()),
        count("storage locations", placement.storages().count()),
        count(
            "transfers",
            placement
                .transfer_points()
                .map(|point| placement.transfers(point).len())
                .sum(),
        ),
    ];
    if let Some(check) = check {
        metrics.extend([
            count("check reachable blocks", check.reachable_blocks),
            count("check block visits", check.block_visits),
            count("check edge visits", check.edge_visits),
            count("check convergence rounds", check.convergence_rounds),
        ]);
    }
    metrics
}

pub(super) fn frame<P>(frame: &FramePlan<'_, '_, '_, P>) -> Vec<BackendMetric> {
    vec![
        bytes("frame size", frame.bytes()),
        bytes("outgoing argument area", frame.outgoing_bytes()),
    ]
}

pub(super) fn physical(body: &VerifiedPhysicalCallable<'_, '_, '_, '_>) -> Vec<BackendMetric> {
    let mut blocks = 0;
    let mut instructions = 0;
    body.visit(|fact| match fact {
        PhysicalFact::Block(_) => blocks += 1,
        PhysicalFact::Instruction(_) => instructions += 1,
        PhysicalFact::Entry(_) => {}
    });
    vec![count("blocks", blocks), count("instructions", instructions)]
}

pub(super) fn program(program: &VerifiedProgram<'_>) -> Vec<BackendMetric> {
    vec![
        count("callables", program.receipts().len()),
        count("data definitions", program.data().len()),
    ]
}

pub(super) fn assembly(assembly: &str) -> Vec<BackendMetric> {
    vec![bytes("assembly", assembly.len())]
}

fn count(name: &'static str, value: usize) -> BackendMetric {
    BackendMetric::count(name, value)
}

fn bytes(name: &'static str, value: usize) -> BackendMetric {
    BackendMetric::bytes(name, value)
}

#[cfg(test)]
mod tests {
    use crate::backend::RecordingBackendObserver;

    use super::*;

    #[test]
    fn every_native_phase_closes_a_started_failure_without_metrics() {
        for phase_name in [
            BackendReportPhase::LowLevelPlanning,
            BackendReportPhase::LirLowering,
            BackendReportPhase::InstructionSelection,
            BackendReportPhase::PlacementChecking,
            BackendReportPhase::FramePlanning,
            BackendReportPhase::PhysicalRealization,
            BackendReportPhase::ProgramEmission,
        ] {
            let mut observer = RecordingBackendObserver::phases();
            let result = phase(
                &mut observer,
                phase_name,
                |_| Err::<(), _>("failure"),
                |_| panic!("failed products have no metrics"),
            );
            assert_eq!(result, Err("failure"));
            assert_eq!(observer.events().len(), 2);
            assert_eq!(
                observer.events()[0],
                BackendReportEvent::PhaseStarted { phase: phase_name }
            );
            assert!(matches!(
                &observer.events()[1],
                BackendReportEvent::PhaseFinished {
                    phase,
                    outcome: BackendReportOutcome::Failed,
                    metrics,
                    ..
                } if *phase == phase_name && metrics.is_empty()
            ));
        }
    }
}
