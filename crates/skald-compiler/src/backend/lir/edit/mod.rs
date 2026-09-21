//! Consuming transformation owner; full verification is the only way back to publication.
mod editor;
mod rebuild;
mod references;
mod split;
#[cfg(test)]
pub(in crate::backend) use editor::LoweredEditFailure;
pub(in crate::backend) use editor::LoweredEditor;
#[cfg(test)]
pub(in crate::backend) use rebuild::LoweredRemap;

#[cfg(test)]
mod tests;
