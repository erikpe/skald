//! Minimal allocation-result translation used to prove the checked boundary.
//!
//! This pilot intentionally accepts only results with no allocator edits or
//! spills. Edit identity and physical spill materialization belong to RA06.

use super::{invoke::invoke_allocator, view};
use crate::backend::{
    placement::{CheckFailure, CheckLocation, CheckReason, PlacementDraft, PlacementTarget},
    selected::VerifiedSelectedCallable,
    x86_64_sysv::SelectedInstruction,
};
use regalloc2::{checker::Checker, RegallocOptions};
use std::fmt;

#[derive(Debug, Eq, PartialEq)]
pub(in crate::backend) enum AllocationPilotError {
    View(String),
    Invocation(String),
    Allocation(String),
    Upstream(String),
    RequiresEdits(usize),
    RequiresSpills(usize),
    NonRegisterAllocation,
    MissingResidence(usize),
    SplitResidence(usize),
    UnknownRegisterView { value: usize },
    InvalidOrigin,
    Draft,
    Check(CheckFailure),
}

impl AllocationPilotError {
    pub(in crate::backend) fn into_check_failure(self) -> CheckFailure {
        match self {
            Self::Check(failure) => failure,
            _ => CheckFailure {
                location: CheckLocation::Entry,
                reason: CheckReason::Constraint,
                origin: None,
                structure: None,
            },
        }
    }
}

impl fmt::Display for AllocationPilotError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::View(error) => write!(out, "allocation view rejected: {error}"),
            Self::Invocation(error) => write!(out, "allocator invocation failed: {error}"),
            Self::Allocation(error) => write!(out, "allocation failed: {error}"),
            Self::Upstream(error) => {
                write!(out, "upstream allocation checker rejected output: {error}")
            }
            Self::RequiresEdits(count) => {
                write!(
                    out,
                    "no-pressure pilot requires no allocator edits (got {count})"
                )
            }
            Self::RequiresSpills(count) => {
                write!(
                    out,
                    "no-pressure pilot requires no spill slots (got {count})"
                )
            }
            Self::NonRegisterAllocation => {
                out.write_str("no-pressure pilot requires register allocations")
            }
            Self::MissingResidence(value) => {
                write!(
                    out,
                    "selected value {value} has no observable register residence"
                )
            }
            Self::SplitResidence(value) => {
                write!(
                    out,
                    "selected value {value} has multiple register residences"
                )
            }
            Self::UnknownRegisterView { value } => {
                write!(
                    out,
                    "selected value {value} allocation has no exact target view"
                )
            }
            Self::InvalidOrigin => {
                out.write_str("allocation result does not match its adapter origin")
            }
            Self::Draft => out.write_str("allocation result could not form a placement draft"),
            Self::Check(error) => {
                write!(
                    out,
                    "checked placement rejected allocation result: {error:?}"
                )
            }
        }
    }
}

impl std::error::Error for AllocationPilotError {}

mod facts;
mod translate;

pub(in crate::backend) fn produce_x86_64_pilot<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target: &impl PlacementTarget,
) -> Result<PlacementDraft<'s, 'p, SelectedInstruction>, AllocationPilotError> {
    let target_view = view::build_x86_64(selected)
        .map_err(|error| AllocationPilotError::View(error.to_string()))?;
    let options = RegallocOptions {
        algorithm: regalloc2::Algorithm::Ion,
        validate_ssa: true,
        ..RegallocOptions::default()
    };
    let output =
        invoke_allocator(|| regalloc2::run(&target_view.view, &target_view.environment, &options))
            .map_err(|error| AllocationPilotError::Invocation(error.to_string()))?
            .map_err(|error| AllocationPilotError::Allocation(error.to_string()))?;

    let mut checker = Checker::new(&target_view.view, &target_view.environment);
    checker.prepare(&output);
    checker
        .run()
        .map_err(|error| AllocationPilotError::Upstream(format!("{error:?}")))?;
    if !output.edits.is_empty() {
        return Err(AllocationPilotError::RequiresEdits(output.edits.len()));
    }
    if output.num_spillslots != 0 {
        return Err(AllocationPilotError::RequiresSpills(output.num_spillslots));
    }
    translate::draft(selected, target, &target_view, &output)
}
