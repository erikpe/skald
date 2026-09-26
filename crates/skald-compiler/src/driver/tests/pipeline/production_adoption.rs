//! Public request and native execution witnesses for the production backend.

use std::{env, fs, process::Command};

use crate::{
    backend::{RuntimeTracePolicy, Target},
    driver::{
        compile_request_to_assembly_observed_inspected, ArtifactKind, ArtifactOptions,
        CompilationEnvironment, CompilationInspectors, CompilationRequest, EntrySelector,
        LinkObservation, MirOptimizationOptions, MirOptimizationProfile, StandardLibrarySelection,
        Toolchain,
    },
    reporting::{MetricValue, RecordingObserver, ReportDetail, ReportEvent},
    test_support::{
        assert_system_assembler_accepts, canonical_standard_library_sources,
        run_native_assembly_output, run_native_assembly_with_runtime_args,
        run_native_assembly_with_runtime_trace_probe, TemporaryDirectory,
    },
};

fn write_canonical_standard_library(root: &std::path::Path) {
    for (relative, source) in canonical_standard_library_sources(&[]) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
}

const DETERMINISM_CHILD: &str = "SKALD_PRODUCTION_DETERMINISM_CHILD";
const DETERMINISM_BEGIN: &str = "PRODUCTION-BEGIN\n";
const DETERMINISM_END: &str = "PRODUCTION-END\n";

fn request(
    directory: &TemporaryDirectory,
    profile: MirOptimizationProfile,
    trace: RuntimeTracePolicy,
) -> CompilationRequest {
    let root = directory.join("modules");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("app.ska"),
        concat!(
            "fn dead()->i64{return 9;}",
            "fn twice(value:i64)->i64{return value+value;}",
            "fn main()->i64{var value:i64=0;while(value<21){value=value+1;}",
            "return twice(value);}"
        ),
    )
    .unwrap();
    CompilationRequest::new(
        EntrySelector::Module("app".parse().unwrap()),
        vec![root],
        StandardLibrarySelection::Disabled,
        Target::X86_64SysV,
        ArtifactOptions::new(ArtifactKind::Assembly, None).with_runtime_trace_policy(trace),
        CompilationEnvironment::new(directory.path().to_owned(), directory.join("unused-std")),
    )
    .with_mir_optimization(MirOptimizationOptions::new(profile))
}

fn deterministic_event_signature(events: &[ReportEvent]) -> String {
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
                format!("phase-finished {phase:?} {outcome:?} [{metrics}]\n")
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
                format!("backend-operation {phase:?} {callable:?} {outcome:?} [{metrics}]\n")
            }
            ReportEvent::BackendStageSummary {
                phase, callables, ..
            } => {
                format!("backend-stage {phase:?} {callables}\n")
            }
            ReportEvent::RunFinished { scope, outcome, .. } => {
                format!("run-finished {scope:?} {outcome:?}\n")
            }
            event => format!("{event:?}\n"),
        })
        .collect()
}

#[test]
fn production_crosses_schedule_and_trace_policies() {
    for profile in [
        MirOptimizationProfile::Default,
        MirOptimizationProfile::None,
    ] {
        for trace in [RuntimeTracePolicy::Enabled, RuntimeTracePolicy::Omitted] {
            let directory = TemporaryDirectory::new("production-adoption-matrix").unwrap();
            let request = request(&directory, profile, trace);
            let mut inspection = String::new();
            let mut inspector = |checkpoint: crate::driver::LowLevelCheckpoint<'_>| {
                checkpoint.write_to(&mut inspection)
            };
            let mut observer = RecordingObserver::new(ReportDetail::Details);
            let inspectors = CompilationInspectors::new().with_low_level(
                crate::driver::LowLevelInspectionSelection::all(),
                &mut inspector,
            );
            let artifact =
                compile_request_to_assembly_observed_inspected(&request, &mut observer, inspectors)
                    .unwrap_or_else(|error| panic!("{profile:?}/{trace:?}: {error:?}"));

            assert!(artifact.report.diagnostics.is_empty());
            assert_eq!(artifact.report.sources.len(), 1);
            assert!(artifact.assembly.contains(".globl main"));
            assert_eq!(
                artifact.assembly.contains("ska_rt_trace_top@tpoff"),
                trace == RuntimeTracePolicy::Enabled
            );
            if profile == MirOptimizationProfile::None {
                assert!(
                    !inspection.contains("callable=Source(Function(FunctionId(0)))"),
                    "{profile:?}/{trace:?}: {inspection}"
                );
            }
            for marker in [
                "stage=lowered",
                "stage=selected",
                "stage=placement",
                "stage=frame",
                "stage=physical",
            ] {
                assert!(
                    inspection.contains(marker),
                    "missing {marker}: {inspection}"
                );
            }
            assert!(observer.events().iter().any(|event| matches!(
                event,
                ReportEvent::PhaseFinished { metrics, .. } if !metrics.is_empty()
            )));
            assert_system_assembler_accepts(&artifact.assembly);
            let output = match trace {
                RuntimeTracePolicy::Enabled => {
                    run_native_assembly_with_runtime_trace_probe(&artifact.assembly)
                }
                RuntimeTracePolicy::Omitted => run_native_assembly_output(&artifact.assembly),
            };
            assert_eq!(output.status.code(), Some(42), "{output:?}");
            assert!(output.stderr.is_empty(), "{output:?}");
        }
    }
}

