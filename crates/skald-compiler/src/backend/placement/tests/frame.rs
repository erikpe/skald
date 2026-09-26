//! Checked manual placement exercises portable frame policy and declared recipes.
use super::fixtures::*;
use crate::backend::{
    frame::*,
    placement::*,
    plan::{LayoutDisposition, LayoutFact},
    selected::*,
};

#[test]
fn abi_object_publication_rejects_forged_extent_and_alignment() {
    fixture(true, |context, lower, target| {
        for (size, alignment) in [(16, 16), (32, 8)] {
            let (mut b, entry) = begin(context, lower);
            let signature = context
                .binding(crate::backend::plan::test_fixtures::source(0))
                .unwrap()
                .signature_id();
            b.object(
                LayoutFact {
                    size,
                    alignment,
                    disposition: LayoutDisposition::Addressable,
                },
                ObjectRole::Abi {
                    signature,
                    area: AbiArea::Outgoing,
                },
                None,
            )
            .unwrap();
            b.terminate(entry, Node::new(Op::Return, target), &[])
                .unwrap();
            assert!(verify_selected(b.finish(), target).is_err());
        }
    });
}

#[test]
fn narrow_displacements_materialize_only_with_existing_bounded_address_scratch() {
    fixture(true, |context, lower, target| {
        let (mut b, entry) = begin(context, lower);
        let object = b
            .object(
                LayoutFact {
                    size: 80,
                    alignment: 16,
                    disposition: LayoutDisposition::Addressable,
                },
                ObjectRole::Semantic,
                None,
            )
            .unwrap();
        let v = b.value(bits(), None).unwrap();
        let mut node = Node::new(Op::Scratch(val(v, bits())), target);
        node.objects.push(object.id());
        node.frame_accesses.push(FrameAccess {
            object: object.id(),
            displacement: 0,
            kind: FrameAccessKind::Address,
        });
        b.append(entry, node).unwrap();
        b.terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(b.finish(), target).unwrap();
        let mut draft = PlacementDraft::new(&selected);
        operand(&mut draft, entry, 0, 0, target.ints[0]);
        let site = Site::Instruction {
            block: entry.id(),
            ordinal: 0,
        };
        for (slot, view) in [target.ints[1], target.ints[2]].into_iter().enumerate() {
            draft
                .assign(
                    Assignment::Scratch {
                        site,
                        group: 0,
                        slot,
                    },
                    Location::Resource(view),
                )
                .unwrap();
        }
        let checked = check_placement(draft, target).unwrap();
        let policy = FramePolicy {
            alignment: 16,
            entry_remainder: 0,
            header_bytes: 16,
            incoming_base: 16,
            return_address: ReturnAddress::Link {
                view: target.link,
                offset: 8,
                bytes: 8,
            },
            max_frame: 4096,
            direct_min: -32,
            direct_max: 31,
            materialization: Some((-4096, 4095, 2)),
            address_scratch_group: 0,
        };
        let frame = plan_frame(&checked, policy).unwrap();
        assert_eq!(frame.bytes(), 80);
        assert!(
            matches!(frame.policy().return_address, ReturnAddress::Link { view, .. } if view == target.link)
        );
        assert_eq!(frame.object(object.id()).unwrap().offset, -80);
        assert_eq!(frame.object(object.id()).unwrap().base, Base::Frame);
        let region: Region = frame.object(object.id()).unwrap();
        assert_eq!(region.alignment, 16);
        let access = frame.frame_access(site, 0).unwrap();
        assert_eq!(access.symbolic.object, object.id());
        assert_eq!(access.region.base, region.base);
        assert_eq!(access.region.offset, region.offset);
        assert_eq!(access.region.bytes, 1);
        assert_eq!(
            access.recipe,
            AddressRecipe::Materialized {
                scratch: target.ints[1],
                steps: 2
            }
        );
        assert_eq!(frame.require_placement(&checked), Ok(()));
        let mut other = PlacementDraft::new(&selected);
        operand(&mut other, entry, 0, 0, target.ints[0]);
        for (slot, view) in [target.ints[1], target.ints[2]].into_iter().enumerate() {
            other
                .assign(
                    Assignment::Scratch {
                        site,
                        group: 0,
                        slot,
                    },
                    Location::Resource(view),
                )
                .unwrap();
        }
        let other = check_placement(other, target).unwrap();
        assert_eq!(
            frame.require_placement(&other),
            Err(FrameError::WrongPlacement)
        );
        assert_eq!(
            plan_frame(
                &checked,
                FramePolicy {
                    address_scratch_group: 99,
                    ..policy
                }
            )
            .err(),
            Some(FrameError::UndeclaredAddressScratch(site))
        );
        assert_eq!(
            plan_frame(
                &checked,
                FramePolicy {
                    return_address: ReturnAddress::Link {
                        view: target.link,
                        offset: 24,
                        bytes: 8
                    },
                    ..policy
                }
            )
            .err(),
            Some(FrameError::InvalidPolicy)
        );
        for invalid in [
            FramePolicy {
                incoming_base: 8,
                ..policy
            },
            FramePolicy {
                return_address: ReturnAddress::Link {
                    view: target.link,
                    offset: 0,
                    bytes: 8,
                },
                ..policy
            },
            FramePolicy {
                return_address: ReturnAddress::Link {
                    view: target.low,
                    offset: 8,
                    bytes: 8,
                },
                ..policy
            },
        ] {
            assert_eq!(
                plan_frame(&checked, invalid).err(),
                Some(FrameError::InvalidPolicy)
            );
        }
        assert_eq!(
            plan_frame(
                &checked,
                FramePolicy {
                    materialization: None,
                    address_scratch_group: 0,
                    ..policy
                }
            )
            .err(),
            Some(FrameError::UnsupportedDisplacement(-80))
        );
        assert_eq!(
            plan_frame(
                &checked,
                FramePolicy {
                    materialization: Some((-64, 63, 2)),
                    ..policy
                }
            )
            .err(),
            Some(FrameError::UnsupportedDisplacement(-80))
        );
        assert_eq!(
            plan_frame(
                &checked,
                FramePolicy {
                    materialization: Some((-4096, 4095, 3)),
                    ..policy
                }
            )
            .err(),
            Some(FrameError::UndeclaredAddressScratch(site))
        );
        assert_eq!(
            plan_frame(
                &checked,
                FramePolicy {
                    max_frame: 64,
                    ..policy
                }
            )
            .err(),
            Some(FrameError::UnsupportedSize(80))
        );
    });
}

