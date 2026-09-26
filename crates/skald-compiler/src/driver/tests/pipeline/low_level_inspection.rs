use std::{collections::BTreeMap, fmt, fs, path::PathBuf, thread};

use crate::{
    backend::{BackendFailureKind, BackendPhase, Target},
    driver::{
        pipeline::{
            compile_request_to_assembly, compile_request_to_assembly_observed,
            compile_request_to_assembly_observed_inspected,
        },
        ArtifactKind, ArtifactOptions, CompilationEnvironment, CompilationError,
        CompilationInspectors, CompilationRequest, EntrySelector, LowLevelCheckpoint,
        LowLevelCheckpointLabel, LowLevelInspectionSelection, StandardLibrarySelection,
    },
    reporting::{MetricValue, RecordingObserver, ReportDetail, ReportEvent, ReportPhase},
    test_support::TemporaryDirectory,
};

fn request(directory: &TemporaryDirectory) -> CompilationRequest {
    let root = directory.join("modules");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("app.ska"),
        "fn twice(value:i64)->i64{return value+value;} fn main()->i64{return twice(21);}",
    )
    .unwrap();
    CompilationRequest::new(
        EntrySelector::Module("app".parse().unwrap()),
        vec![root],
        StandardLibrarySelection::Disabled,
        Target::X86_64SysV,
        ArtifactOptions::new(ArtifactKind::Assembly, None),
        CompilationEnvironment::new(directory.path().to_owned(), PathBuf::from("unused-std")),
    )
}

fn inspect(
    request: &CompilationRequest,
    selection: LowLevelInspectionSelection,
) -> (
    String,
    Vec<LowLevelCheckpointLabel>,
    BTreeMap<LowLevelCheckpointLabel, String>,
) {
    let mut labels = Vec::new();
    let mut streams = BTreeMap::<LowLevelCheckpointLabel, String>::new();
    let mut inspector = |checkpoint: LowLevelCheckpoint<'_>| {
        let label = checkpoint.label();
        labels.push(label);
        checkpoint.write_to(streams.entry(label).or_default())
    };
    let mut observer = RecordingObserver::new(ReportDetail::Details);
    let artifact = compile_request_to_assembly_observed_inspected(
        request,
        &mut observer,
        CompilationInspectors::new().with_low_level(selection, &mut inspector),
    )
    .unwrap();
    (artifact.assembly, labels, streams)
}

