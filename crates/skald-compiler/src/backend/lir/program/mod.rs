//! Finalized lowered inventory, without requiring resident predecessor bodies.
mod closure;
mod data;
mod inventory;
mod target;

pub(in crate::backend) use data::{DataDefinition, DataInitializer};
#[cfg(test)]
pub(in crate::backend) use inventory::InventoryState;
pub(in crate::backend) use inventory::{ProgramBuilder, ProgramError, VerifiedProgram};
pub(in crate::backend) use target::{TargetCatalog, TargetDeclarations};

#[cfg(test)]
mod tests;
