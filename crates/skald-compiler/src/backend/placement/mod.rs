//! Exact-snapshot drafts and independent checked-placement authority.
//! Structural validation alone cannot authorize realization.
//! See `docs/compiler/PLACEMENT_CHECKING.md` for the independent checker contract.
mod baseline;
mod check;
mod inspect;
mod legality;
mod measurement;
mod model;
mod preservation;
mod requirements;
mod state;
mod structure;
mod target;
mod transfers;

pub(in crate::backend) use baseline::{place_baseline, place_baseline_profiled};

#[cfg(test)]
pub(in crate::backend) use baseline::produce_baseline;

#[cfg(test)]
pub(in crate::backend) use check::check_placement_profiled;
pub(in crate::backend) use check::{check_placement, CheckedPlacement};
pub(in crate::backend) use measurement::PlacementCheckMetrics;
pub(super) use preservation::finalize_preservation;
pub(in crate::backend) use requirements::{CheckFailure, CheckLocation, CheckReason};
pub(in crate::backend) use target::{PlacementTarget, SlotFootprint};

pub(in crate::backend) use model::{
    Assignment, Location, PlacementDraft, Site, SpillSlotId, StorageId, Transfer, TransferKind,
    TransferPoint, TransferValue,
};

#[cfg(test)]
pub(super) mod tests;

#[cfg(test)]
pub(in crate::backend) use model::{
    PlacementError, SpillSlotViewId, Storage, StorageLifetime, StoragePurpose,
};
