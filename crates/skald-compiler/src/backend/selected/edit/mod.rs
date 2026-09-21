//! Target-owned rewriting over consuming selected snapshots; no opcode knowledge here.
mod editor;
mod rebuild;
#[cfg(test)]
pub(in crate::backend) use editor::SelectedEditFailure;
pub(in crate::backend) use editor::{EditablePayload, SelectedEditor};
pub(in crate::backend) use rebuild::SelectedRemap;
