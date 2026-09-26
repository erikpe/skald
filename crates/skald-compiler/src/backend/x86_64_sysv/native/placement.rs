//! Native move/preservation/ABI footprints shared by independent placement checking.
use super::{abi::STACK_SLOT_BYTES, selected::Instruction, Gpr, NativeResources};
#[cfg(test)]
use crate::backend::allocation::{
    produce_x86_64, produce_x86_64_with_identity_corruption, IdentityCorruption,
};
use crate::backend::{
    allocation::{produce_x86_64_observed, AllocationDraft, AllocationError},
    placement::{
        self, CheckFailure, CheckLocation, CheckReason, CheckedPlacement, Location,
        PlacementTarget, SlotFootprint, Transfer, TransferKind,
    },
    plan::{SignatureId, TargetProfile},
    selected::{
        AbiArea, BankKind, Representation, RepresentationKind, UnitId, VerifiedSelectedCallable,
        ViewId,
    },
};

#[cfg(test)]
use crate::backend::placement::PlacementDraft;

struct NativeTarget {
    resources: NativeResources,
    profile: TargetProfile,
}

#[cfg(test)]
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

pub(super) fn produce_native_allocation<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
    evidence: bool,
) -> Result<AllocationDraft<'s, 'p>, AllocationError> {
    let profile = selected.draft().context().catalog().plan().profile();
    let target = NativeTarget::new(profile).map_err(AllocationError::Check)?;
    produce_x86_64_observed(selected, &target, evidence)
}

pub(super) struct CheckedNativeAllocation<'s, 'p> {
    pub placement: CheckedPlacement<'s, 'p, Instruction>,
    pub metrics: Option<placement::PlacementCheckMetrics>,
    pub report: Option<crate::backend::allocation::AllocationReport>,
}

pub(super) fn check_native_allocation<'s, 'p>(
    mut allocation: AllocationDraft<'s, 'p>,
) -> Result<CheckedNativeAllocation<'s, 'p>, AllocationError> {
    let profile = allocation
        .draft
        .selected()
        .draft()
        .context()
        .catalog()
        .plan()
        .profile();
    let target = NativeTarget::new(profile).map_err(AllocationError::Check)?;
    if let Some(report) = &mut allocation.report {
        let started = std::time::Instant::now();
        let (checked, metrics) = placement::check_placement_profiled(allocation.draft, &target)
            .map_err(AllocationError::Check)?;
        report.metrics.timings.checking = started.elapsed();
        return Ok(CheckedNativeAllocation {
            placement: checked,
            metrics: Some(metrics),
            report: allocation.report,
        });
    }
    let checked =
        placement::check_placement(allocation.draft, &target).map_err(AllocationError::Check)?;
    Ok(CheckedNativeAllocation {
        placement: checked,
        metrics: None,
        report: None,
    })
}

#[cfg(test)]
pub(in crate::backend) fn place_native_allocation<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
) -> Result<CheckedPlacement<'s, 'p, Instruction>, AllocationError> {
    let allocation = produce_native_allocation(selected, false)?;
    Ok(check_native_allocation(allocation)?.placement)
}

/// Exposes the untrusted allocation draft only to focused allocation tests.
#[cfg(test)]
pub(in crate::backend) fn produce_native_allocation_draft_with_identity_corruption<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
    corruption: IdentityCorruption,
) -> Result<PlacementDraft<'s, 'p, Instruction>, AllocationError> {
    let profile = selected.draft().context().catalog().plan().profile();
    let target = NativeTarget::new(profile).map_err(AllocationError::Check)?;
    produce_x86_64_with_identity_corruption(selected, &target, corruption)
}

#[cfg(test)]
pub(in crate::backend) fn produce_native_allocation_draft<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, Instruction>,
) -> Result<PlacementDraft<'s, 'p, Instruction>, AllocationError> {
    let profile = selected.draft().context().catalog().plan().profile();
    let target = NativeTarget::new(profile).map_err(AllocationError::Check)?;
    produce_x86_64(selected, &target)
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
