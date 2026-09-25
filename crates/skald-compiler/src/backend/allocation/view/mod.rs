//! Immutable callable-local projection accepted by the allocation dependency.

mod build;
mod function;
mod model;
mod order;

use crate::backend::selected::{Payload, VerifiedSelectedCallable};

pub(super) use model::{AllocationView, ViewBuildError};

pub(super) fn build<'p, P: Payload>(
    selected: &VerifiedSelectedCallable<'p, P>,
) -> Result<AllocationView<'p>, ViewBuildError> {
    build::build(selected)
}

#[cfg(test)]
pub(super) mod testing;
