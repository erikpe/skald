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
pub(in crate::backend) use frame::plan_native_frame;
pub(in crate::backend) use physical::{
    check_native_physical, realize_native, Inspection, PhysicalProgramBuilder,
};
#[cfg(test)]
pub(in crate::backend) use physical::{
    PhysicalFact, PhysicalReceipt, VerifiedAssembly, VerifiedPhysicalCallable,
};
#[cfg(test)]
pub(in crate::backend) use pipeline::compile_native_pipeline;
#[cfg(test)]
pub(in crate::backend) use pipeline::compile_native_pipeline_observed;
#[cfg(test)]
pub(in crate::backend) use placement::check_native_placement;
pub(in crate::backend) use placement::place_native_baseline;
#[cfg(test)]
pub(in crate::backend) use placement::place_native_baseline_profiled;
pub(in crate::backend) use placement::place_native_baseline_with_metrics;
pub(in crate::backend) use resources::{Gpr, NativeResources};

#[cfg(test)]
mod tests;
