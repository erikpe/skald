//! Deterministic checked frame layout over an exact checked placement.
//! Target policy supplies stack and displacement bounds; planning never allocates registers.
mod addressing;
mod inspect;
mod layout;
mod model;
mod planning;

#[cfg(test)]
pub(in crate::backend) use model::Region;
pub(in crate::backend) use model::{AddressRecipe, Base};
pub(in crate::backend) use model::{FrameError, FramePlan, FramePolicy, ReturnAddress};
pub(in crate::backend) use planning::plan_frame;
#[cfg(test)]
mod tests;
