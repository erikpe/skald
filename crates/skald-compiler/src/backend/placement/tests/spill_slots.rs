//! Producer-independent typed physical spill-slot acceptance and corruption tests.
use super::fixtures::*;
use crate::backend::{frame::*, placement::*, selected::*};

fn integer(bits: u16) -> Representation {
    Representation::new(RepresentationKind::Bits, bits).unwrap()
}

fn reject<P>(result: Result<CheckedPlacement<'_, '_, P>, CheckFailure>, reason: CheckReason) {
    match result {
        Ok(_) => panic!("corrupted physical spill slot accepted"),
        Err(error) => assert_eq!(error.reason, reason, "{error:?}"),
    }
}

fn sysv_policy() -> FramePolicy {
    FramePolicy {
        alignment: 16,
        entry_remainder: 8,
        header_bytes: 8,
        incoming_base: 16,
        return_address: ReturnAddress::Stack {
            offset: 8,
            bytes: 8,
        },
        max_frame: i32::MAX as usize,
        direct_min: i32::MIN as i64,
        direct_max: i32::MAX as i64,
        materialization: None,
        address_scratch_group: 0,
    }
}

#[test]
fn one_slot_reuses_typed_integer_and_float_views_in_program_order() {
    fixture(false, |context, lower, target| {
        let representations = [integer(8), integer(16), integer(32), integer(64), float()];
        let resources = [
            target.bytes[0],
            target.halves[0],
            target.words[0],
            target.ints[0],
            target.fp,
        ];
        let (mut builder, entry) = begin(context, lower);
        let values: Vec<_> = representations
            .into_iter()
            .map(|representation| builder.value(representation, None).unwrap())
            .collect();
        for (&value, &representation) in values.iter().zip(&representations) {
            builder
                .append(
                    entry,
                    Node::new(Op::Constant(val(value, representation)), target),
                )
                .unwrap();
            builder
                .append(
                    entry,
                    Node::new(Op::Read(val(value, representation)), target),
                )
                .unwrap();
        }
        builder
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).unwrap();
        let mut draft = PlacementDraft::new(&selected);
        let contributors = values.iter().map(|value| value.id()).collect();
        let slot = draft.spill_slot(representations.to_vec(), contributors);
        for (index, ((&value, &representation), &resource)) in values
            .iter()
            .zip(&representations)
            .zip(&resources)
            .enumerate()
        {
            let definition = index * 2;
            let use_ordinal = definition + 1;
            operand(&mut draft, entry, definition, 0, resource);
            operand(&mut draft, entry, use_ordinal, 0, resource);
            let view = draft.spill_view(slot, representation).unwrap();
            draft.transfer(
                TransferPoint::After(Site::Instruction {
                    block: entry.id(),
                    ordinal: definition,
                }),
                copy(
                    value.id(),
                    representation,
                    Location::Resource(resource),
                    view,
                ),
            );
            draft.transfer(
                TransferPoint::Before(Site::Instruction {
                    block: entry.id(),
                    ordinal: use_ordinal,
                }),
                copy(
                    value.id(),
                    representation,
                    view,
                    Location::Resource(resource),
                ),
            );
        }

        let (checked, metrics) = check_placement_profiled(draft, target).unwrap();
        let baseline = place_baseline(&selected, target).unwrap();
        assert_eq!(baseline.spill_slots().count(), 0);
        let physical = checked.spill_slot(slot).unwrap();
        assert_eq!(physical.bytes, 8);
        assert_eq!(physical.alignment, 8);
        assert_eq!(physical.admitted_views, representations);
        assert_eq!(physical.contributors.len(), representations.len());
        assert_eq!(metrics.spill_slots, 1);
        assert_eq!(metrics.spill_slot_locations, representations.len());
        assert_eq!(metrics.spill_bytes, 8);
        assert_eq!(metrics.reused_spill_slots, 1);
        assert_eq!(metrics.spill_contributors, representations.len());
        assert_eq!(metrics.spill_slot_details.len(), 1);
        let detail = &metrics.spill_slot_details[0];
        assert_eq!(detail.id, slot);
        assert_eq!((detail.bytes, detail.alignment), (8, 8));
        assert_eq!(detail.admitted_views, representations);
        assert_eq!(detail.contributors, physical.contributors);
        assert!(detail.reused);

        let mut dump = String::new();
        checked.dump_presentation(&mut dump, false).unwrap();
        assert!(dump.contains("spill-slot 0 bytes=8 alignment=8"));
        for representation in representations {
            assert!(dump.contains(&format!("{representation:?}")));
        }
    });
}