#[test]
fn portable_abi_objects_overlay_fixed_areas_and_partial_width_saves_stay_separate() {
    fixture(true, |context, lower, target| {
        let (mut b, entry) = begin(context, lower);
        let signature = context
            .binding(crate::backend::plan::test_fixtures::source(0))
            .unwrap()
            .signature_id();
        let outgoing = b
            .object(
                LayoutFact {
                    size: 32,
                    alignment: 16,
                    disposition: LayoutDisposition::Addressable,
                },
                ObjectRole::Abi {
                    signature,
                    area: AbiArea::Outgoing,
                },
                None,
            )
            .unwrap();
        let result = b
            .object(
                LayoutFact {
                    size: 16,
                    alignment: 16,
                    disposition: LayoutDisposition::Addressable,
                },
                ObjectRole::Abi {
                    signature,
                    area: AbiArea::Results,
                },
                None,
            )
            .unwrap();
        let floating = b.value(float(), None).unwrap();
        b.append(
            entry,
            Node::new(Op::Constant(val(floating, float())), target),
        )
        .unwrap();
        let call_signature = context
            .binding(crate::backend::plan::test_fixtures::source(1))
            .unwrap()
            .signature_id();
        b.append(
            entry,
            Node::new(
                Op::Call {
                    target: None,
                    signature: call_signature,
                },
                target,
            ),
        )
        .unwrap();
        b.terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();
        let selected = verify_selected(b.finish(), target).unwrap();
        let mut draft = PlacementDraft::new(&selected);
        operand(&mut draft, entry, 0, 0, target.floats[0]);
        let draft = finalize_preservation(draft, target).unwrap();
        let checked = check_placement(draft, target).unwrap();
        let frame = plan_frame(
            &checked,
            FramePolicy {
                alignment: 16,
                entry_remainder: 0,
                header_bytes: 16,
                incoming_base: 16,
                return_address: ReturnAddress::Link {
                    view: target.link,
                    offset: 8,
                    bytes: 8,
                },
                max_frame: 4096,
                direct_min: -4096,
                direct_max: 4095,
                materialization: None,
                address_scratch_group: 0,
            },
        )
        .unwrap();
        assert_eq!(frame.outgoing_bytes(), 32);
        assert_eq!(frame.object(outgoing.id()).unwrap().base, Base::Stack);
        assert_eq!(frame.object(result.id()).unwrap().offset, 32);
        // Two exact 64-bit saves include a partial SIMD view.
        assert_eq!(frame.bytes(), 64);
        assert_eq!(checked.storage().len(), 2);
        for storage in checked.storage() {
            assert_eq!(storage.bytes, 8);
        }
        for point in checked.transfer_points() {
            for transfer in checked.transfers(point) {
                if let Location::Storage(id) = transfer.source {
                    let region = frame.storage(id).unwrap();
                    assert_eq!(region.base, Base::Frame);
                    assert_eq!(region.bytes, 8);
                }
            }
        }
    });
}

