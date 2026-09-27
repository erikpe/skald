//! Request-local reporting for the native pipeline's verified phase products.
mod trace_events;

use std::time::Instant;

use crate::backend::{
    allocation::AllocationReport,
    frame::FramePlan,
    lir::{VerifiedCallable, VerifiedProgram},
    placement::{CheckedPlacement, PlacementCheckMetrics},
    selected::{SelectedFact, VerifiedSelectedCallable},
    BackendMetric, BackendObserver, BackendReportEvent, BackendReportOutcome, BackendReportPhase,
};

use super::super::{
    physical::{PhysicalFact, PhysicalInstruction, VerifiedPhysicalCallable},
    selected::{
        measure_formation_and_compare_eligibility, measure_immediate_eligibility, AddressMode,
        Instruction, Opcode,
    },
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

/// Observe a streamed callable operation without presenting it as a
/// whole-program phase. Structured observers still receive paired events.
pub(super) fn callable_phase<T, E>(
    observer: &mut dyn BackendObserver,
    phase: BackendReportPhase,
    callable: &str,
    operation: impl FnOnce(&mut dyn BackendObserver) -> Result<T, E>,
    metrics: impl FnOnce(&T) -> Vec<BackendMetric>,
) -> Result<T, E> {
    if !observer.phases_enabled() {
        return operation(observer);
    }

    let started = Instant::now();
    observer.observe(BackendReportEvent::CallableStarted {
        phase,
        callable: callable.to_owned(),
    });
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
    observer.observe(BackendReportEvent::CallableFinished {
        phase,
        callable: callable.to_owned(),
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

pub(super) fn selected(
    body: &VerifiedSelectedCallable<'_, Instruction>,
    lower: &VerifiedCallable<'_>,
) -> Vec<BackendMetric> {
    let mut values = 0;
    let mut objects = 0;
    let mut blocks = 0;
    let mut instructions = 0;
    let mut object_address_modes = 0;
    let mut value_address_modes = 0;
    let mut trace_record_cells = 0;
    let mut object_address_values = 0;
    body.visit::<()>(|fact| {
        match fact {
            SelectedFact::Value { .. } => values += 1,
            SelectedFact::Object { .. } => objects += 1,
            SelectedFact::Block { .. } => blocks += 1,
            SelectedFact::Instruction { payload, .. } => {
                instructions += 1;
                match payload.opcode() {
                    Opcode::Load { address, .. } | Opcode::Store { address, .. } => match address {
                        AddressMode::Object { .. } => object_address_modes += 1,
                        AddressMode::Value(_) => value_address_modes += 1,
                    },
                    Opcode::TraceRecordLoad { .. } | Opcode::TraceRecordStore { .. } => {
                        trace_record_cells += 1
                    }
                    Opcode::ObjectAddress { .. } => object_address_values += 1,
                    _ => {}
                }
            }
            SelectedFact::Terminal { .. } => instructions += 1,
            _ => {}
        }
        Ok(())
    })
    .expect("infallible selected metrics visitor");
    let (formation, compare_branches) = measure_formation_and_compare_eligibility(lower);
    let immediates = measure_immediate_eligibility(lower);
    vec![
        count("values", values),
        count("objects", objects),
        count("blocks", blocks),
        count("instructions", instructions),
        count("object address modes", object_address_modes),
        count("value address modes", value_address_modes),
        count("trace record cells", trace_record_cells),
        count("eligible object accesses", formation.eligible_accesses),
        count("formed object accesses", formation.formed_accesses),
        count("retained value accesses", formation.retained_accesses),
        count("retained static addresses", formation.retained_static),
        count("retained unknown addresses", formation.retained_unknown),
        count(
            "retained trace-object addresses",
            formation.retained_trace_object,
        ),
        count(
            "retained unsupported address graphs",
            formation.retained_unsupported_graph,
        ),
        count(
            "retained unrepresentable accesses",
            formation.retained_unrepresentable,
        ),
        count("object address values", object_address_values),
        count("compare-branch candidates", compare_branches.candidates()),
        count("eligible compare-branches", compare_branches.eligible()),
        count(
            "eligible i64 compare-branches",
            compare_branches.eligible_i64,
        ),
        count(
            "eligible u64 compare-branches",
            compare_branches.eligible_u64,
        ),
        count("eligible u8 compare-branches", compare_branches.eligible_u8),
        count(
            "retained compare-branch other types",
            compare_branches.retained_other_type,
        ),
        count(
            "retained compare-branch nonterminal",
            compare_branches.retained_nonterminal,
        ),
        count(
            "retained compare-branch cross-block",
            compare_branches.retained_cross_block,
        ),
        count(
            "retained compare-branch extra-use",
            compare_branches.retained_extra_use,
        ),
        count(
            "retained compare-branch branch-kind",
            compare_branches.retained_branch_kind,
        ),
        count(
            "retained compare-branch formation-conflict",
            compare_branches.retained_formation_conflict,
        ),
        count("immediate candidates", immediates.candidates()),
        count("eligible immediate sites", immediates.eligible()),
        count("eligible add immediates", immediates.add),
        count("eligible subtract immediates", immediates.subtract),
        count("eligible compare immediates", immediates.compare),
        count(
            "retained immediate nonconstants",
            immediates.retained_nonconstant,
        ),
        count("retained immediate types", immediates.retained_type),
        count(
            "retained immediate cross-block",
            immediates.retained_cross_block,
        ),
        count(
            "retained immediate multiple-use",
            immediates.retained_multiple_use,
        ),
        count(
            "retained immediate unencodable",
            immediates.retained_unencodable,
        ),
    ]
}

pub(super) fn allocation(report: &AllocationReport) -> Vec<BackendMetric> {
    let metrics = &report.metrics;
    vec![
        count("selected values", metrics.selected_values),
        count("register-resident values", metrics.register_resident_values),
        count("split values", metrics.split_values),
        count("spill slots", metrics.spill_slots),
        bytes("spill bytes", metrics.spill_bytes),
        count("reused spill slots", metrics.reused_spill_slots),
        count("spills", metrics.spills),
        count("reloads", metrics.reloads),
        count("allocator moves", metrics.allocator_moves),
        count("coalesced moves", metrics.coalesced_moves),
        count("preserved resources", metrics.preserved_resources),
        count("preservation transfers", metrics.preservation_transfers),
        count("allocation ranges", metrics.ranges),
        count("peak live ranges", metrics.peak_live_ranges),
        BackendMetric::nanoseconds("adapter construction", metrics.timings.adapter),
        BackendMetric::nanoseconds("dependency allocation", metrics.timings.allocation),
        BackendMetric::nanoseconds("edit translation", metrics.timings.translation),
        BackendMetric::nanoseconds("independent checking", metrics.timings.checking),
    ]
}

pub(super) fn allocation_checking(report: &AllocationReport) -> Vec<BackendMetric> {
    vec![BackendMetric::nanoseconds(
        "independent allocation checking",
        report.metrics.timings.checking,
    )]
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
            count("check state updates", check.state_updates),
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

pub(super) fn physical(
    body: &VerifiedPhysicalCallable<'_, '_, '_, '_>,
    lower: &VerifiedCallable<'_>,
    selected: &VerifiedSelectedCallable<'_, Instruction>,
) -> Vec<BackendMetric> {
    let mut blocks = 0;
    let mut instructions = 0;
    let mut object_address_leas = 0;
    body.visit(|fact| match fact {
        PhysicalFact::Block(_) => blocks += 1,
        PhysicalFact::Instruction(instruction) => {
            instructions += 1;
            if matches!(instruction, PhysicalInstruction::Lea { .. }) {
                object_address_leas += 1;
            }
        }
        PhysicalFact::Entry(_) | PhysicalFact::Group { .. } => {}
    });
    let mut metrics = vec![
        count("blocks", blocks),
        count("instructions", instructions),
        count("object address lea instructions", object_address_leas),
    ];
    metrics.extend(trace_events::metrics(body, lower, selected));
    metrics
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
            BackendReportPhase::RegisterAllocation,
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
