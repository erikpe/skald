//! Normalize source import paths before ordinary provider lookup.

use crate::syntax::{ImportPath, ImportPathAnchor};

use super::ModulePath;

/// Resolve against logical provenance, never the physical file or process directory.
/// Both graph loading and semantic binding use this rule.
pub(crate) fn canonical_import_path(import: &ImportPath, importing: &ModulePath) -> ModulePath {
    let prefix_length = match import.anchor {
        ImportPathAnchor::Absolute => 0,
        ImportPathAnchor::Relative { .. } => importing.len() - 1,
    };
    ModulePath::from_components(
        importing
            .components()
            .take(prefix_length)
            .chain(import.name.components().map(|component| component.text)),
    )
    .expect("parsed import components are valid source identifiers")
}