#[test]
fn production_executes_installed_process_arguments_with_shared_string_storage() {
    let directory = TemporaryDirectory::new("production-process-arguments").unwrap();
    let application = directory.join("application");
    let installed = directory.join("installed");
    fs::create_dir_all(&application).unwrap();
    fs::write(
        application.join("app.ska"),
        concat!(
            "from std::process import args;\n",
            "import std::str;\n",
            "fn main() -> i64 {\n",
            "  var values: std::str::Str[] = args();\n",
            "  if (values.len() != 3u) { return 100; }\n",
            "  return (i64) values[1].len();\n",
            "}\n",
        ),
    )
    .unwrap();
    write_canonical_standard_library(&installed);
    let request = CompilationRequest::new(
        EntrySelector::Module("app".parse().unwrap()),
        vec![application],
        StandardLibrarySelection::Default,
        Target::X86_64SysV,
        ArtifactOptions::new(ArtifactKind::Assembly, None)
            .with_runtime_trace_policy(RuntimeTracePolicy::Omitted),
        CompilationEnvironment::new(directory.path().to_owned(), installed),
    );
    let mut observer = RecordingObserver::new(ReportDetail::Off);
    let artifact = compile_request_to_assembly_observed_inspected(
        &request,
        &mut observer,
        CompilationInspectors::new(),
    )
    .unwrap();

    let output = run_native_assembly_with_runtime_args(&artifact.assembly, &["17", "1000000"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn production_closes_nested_generic_array_lifecycle_artifacts() {
    let directory = TemporaryDirectory::new("production-nested-generic-arrays").unwrap();
    let application = directory.join("application");
    let installed = directory.join("installed");
    fs::create_dir_all(&application).unwrap();
    fs::write(
        application.join("app.ska"),
        concat!(
            "from std::vec import Vec;\n",
            "fn main() -> i64 {\n",
            "  var rows: Vec<Vec<i64>> = Vec<Vec<i64>>();\n",
            "  var row: Vec<i64> = Vec<i64>();\n",
            "  row.push(7); rows.push(row);\n",
            "  return rows.index_get(0).index_get(0);\n",
            "}\n",
        ),
    )
    .unwrap();
    write_canonical_standard_library(&installed);
    let request = CompilationRequest::new(
        EntrySelector::Module("app".parse().unwrap()),
        vec![application],
        StandardLibrarySelection::Default,
        Target::X86_64SysV,
        ArtifactOptions::new(ArtifactKind::Assembly, None)
            .with_runtime_trace_policy(RuntimeTracePolicy::Omitted),
        CompilationEnvironment::new(directory.path().to_owned(), installed),
    );
    let mut observer = RecordingObserver::new(ReportDetail::Off);
    let artifact = compile_request_to_assembly_observed_inspected(
        &request,
        &mut observer,
        CompilationInspectors::new(),
    )
    .unwrap();

    let output = run_native_assembly_with_runtime_args(&artifact.assembly, &[]);
    assert_eq!(output.status.code(), Some(7), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn production_artifact_crosses_driver_toolchain_and_atomic_publication() {
    let directory = TemporaryDirectory::new("production-adoption-publication").unwrap();
    let request = request(
        &directory,
        MirOptimizationProfile::Default,
        RuntimeTracePolicy::Omitted,
    );
    let mut observer = RecordingObserver::new(ReportDetail::Off);
    let artifact = compile_request_to_assembly_observed_inspected(
        &request,
        &mut observer,
        CompilationInspectors::new(),
    )
    .unwrap();
    let runtime = directory.join("runtime.a");
    let output = directory.join("program");
    fs::write(&runtime, "test runtime marker").unwrap();

    Toolchain::new("production-test-cc", &runtime)
        .link_assembly_with(&artifact.assembly, &output, |invocation| {
            assert_eq!(invocation.stdin(), artifact.assembly.as_bytes());
            assert_eq!(invocation.arguments()[5], runtime.as_os_str());
            fs::write(&invocation.arguments()[7], "linked production").unwrap();
            Ok(LinkObservation::new(Some(0), Vec::new(), Vec::new()))
        })
        .unwrap();

    assert_eq!(fs::read_to_string(output).unwrap(), "linked production");
    assert_system_assembler_accepts(&artifact.assembly);
    assert_eq!(
        run_native_assembly_output(&artifact.assembly).status.code(),
        Some(42)
    );
}

#[test]
fn production_products_and_metrics_are_deterministic_across_processes() {
    if env::var_os(DETERMINISM_CHILD).is_some() {
        let directory = TemporaryDirectory::new("production-adoption-determinism").unwrap();
        let request = request(
            &directory,
            MirOptimizationProfile::Default,
            RuntimeTracePolicy::Omitted,
        );
        let mut inspection = String::new();
        let mut inspector = |checkpoint: crate::driver::LowLevelCheckpoint<'_>| {
            checkpoint.write_to(&mut inspection)
        };
        let mut observer = RecordingObserver::new(ReportDetail::Details);
        let artifact = compile_request_to_assembly_observed_inspected(
            &request,
            &mut observer,
            CompilationInspectors::new().with_low_level(
                crate::driver::LowLevelInspectionSelection::all(),
                &mut inspector,
            ),
        )
        .unwrap();
        print!(
            "{DETERMINISM_BEGIN}{inspection}{}{}{DETERMINISM_END}",
            deterministic_event_signature(observer.events()),
            artifact.assembly
        );
        return;
    }

    let run = || {
        let output = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "driver::tests::pipeline::production_adoption::production_products_and_metrics_are_deterministic_across_processes",
                "--nocapture",
            ])
            .env(DETERMINISM_CHILD, "1")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .split_once(DETERMINISM_BEGIN)
            .and_then(|(_, rest)| rest.split_once(DETERMINISM_END))
            .map(|(payload, _)| payload.to_owned())
            .expect("child emitted production backend evidence")
    };

    assert_eq!(run(), run());
}
