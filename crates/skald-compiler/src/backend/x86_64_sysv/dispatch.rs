//! Deterministic target-side dynamic-dispatch analysis.
//!
//! MIR owns virtual-family, interface, and requirement identities. This module
//! derives concrete per-class selections and target table facts so
//! machine details never leak back into target-independent IR.

use crate::{
    backend::{BackendError, BackendInput, Target},
    identity::{ClassId, MethodId},
    mir::{MirProgram, MirVirtualFamily},
};

const DISPATCH_ENTRY_SIZE: usize = 8;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct DispatchMetadata {
    /// Per-class entries: canonical virtual slots, then each interface's
    /// requirements in typed identity order.
    tables: Vec<Vec<Option<MethodId>>>,
    finalizer_displacement: i32,
}

impl DispatchMetadata {
    pub(super) fn compute(input: BackendInput<'_>) -> Result<Self, BackendError> {
        let program = input.program();
        let (interface_starts, entry_count) = interface_layout(program)?;
        let mut tables = Vec::with_capacity(program.classes.len());
        for class in program.classes.iter() {
            let mut entries = vec![None; entry_count];
            for family in program.virtual_families.iter() {
                let selected = select_for_class(program, family, class.id);
                entries[family.slot.index()] = retained_selection(
                    program,
                    class.id,
                    "virtual table",
                    selected,
                    input.uses_virtual_family(family.id),
                )?;
            }
            for conformance in &class.conformances {
                let start = interface_starts[conformance.interface.index()];
                for implementation in &conformance.implementations {
                    entries[start + implementation.requirement.index()] = retained_selection(
                        program,
                        class.id,
                        "interface witness",
                        Some(implementation.method),
                        input.uses_interface_requirement(implementation.requirement),
                    )?;
                }
            }
            tables.push(entries);
        }
        let finalizer_displacement = entry_displacement(entry_count, "complete finalizer table")?;
        Ok(Self {
            tables,
            finalizer_displacement,
        })
    }

    pub(super) fn classes_providing_view(
        &self,
        program: &MirProgram,
        target: crate::mir::MirViewTarget,
    ) -> Vec<ClassId> {
        program
            .classes
            .iter()
            .filter(|class| match target {
                crate::mir::MirViewTarget::Class(target) => {
                    class.id == target || program.is_ancestor(target, class.id)
                }
                crate::mir::MirViewTarget::Interface(interface) => {
                    program.conformance(class.id, interface).is_some()
                }
                crate::mir::MirViewTarget::Obj => true,
            })
            .map(|class| class.id)
            .collect()
    }

    pub(super) fn class_entries(&self, class: ClassId) -> Option<&[Option<MethodId>]> {
        self.tables.get(class.index()).map(Vec::as_slice)
    }

    pub(super) const fn finalizer_index(&self) -> usize {
        self.finalizer_displacement as usize / DISPATCH_ENTRY_SIZE
    }
}

fn interface_layout(program: &MirProgram) -> Result<(Vec<usize>, usize), BackendError> {
    let mut starts = Vec::with_capacity(program.interfaces.iter().len());
    let mut entry_count = program.virtual_families.len();
    for interface in program.interfaces.iter() {
        starts.push(entry_count);
        entry_count = entry_count
            .checked_add(interface.requirements.len())
            .ok_or_else(|| displacement_error("interface witness table"))?;
    }
    if entry_count != 0 {
        entry_displacement(entry_count - 1, "class dispatch table")?;
    }
    Ok((starts, entry_count))
}

/// Keeps complete-emission metadata for every physically present body. An
/// absent body is represented only in an unused slot; a slot reachable MIR
/// can select must remain backed by executable code.
fn retained_selection(
    program: &MirProgram,
    class: ClassId,
    table: &str,
    selected: Option<MethodId>,
    required: bool,
) -> Result<Option<MethodId>, BackendError> {
    if let Some(method) = selected {
        if program.member_definition(method.into()).is_some() {
            return Ok(Some(method));
        }
        if required {
            return Err(BackendError::new(
                Target::X86_64SysV,
                None,
                format!(
                    "{table} for class {class} selects method {method} without a MIR definition"
                ),
            ));
        }
    }
    Ok(None)
}

fn entry_displacement(index: usize, table: &str) -> Result<i32, BackendError> {
    index
        .checked_mul(DISPATCH_ENTRY_SIZE)
        .and_then(|offset| i32::try_from(offset).ok())
        .ok_or_else(|| displacement_error(table))
}

fn displacement_error(table: &str) -> BackendError {
    BackendError::new(
        Target::X86_64SysV,
        None,
        format!("{table} exceeds x86-64 displacement limits"),
    )
}

fn select_for_class(
    program: &MirProgram,
    family: &MirVirtualFamily,
    class: ClassId,
) -> Option<MethodId> {
    family
        .members
        .iter()
        .copied()
        .fold(None, |selected, method| {
            let owner = method.class();
            if owner != class && !program.is_ancestor(owner, class) {
                return selected;
            }
            match selected {
                Some(current) if !program.is_ancestor(current.class(), owner) => Some(current),
                _ => Some(method),
            }
        })
}
