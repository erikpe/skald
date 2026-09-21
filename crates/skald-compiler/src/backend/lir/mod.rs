//! Lowered executable drafts. Construction is not verification or publication.

mod builder;
mod call;
mod graph;
mod model;
mod observable;
mod program;
mod read;
mod scalar;
mod verify;
use read::DraftChecks;
mod schema;
mod trace;

pub(in crate::backend) use builder::{BuildError, DraftBuilder};
pub(in crate::backend) use model::{
    Block, BlockHandle, CallableDraft, Definition, Edge, EdgeOccurrence, InstructionLocation,
    LifetimeDisposition, LifetimeMarker, Object, ObjectHandle, ObjectRole, Operation, ScalarCheck,
    ScalarDomainEvidence, Terminator, Value, ValueHandle,
};
pub(in crate::backend) use scalar::{
    AddressStride, BinaryOperation, Constant, Conversion, DivisionResult, MemoryRepresentation,
    ShiftDirection, UnaryOperation,
};

#[cfg(test)]
mod tests;

pub(in crate::backend) use call::{Call, CallArgument, CallAttribution, CallTarget};
pub(in crate::backend) use observable::AddressProvenance;
pub(in crate::backend) use trace::{TraceAction, TracePlan, TraceSite};

pub(in crate::backend) use verify::{
    verify_callable, CompletionReceipt, VerificationFailure, VerifiedCallable,
};

pub(in crate::backend) use program::{
    DataDefinition, DataInitializer, ProgramBuilder, ProgramError, TargetCatalog,
    TargetDeclarations, VerifiedProgram,
};

mod edit;
pub(in crate::backend) use edit::LoweredEditor;
#[cfg(test)]
pub(in crate::backend) use edit::{LoweredEditFailure, LoweredRemap};

mod inspect;
#[cfg(test)]
pub(in crate::backend) use inspect::LoweredFact;

#[cfg(test)]
pub(in crate::backend) use model::Instruction;
#[cfg(test)]
pub(in crate::backend) use program::InventoryState;
#[cfg(test)]
pub(in crate::backend) use verify::VerificationReason;
