//! Driver adapter from target-neutral backend observations to public reports.

use std::{collections::BTreeMap, time::Duration};

use crate::{
    backend::{
        BackendMetric, BackendMetricValue, BackendObserver, BackendReportEvent,
        BackendReportOutcome, BackendReportPhase,
    },
    reporting::{
        MetricValue, ReportDetail, ReportEvent, ReportMetric, ReportObserver, ReportOutcome,
        ReportPhase,
    },
};

pub(in crate::driver) struct BackendReportAdapter<'a> {
    observer: &'a mut dyn ReportObserver,
    stages: BTreeMap<BackendReportPhase, (u64, Duration)>,
    callable: Option<(String, Vec<(ReportPhase, Duration)>)>,
    failure_reported: bool,
}

impl<'a> BackendReportAdapter<'a> {
    pub(in crate::driver) fn new(observer: &'a mut dyn ReportObserver) -> Self {
        Self {
            observer,
            stages: BTreeMap::new(),
            callable: None,
            failure_reported: false,
        }
    }

    /// Publish totals once, including on a failed backend run.
    pub(in crate::driver) fn finish(&mut self) {
        if !self.observer.enabled(ReportDetail::Details) {
            return;
        }
        for (&phase, &(callables, elapsed)) in &self.stages {
            self.observer.observe(ReportEvent::BackendStageSummary {
                phase: report_phase(phase),
                callables,
                elapsed,
            });
        }
    }

    fn report_failure(&mut self, phase: BackendReportPhase, callable: Option<String>) {
        if !self.failure_reported {
            self.observer.observe(ReportEvent::BackendFailure {
                phase: report_phase(phase),
                callable,
            });
            self.failure_reported = true;
        }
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
        match event {
            BackendReportEvent::PhaseStarted { phase } => {
                self.observer.observe(ReportEvent::BackendOperationStarted {
                    phase: report_phase(phase),
                    callable: None,
                });
            }
            BackendReportEvent::CallableStarted { phase, callable } => {
                self.observer.observe(ReportEvent::BackendOperationStarted {
                    phase: report_phase(phase),
                    callable: Some(callable),
                });
            }
            BackendReportEvent::PhaseFinished {
                phase,
                elapsed,
                outcome,
                metrics,
            } => {
                self.observer
                    .observe(ReportEvent::BackendOperationFinished {
                        phase: report_phase(phase),
                        callable: None,
                        elapsed,
                        outcome: report_outcome(outcome),
                        metrics: report_metrics(metrics),
                    });
                if outcome == BackendReportOutcome::Failed {
                    self.report_failure(phase, None);
                }
            }
            BackendReportEvent::CallableFinished {
                phase,
                callable,
                elapsed,
                outcome,
                metrics,
            } => {
                self.observer
                    .observe(ReportEvent::BackendOperationFinished {
                        phase: report_phase(phase),
                        callable: Some(callable.clone()),
                        elapsed,
                        outcome: report_outcome(outcome),
                        metrics: report_metrics(metrics),
                    });
                if self.observer.enabled(ReportDetail::Details) {
                    let entry = self.stages.entry(phase).or_default();
                    entry.0 += 1;
                    entry.1 += elapsed;
                }
                if self.observer.enabled(ReportDetail::Trace) {
                    let current = self
                        .callable
                        .get_or_insert_with(|| (callable.clone(), Vec::new()));
                    debug_assert_eq!(current.0, callable);
                    current.1.push((report_phase(phase), elapsed));
                    if phase == BackendReportPhase::ProgramEmission
                        || outcome == BackendReportOutcome::Failed
                    {
                        let (callable, stages) = self.callable.take().expect("current callable");
                        self.observer.observe(ReportEvent::BackendCallableSummary {
                            callable,
                            stages,
                            outcome: report_outcome(outcome),
                        });
                    }
                }
                if outcome == BackendReportOutcome::Failed {
                    self.report_failure(phase, Some(callable));
                }
            }
        }
    }
}

fn report_metrics(metrics: Vec<BackendMetric>) -> Vec<ReportMetric> {
    metrics
        .into_iter()
        .map(|metric| {
            ReportMetric::new(
                metric.name,
                match metric.value {
                    BackendMetricValue::Count(value) => MetricValue::Count(value),
                    BackendMetricValue::Bytes(value) => MetricValue::Bytes(value),
                    BackendMetricValue::Nanoseconds(value) => MetricValue::Nanoseconds(value),
                },
            )
        })
        .collect()
}

