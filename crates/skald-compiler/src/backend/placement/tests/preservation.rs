use super::fixtures::*;
use crate::backend::{placement::*, selected::*};

fn saved_views<P>(draft: &PlacementDraft<'_, '_, P>) -> Vec<ViewId> {
    draft
        .storage
        .iter()
        .filter_map(|storage| match storage.purpose {
            StoragePurpose::CalleeSave(view) => Some(view),
            _ => None,
        })
        .collect()
}

#[test]
fn finalizer_derives_preservation_from_every_resource_write_kind() {
    fixture(true, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let value = builder.value(bits(), None).unwrap();
        let scratch_value = builder.value(bits(), None).unwrap();
        builder
            .append(entry, Node::new(Op::Constant(val(value, bits())), target))
            .unwrap();
        builder
            .append(entry, Node::new(Op::Read(val(value, bits())), target))
            .unwrap();
        builder
            .append(
                entry,
                Node::new(Op::Scratch(val(scratch_value, bits())), target),
            )
            .unwrap();
        builder
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).unwrap();

        let mut read_only = PlacementDraft::new(&selected);
        operand(&mut read_only, entry, 1, 0, target.secured);
        let read_only = finalize_preservation(read_only, target).unwrap();
        assert!(saved_views(&read_only).is_empty());

        let mut narrow_definition = PlacementDraft::new(&selected);
        operand(&mut narrow_definition, entry, 0, 0, target.secured_narrow);
        let narrow_definition = finalize_preservation(narrow_definition, target).unwrap();
        assert_eq!(saved_views(&narrow_definition), vec![target.secured]);

        let mut overlapping_definition = PlacementDraft::new(&selected);
        operand(&mut overlapping_definition, entry, 0, 0, target.wide);
        let overlapping_definition = finalize_preservation(overlapping_definition, target).unwrap();
        assert_eq!(saved_views(&overlapping_definition), vec![target.low]);

        let mut scratch = PlacementDraft::new(&selected);
        scratch
            .assign(
                Assignment::Scratch {
                    site: Site::Instruction {
                        block: entry.id(),
                        ordinal: 2,
                    },
                    group: 0,
                    slot: 0,
                },
                Location::Resource(target.secured_narrow),
            )
            .unwrap();
        let scratch = finalize_preservation(scratch, target).unwrap();
        assert_eq!(saved_views(&scratch), vec![target.secured]);

        let transfer = |destination, scratch| Transfer {
            value: TransferValue::Selected(value.id()),
            source: Location::Resource(target.ints[0]),
            destination,
            source_representation: bits(),
            destination_representation: bits(),
            kind: TransferKind::Copy,
            scratch,
        };
        let mut destination = PlacementDraft::new(&selected);
        destination.transfer(
            TransferPoint::Entry,
            transfer(Location::Resource(target.secured_narrow), vec![]),
        );
        let destination = finalize_preservation(destination, target).unwrap();
        assert_eq!(saved_views(&destination), vec![target.secured]);

        let mut transfer_scratch = PlacementDraft::new(&selected);
        transfer_scratch.transfer(
            TransferPoint::Entry,
            transfer(
                Location::Resource(target.ints[1]),
                vec![target.secured_narrow],
            ),
        );
        let transfer_scratch = finalize_preservation(transfer_scratch, target).unwrap();
        assert_eq!(saved_views(&transfer_scratch), vec![target.secured]);
    });
}

#[test]
fn finalizer_tracks_clobbers_and_rejects_existing_preservation() {
    fixture(true, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let signature = context
            .binding(crate::backend::plan::test_fixtures::source(1))
            .unwrap()
            .signature_id();
        builder
            .append(
                entry,
                Node::new(
                    Op::Call {
                        target: None,
                        signature,
                    },
                    target,
                ),
            )
            .unwrap();
        builder
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).unwrap();

        let finalized = finalize_preservation(PlacementDraft::new(&selected), target).unwrap();
        assert_eq!(saved_views(&finalized), vec![target.secured]);
        let failure = finalize_preservation(finalized, target).err().unwrap();
        assert_eq!(failure.reason, CheckReason::Preservation);
        assert!(matches!(failure.location, CheckLocation::Storage(_)));
    });
}

#[test]
fn preservation_omits_untouched_promises_and_restores_each_written_view() {
    fixture(true, |context, lower, target| {
        let (mut empty, entry) = begin(context, lower);
        empty
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(empty.finish(), target).unwrap();
        let draft = finalize_preservation(PlacementDraft::new(&selected), target).unwrap();
        assert!(saved_views(&draft).is_empty());
        assert!(check_placement(draft, target).is_ok());

        let (mut builder, entry) = begin(context, lower);
        let left = builder.block(&[], None).unwrap();
        let right = builder.block(&[], None).unwrap();
        let signature = context
            .binding(crate::backend::plan::test_fixtures::source(1))
            .unwrap()
            .signature_id();
        builder
            .append(
                entry,
                Node::new(
                    Op::Call {
                        target: None,
                        signature,
                    },
                    target,
                ),
            )
            .unwrap();
        builder
            .terminate(
                entry,
                Node::new(Op::Jump(2), target),
                &[(left, vec![]), (right, vec![])],
            )
            .unwrap();
        for block in [left, right] {
            builder
                .terminate(block, Node::new(Op::Return, target), &[])
                .unwrap();
        }
        let selected = verify_selected(builder.finish(), target).unwrap();
        let draft = finalize_preservation(PlacementDraft::new(&selected), target).unwrap();
        assert_eq!(saved_views(&draft), vec![target.secured]);
        assert!(matches!(
            draft.transfers[&TransferPoint::Entry].first().unwrap().value,
            TransferValue::Preserved(view) if view == target.secured
        ));
        for block in [left, right] {
            assert!(matches!(
                draft.transfers[&TransferPoint::Before(Site::Terminal(block.id()))]
                    .last()
                    .unwrap()
                    .value,
                TransferValue::Preserved(view) if view == target.secured
            ));
        }
        assert!(check_placement(draft, target).is_ok());
    });
}

#[test]
fn saves_precede_entry_moves_and_restores_follow_return_moves() {
    fixture(true, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let value = builder.value(bits(), None).unwrap();
        builder
            .append(entry, Node::new(Op::Constant(val(value, bits())), target))
            .unwrap();
        builder
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).unwrap();
        let mut draft = PlacementDraft::new(&selected);
        let ordinary = Transfer {
            value: TransferValue::Selected(value.id()),
            source: Location::Resource(target.ints[0]),
            destination: Location::Resource(target.ints[1]),
            source_representation: bits(),
            destination_representation: bits(),
            kind: TransferKind::Copy,
            scratch: vec![],
        };
        draft.transfer(TransferPoint::Entry, ordinary.clone());
        draft.transfer(TransferPoint::Before(Site::Terminal(entry.id())), ordinary);
        operand(&mut draft, entry, 0, 0, target.secured_narrow);

        let draft = finalize_preservation(draft, target).unwrap();
        let entry_transfers = &draft.transfers[&TransferPoint::Entry];
        assert!(matches!(
            entry_transfers.first().unwrap().value,
            TransferValue::Preserved(_)
        ));
        assert!(matches!(
            entry_transfers.last().unwrap().value,
            TransferValue::Selected(_)
        ));
        let returns = &draft.transfers[&TransferPoint::Before(Site::Terminal(entry.id()))];
        assert!(matches!(
            returns.first().unwrap().value,
            TransferValue::Selected(_)
        ));
        assert!(matches!(
            returns.last().unwrap().value,
            TransferValue::Preserved(_)
        ));
    });
}
