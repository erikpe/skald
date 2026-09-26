//! Private allocation-result translation used to prove the checked boundary.
//!
//! Allocator assignments, edits, and spills are translated into an ordinary
//! placement draft and must pass Skald's independent placement checker before
//! they can acquire authority.

use super::{
    invoke::{invoke_allocator, AllocatorPanic},
    view,
};
use crate::backend::{
    placement::{CheckFailure, PlacementDraft, PlacementTarget},
    selected::VerifiedSelectedCallable,
    x86_64_sysv::SelectedInstruction,
};
use regalloc2::{checker::Checker, RegAllocError, RegallocOptions};
use std::{fmt, time::Instant};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::backend) struct AllocationPoint(String);

impl AllocationPoint {
    fn new(text: String) -> Self {
        Self(text)
    }
}

impl fmt::Display for AllocationPoint {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum AllocationErrorKind {
    AdapterPrecondition,
    UnsupportedConstraint,
    DependencyLimit,
    DependencyFailure,
    DependencyPanic,
    ScratchSelection,
    EditAttribution,
    Translation,
    IndependentPlacement,
}

#[derive(Debug)]
pub(in crate::backend) enum AllocationPilotError {
    Adapter(view::ViewBuildError),
    DependencyPanic(AllocatorPanic),
    DependencyFailure(RegAllocError),
    DependencyCheck(String),
    MissingEditIdentity(AllocationPoint),
    AmbiguousEditIdentity {
        point: AllocationPoint,
        count: usize,
    },
    InvalidEditPoint(AllocationPoint),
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
    pub(in crate::backend) fn kind(&self) -> AllocationErrorKind {
        match self {
            Self::Adapter(view::ViewBuildError::DependencyLimit(_)) => {
                AllocationErrorKind::DependencyLimit
            }
            Self::Adapter(
                view::ViewBuildError::UnsupportedValueClass { .. }
                | view::ViewBuildError::InvalidTargetMapping(_),
            ) => AllocationErrorKind::UnsupportedConstraint,
            Self::Adapter(_) => AllocationErrorKind::AdapterPrecondition,
            Self::DependencyPanic(_) => AllocationErrorKind::DependencyPanic,
            Self::DependencyFailure(_) | Self::DependencyCheck(_) => {
                AllocationErrorKind::DependencyFailure
            }
            Self::ScratchSpill { .. } => AllocationErrorKind::ScratchSelection,
            Self::MissingEditIdentity(_)
            | Self::AmbiguousEditIdentity { .. }
            | Self::InvalidEditPoint(_) => AllocationErrorKind::EditAttribution,
            Self::Check(_) => AllocationErrorKind::IndependentPlacement,
            _ => AllocationErrorKind::Translation,
        }
    }
}

impl fmt::Display for AllocationPilotError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Adapter(error) => write!(out, "allocation adapter rejected input: {error}"),
            Self::DependencyPanic(error) => write!(out, "allocator dependency failed: {error}"),
            Self::DependencyFailure(error) => {
                write!(out, "allocator dependency rejected input: {error}")
            }
            Self::DependencyCheck(error) => {
                write!(out, "allocator dependency checker rejected output: {error}")
            }
            Self::MissingEditIdentity(point) => {
                write!(out, "allocator edit at {point} has no exact Skald token")
            }
            Self::AmbiguousEditIdentity { point, count } => write!(
                out,
                "allocator edit at {point} has {count} possible Skald tokens"
            ),
            Self::InvalidEditPoint(point) => write!(
                out,
                "allocator edit at {point} has no stable placement coordinate"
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
mod report;
mod translate;

#[cfg(test)]
pub(in crate::backend) use report::{collection_count, reset_collection_count};
pub(in crate::backend) use report::{AllocationReport, AllocationTimings};

pub(in crate::backend) struct AllocationPilot<'s, 'p> {
    pub draft: PlacementDraft<'s, 'p, SelectedInstruction>,
    pub report: Option<AllocationReport>,
}

pub(in crate::backend) fn produce_x86_64_pilot<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target: &impl PlacementTarget,
) -> Result<PlacementDraft<'s, 'p, SelectedInstruction>, AllocationPilotError> {
    Ok(produce_x86_64_pilot_observed(selected, target, false)?.draft)
}

pub(in crate::backend) fn produce_x86_64_pilot_observed<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target: &impl PlacementTarget,
    evidence: bool,
) -> Result<AllocationPilot<'s, 'p>, AllocationPilotError> {
    let (target_view, output, mut timings) = allocation_output(selected)?;
    let started = Instant::now();
    let (draft, mut report) =
        translate::draft(selected, target, &target_view, &output, evidence, timings)?;
    timings.translation = started.elapsed();
    if let Some(report) = &mut report {
        report.metrics.timings = timings;
    }
    Ok(AllocationPilot { draft, report })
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
    let (target_view, mut output, timings) = allocation_output(selected)?;
    corrupt_identity_metadata(&mut output, corruption);
    translate::draft(selected, target, &target_view, &output, false, timings)
        .map(|(draft, _)| draft)
}

fn allocation_output<'p>(
    selected: &VerifiedSelectedCallable<'p, SelectedInstruction>,
) -> Result<(view::TargetView<'p>, regalloc2::Output, AllocationTimings), AllocationPilotError> {
    let started = Instant::now();
    let target_view = view::build_x86_64(selected).map_err(AllocationPilotError::Adapter)?;
    let adapter = started.elapsed();
    let options = RegallocOptions {
        verbose_log: false,
        algorithm: regalloc2::Algorithm::Ion,
        validate_ssa: true,
    };
    let started = Instant::now();
    let output =
        invoke_allocator(|| regalloc2::run(&target_view.view, &target_view.environment, &options))
            .map_err(AllocationPilotError::DependencyPanic)?
            .map_err(AllocationPilotError::DependencyFailure)?;
    let allocation = started.elapsed();

    let mut checker = Checker::new(&target_view.view, &target_view.environment);
    checker.prepare(&output);
    checker
        .run()
        .map_err(|error| AllocationPilotError::DependencyCheck(format!("{error:?}")))?;
    Ok((
        target_view,
        output,
        AllocationTimings {
            adapter,
            allocation,
            ..AllocationTimings::default()
        },
    ))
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
                    let identifies_destination =
                        allocation == to && (start == point || start <= point && point < end);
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

#[cfg(test)]
mod error_tests;
