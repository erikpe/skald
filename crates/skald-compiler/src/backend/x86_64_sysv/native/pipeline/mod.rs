//! Whole-program native orchestration over checked low-level phase products.
//! The target facade owns access to this checked production pipeline.
mod error;
mod orchestrate;
mod profile;
mod reporting;

pub(in crate::backend) use error::NativePipelineError;
pub(in crate::backend) use orchestrate::{
    compile_native_pipeline, compile_native_pipeline_observed,
};
#[cfg(test)]
mod tests;
