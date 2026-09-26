//! Private boundary around the register-allocation dependency.
//!
//! This module owns dependency IDs, invocation, and the future callable-local
//! adapter. Dependency types must not cross into selected LIR, placement,
//! frames, physical realization, or public compiler APIs.

mod invoke;
mod limits;
mod pilot;
mod view;

pub(in crate::backend) use pilot::produce_x86_64_pilot;
#[cfg(test)]
pub(in crate::backend) use pilot::{
    produce_x86_64_pilot_with_identity_corruption, AllocationPilotError, IdentityCorruption,
};

#[cfg(test)]
pub(in crate::backend) use view::testing::{
    checked_summary, checked_x86_summary, view_matches, x86_rejects_unexplained_subset,
    ViewSummary, X86ViewSummary,
};

#[cfg(test)]
mod tests;