#[test]
fn symbolic_frame_accesses_validate_object_bounds_alignment_effects_and_uniqueness() {
    use crate::backend::effects::{Effect, Effects, MemoryRegion};

    #[derive(Clone, Copy)]
    enum Corruption {
        MissingReference,
        Duplicate,
        AddressOutOfBounds,
        ExtentOutOfBounds,
        ExtentOverflow,
        InvalidAlignment,
        MissingEffect,
    }

    fixture(true, |context, lower, target| {
        for corruption in [
            Corruption::MissingReference,
            Corruption::Duplicate,
            Corruption::AddressOutOfBounds,
            Corruption::ExtentOutOfBounds,
            Corruption::ExtentOverflow,
            Corruption::InvalidAlignment,
            Corruption::MissingEffect,
        ] {
            let (mut b, entry) = begin(context, lower);
            let object = b
                .object(
                    LayoutFact {
                        size: 16,
                        alignment: 8,
                        disposition: LayoutDisposition::Addressable,
                    },
                    ObjectRole::Semantic,
                    None,
                )
                .unwrap();
            let out = b.value(bits(), None).unwrap();
            let mut node = Node::new(Op::Constant(val(out, bits())), target);
            if !matches!(corruption, Corruption::MissingReference) {
                node.objects.push(object.id());
            }
            node.frame_accesses.push(match corruption {
                Corruption::AddressOutOfBounds => FrameAccess {
                    object: object.id(),
                    displacement: 17,
                    kind: FrameAccessKind::Address,
                },
                Corruption::ExtentOutOfBounds => FrameAccess {
                    object: object.id(),
                    displacement: 12,
                    kind: FrameAccessKind::Memory {
                        bytes: 8,
                        alignment: 4,
                    },
                },
                Corruption::ExtentOverflow => FrameAccess {
                    object: object.id(),
                    displacement: usize::MAX,
                    kind: FrameAccessKind::Memory {
                        bytes: 8,
                        alignment: 1,
                    },
                },
                Corruption::InvalidAlignment => FrameAccess {
                    object: object.id(),
                    displacement: 0,
                    kind: FrameAccessKind::Memory {
                        bytes: 8,
                        alignment: 3,
                    },
                },
                Corruption::MissingEffect => FrameAccess {
                    object: object.id(),
                    displacement: 0,
                    kind: FrameAccessKind::Memory {
                        bytes: 8,
                        alignment: 8,
                    },
                },
                _ => FrameAccess {
                    object: object.id(),
                    displacement: 0,
                    kind: FrameAccessKind::Address,
                },
            });
            if matches!(corruption, Corruption::Duplicate) {
                node.frame_accesses.push(node.frame_accesses[0]);
            }
            if matches!(
                corruption,
                Corruption::ExtentOutOfBounds
                    | Corruption::ExtentOverflow
                    | Corruption::InvalidAlignment
            ) {
                node.effects = Effects::new([Effect::Read(MemoryRegion::Object(object.id()))]);
            }
            b.append(entry, node).unwrap();
            b.terminate(entry, Node::new(Op::Return, target), &[])
                .unwrap();
            let failures = verify_selected(b.finish(), target)
                .err()
                .expect("must reject");
            assert!(failures
                .iter()
                .any(|failure| failure.reason == SelectedReason::FrameAccess));
        }
    });
}

