use super::*;
use crate::{
    backend::{
        effects::Effects,
        graph::GraphView,
        lir::{self, ProgramBuilder, TargetDeclarations},
        lowering::lower_next,
        plan::{self, LirCallableId},
        planning::plan_program,
        selected::{self, Bundle, Constraint, Payload, SelectedFact, TargetVerifier, Timing},
    },
    test_support::lower_source_to_complete_final_mir_with_sources,
};

pub(in crate::backend::x86_64_sysv::native) fn for_sources(
    source: &str,
    check: impl for<'p> FnMut(&'p selected::SelectionContext<'p>, &lir::VerifiedCallable<'p>),
) {
    let fixture = lower_source_to_complete_final_mir_with_sources("native.ska", source);
    for_fixture(&fixture, check);
}

fn for_fixture(
    fixture: &crate::test_support::FinalMirWithSources,
    mut check: impl for<'p> FnMut(&'p selected::SelectionContext<'p>, &lir::VerifiedCallable<'p>),
) {
    let planned = plan_program(crate::backend::BackendInput::without_runtime_trace(
        &fixture.mir,
    ))
    .unwrap();
    let catalog = TargetDeclarations::new(planned.plan().view())
        .freeze()
        .unwrap();
    let context = selection_context(&catalog).unwrap();
    let mut worklist = ProgramBuilder::new(planned.plan().view());
    while worklist.next() != Some(LirCallableId::Entry) {
        let body = lower_next(&planned, &mut worklist).unwrap().unwrap();
        check(&context, &body);
    }
}

mod address_modes;
mod allocation;
mod calls;
mod compare_branch;
mod editing;
mod malformed;
mod numeric;
mod oracle;
mod predicates;
mod selection;

mod frame;
mod placement;

pub(in crate::backend::x86_64_sysv::native) use address_modes::{
    object_mode_draft, FixtureObject, FixtureSpec, FixtureValue,
};

mod square_root;

mod math;
