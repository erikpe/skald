//! Private allocation-result translation used to prove the checked boundary.
//!
//! Allocator assignments, edits, and spills are translated into an ordinary
//! placement draft and must pass Skald's independent placement checker before
//! they can acquire authority.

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
    MissingEditIdentity(regalloc2::ProgPoint),
    AmbiguousEditIdentity {
        point: regalloc2::ProgPoint,
        count: usize,
    },
    InvalidEditPoint(regalloc2::ProgPoint),
    UnknownRegisterView {
        value: usize,
    },
    UnknownSpillSlot(usize),
    UnidentifiedSpillSlot(usize),
    UnknownSpillView {
        slot: usize,
        representation: crate::backend::selected::Representation,
    },
    ScratchSpill {
        instruction: usize,
        operand: usize,
    },
    InvalidAllocation,
    MissingAssignmentAllocation,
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
            Self::MissingEditIdentity(point) => {
                write!(out, "allocator edit at {point:?} has no exact Skald token")
            }
            Self::AmbiguousEditIdentity { point, count } => write!(
                out,
                "allocator edit at {point:?} has {count} possible Skald tokens"
            ),
            Self::InvalidEditPoint(point) => write!(
                out,
                "allocator edit at {point:?} has no stable placement coordinate"
            ),
            Self::UnknownRegisterView { value } => write!(
                out,
                "selected value {value} allocation has no exact target view"
            ),
            Self::UnknownSpillSlot(slot) => {
                write!(out, "allocator referenced unknown spill slot {slot}")
            }
            Self::UnidentifiedSpillSlot(slot) => write!(
                out,
                "allocator spill slot {slot} has no exact Skald contributor"
            ),
            Self::UnknownSpillView {
                slot,
                representation,
            } => write!(
                out,
                "allocator spill slot {slot} has no {representation:?} view"
            ),
            Self::ScratchSpill {
                instruction,
                operand,
            } => write!(
                out,
                "adapter scratch operand {operand} at instruction {instruction} was spilled"
            ),
            Self::InvalidAllocation => {
                out.write_str("allocator returned neither register nor spill allocation")
            }
            Self::MissingAssignmentAllocation => {
                out.write_str("allocator output has no location for a required assignment")
            }
            Self::InvalidOrigin => {
                out.write_str("allocation result does not match its adapter origin")
            }
            Self::Draft => out.write_str("allocation result could not form a placement draft"),
            Self::Check(error) => write!(
                out,
                "checked placement rejected allocation result: {error:?}"
            ),
        }
    }
}

impl std::error::Error for AllocationPilotError {}

mod facts;
mod identity;
mod translate;

pub(in crate::backend) fn produce_x86_64_pilot<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target: &impl PlacementTarget,
) -> Result<PlacementDraft<'s, 'p, SelectedInstruction>, AllocationPilotError> {
    let (target_view, output) = allocation_output(selected)?;
    translate::draft(selected, target, &target_view, &output)
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum IdentityCorruption {
    Missing,
    Ambiguous,
}

#[cfg(test)]
pub(in crate::backend) fn produce_x86_64_pilot_with_identity_corruption<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target: &impl PlacementTarget,
    corruption: IdentityCorruption,
) -> Result<PlacementDraft<'s, 'p, SelectedInstruction>, AllocationPilotError> {
    let (target_view, mut output) = allocation_output(selected)?;
    corrupt_identity_metadata(&mut output, corruption);
    translate::draft(selected, target, &target_view, &output)
}

fn allocation_output<'p>(
    selected: &VerifiedSelectedCallable<'p, SelectedInstruction>,
) -> Result<(view::TargetView<'p>, regalloc2::Output), AllocationPilotError> {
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
    Ok((target_view, output))
}

#[cfg(test)]
fn corrupt_identity_metadata(output: &mut regalloc2::Output, corruption: IdentityCorruption) {
    let candidate = match corruption {
        IdentityCorruption::Missing => output.edits.first(),
        IdentityCorruption::Ambiguous => output.edits.last(),
    };
    let Some(&(point, ref edit)) = candidate else {
        return;
    };
    let regalloc2::Edit::Move { from, to } = *edit;
    let Some(index) = output
        .debug_locations
        .iter()
        .position(|&(_, start, end, allocation)| {
            allocation == from && (end == point || start <= point && point < end)
        })
    else {
        return;
    };
    match corruption {
        IdentityCorruption::Missing => {
            output
                .debug_locations
                .retain(|&(_, start, end, allocation)| {
                    let identifies_source =
                        allocation == from && (end == point || start <= point && point < end);
                    let identifies_destination = allocation == to && start == point;
                    !identifies_source && !identifies_destination
                });
        }
        IdentityCorruption::Ambiguous => {
            let (label, start, end, allocation) = output.debug_locations[index];
            let other = output
                .debug_locations
                .iter()
                .map(|entry| entry.0)
                .find(|&candidate| candidate != label)
                .unwrap_or(label.wrapping_add(1));
            output.debug_locations.push((other, start, end, allocation));
            output.debug_locations.sort_unstable();
        }
    }
}