#[test]
fn frame_access_slots_distinguish_same_object_accesses_and_skip_plain_references() {
    use crate::backend::effects::{Effect, Effects, MemoryRegion};

    fixture(true, |context, lower, target| {
        let (mut b, entry) = begin(context, lower);
        let object = b
            .object(
                LayoutFact {
                    size: 24,
                    alignment: 8,
                    disposition: LayoutDisposition::Addressable,
                },
                ObjectRole::Semantic,
                None,
            )
            .unwrap();
        let first = b.value(bits(), None).unwrap();
        let mut accesses = Node::new(Op::Constant(val(first, bits())), target);
        accesses.objects.push(object.id());
        accesses.effects = Effects::new([Effect::Read(MemoryRegion::Object(object.id()))]);
        accesses.frame_accesses.extend([
            FrameAccess {
                object: object.id(),
                displacement: 0,
                kind: FrameAccessKind::Memory {
                    bytes: 8,
                    alignment: 8,
                },
            },
            FrameAccess {
                object: object.id(),
                displacement: 8,
                kind: FrameAccessKind::Memory {
                    bytes: 8,
                    alignment: 8,
                },
            },
        ]);
        b.append(entry, accesses).unwrap();

        let second = b.value(bits(), None).unwrap();
        let mut reference_only = Node::new(Op::Constant(val(second, bits())), target);
        reference_only.objects.push(object.id());
        reference_only.effects = Effects::new([Effect::Read(MemoryRegion::Object(object.id()))]);
        b.append(entry, reference_only).unwrap();
        b.terminate(entry, Node::new(Op::Return, target), &[])
            .unwrap();

        let selected = verify_selected(b.finish(), target).unwrap();
        let mut draft = PlacementDraft::new(&selected);
        operand(&mut draft, entry, 0, 0, target.ints[0]);
        operand(&mut draft, entry, 1, 0, target.ints[1]);
        let placement = check_placement(draft, target).unwrap();
        let frame = plan_frame(
            &placement,
            FramePolicy {
                alignment: 16,
                entry_remainder: 0,
                header_bytes: 16,
                incoming_base: 16,
                return_address: ReturnAddress::Link {
                    view: target.link,
                    offset: 8,
                    bytes: 8,
                },
                max_frame: 4096,
                direct_min: -4096,
                direct_max: 4095,
                materialization: None,
                address_scratch_group: 0,
            },
        )
        .unwrap();
        let site = Site::Instruction {
            block: entry.id(),
            ordinal: 0,
        };
        let first = frame.frame_access(site, 0).unwrap();
        let second = frame.frame_access(site, 1).unwrap();
        assert_eq!(first.symbolic.displacement, 0);
        assert_eq!(second.symbolic.displacement, 8);
        assert_eq!(second.region.offset, first.region.offset + 8);
        assert_eq!(first.region.bytes, 8);
        assert_eq!(second.region.bytes, 8);
        assert_eq!(first.recipe, AddressRecipe::Direct);
        assert_eq!(second.recipe, AddressRecipe::Direct);
        assert!(frame
            .frame_access(
                Site::Instruction {
                    block: entry.id(),
                    ordinal: 1,
                },
                0,
            )
            .is_none());

        let mut dump = String::new();
        frame.dump_presentation(&mut dump, false).unwrap();
        assert!(dump.contains(&format!("access {site:?} slot=0")));
        assert!(dump.contains(&format!("access {site:?} slot=1")));
        assert!(dump.contains("Memory { bytes: 8, alignment: 8 }"));
    });
}
