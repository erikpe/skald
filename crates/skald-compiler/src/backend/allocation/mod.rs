//! Private boundary around the register-allocation dependency.
//!
//! This module owns dependency IDs, invocation, and the future callable-local
//! adapter. Dependency types must not cross into selected LIR, placement,
//! frames, physical realization, or public compiler APIs.

mod invoke;
mod limits;
mod view;

#[cfg(test)]
pub(in crate::backend) use view::testing::{
    checked_summary, checked_x86_summary, view_matches, x86_rejects_unexplained_subset,
    ViewSummary, X86ViewSummary,
};

#[cfg(test)]
mod tests;
