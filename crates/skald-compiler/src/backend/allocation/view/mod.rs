//! Immutable callable-local projection accepted by the allocation dependency.

mod build;
mod function;
mod model;
mod order;
mod target;
mod x86_64;

use crate::backend::selected::{Payload, VerifiedSelectedCallable};

pub(super) use model::{
    AbiProxyKind, AllocationView, BlockOrigin, InstructionOrigin, OperandOrigin, SelectedEdge,
    ViewBuildError,
};
pub(super) use target::TargetView;

pub(super) fn build<'p, P: Payload>(
    selected: &VerifiedSelectedCallable<'p, P>,
) -> Result<AllocationView<'p>, ViewBuildError> {
    build::build(selected)
}

pub(super) fn build_x86_64<'p>(
    selected: &VerifiedSelectedCallable<'p, crate::backend::x86_64_sysv::SelectedInstruction>,
) -> Result<target::TargetView<'p>, ViewBuildError> {
    let target = x86_64::X86_64::new(selected)?;
    let view = build::build_with(selected, &target)?;
    Ok(target.finish(view))
}

#[cfg(test)]
pub(super) mod testing;
