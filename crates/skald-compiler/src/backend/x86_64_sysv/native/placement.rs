//! Native move/preservation/ABI footprints shared by independent placement checking.
use super::{abi::STACK_SLOT_BYTES, selected::Instruction, Gpr, NativeResources};
#[cfg(test)]
use crate::backend::allocation::{
    produce_x86_64_pilot, produce_x86_64_pilot_with_identity_corruption, IdentityCorruption,
};
use crate::backend::{
    allocation::{produce_x86_64_pilot_observed, AllocationPilot, AllocationPilotError},
    placement::{
        self, CheckFailure, CheckLocation, CheckReason, CheckedPlacement, Location, PlacementDraft,
        PlacementTarget, SlotFootprint, Transfer, TransferKind,
    },
    plan::{SignatureId, TargetProfile},
    selected::{
        AbiArea, BankKind, Representation, RepresentationKind, UnitId, VerifiedSelectedCallable,
        ViewId,
    },
};

use std::time::Duration;
#[cfg(test)]
use std::time::Instant;

struct NativeTarget {
    resources: NativeResources,
    profile: TargetProfile,
}

#[cfg_attr(not(test), allow(dead_code))]
pub(in crate::backend) fn check_native_placement<'s, 'p>(
    draft: PlacementDraft<'s, 'p, Instruction>,
) -> Result<CheckedPlacement<'s, 'p, Instruction>, CheckFailure> {
    let profile = draft
        .selected()
        .draft()
        .context()
        .catalog()
        .plan()
        .profile();
    placement::check_placement(draft, &NativeTarget::new(profile)?)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum NativePlacementPolicy {
    Baseline,
    AllocationPilot,
}

impl NativePlacementPolicy {
    pub(super) const fn production() -> Self {
        if cfg!(feature = "register-allocation-pilot") {
            Self::AllocationPilot
        } else {
            Self::Baseline
        }
    }
}

pub(super) fn produce_native_allocation<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
    evidence: bool,
) -> Result<AllocationPilot<'s, 'p>, AllocationPilotError> {
    let profile = selected.draft().context().catalog().plan().profile();
    let target = NativeTarget::new(profile).map_err(AllocationPilotError::Check)?;
    produce_x86_64_pilot_observed(selected, &target, evidence)
}

pub(super) struct CheckedNativeAllocation<'s, 'p> {
    pub placement: CheckedPlacement<'s, 'p, Instruction>,
    pub metrics: Option<placement::PlacementCheckMetrics>,
    pub report: Option<crate::backend::allocation::AllocationReport>,
}

pub(super) fn check_native_allocation<'s, 'p>(
    mut pilot: AllocationPilot<'s, 'p>,
) -> Result<CheckedNativeAllocation<'s, 'p>, AllocationPilotError> {
    let profile = pilot
        .draft
        .selected()
        .draft()
        .context()
        .catalog()
        .plan()
        .profile();
    let target = NativeTarget::new(profile).map_err(AllocationPilotError::Check)?;
    if let Some(report) = &mut pilot.report {
        let started = std::time::Instant::now();
        let (checked, metrics) = placement::check_placement_profiled(pilot.draft, &target)
            .map_err(AllocationPilotError::Check)?;
        report.metrics.timings.checking = started.elapsed();
        return Ok(CheckedNativeAllocation {
            placement: checked,
            metrics: Some(metrics),
            report: pilot.report,
        });
    }
    let checked =
        placement::check_placement(pilot.draft, &target).map_err(AllocationPilotError::Check)?;
    Ok(CheckedNativeAllocation {
        placement: checked,
        metrics: None,
        report: None,
    })
}

/// Conservative placement remains private until whole-program orchestration.
pub(in crate::backend) fn place_native_baseline<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
) -> Result<CheckedPlacement<'s, 'p, Instruction>, CheckFailure> {
    let profile = selected.draft().context().catalog().plan().profile();
    placement::place_baseline(selected, &NativeTarget::new(profile)?)
}

/// Exposes the untrusted allocation draft only to focused pilot tests.
#[cfg(test)]
pub(in crate::backend) fn produce_native_allocation_pilot_with_identity_corruption<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
    corruption: IdentityCorruption,
) -> Result<PlacementDraft<'s, 'p, Instruction>, AllocationPilotError> {
    let profile = selected.draft().context().catalog().plan().profile();
    let target = NativeTarget::new(profile).map_err(AllocationPilotError::Check)?;
    produce_x86_64_pilot_with_identity_corruption(selected, &target, corruption)
}

#[cfg(test)]
pub(in crate::backend) fn produce_native_allocation_pilot<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
) -> Result<PlacementDraft<'s, 'p, Instruction>, AllocationPilotError> {
    let profile = selected.draft().context().catalog().plan().profile();
    let target = NativeTarget::new(profile).map_err(AllocationPilotError::Check)?;
    produce_x86_64_pilot(selected, &target)
}

