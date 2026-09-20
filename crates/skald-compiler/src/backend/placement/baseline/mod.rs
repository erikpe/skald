//! Conservative private homes and descriptor-local resource placement.
mod operands;
mod produce;

#[cfg(test)]
pub(in crate::backend) use produce::produce_baseline;
pub(in crate::backend) use produce::{place_baseline, place_baseline_profiled};
