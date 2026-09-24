//! Target payloads expose requirements; shared and target checks own publication.
mod abi;
mod area_layout;
pub(in crate::backend) use area_layout::{AbiAreaLayout, AbiSlotLayout};
mod builder;
mod context;
mod description;
mod graph;
mod resources;
mod storage;
mod verify;

pub(in crate::backend) use abi::{AbiAreas, AbiBindings};
pub(in crate::backend) use builder::{SelectedBuildError, SelectedBuilder};
pub(in crate::backend) use context::SelectionContext;
pub(in crate::backend) use description::{
    AbiArea, AbiBinding, AbiLocation, Bundle, Constraint, Description, Event, Flow, FrameAccess,
    FrameAccessKind, Operand, OperandRole, Payload, Phase, Representation, RepresentationKind,
    Scratch, Tie, Timing,
};
pub(in crate::backend) use resources::{
    BankId, BankKind, ResourceCatalog, ResourceError, ResourceView, UnitId, ViewId,
};
pub(in crate::backend) use storage::{ObjectRole, SelectedDraft};

#[cfg(test)]
mod tests;

pub(in crate::backend) use verify::{
    verify_selected, SelectedFailure, SelectedProgramBuilder, SelectedReceipt, TargetVerifier,
    VerifiedSelectedCallable, VerifiedSelectedProgram,
};

mod edit;
pub(in crate::backend) use edit::{EditablePayload, SelectedEditor, SelectedRemap};

mod inspect;
pub(in crate::backend) use inspect::{InspectPayload, SelectedFact};

#[cfg(test)]
pub(in crate::backend) use edit::SelectedEditFailure;
#[cfg(test)]
pub(in crate::backend) use verify::SelectedReason;
