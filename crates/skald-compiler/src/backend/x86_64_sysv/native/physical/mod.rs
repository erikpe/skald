//! Concrete native drafts. Only independent physical checking can authorize publication.
mod format;
mod model;
mod operands;
mod program;
mod realize;
mod recipes;
mod transfers;
mod verify;
pub(super) use model::Instruction as PhysicalInstruction;
pub(in crate::backend) use model::RealizeError;
pub(in crate::backend) use program::{PhysicalProgramBuilder, ProgramError};
pub(in crate::backend) use realize::realize_native;
pub(in crate::backend) use verify::{
    check_native_physical, PhysicalError, PhysicalFact, VerifiedPhysicalCallable,
};
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(in crate::backend) use program::VerifiedAssembly;
#[cfg(test)]
pub(in crate::backend) use verify::PhysicalReceipt;

#[cfg(test)]
pub(in crate::backend::x86_64_sysv::native) use tests::immediates::check_immediate_physical;