#[test]
fn slot_shape_views_contributors_and_transfer_types_are_checked() {
    fixture(false, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let value = builder.value(bits(), None).unwrap();
        builder
            .append(entry, Node::new(Op::Constant(val(value, bits())), target))
            .unwrap();
        builder
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).unwrap();
        let point = TransferPoint::After(Site::Instruction {
            block: entry.id(),
            ordinal: 0,
        });

        for corrupt in 0..6 {
            let mut draft = PlacementDraft::new(&selected);
            operand(&mut draft, entry, 0, 0, target.ints[0]);
            let slot = draft.spill_slot(vec![bits()], vec![value.id()]);
            assert_eq!(
                draft.spill_view(slot, float()),
                Err(PlacementError::InvalidSpillView(slot, float()))
            );
            let mut view = draft.spill_view(slot, bits()).unwrap();
            match corrupt {
                0 => draft.spill_slots[0].bytes = 4,
                1 => draft.spill_slots[0].alignment = 4,
                2 => draft.spill_slots[0].admitted_views.push(bits()),
                3 => draft.spill_slots[0].contributors.clear(),
                4 => view = Location::Spill(SpillSlotViewId { slot, view: 99 }),
                5 => {}
                _ => unreachable!(),
            }
            draft.transfer(
                point,
                Transfer {
                    value: TransferValue::Selected(value.id()),
                    source: Location::Resource(target.ints[0]),
                    destination: view,
                    source_representation: bits(),
                    destination_representation: if corrupt == 5 { float() } else { bits() },
                    kind: TransferKind::Copy,
                    scratch: vec![],
                },
            );
            assert!(
                check_placement(draft, target).is_err(),
                "corruption {corrupt}"
            );
        }

        let mut draft = PlacementDraft::new(&selected);
        operand(&mut draft, entry, 0, 0, target.ints[0]);
        let slot = draft.spill_slot(vec![bits()], vec![value.id()]);
        draft.transfer(
            TransferPoint::Entry,
            Transfer {
                value: TransferValue::Preserved(target.ints[0]),
                source: Location::Resource(target.ints[0]),
                destination: draft.spill_view(slot, bits()).unwrap(),
                source_representation: bits(),
                destination_representation: bits(),
                kind: TransferKind::Copy,
                scratch: vec![],
            },
        );
        assert!(matches!(
            check_placement(draft, target)
                .err()
                .unwrap()
                .structure
                .as_deref(),
            Some(PlacementError::InvalidTransfer(TransferPoint::Entry, 0))
        ));
    });
}

#[test]
fn simultaneous_definitions_cannot_alias_typed_views_of_one_slot() {
    fixture(false, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let integer = builder.value(bits(), None).unwrap();
        let floating = builder.value(float(), None).unwrap();
        builder
            .append(
                entry,
                Node::new(
                    Op::MemoryPair(val(integer, bits()), val(floating, float())),
                    target,
                ),
            )
            .unwrap();
        builder
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).unwrap();
        let mut draft = PlacementDraft::new(&selected);
        let slot = draft.spill_slot(vec![bits(), float()], vec![integer.id(), floating.id()]);
        for (operand, representation) in [(0, bits()), (1, float())] {
            draft
                .assign(
                    Assignment::Operand {
                        site: Site::Instruction {
                            block: entry.id(),
                            ordinal: 0,
                        },
                        slot: operand,
                    },
                    draft.spill_view(slot, representation).unwrap(),
                )
                .unwrap();
        }
        reject(check_placement(draft, target), CheckReason::Overlap);
    });
}

#[test]
fn frame_allocates_one_region_for_all_views_and_keeps_product_identity() {
    fixture(false, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let value = builder.value(bits(), None).unwrap();
        builder
            .append(entry, Node::new(Op::Constant(val(value, bits())), target))
            .unwrap();
        builder
            .append(entry, Node::new(Op::Read(val(value, bits())), target))
            .unwrap();
        builder
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).unwrap();
        let make = || {
            let mut draft = PlacementDraft::new(&selected);
            operand(&mut draft, entry, 0, 0, target.ints[0]);
            operand(&mut draft, entry, 1, 0, target.ints[0]);
            let slot = draft.spill_slot(
                vec![integer(8), integer(16), integer(32), bits(), float()],
                vec![value.id()],
            );
            let view = draft.spill_view(slot, bits()).unwrap();
            draft.transfer(
                TransferPoint::After(Site::Instruction {
                    block: entry.id(),
                    ordinal: 0,
                }),
                copy(value.id(), bits(), Location::Resource(target.ints[0]), view),
            );
            draft.transfer(
                TransferPoint::Before(Site::Instruction {
                    block: entry.id(),
                    ordinal: 1,
                }),
                copy(value.id(), bits(), view, Location::Resource(target.ints[0])),
            );
            (check_placement(draft, target).unwrap(), slot, view)
        };
        let (checked, slot, view) = make();
        let frame = plan_frame(&checked, sysv_policy()).unwrap();
        let region = frame.spill_slot(slot).unwrap();
        assert_eq!((region.bytes, region.alignment), (8, 8));
        assert_eq!(frame.location(view).unwrap().unwrap(), region);
        for representation in [integer(8), integer(16), integer(32), bits(), float()] {
            let view = checked
                .spill_slots()
                .next()
                .and_then(|(id, _)| {
                    let index = checked
                        .spill_slot(id)
                        .unwrap()
                        .admitted_views
                        .iter()
                        .position(|&candidate| candidate == representation)?;
                    Some(Location::Spill(SpillSlotViewId {
                        slot: id,
                        view: index,
                    }))
                })
                .unwrap();
            let typed = frame.location(view).unwrap().unwrap();
            assert_eq!(typed.offset, region.offset);
            assert_eq!(typed.bytes, usize::from(representation.bits()).div_ceil(8));
        }
        assert_eq!(frame.bytes(), 16);

        let (other, _, _) = make();
        assert_eq!(
            frame.require_placement(&other),
            Err(FrameError::WrongPlacement)
        );

        let mut first = String::new();
        let mut second = String::new();
        frame.dump_presentation(&mut first, false).unwrap();
        frame.dump_presentation(&mut second, false).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.matches("spill-slot 0 ").count(), 1);
        assert!(first.contains("region=Some(Region"));
    });
}