fn report_outcome(outcome: BackendReportOutcome) -> ReportOutcome {
    match outcome {
        BackendReportOutcome::Completed => ReportOutcome::Completed,
        BackendReportOutcome::Failed => ReportOutcome::Failed,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reporting::{render_event, RecordingObserver};

    fn record(detail: ReportDetail, fail: bool) -> Vec<ReportEvent> {
        let mut observer = RecordingObserver::new(detail);
        let mut adapter = BackendReportAdapter::new(&mut observer);
        for callable in ["module::a [callable 0]", "module::b [callable 1]"] {
            for phase in [
                BackendReportPhase::InstructionSelection,
                BackendReportPhase::RegisterAllocation,
                BackendReportPhase::PlacementChecking,
                BackendReportPhase::FramePlanning,
                BackendReportPhase::PhysicalRealization,
                BackendReportPhase::ProgramEmission,
            ] {
                let outcome = if fail
                    && callable.contains("::b")
                    && phase == BackendReportPhase::PlacementChecking
                {
                    BackendReportOutcome::Failed
                } else {
                    BackendReportOutcome::Completed
                };
                adapter.observe(BackendReportEvent::CallableStarted {
                    phase,
                    callable: callable.into(),
                });
                adapter.observe(BackendReportEvent::CallableFinished {
                    phase,
                    callable: callable.into(),
                    elapsed: Duration::from_millis(2),
                    outcome,
                    metrics: Vec::new(),
                });
                if outcome == BackendReportOutcome::Failed {
                    adapter.observe(BackendReportEvent::PhaseFinished {
                        phase: BackendReportPhase::LirLowering,
                        elapsed: Duration::from_millis(1),
                        outcome,
                        metrics: Vec::new(),
                    });
                    adapter.finish();
                    return observer.into_events();
                }
            }
        }
        adapter.finish();
        observer.into_events()
    }

    #[test]
    fn verbosity_scales_from_program_milestone_to_stage_totals_to_callable_lines() {
        let phases = record(ReportDetail::Phases, false);
        assert!(phases.iter().all(|event| matches!(
            event,
            ReportEvent::BackendOperationStarted { .. }
                | ReportEvent::BackendOperationFinished { .. }
        )));
        let details = record(ReportDetail::Details, false);
        assert_eq!(
            details
                .iter()
                .filter(|event| matches!(event, ReportEvent::BackendStageSummary { .. }))
                .count(),
            6
        );
        assert!(details
            .iter()
            .filter(|event| matches!(event, ReportEvent::BackendStageSummary { .. }))
            .all(|event| matches!(
                event,
                ReportEvent::BackendStageSummary {
                    callables: 2,
                    elapsed,
                    ..
                } if *elapsed == Duration::from_millis(4)
            )));
        let trace = record(ReportDetail::Trace, false);
        assert_eq!(
            trace
                .iter()
                .filter(|event| matches!(event, ReportEvent::BackendCallableSummary { .. }))
                .count(),
            2
        );
        let callable_lines = trace
            .iter()
            .filter(|event| matches!(event, ReportEvent::BackendCallableSummary { .. }))
            .map(|event| render_event(event, ReportDetail::Trace))
            .collect::<Vec<_>>();
        assert_eq!(callable_lines.len(), 2);
        assert!(callable_lines[0].contains("module::a [callable 0]"));
        assert!(callable_lines[1].contains("module::b [callable 1]"));
        assert!(callable_lines.iter().all(|line| line.lines().count() == 1));
    }

    #[test]
    fn failed_callable_is_reported_immediately_and_partial_totals_are_flushed() {
        let events = record(ReportDetail::Trace, true);
        assert!(events.iter().any(|event| matches!(
            event,
            ReportEvent::BackendFailure {
                phase: ReportPhase::PlacementChecking,
                callable: Some(name),
            } if name.contains("module::b")
        )));
        assert_eq!(
            events
                .iter()
                .filter(|event| matches!(event, ReportEvent::BackendFailure { .. }))
                .count(),
            1
        );
        assert!(events.iter().any(|event| matches!(
            event,
            ReportEvent::BackendStageSummary {
                phase: ReportPhase::PlacementChecking,
                callables: 2,
                ..
            }
        )));
    }
}
