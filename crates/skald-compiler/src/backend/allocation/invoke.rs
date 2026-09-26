use std::{
    any::Any,
    fmt,
    panic::{catch_unwind, AssertUnwindSafe},
};

/// A panic raised inside the allocator dependency.
///
/// Allocation state is callable-local and consumed by the invocation, so an
/// unwind cannot publish a partial placement product. The native pipeline will
/// attach callable and phase context when it starts using this boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::backend) struct AllocatorPanic {
    pub(super) message: Option<String>,
}

impl fmt::Display for AllocatorPanic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.message {
            Some(message) => write!(formatter, "register allocator panicked: {message}"),
            None => formatter.write_str("register allocator panicked with a non-string payload"),
        }
    }
}

impl std::error::Error for AllocatorPanic {}

/// Isolate one dependency invocation before any result can reach placement.
pub(super) fn invoke_allocator<T>(operation: impl FnOnce() -> T) -> Result<T, AllocatorPanic> {
    catch_unwind(AssertUnwindSafe(operation)).map_err(|payload| AllocatorPanic {
        message: panic_message(payload.as_ref()),
    })
}

fn panic_message(payload: &(dyn Any + Send)) -> Option<String> {
    payload
        .downcast_ref::<&str>()
        .map(|message| (*message).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
}
