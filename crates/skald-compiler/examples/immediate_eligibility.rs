//! Repeatable x86 integer-immediate corpus capture for the structural and adoption gates.
//! The example emits typed per-callable metrics and keeps assembly outside the repository.
use skald_compiler::{
    backend::{RuntimeTracePolicy, Target},
    driver::{
        compile_request_to_assembly_observed, ArtifactKind, ArtifactOptions,
        CompilationEnvironment, CompilationRequest, EntrySelector, StandardLibrarySelection,
    },
    reporting::{MetricValue, RecordingObserver, ReportDetail, ReportEvent},
};
use std::{env, fs, path::PathBuf};

struct Case {
    id: &'static str,
    source: &'static str,
    module_root: Option<&'static str>,
    no_std: bool,
    omit_trace: bool,
}

const CASES: &[Case] = &[
    Case {
        id: "u64_while",
        source: "tests/benchmarks/range_loop/u64_while.ska",
        module_root: None,
        no_std: false,
        omit_trace: true,
    },
    Case {
        id: "u8_range",
        source: "tests/benchmarks/range_loop/u8_range.ska",
        module_root: None,
        no_std: false,
        omit_trace: true,
    },
    Case {
        id: "scalar_omitted",
        source: "tests/benchmarks/low_level_compiler/scalar_calls.ska",
        module_root: None,
        no_std: false,
        omit_trace: true,
    },
    Case {
        id: "scalar_enabled",
        source: "tests/benchmarks/low_level_compiler/scalar_calls.ska",
        module_root: None,
        no_std: false,
        omit_trace: false,
    },
    Case {
        id: "allocation_pilot",
        source: "tests/benchmarks/register_allocation/representative_pilot.ska",
        module_root: None,
        no_std: true,
        omit_trace: true,
    },
    Case {
        id: "vec_growth",
        source: "tests/benchmarks/generic_vec/growth.ska",
        module_root: None,
        no_std: false,
        omit_trace: false,
    },
    Case {
        id: "primitive_profile",
        source: "tests/golden/operators/primitive_operator_profile.ska",
        module_root: None,
        no_std: false,
        omit_trace: true,
    },
    Case {
        id: "vm_modules",
        source: "app",
        module_root: Some("tests/golden/vm_benchmark/cases/modules"),
        no_std: false,
        omit_trace: false,
    },
];

fn main() {
    let repo = PathBuf::from(env::args().nth(1).expect("repository root argument"));
    let out = PathBuf::from(env::args().nth(2).expect("output directory argument"));
    fs::create_dir_all(&out).unwrap();
    println!("case\tcallable\tphase\tmetric\tunit\tvalue");
    for case in CASES {
        let entry = if case.module_root.is_some() {
            EntrySelector::Module(case.source.parse().unwrap())
        } else {
            EntrySelector::File(repo.join(case.source))
        };
        let roots = case
            .module_root
            .map(|path| vec![repo.join(path)])
            .unwrap_or_default();
        let standard_library = if case.no_std {
            StandardLibrarySelection::Disabled
        } else {
            StandardLibrarySelection::Default
        };
        let trace = if case.omit_trace {
            RuntimeTracePolicy::Omitted
        } else {
            RuntimeTracePolicy::Enabled
        };
        let request = CompilationRequest::new(
            entry,
            roots,
            standard_library,
            Target::X86_64SysV,
            ArtifactOptions::new(ArtifactKind::Assembly, None).with_runtime_trace_policy(trace),
            CompilationEnvironment::new(repo.clone(), repo.join("std")),
        );
        let mut observer = RecordingObserver::new(ReportDetail::Details);
        let artifact = compile_request_to_assembly_observed(&request, &mut observer)
            .unwrap_or_else(|failure| panic!("{}: {failure:?}", case.id));
        fs::write(out.join(format!("{}.s", case.id)), artifact.assembly).unwrap();
        for event in observer.events() {
            if let ReportEvent::BackendOperationFinished {
                phase,
                callable: Some(callable),
                metrics,
                ..
            } = event
            {
                for metric in metrics {
                    let (unit, value) = match metric.value() {
                        MetricValue::Count(v) => ("count", v),
                        MetricValue::Bytes(v) => ("bytes", v),
                        MetricValue::Nanoseconds(v) => ("ns", v),
                    };
                    println!(
                        "{}\t{}\t{:?}\t{}\t{}\t{}",
                        case.id,
                        callable,
                        phase,
                        metric.name(),
                        unit,
                        value
                    );
                }
            }
        }
    }
}