/// Exposes the untrusted baseline draft only to tests which exercise the
/// independent native checker with deliberate producer corruption.
#[cfg(test)]
pub(in crate::backend) fn produce_native_baseline<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
) -> Result<PlacementDraft<'s, 'p, Instruction>, CheckFailure> {
    let profile = selected.draft().context().catalog().plan().profile();
    placement::produce_baseline(selected, &NativeTarget::new(profile)?)
}

pub(in crate::backend) fn place_native_baseline_with_metrics<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
) -> Result<
    (
        CheckedPlacement<'s, 'p, Instruction>,
        placement::PlacementCheckMetrics,
    ),
    CheckFailure,
> {
    let profile = selected.draft().context().catalog().plan().profile();
    placement::place_baseline_profiled(selected, &NativeTarget::new(profile)?)
}

#[derive(Clone, Debug)]
#[cfg_attr(not(test), allow(dead_code))]
pub(in crate::backend) struct NativePlacementProfile {
    pub production: Duration,
    pub checking: Duration,
    pub check: placement::PlacementCheckMetrics,
}

#[cfg(test)]
pub(in crate::backend) fn place_native_baseline_profiled<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
) -> Result<
    (
        CheckedPlacement<'s, 'p, Instruction>,
        NativePlacementProfile,
    ),
    CheckFailure,
> {
    let profile = selected.draft().context().catalog().plan().profile();
    let target = NativeTarget::new(profile)?;
    let started = Instant::now();
    let draft = placement::produce_baseline(selected, &target)?;
    let production = started.elapsed();
    let started = Instant::now();
    let (placement, check) = placement::check_placement_profiled(draft, &target)?;
    let checking = started.elapsed();
    Ok((
        placement,
        NativePlacementProfile {
            production,
            checking,
            check,
        },
    ))
}
impl NativeTarget {
    fn new(profile: TargetProfile) -> Result<Self, CheckFailure> {
        let resources = NativeResources::for_profile(profile).map_err(|_| CheckFailure {
            location: CheckLocation::Entry,
            reason: CheckReason::WrongTarget,
            origin: None,
            structure: None,
        })?;
        Ok(Self { resources, profile })
    }
}
impl PlacementTarget for NativeTarget {
    fn profile(&self) -> TargetProfile {
        self.profile
    }
    fn preserved_views(&self) -> Vec<ViewId> {
        Gpr::ALL
            .into_iter()
            .filter(|register| register.preserved() && !register.reserved())
            .map(|register| self.resources.gpr(register, 64).expect("canonical view"))
            .collect()
    }
    fn slot_footprint(
        &self,
        _: SignatureId,
        _: AbiArea,
        index: usize,
        representation: Representation,
    ) -> Result<SlotFootprint, CheckReason> {
        if representation.bits() > 64 {
            return Err(CheckReason::Abi);
        }
        Ok(SlotFootprint {
            offset: index
                .checked_mul(STACK_SLOT_BYTES)
                .ok_or(CheckReason::Capacity)?,
            bytes: STACK_SLOT_BYTES,
        })
    }
    fn check_transfer(&self, transfer: &Transfer) -> Result<Vec<UnitId>, CheckReason> {
        for representation in [
            transfer.source_representation,
            transfer.destination_representation,
        ] {
            if (representation.bank() == BankKind::Float && representation.bits() != 64)
                || (representation.bank() == BankKind::Integer
                    && !matches!(representation.bits(), 8 | 16 | 32 | 64))
            {
                return Err(CheckReason::Transfer);
            }
        }
        let memory_to_memory = !matches!(transfer.source, Location::Resource(_))
            && !matches!(transfer.destination, Location::Resource(_));
        if transfer.scratch.len() != usize::from(memory_to_memory) {
            return Err(CheckReason::Scratch);
        }
        let mut kills = vec![];
        if let Some(&scratch) = transfer.scratch.first() {
            let bank = if transfer.kind == TransferKind::Bitwise
                && transfer.source_representation != transfer.destination_representation
            {
                BankKind::Integer
            } else {
                transfer.source_representation.bank()
            };
            self.resources
                .catalog()
                .require_view(scratch, transfer.source_representation.bits(), bank, true)
                .map_err(|_| CheckReason::Scratch)?;
            kills.extend_from_slice(
                self.resources
                    .catalog()
                    .view_units(scratch)
                    .map_err(|_| CheckReason::Scratch)?,
            );
        }
        if transfer.kind == TransferKind::Bitwise
            && (!matches!(
                transfer.source_representation.kind,
                RepresentationKind::Bits | RepresentationKind::Float
            ) || !matches!(
                transfer.destination_representation.kind,
                RepresentationKind::Bits | RepresentationKind::Float
            ))
        {
            return Err(CheckReason::Transfer);
        }
        Ok(kills)
    }
}
