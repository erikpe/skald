//! Derive callee preservation from the resources an otherwise complete draft writes.

use super::{model::*, requirements::*, target::PlacementTarget, transfers::*};
use crate::backend::selected::{
    BankKind, Bundle, Flow, OperandRole, Payload, Representation, RepresentationKind, SelectedFact,
    ViewId,
};
use std::collections::BTreeSet;

/// Add the preservation required by an ordinary placement without trusting the
/// producer to declare which target resources it overwrites.
pub(in crate::backend) fn finalize_preservation<'s, 'p, P: Payload>(
    mut draft: PlacementDraft<'s, 'p, P>,
    target: &impl PlacementTarget,
) -> Result<PlacementDraft<'s, 'p, P>, CheckFailure> {
    reject_existing_preservation(&draft)?;
    let views = overwritten_preserved_views(&draft, target);
    if views.is_empty() {
        return Ok(draft);
    }

    let mut saves = Vec::with_capacity(views.len());
    let mut restores = Vec::with_capacity(views.len());
    for view in views {
        let representation = view_representation(&draft, view);
        let saved = Location::Storage(draft.storage(storage(
            representation,
            StoragePurpose::CalleeSave(view),
            StorageLifetime::WholeCallable,
        )));
        saves.push(copy(
            TransferValue::Preserved(view),
            Location::Resource(view),
            saved,
            representation,
        ));
        restores.push(copy(
            TransferValue::Preserved(view),
            saved,
            Location::Resource(view),
            representation,
        ));
    }

    let existing_entry = draft
        .transfers
        .get(&TransferPoint::Entry)
        .map_or(0, Vec::len);
    resolve(&mut draft, target, TransferPoint::Entry, saves)?;
    let entry = draft
        .transfers
        .get_mut(&TransferPoint::Entry)
        .expect("preservation saves create entry transfers");
    let added = entry.len() - existing_entry;
    entry.rotate_right(added);

    let mut returns = Vec::new();
    draft
        .selected()
        .visit::<()>(|fact| {
            if let SelectedFact::Terminal { block, payload, .. } = fact {
                if payload.is_some_and(|payload| payload.describe().flow == Flow::Return) {
                    returns.push(Site::Terminal(block));
                }
            }
            Ok(())
        })
        .expect("infallible selected visitor");
    returns.sort_unstable();
    for site in returns {
        resolve(
            &mut draft,
            target,
            TransferPoint::Before(site),
            restores.clone(),
        )?;
    }
    Ok(draft)
}

fn reject_existing_preservation<P: Payload>(
    draft: &PlacementDraft<'_, '_, P>,
) -> Result<(), CheckFailure> {
    if let Some(index) = draft
        .storage
        .iter()
        .position(|storage| matches!(storage.purpose, StoragePurpose::CalleeSave(_)))
    {
        return Err(CheckFailure::new(
            CheckLocation::Storage(index),
            CheckReason::Preservation,
        ));
    }
    for (&point, transfers) in &draft.transfers {
        if let Some(index) = transfers
            .iter()
            .position(|transfer| matches!(transfer.value, TransferValue::Preserved(_)))
        {
            return Err(CheckFailure::new(
                CheckLocation::Transfer { point, index },
                CheckReason::Preservation,
            ));
        }
    }
    Ok(())
}

fn overwritten_preserved_views<P: Payload>(
    draft: &PlacementDraft<'_, '_, P>,
    target: &impl PlacementTarget,
) -> Vec<ViewId> {
    let resources = &draft.selected().draft().context().resources;
    let mut written_views = BTreeSet::new();
    let mut written_units = BTreeSet::new();

    for transfer in draft.transfers.values().flatten() {
        if let Location::Resource(view) = transfer.destination {
            written_views.insert(view);
        }
        written_views.extend(transfer.scratch.iter().copied());
    }

    draft
        .selected()
        .visit::<()>(|fact| {
            let (site, payload) = match fact {
                SelectedFact::Instruction {
                    block,
                    ordinal,
                    payload,
                } => (Site::Instruction { block, ordinal }, payload),
                SelectedFact::Terminal {
                    block,
                    payload: Some(payload),
                    ..
                } => (Site::Terminal(block), payload),
                _ => return Ok(()),
            };
            let description = payload.describe();
            for (slot, operand) in description.operands.iter().enumerate() {
                if operand.role == OperandRole::Definition {
                    if let Some(Location::Resource(view)) = draft
                        .assignments
                        .get(&Assignment::Operand { site, slot })
                        .copied()
                    {
                        written_views.insert(view);
                    }
                }
            }
            if let Some(Bundle::Bounded { scratch, .. }) = description.bundle {
                for (group, scratch) in scratch.iter().enumerate() {
                    for slot in 0..usize::from(scratch.count.get()) {
                        if let Some(Location::Resource(view)) = draft
                            .assignments
                            .get(&Assignment::Scratch { site, group, slot })
                            .copied()
                        {
                            written_views.insert(view);
                        }
                    }
                }
            }
            written_units.extend(description.clobbers.iter().map(|&(_, unit)| unit));
            Ok(())
        })
        .expect("infallible selected visitor");

    let mut preserved = target.preserved_views();
    preserved.sort_unstable();
    preserved.dedup();
    preserved.retain(|&preserved| {
        let preserved_units = resources
            .view_units(preserved)
            .expect("target preserved view");
        written_units
            .iter()
            .any(|unit| preserved_units.contains(unit))
            || written_views.iter().any(|&written| {
                resources
                    .overlaps(preserved, written)
                    .expect("placement resource view")
            })
    });
    preserved
}

fn view_representation<P: Payload>(
    draft: &PlacementDraft<'_, '_, P>,
    view: ViewId,
) -> Representation {
    let resources = &draft.selected().draft().context().resources;
    let resource = resources
        .views()
        .find(|(id, _)| *id == view)
        .expect("target preserved view")
        .1;
    let bank = resources
        .banks()
        .find(|(id, _)| *id == resource.bank)
        .expect("target preserved bank")
        .1;
    Representation::new(
        if bank == BankKind::Float {
            RepresentationKind::Float
        } else {
            RepresentationKind::Bits
        },
        resource.bits,
    )
    .expect("nonzero target preserved width")
}
