//! Representation/checker regressions and a separate independent specification oracle.
mod checking;
mod fixtures;
mod frame;
mod generated;
mod oracle;
mod preservation;
mod representation;
mod spill_slots;

pub(in crate::backend) use oracle::check_native_resource_events;
