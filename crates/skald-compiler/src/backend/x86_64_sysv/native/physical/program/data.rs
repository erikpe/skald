//! Policy-aware data closure at the final physical publication boundary.

use super::ProgramError;
use crate::backend::{
    lir::{DataDefinition, DataInitializer},
    plan::{ArtifactCategory, ArtifactId, ArtifactPolicy},
};
use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};

enum Definition<'a> {
    Unique(&'a DataDefinition),
    Duplicate,
}

pub(super) fn close<'a>(
    policy: ArtifactPolicy,
    definitions: impl IntoIterator<Item = &'a DataDefinition>,
    reachable_roots: impl IntoIterator<Item = ArtifactId>,
    mut validate: impl FnMut(ArtifactId, ArtifactCategory) -> Result<(), ProgramError>,
) -> Result<Vec<&'a DataDefinition>, ProgramError> {
    let mut catalog = BTreeMap::new();
    let mut order = Vec::new();
    for definition in definitions {
        match catalog.entry(definition.key) {
            Entry::Vacant(entry) => {
                order.push(definition.key);
                entry.insert(Definition::Unique(definition));
            }
            Entry::Occupied(mut entry) => {
                entry.insert(Definition::Duplicate);
            }
        }
    }

    let mut pending = match policy {
        ArtifactPolicy::Complete => order
            .iter()
            .copied()
            .map(|key| (ArtifactId::Data(key), ArtifactCategory::Data))
            .collect::<Vec<_>>(),
        ArtifactPolicy::Reachable => reachable_roots
            .into_iter()
            .map(|artifact| (artifact, artifact.category()))
            .collect(),
    };
    let mut reached = BTreeSet::new();
    while let Some((artifact, category)) = pending.pop() {
        validate(artifact, category)?;
        if !reached.insert(artifact) {
            continue;
        }
        let ArtifactId::Data(key) = artifact else {
            continue;
        };
        let definition = match catalog.get(&key) {
            Some(Definition::Unique(definition)) => *definition,
            Some(Definition::Duplicate) => {
                return Err(ProgramError::DuplicateDataDefinition(artifact));
            }
            None => return Err(ProgramError::MissingDefinition(artifact)),
        };
        pending.extend(definition.initializers.iter().filter_map(
            |initializer| match initializer {
                DataInitializer::Address {
                    target, category, ..
                } => Some((*target, *category)),
                DataInitializer::Bytes(_) | DataInitializer::U64(_) | DataInitializer::Zero(_) => {
                    None
                }
            },
        ));
    }

    Ok(order
        .into_iter()
        .filter_map(|key| match catalog.get(&key) {
            Some(Definition::Unique(definition)) if reached.contains(&ArtifactId::Data(key)) => {
                Some(*definition)
            }
            Some(Definition::Unique(_) | Definition::Duplicate) | None => None,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::plan::DataKey;

    fn definition(key: usize, initializers: Vec<DataInitializer>) -> DataDefinition {
        DataDefinition {
            key: DataKey::Table(key),
            initializers,
        }
    }

    fn address(key: usize) -> DataInitializer {
        DataInitializer::Address {
            target: ArtifactId::Data(DataKey::Table(key)),
            category: ArtifactCategory::Data,
            addend: 0,
        }
    }

    fn keys(definitions: &[&DataDefinition]) -> Vec<DataKey> {
        definitions
            .iter()
            .map(|definition| definition.key)
            .collect()
    }

    #[test]
    fn complete_publication_is_definition_complete_and_preserves_catalog_order() {
        let later = definition(9, vec![DataInitializer::Zero(8)]);
        let earlier = definition(2, vec![DataInitializer::Zero(8)]);
        let mut validated = Vec::new();
        let closed = close(
            ArtifactPolicy::Complete,
            [&later, &earlier],
            [],
            |artifact, category| {
                validated.push((artifact, category));
                Ok(())
            },
        )
        .unwrap();

        assert_eq!(keys(&closed), vec![DataKey::Table(9), DataKey::Table(2)]);
        assert_eq!(validated.len(), 2);
    }

    #[test]
    fn reachable_publication_follows_data_only_and_validates_other_dependencies() {
        let leaf = definition(1, vec![DataInitializer::Bytes(vec![1, 2, 3])]);
        let root = DataDefinition {
            key: DataKey::Table(4),
            initializers: vec![
                address(1),
                DataInitializer::Address {
                    target: ArtifactId::Runtime(crate::backend::plan::RuntimeService::Panic),
                    category: ArtifactCategory::Runtime,
                    addend: 0,
                },
            ],
        };
        let unused = definition(7, vec![DataInitializer::Zero(8)]);
        let mut validated = Vec::new();
        let closed = close(
            ArtifactPolicy::Reachable,
            [&unused, &root, &leaf],
            [ArtifactId::Data(root.key)],
            |artifact, category| {
                validated.push((artifact, category));
                Ok(())
            },
        )
        .unwrap();

        assert_eq!(keys(&closed), vec![DataKey::Table(4), DataKey::Table(1)]);
        assert!(validated.contains(&(
            ArtifactId::Runtime(crate::backend::plan::RuntimeService::Panic),
            ArtifactCategory::Runtime
        )));
    }

    #[test]
    fn receipt_and_explicit_roots_filter_the_deterministic_catalog_order() {
        let receipt = definition(5, vec![DataInitializer::Zero(8)]);
        let explicit = definition(3, vec![DataInitializer::Zero(8)]);
        let closed = close(
            ArtifactPolicy::Reachable,
            [&receipt, &explicit],
            [
                ArtifactId::Data(receipt.key),
                ArtifactId::Data(explicit.key),
            ],
            |_, _| Ok(()),
        )
        .unwrap();

        assert_eq!(keys(&closed), vec![DataKey::Table(5), DataKey::Table(3)]);
    }

    #[test]
    fn malformed_reached_definitions_have_stable_artifact_errors() {
        let duplicate = definition(3, vec![DataInitializer::Zero(8)]);
        let replacement = definition(3, vec![DataInitializer::Zero(8)]);
        let id = ArtifactId::Data(DataKey::Table(3));
        assert!(matches!(
            close(
                ArtifactPolicy::Reachable,
                [&duplicate, &replacement],
                [id],
                |_, _| Ok(())
            ),
            Err(ProgramError::DuplicateDataDefinition(actual)) if actual == id
        ));
        assert!(matches!(
            close(
                ArtifactPolicy::Reachable,
                [],
                [id],
                |_, _| Ok(())
            ),
            Err(ProgramError::MissingDefinition(actual)) if actual == id
        ));
    }

    #[test]
    fn unreachable_duplicate_definitions_do_not_poison_reachable_publication() {
        let root = definition(1, vec![DataInitializer::Zero(8)]);
        let duplicate = definition(8, vec![DataInitializer::Zero(8)]);
        let replacement = definition(8, vec![DataInitializer::Zero(8)]);
        let closed = close(
            ArtifactPolicy::Reachable,
            [&duplicate, &root, &replacement],
            [ArtifactId::Data(root.key)],
            |_, _| Ok(()),
        )
        .unwrap();

        assert_eq!(keys(&closed), vec![DataKey::Table(1)]);
    }

    #[test]
    fn dependency_category_is_validated_even_when_the_artifact_was_reached() {
        let root = DataDefinition {
            key: DataKey::Table(1),
            initializers: vec![DataInitializer::Address {
                target: ArtifactId::Data(DataKey::Table(1)),
                category: ArtifactCategory::Callable,
                addend: 0,
            }],
        };
        let result = close(
            ArtifactPolicy::Reachable,
            [&root],
            [ArtifactId::Data(root.key)],
            |_, category| {
                if category != ArtifactCategory::Data {
                    Err(ProgramError::Inventory(
                        crate::backend::lir::ProgramError::Plan(
                            crate::backend::plan::PlanError::ArtifactCategoryMismatch,
                        ),
                    ))
                } else {
                    Ok(())
                }
            },
        );
        assert!(matches!(
            result,
            Err(ProgramError::Inventory(
                crate::backend::lir::ProgramError::Plan(
                    crate::backend::plan::PlanError::ArtifactCategoryMismatch
                )
            ))
        ));
    }
}
