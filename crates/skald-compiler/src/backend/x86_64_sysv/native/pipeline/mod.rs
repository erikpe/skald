//! Whole-program native orchestration over checked low-level phase products.
//! Candidate access remains private while public emission deliberately stays legacy.
mod error;
mod observation;
mod orchestrate;
mod profile;
mod reporting;

pub(in crate::backend) use error::NativePipelineError;
pub(in crate::backend) use observation::NativePipelineInspection;
#[cfg(test)]
pub(in crate::backend) use orchestrate::{
    compile_native_pipeline, compile_native_pipeline_inspected, compile_native_pipeline_observed,
};
#[cfg(test)]
mod tests;
