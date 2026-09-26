//! Immutable native target facts over checked low-level signatures and resources.
//! Target selection owns virtual instructions; physical emission is separate.
mod abi;
mod frame;
mod physical;
mod pipeline;
mod placement;
mod resources;
mod selected;

#[cfg(test)]
pub(in crate::backend) use abi::ComponentAbi;
pub(in crate::backend) use abi::{classify, AbiError, CallArity};
#[cfg(test)]
pub(in crate::backend) use frame::native_frame_policy;
pub(in crate::backend) use frame::plan_native_frame;
pub(in crate::backend) use physical::{
    check_native_physical, realize_native, PhysicalProgramBuilder,
};
#[cfg(test)]
pub(in crate::backend) use physical::{
    PhysicalFact, PhysicalReceipt, VerifiedAssembly, VerifiedPhysicalCallable,
};
pub(in crate::backend) use pipeline::{compile_native_pipeline, compile_native_pipeline_observed};
pub(in crate::backend) use placement::place_native_baseline;
#[cfg(test)]
pub(in crate::backend) use placement::place_native_baseline_profiled;
pub(in crate::backend) use placement::place_native_baseline_with_metrics;
#[cfg(test)]
pub(in crate::backend) use placement::{
    check_native_placement, produce_native_allocation_pilot,
    produce_native_allocation_pilot_with_identity_corruption, produce_native_baseline,
};
pub(in crate::backend) use resources::{Gpr, NativeResources};
pub(in crate::backend) use selected::{
    Instruction as SelectedInstruction, Numeric as SelectedNumeric, Opcode as SelectedOpcode,
};

#[cfg(test)]
mod tests;