fn event_signature(events: &[ReportEvent]) -> Vec<String> {
    events
        .iter()
        .map(|event| match event {
            ReportEvent::PhaseFinished {
                phase,
                outcome,
                metrics,
                ..
            } => {
                let metrics = metrics
                    .iter()
                    .map(|metric| match metric.value() {
                        MetricValue::Nanoseconds(_) => {
                            format!("{}=Nanoseconds", metric.name())
                        }
                        value => format!("{}={value:?}", metric.name()),
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("phase-finished {phase:?} {outcome:?} [{metrics}]")
            }
            ReportEvent::BackendOperationFinished {
                phase,
                callable,
                outcome,
                metrics,
                ..
            } => {
                let metrics = metrics
                    .iter()
                    .map(|metric| match metric.value() {
                        MetricValue::Nanoseconds(_) => format!("{}=Nanoseconds", metric.name()),
                        value => format!("{}={value:?}", metric.name()),
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                format!("backend-operation {phase:?} {callable:?} {outcome:?} [{metrics}]")
            }
            ReportEvent::BackendStageSummary {
                phase, callables, ..
            } => {
                format!("backend-stage {phase:?} {callables}")
            }
            ReportEvent::RunFinished { scope, outcome, .. } => {
                format!("run-finished {scope:?} {outcome:?}")
            }
            event => format!("{event:?}"),
        })
        .collect()
}

#[test]
fn production_streams_each_selected_checkpoint_without_affecting_assembly() {
    let directory = TemporaryDirectory::new("production-low-level-inspection").unwrap();
    let request = request(&directory);
    let quiet = compile_request_to_assembly(&request).unwrap().assembly;

    let cases = [
        (
            LowLevelInspectionSelection::new().with_lowered(),
            &[
                LowLevelCheckpointLabel::LoweredCallable,
                LowLevelCheckpointLabel::LoweredProgram,
            ][..],
        ),
        (
            LowLevelInspectionSelection::new().with_selected(),
            &[
                LowLevelCheckpointLabel::SelectedCallable,
                LowLevelCheckpointLabel::SelectedProgram,
            ][..],
        ),
        (
            LowLevelInspectionSelection::new().with_placement(),
            &[LowLevelCheckpointLabel::Placement][..],
        ),
        (
            LowLevelInspectionSelection::new().with_frame(),
            &[LowLevelCheckpointLabel::Frame][..],
        ),
        (
            LowLevelInspectionSelection::new().with_physical(),
            &[LowLevelCheckpointLabel::Physical][..],
        ),
    ];

    for (selection, expected_labels) in cases {
        let (assembly, labels, streams) = inspect(&request, selection);
        assert_eq!(assembly, quiet);
        assert!(!labels.is_empty());
        assert!(labels.iter().all(|label| expected_labels.contains(label)));
        for expected in expected_labels {
            assert!(
                labels.contains(expected),
                "missing {expected:?}: {labels:?}"
            );
            assert!(!streams[expected].is_empty());
        }
        let (_, repeated_labels, repeated_streams) = inspect(&request, selection);
        assert_eq!(labels, repeated_labels);
        assert_eq!(streams, repeated_streams);
    }
}

#[test]
fn combined_stream_has_stable_order_and_prints_shared_context_once_per_stage() {
    let directory = TemporaryDirectory::new("production-low-level-context").unwrap();
    let request = request(&directory);
    let (_, labels, streams) = inspect(&request, LowLevelInspectionSelection::all());

    assert!(matches!(
        labels.first(),
        Some(LowLevelCheckpointLabel::LoweredCallable)
    ));
    assert_eq!(
        labels
            .iter()
            .filter(|label| **label == LowLevelCheckpointLabel::LoweredProgram)
            .count(),
        1
    );
    assert_eq!(
        labels
            .iter()
            .filter(|label| **label == LowLevelCheckpointLabel::SelectedProgram)
            .count(),
        1
    );
    assert!(
        labels
            .iter()
            .position(|label| *label == LowLevelCheckpointLabel::LoweredProgram)
            < labels
                .iter()
                .position(|label| *label == LowLevelCheckpointLabel::SelectedProgram)
    );

    let lowered = format!(
        "{}{}",
        streams[&LowLevelCheckpointLabel::LoweredCallable],
        streams[&LowLevelCheckpointLabel::LoweredProgram]
    );
    let selected = format!(
        "{}{}",
        streams[&LowLevelCheckpointLabel::SelectedCallable],
        streams[&LowLevelCheckpointLabel::SelectedProgram]
    );
    assert_eq!(lowered.matches("policy trace=").count(), 1, "{lowered}");
    assert_eq!(selected.matches("policy trace=").count(), 1, "{selected}");
    for label in [
        LowLevelCheckpointLabel::Placement,
        LowLevelCheckpointLabel::Frame,
        LowLevelCheckpointLabel::Physical,
    ] {
        assert_eq!(streams[&label].matches("profile TargetProfile").count(), 1);
    }
}

#[test]
fn inspection_preserves_report_structure_and_metrics() {
    let directory = TemporaryDirectory::new("production-low-level-report-equivalence").unwrap();
    let request = request(&directory);
    let mut ordinary_observer = RecordingObserver::new(ReportDetail::Details);
    let ordinary = compile_request_to_assembly_observed(&request, &mut ordinary_observer).unwrap();

    let mut text = String::new();
    let mut inspector = |checkpoint: LowLevelCheckpoint<'_>| checkpoint.write_to(&mut text);
    let mut inspected_observer = RecordingObserver::new(ReportDetail::Details);
    let inspected = compile_request_to_assembly_observed_inspected(
        &request,
        &mut inspected_observer,
        CompilationInspectors::new()
            .with_low_level(LowLevelInspectionSelection::all(), &mut inspector),
    )
    .unwrap();

    assert_eq!(inspected.assembly, ordinary.assembly);
    assert_eq!(
        event_signature(inspected_observer.events()),
        event_signature(ordinary_observer.events())
    );
    assert!(!text.is_empty());
}

#[test]
fn empty_selection_performs_no_callback_or_rendering() {
    let directory = TemporaryDirectory::new("production-empty-low-level-inspection").unwrap();
    let request = request(&directory);
    let quiet = compile_request_to_assembly(&request).unwrap().assembly;
    let mut inspector = |_: LowLevelCheckpoint<'_>| -> fmt::Result {
        panic!("empty low-level selection must not invoke an inspector")
    };
    let mut observer = RecordingObserver::new(ReportDetail::Off);
    let artifact = compile_request_to_assembly_observed_inspected(
        &request,
        &mut observer,
        CompilationInspectors::new()
            .with_low_level(LowLevelInspectionSelection::new(), &mut inspector),
    )
    .unwrap();
    assert_eq!(artifact.assembly, quiet);
}

#[test]
fn inspection_failure_is_terminal_and_keeps_its_backend_classification() {
    struct BoundedSink {
        remaining: usize,
    }

    impl fmt::Write for BoundedSink {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            if text.len() > self.remaining {
                return Err(fmt::Error);
            }
            self.remaining -= text.len();
            Ok(())
        }
    }

    let directory = TemporaryDirectory::new("production-low-level-inspection-failure").unwrap();
    let request = request(&directory);
    let mut calls = 0;
    let mut sink = BoundedSink { remaining: 128 };
    let mut inspector = |checkpoint: LowLevelCheckpoint<'_>| {
        calls += 1;
        checkpoint.write_to(&mut sink)
    };
    let mut observer = RecordingObserver::new(ReportDetail::Phases);
    let error = compile_request_to_assembly_observed_inspected(
        &request,
        &mut observer,
        CompilationInspectors::new().with_low_level(
            LowLevelInspectionSelection::new().with_lowered(),
            &mut inspector,
        ),
    )
    .unwrap_err();

    assert_eq!(calls, 1);
    let CompilationError::Backend(error) = error else {
        panic!("inspection failure must cross the backend boundary")
    };
    assert_eq!(error.kind(), BackendFailureKind::Observation);
    assert_eq!(error.phase(), Some(BackendPhase::Observation));
    assert!(observer.events().iter().any(|event| matches!(
        event,
        ReportEvent::PhaseFinished {
            phase: ReportPhase::BackendEmission,
            outcome: crate::reporting::ReportOutcome::Failed,
            ..
        }
    )));
}

#[test]
fn repeated_and_parallel_inspection_streams_are_request_local() {
    let directory = TemporaryDirectory::new("production-parallel-low-level-inspection").unwrap();
    let request = request(&directory);
    let expected = inspect(&request, LowLevelInspectionSelection::all());
    let handles = (0..4)
        .map(|_| {
            let request = request.clone();
            thread::spawn(move || inspect(&request, LowLevelInspectionSelection::all()))
        })
        .collect::<Vec<_>>();
    for handle in handles {
        assert_eq!(handle.join().unwrap(), expected);
    }
}