#[test]
fn spill_identity_cannot_impersonate_abi_or_semantic_object_storage() {
    use crate::backend::plan::{LayoutDisposition, LayoutFact};

    fixture(false, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let object = builder
            .object(
                LayoutFact {
                    size: 8,
                    alignment: 8,
                    disposition: LayoutDisposition::Addressable,
                },
                ObjectRole::Semantic,
                None,
            )
            .unwrap();
        let value = builder.value(bits(), None).unwrap();
        builder
            .append(entry, Node::new(Op::Constant(val(value, bits())), target))
            .unwrap();
        builder
            .append(entry, Node::new(Op::AbiUse(val(value, bits())), target))
            .unwrap();
        builder
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).unwrap();
        let mut draft = PlacementDraft::new(&selected);
        operand(&mut draft, entry, 0, 0, target.ints[0]);
        let slot = draft.spill_slot(vec![bits()], vec![value.id()]);
        draft
            .assign(
                Assignment::Operand {
                    site: Site::Instruction {
                        block: entry.id(),
                        ordinal: 1,
                    },
                    slot: 0,
                },
                draft.spill_view(slot, bits()).unwrap(),
            )
            .unwrap();
        reject(check_placement(draft, target), CheckReason::Constraint);

        let mut ordinary = PlacementDraft::new(&selected);
        operand(&mut ordinary, entry, 0, 0, target.ints[0]);
        let signature = context
            .binding(crate::backend::plan::test_fixtures::source(0))
            .unwrap()
            .signature_id();
        let abi = Location::Abi {
            signature,
            area: AbiArea::Outgoing,
            index: 0,
        };
        ordinary
            .assign(
                Assignment::Operand {
                    site: Site::Instruction {
                        block: entry.id(),
                        ordinal: 1,
                    },
                    slot: 0,
                },
                abi,
            )
            .unwrap();
        ordinary.transfer(
            TransferPoint::Before(Site::Instruction {
                block: entry.id(),
                ordinal: 1,
            }),
            copy(value.id(), bits(), Location::Resource(target.ints[0]), abi),
        );
        let ordinary = check_placement(ordinary, target).unwrap();
        let frame = plan_frame(&ordinary, sysv_policy()).unwrap();
        assert!(frame.object(object.id()).is_some());
        assert_eq!(ordinary.spill_slots().count(), 0);
    });
}

#[test]
fn replacing_a_slot_token_invalidates_an_earlier_contributor() {
    fixture(false, |context, lower, target| {
        let (mut builder, entry) = begin(context, lower);
        let first = builder.value(bits(), None).unwrap();
        let second = builder.value(bits(), None).unwrap();
        builder
            .append(entry, Node::new(Op::Constant(val(first, bits())), target))
            .unwrap();
        builder
            .append(entry, Node::new(Op::Constant(val(second, bits())), target))
            .unwrap();
        builder
            .append(entry, Node::new(Op::Read(val(first, bits())), target))
            .unwrap();
        builder
            .terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(builder.finish(), target).unwrap();
        let mut draft = PlacementDraft::new(&selected);
        operand(&mut draft, entry, 0, 0, target.ints[0]);
        operand(&mut draft, entry, 1, 0, target.ints[1]);
        operand(&mut draft, entry, 2, 0, target.ints[0]);
        let slot = draft.spill_slot(vec![bits()], vec![first.id(), second.id()]);
        let view = draft.spill_view(slot, bits()).unwrap();
        draft.transfer(
            TransferPoint::After(Site::Instruction {
                block: entry.id(),
                ordinal: 0,
            }),
            copy(first.id(), bits(), Location::Resource(target.ints[0]), view),
        );
        draft.transfer(
            TransferPoint::After(Site::Instruction {
                block: entry.id(),
                ordinal: 1,
            }),
            copy(
                second.id(),
                bits(),
                Location::Resource(target.ints[1]),
                view,
            ),
        );
        draft.transfer(
            TransferPoint::Before(Site::Instruction {
                block: entry.id(),
                ordinal: 2,
            }),
            copy(first.id(), bits(), view, Location::Resource(target.ints[0])),
        );
        reject(check_placement(draft, target), CheckReason::MissingValue);
    });
}
