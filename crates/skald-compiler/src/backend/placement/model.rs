use crate::backend::{
    graph::{SelectedBlockId, SelectedValueId},
    plan::SignatureId,
    selected::{AbiArea, Representation, RepresentationKind, VerifiedSelectedCallable, ViewId},
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::backend) enum Site {
    Instruction {
        block: SelectedBlockId,
        ordinal: usize,
    },
    Terminal(SelectedBlockId),
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::backend) enum Assignment {
    Input(usize),
    Parameter {
        block: SelectedBlockId,
        slot: usize,
    },
    Operand {
        site: Site,
        slot: usize,
    },
    EdgeArgument {
        block: SelectedBlockId,
        edge: usize,
        slot: usize,
    },
    Scratch {
        site: Site,
        group: usize,
        slot: usize,
    },
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::backend) enum TransferPoint {
    Entry,
    Before(Site),
    After(Site),
    Edge { block: SelectedBlockId, slot: usize },
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::backend) struct StorageId(pub(super) usize);
impl StorageId {
    pub(in crate::backend) fn index(self) -> usize {
        self.0
    }
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::backend) struct SpillSlotId(pub(super) usize);
impl SpillSlotId {
    pub(in crate::backend) fn index(self) -> usize {
        self.0
    }
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::backend) struct SpillSlotViewId {
    pub(super) slot: SpillSlotId,
    pub(super) view: usize,
}
impl SpillSlotViewId {
    pub(in crate::backend) fn slot(self) -> SpillSlotId {
        self.slot
    }
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::backend) enum Location {
    Resource(ViewId),
    Storage(StorageId),
    Spill(SpillSlotViewId),
    Abi {
        signature: SignatureId,
        area: AbiArea,
        index: usize,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum StoragePurpose {
    // Retained through RA13 for the focused baseline-placement differential oracle.
    #[cfg_attr(not(test), allow(dead_code))]
    Home(SelectedValueId),
    TransferScratch,
    CalleeSave(ViewId),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum StorageLifetime {
    WholeCallable,
    Transfer(TransferPoint),
}
#[derive(Clone, Debug)]
pub(in crate::backend) struct Storage {
    pub representation: Representation,
    pub bytes: usize,
    pub alignment: usize,
    pub purpose: StoragePurpose,
    pub lifetime: StorageLifetime,
}
/// One reusable machine spill slot. Typed views name the exact representation
/// used by an assignment or transfer; contributors bound the selected tokens
/// that may ever inhabit the slot.
#[derive(Clone, Debug)]
pub(in crate::backend) struct PhysicalSpillSlot {
    pub bytes: usize,
    pub alignment: usize,
    pub admitted_views: Vec<Representation>,
    pub contributors: Vec<SelectedValueId>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum TransferKind {
    Copy,
    /// Same-width bits, including integer/SIMD movement; never a numeric conversion.
    Bitwise,
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::backend) enum TransferValue {
    Selected(SelectedValueId),
    /// Original incoming bits at the target's promised preservation width.
    Preserved(ViewId),
}
#[derive(Clone, Debug)]
pub(in crate::backend) struct Transfer {
    pub value: TransferValue,
    pub source: Location,
    pub destination: Location,
    pub source_representation: Representation,
    pub destination_representation: Representation,
    pub kind: TransferKind,
    /// Required target working views for this move; no implicit scratch is allowed.
    pub scratch: Vec<ViewId>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::backend) enum PlacementError {
    WrongSnapshot,
    DuplicateAssignment(Assignment),
    MissingAssignment(Assignment),
    UnknownAssignment(Assignment),
    InvalidLocation(Assignment),
    InvalidStorage(usize),
    InvalidSpillSlot(usize),
    InvalidSpillView(SpillSlotId, Representation),
    InvalidTransfer(TransferPoint, usize),
    UnknownTransferPoint(TransferPoint),
}

/// The borrow prevents consuming edits while this draft is in use. No seal,
/// success flag, frame offset or semantic-object ID belongs in this product.
pub(in crate::backend) struct PlacementDraft<'s, 'p, P> {
    pub(super) selected: &'s VerifiedSelectedCallable<'p, P>,
    pub(super) assignments: BTreeMap<Assignment, Location>,
    pub(super) storage: Vec<Storage>,
    pub(super) spill_slots: Vec<PhysicalSpillSlot>,
    pub(super) transfers: BTreeMap<TransferPoint, Vec<Transfer>>,
}
impl<'s, 'p, P> PlacementDraft<'s, 'p, P> {
    pub(in crate::backend) fn selected(&self) -> &'s VerifiedSelectedCallable<'p, P> {
        self.selected
    }
    pub(in crate::backend) fn new(selected: &'s VerifiedSelectedCallable<'p, P>) -> Self {
        Self {
            selected,
            assignments: BTreeMap::new(),
            storage: vec![],
            spill_slots: vec![],
            transfers: BTreeMap::new(),
        }
    }
    pub(in crate::backend) fn require_selected(
        &self,
        selected: &VerifiedSelectedCallable<'p, P>,
    ) -> Result<(), PlacementError> {
        if self.selected.receipt().same_snapshot(&selected.receipt()) {
            Ok(())
        } else {
            Err(PlacementError::WrongSnapshot)
        }
    }
    pub(in crate::backend) fn assign(
        &mut self,
        assignment: Assignment,
        location: Location,
    ) -> Result<(), PlacementError> {
        if self.assignments.contains_key(&assignment) {
            return Err(PlacementError::DuplicateAssignment(assignment));
        }
        self.assignments.insert(assignment, location);
        Ok(())
    }
    #[cfg(test)]
    pub(in crate::backend) fn replace_assignment(
        &mut self,
        assignment: Assignment,
        location: Location,
    ) -> Result<Location, PlacementError> {
        self.assignments
            .insert(assignment, location)
            .ok_or(PlacementError::MissingAssignment(assignment))
    }
    pub(in crate::backend) fn storage(&mut self, requirement: Storage) -> StorageId {
        let id = StorageId(self.storage.len());
        self.storage.push(requirement);
        id
    }
    #[cfg_attr(not(test), allow(dead_code))]
    pub(in crate::backend) fn spill_slot(
        &mut self,
        mut admitted_views: Vec<Representation>,
        mut contributors: Vec<SelectedValueId>,
    ) -> SpillSlotId {
        admitted_views.sort_unstable();
        admitted_views.dedup();
        contributors.sort_unstable();
        contributors.dedup();
        let bytes = admitted_views
            .iter()
            .map(|view| usize::from(view.bits()).div_ceil(8))
            .max()
            .unwrap_or(0);
        let id = SpillSlotId(self.spill_slots.len());
        self.spill_slots.push(PhysicalSpillSlot {
            bytes,
            alignment: bytes.next_power_of_two(),
            admitted_views,
            contributors,
        });
        id
    }
    #[cfg_attr(not(test), allow(dead_code))]
    pub(in crate::backend) fn spill_view(
        &self,
        slot: SpillSlotId,
        representation: Representation,
    ) -> Result<Location, PlacementError> {
        let spill = self
            .spill_slots
            .get(slot.0)
            .ok_or(PlacementError::InvalidSpillSlot(slot.0))?;
        let view = spill
            .admitted_views
            .iter()
            .position(|&view| view == representation)
            .ok_or(PlacementError::InvalidSpillView(slot, representation))?;
        Ok(Location::Spill(SpillSlotViewId { slot, view }))
    }
    pub(in crate::backend) fn transfer(&mut self, point: TransferPoint, transfer: Transfer) {
        self.transfers.entry(point).or_default().push(transfer);
    }
    #[cfg(test)]
    pub(in crate::backend) fn assignment(&self, assignment: Assignment) -> Option<Location> {
        self.assignments.get(&assignment).copied()
    }
    pub(in crate::backend) fn storage_for_evidence(&self) -> impl Iterator<Item = &Storage> {
        self.storage.iter()
    }
    pub(in crate::backend) fn spill_slots_for_evidence(
        &self,
    ) -> impl Iterator<Item = &PhysicalSpillSlot> {
        self.spill_slots.iter()
    }
    pub(in crate::backend) fn transfers_for_evidence(&self) -> impl Iterator<Item = &Transfer> {
        self.transfers.values().flatten()
    }

    #[cfg(test)]
    pub(in crate::backend) fn storage_requirements(&self) -> &[Storage] {
        &self.storage
    }
    #[cfg(test)]
    pub(in crate::backend) fn transfers(&self, point: TransferPoint) -> &[Transfer] {
        self.transfers.get(&point).map_or(&[], Vec::as_slice)
    }
    #[cfg(test)]
    pub(in crate::backend) fn remove_transfer(
        &mut self,
        point: TransferPoint,
        index: usize,
    ) -> Option<Transfer> {
        let transfers = self.transfers.get_mut(&point)?;
        (index < transfers.len()).then(|| transfers.remove(index))
    }
    #[cfg(test)]
    pub(in crate::backend) fn replace_transfer(
        &mut self,
        point: TransferPoint,
        index: usize,
        transfer: Transfer,
    ) -> Option<Transfer> {
        let current = self.transfers.get_mut(&point)?.get_mut(index)?;
        Some(std::mem::replace(current, transfer))
    }
    #[cfg(test)]
    pub(in crate::backend) fn swap_transfers(
        &mut self,
        point: TransferPoint,
        left: usize,
        right: usize,
    ) -> bool {
        let Some(transfers) = self.transfers.get_mut(&point) else {
            return false;
        };
        if left >= transfers.len() || right >= transfers.len() {
            return false;
        }
        transfers.swap(left, right);
        true
    }
    #[cfg(test)]
    pub(in crate::backend) fn spill_slot_count(&self) -> usize {
        self.spill_slots.len()
    }
    #[cfg(test)]
    pub(in crate::backend) fn clone_for_test(&self) -> Self {
        Self {
            selected: self.selected,
            assignments: self.assignments.clone(),
            storage: self.storage.clone(),
            spill_slots: self.spill_slots.clone(),
            transfers: self.transfers.clone(),
        }
    }
}

/// Moves can reinterpret raw equal-width bits, never address/signature identity.
pub(super) fn transfer_compatible(a: Representation, b: Representation) -> bool {
    a == b
        || (a.bits() == b.bits()
            && matches!(a.kind, RepresentationKind::Bits | RepresentationKind::Float)
            && matches!(b.kind, RepresentationKind::Bits | RepresentationKind::Float))
}
