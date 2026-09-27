//! Virtual x86 scalar instructions, bounded flag bundles and independent legality.
mod calls;
mod compare_branch;
mod context;
mod describe;
mod edit;
mod formation;
mod immediate_eligibility;
mod model;
mod numeric;
mod recipes;
mod requests;
mod select;
mod uses;
mod verify;

pub(in crate::backend) use context::selection_context;
pub(super) use immediate_eligibility::measure as measure_immediate_eligibility;
pub(super) fn measure_formation_and_compare_eligibility(
    body: &crate::backend::lir::VerifiedCallable<'_>,
) -> (formation::FormationMetrics, compare_branch::Metrics) {
    let formation = formation::FormationPlan::analyze(body);
    let compare_branches =
        compare_branch::measure_with_omissions(body, |value| formation.omits(value));
    (formation.metrics(), compare_branches)
}
pub(in crate::backend) use model::{AddressMode, Instruction, Opcode, Origin, Site, ValueRef};
pub(in crate::backend) use model::{FloatCondition, IntegerCondition};
pub(in crate::backend) use numeric::{Cell, Numeric};
pub(in crate::backend) use requests::requests as discover_requests;
pub(in crate::backend) use select::{select, SelectionError};
pub(in crate::backend) use verify::Verifier;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(in crate::backend::x86_64_sysv::native) use tests::{
    for_sources as for_test_sources, object_mode_draft, FixtureObject, FixtureSpec, FixtureValue,
};
