//! Driver adapter from target-neutral backend observations to public reports.

use crate::{
    backend::{
        BackendMetricValue, BackendObserver, BackendReportEvent, BackendReportOutcome,
        BackendReportPhase,
    },
    reporting::{
        MetricValue, ReportDetail, ReportEvent, ReportMetric, ReportObserver, ReportOutcome,
        ReportPhase,
    },
};

pub(in crate::driver) struct BackendReportAdapter<'a> {
    observer: &'a mut dyn ReportObserver,
}

impl<'a> BackendReportAdapter<'a> {
    pub(in crate::driver) fn new(observer: &'a mut dyn ReportObserver) -> Self {
        Self { observer }
    }
}

impl BackendObserver for BackendReportAdapter<'_> {
    fn phases_enabled(&self) -> bool {
        self.observer.enabled(ReportDetail::Phases)
    }

    fn details_enabled(&self) -> bool {
        self.observer.enabled(ReportDetail::Details)
    }

    fn observe(&mut self, event: BackendReportEvent) {
        self.observer.observe(match event {
            BackendReportEvent::PhaseStarted { phase } => ReportEvent::PhaseStarted {
                phase: report_phase(phase),
            },
            BackendReportEvent::PhaseFinished {
                phase,
                elapsed,
                outcome,
                metrics,
            } => ReportEvent::PhaseFinished {
                phase: report_phase(phase),
                elapsed,
                outcome: match outcome {
                    BackendReportOutcome::Completed => ReportOutcome::Completed,
                    BackendReportOutcome::Failed => ReportOutcome::Failed,
                },
                metrics: metrics
                    .into_iter()
                    .map(|metric| {
                        ReportMetric::new(
                            metric.name,
                            match metric.value {
                                BackendMetricValue::Count(value) => MetricValue::Count(value),
                                BackendMetricValue::Bytes(value) => MetricValue::Bytes(value),
                                BackendMetricValue::Nanoseconds(value) => {
                                    MetricValue::Nanoseconds(value)
                                }
                            },
                        )
                    })
                    .collect(),
            },
        });
    }
}

fn report_phase(phase: BackendReportPhase) -> ReportPhase {
    match phase {
        BackendReportPhase::LowLevelPlanning => ReportPhase::LowLevelPlanning,
        BackendReportPhase::LirLowering => ReportPhase::LirLowering,
        BackendReportPhase::InstructionSelection => ReportPhase::InstructionSelection,
        BackendReportPhase::RegisterAllocation => ReportPhase::RegisterAllocation,
        BackendReportPhase::PlacementChecking => ReportPhase::PlacementChecking,
        BackendReportPhase::FramePlanning => ReportPhase::FramePlanning,
        BackendReportPhase::PhysicalRealization => ReportPhase::PhysicalRealization,
        BackendReportPhase::ProgramEmission => ReportPhase::ProgramEmission,
    }
}
