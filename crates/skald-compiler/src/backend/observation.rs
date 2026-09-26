//! Target-neutral request-local observations emitted by backend orchestration.

use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum BackendReportPhase {
    LowLevelPlanning,
    LirLowering,
    InstructionSelection,
    RegisterAllocation,
    PlacementChecking,
    FramePlanning,
    PhysicalRealization,
    ProgramEmission,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BackendReportOutcome {
    Completed,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BackendMetricValue {
    Count(u64),
    Bytes(u64),
    Nanoseconds(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct BackendMetric {
    pub name: &'static str,
    pub value: BackendMetricValue,
}

impl BackendMetric {
    pub(crate) fn count(name: &'static str, value: usize) -> Self {
        Self {
            name,
            value: BackendMetricValue::Count(value.try_into().unwrap_or(u64::MAX)),
        }
    }

    pub(crate) fn nanoseconds(name: &'static str, value: Duration) -> Self {
        Self {
            name,
            value: BackendMetricValue::Nanoseconds(value.as_nanos().try_into().unwrap_or(u64::MAX)),
        }
    }

    pub(crate) fn bytes(name: &'static str, value: usize) -> Self {
        Self {
            name,
            value: BackendMetricValue::Bytes(value.try_into().unwrap_or(u64::MAX)),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum BackendReportEvent {
    PhaseStarted {
        phase: BackendReportPhase,
    },
    CallableStarted {
        phase: BackendReportPhase,
        callable: String,
    },
    PhaseFinished {
        phase: BackendReportPhase,
        elapsed: Duration,
        outcome: BackendReportOutcome,
        metrics: Vec<BackendMetric>,
    },
    CallableFinished {
        phase: BackendReportPhase,
        callable: String,
        elapsed: Duration,
        outcome: BackendReportOutcome,
        metrics: Vec<BackendMetric>,
    },
}

pub(crate) trait BackendObserver {
    fn phases_enabled(&self) -> bool;
    fn details_enabled(&self) -> bool;
    fn observe(&mut self, event: BackendReportEvent);
}

#[derive(Default)]
pub(crate) struct Unobserved;

impl BackendObserver for Unobserved {
    fn phases_enabled(&self) -> bool {
        false
    }

    fn details_enabled(&self) -> bool {
        false
    }

    fn observe(&mut self, _event: BackendReportEvent) {}
}

#[cfg(test)]
pub(crate) struct RecordingBackendObserver {
    events: Vec<BackendReportEvent>,
    details: bool,
}

#[cfg(test)]
impl RecordingBackendObserver {
    pub(crate) fn phases() -> Self {
        Self {
            events: Vec::new(),
            details: false,
        }
    }

    pub(crate) fn details() -> Self {
        Self {
            events: Vec::new(),
            details: true,
        }
    }

    pub(crate) fn events(&self) -> &[BackendReportEvent] {
        &self.events
    }
}

#[cfg(test)]
impl BackendObserver for RecordingBackendObserver {
    fn phases_enabled(&self) -> bool {
        true
    }

    fn details_enabled(&self) -> bool {
        self.details
    }

    fn observe(&mut self, event: BackendReportEvent) {
        self.events.push(event);
    }
}
