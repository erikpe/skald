//! Linux x86-64 backend using the System V AMD64 ABI.
//!
//! Target fact projection and the checked native pipeline are owned here.

mod assembly_display;
mod callable_names;
mod dispatch;
mod fact_projection;
mod layout;
mod native;
mod trace_projection;

pub(in crate::backend) use fact_projection::{
    begin_semantic_projection, finish_semantic_projection,
};
pub(in crate::backend) use native::{
    NativeResources, SelectedInstruction, SelectedNumeric, SelectedOpcode,
};
pub(in crate::backend) use trace_projection::project_trace;

use super::{BackendError, BackendInput};

pub fn emit_assembly(input: BackendInput<'_>) -> Result<String, BackendError> {
    native::compile_native_pipeline(input).map_err(|error| error.backend_error())
}

pub(in crate::backend) fn emit_assembly_observed(
    input: BackendInput<'_>,
    observer: &mut dyn crate::backend::BackendObserver,
    inspection: Option<crate::backend::LowLevelInspectionRequest<'_>>,
) -> Result<String, BackendError> {
    native::compile_native_pipeline_observed(input, observer, inspection)
        .map_err(|error| error.backend_error())
}
