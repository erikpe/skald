use super::*;
use crate::backend::{
    frame::{plan_frame, AddressRecipe, Base, FrameError},
    placement::{
        Assignment, CheckLocation, PlacementError, Site as PlacementSite, StoragePurpose,
        TransferPoint, TransferValue,
    },
    plan::{LayoutDisposition, LayoutFact},
    selected::{FrameAccessKind, SelectedFact},
    x86_64_sysv::native::{
        check_native_placement, native_frame_policy, place_native_baseline, produce_native_baseline,
    },
};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
struct ObjectModeFacts {
    object: crate::backend::graph::SelectedObjectId,
    store_site: PlacementSite,
    load_site: PlacementSite,
    stored: crate::backend::graph::SelectedValueId,
    loaded: crate::backend::graph::SelectedValueId,
}

fn object_mode_facts(
    body: &selected::VerifiedSelectedCallable<'_, Instruction>,
) -> ObjectModeFacts {
    let mut object = None;
    let mut store = None;
    let mut load = None;
    body.visit(|fact| {
        if let SelectedFact::Instruction {
            block,
            ordinal,
            payload,
        } = fact
        {
            let site = PlacementSite::Instruction { block, ordinal };
            match payload.opcode() {
                Opcode::Store {
                    address: AddressMode::Object { object: id, .. },
                    value,
                    ..
                } => {
                    object = Some(*id);
                    store = Some((site, value.value));
                }
                Opcode::Load {
                    address: AddressMode::Object { object: id, .. },
                    out,
                    ..
                } => {
                    object = Some(*id);
                    load = Some((site, out.value));
                }
                _ => {}
            }
        }
        Ok::<_, std::convert::Infallible>(())
    })
    .unwrap();
    let (store_site, stored) = store.expect("object-mode store");
    let (load_site, loaded) = load.expect("object-mode load");
    ObjectModeFacts {
        object: object.expect("object-mode object"),
        store_site,
        load_site,
        stored,
        loaded,
    }
}

fn displaced_object_mode_body<'p>(
    context: &'p selected::SelectionContext<'p>,
    lower: &lir::VerifiedCallable<'p>,
) -> selected::VerifiedSelectedCallable<'p, Instruction> {
    let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
    selected::verify_selected(
        object_mode_draft(
            context,
            lower,
            FixtureSpec {
                displacement: 8,
                object_layout: Some(LayoutFact {
                    size: 16,
                    alignment: 8,
                    disposition: LayoutDisposition::Addressable,
                }),
                ..FixtureSpec::VALID
            },
        ),
        &verifier,
    )
    .unwrap()
}

#[test]
fn object_modes_place_only_real_value_operands_and_transfers() {
    for_sources(
        "fn main() -> i64 { var first: i64 = 0; var second: i64 = 1; return first + second; }",
        |context, lower| {
            let body = object_mode_body(context, lower);
            let facts = object_mode_facts(&body);
            let placement = place_native_baseline(&body).unwrap();

            assert!(placement
                .assignment(Assignment::Operand {
                    site: facts.store_site,
                    slot: 0,
                })
                .is_some());
            assert!(placement
                .assignment(Assignment::Operand {
                    site: facts.load_site,
                    slot: 0,
                })
                .is_some());
            assert_eq!(
                placement.assignment(Assignment::Operand {
                    site: facts.store_site,
                    slot: 1,
                }),
                None
            );
            assert_eq!(
                placement.assignment(Assignment::Operand {
                    site: facts.load_site,
                    slot: 1,
                }),
                None
            );

            let mut selected_values = BTreeSet::new();
            body.visit(|fact| {
                if let SelectedFact::Value { id, .. } = fact {
                    selected_values.insert(id);
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
            let homes = placement
                .storages()
                .filter_map(|(_, storage)| match storage.purpose {
                    StoragePurpose::Home(value) => Some(value),
                    _ => None,
                })
                .collect::<BTreeSet<_>>();
            assert_eq!(homes, selected_values);
            assert_eq!(homes, BTreeSet::from([facts.stored, facts.loaded]));

            assert!(placement
                .transfers(TransferPoint::Before(facts.store_site))
                .iter()
                .any(|transfer| transfer.value == TransferValue::Selected(facts.stored)));
            assert!(placement
                .transfers(TransferPoint::After(facts.load_site))
                .iter()
                .any(|transfer| transfer.value == TransferValue::Selected(facts.loaded)));

            let mut first = String::new();
            let mut second = String::new();
            placement.dump_presentation(&mut first, false).unwrap();
            placement.dump_presentation(&mut second, false).unwrap();
            assert_eq!(first, second);
        },
    );
}

#[test]
fn independent_placement_check_rejects_an_invented_address_operand() {
    for_sources(
        "fn main() -> i64 { var first: i64 = 0; var second: i64 = 1; return first + second; }",
        |context, lower| {
            let body = object_mode_body(context, lower);
            let facts = object_mode_facts(&body);
            let checked = place_native_baseline(&body).unwrap();
            let location = checked
                .assignment(Assignment::Operand {
                    site: facts.store_site,
                    slot: 0,
                })
                .unwrap();

            let mut draft = produce_native_baseline(&body).unwrap();
            let invented = Assignment::Operand {
                site: facts.store_site,
                slot: 1,
            };
            draft.assign(invented, location).unwrap();
            let failure = check_native_placement(draft).err().unwrap();
            assert_eq!(failure.location, CheckLocation::Assignment(invented));
            assert_eq!(
                failure.structure.as_deref(),
                Some(&PlacementError::UnknownAssignment(invented))
            );
        },
    );
}

#[test]
fn displaced_object_accesses_resolve_exactly_and_require_declared_scratch() {
    for_sources(
        "fn main() -> i64 { var first: i64 = 0; var second: i64 = 1; return first + second; }",
        |context, lower| {
            let body = displaced_object_mode_body(context, lower);
            let facts = object_mode_facts(&body);
            let placement = place_native_baseline(&body).unwrap();
            let frame = super::super::super::super::plan_native_frame(&placement).unwrap();
            let object = frame.object(facts.object).unwrap();

            for site in [facts.store_site, facts.load_site] {
                let access = frame.frame_access(site, 0).unwrap();
                assert_eq!(access.symbolic.object, facts.object);
                assert_eq!(access.symbolic.displacement, 8);
                assert_eq!(
                    access.symbolic.kind,
                    FrameAccessKind::Memory {
                        bytes: 8,
                        alignment: 8,
                    }
                );
                assert_eq!(access.region.base, Base::Frame);
                assert_eq!(access.region.offset, object.offset.checked_add(8).unwrap());
                assert_eq!(access.region.bytes, 8);
                assert_eq!(access.region.alignment, 8);
                assert_eq!(access.recipe, AddressRecipe::Direct);
                assert_eq!(frame.frame_access(site, 1), None);
            }

            let mut first = String::new();
            let mut second = String::new();
            frame.dump_presentation(&mut first, false).unwrap();
            frame.dump_presentation(&mut second, false).unwrap();
            assert_eq!(first, second);
            assert!(first.contains("slot=0"), "{first}");
            assert!(first.contains("displacement: 8"), "{first}");
            assert!(first.contains("base: Frame"), "{first}");
            assert!(first.contains("recipe=Direct"), "{first}");

            let access_offset = frame
                .frame_access(facts.store_site, 0)
                .unwrap()
                .region
                .offset;
            let mut restricted = native_frame_policy();
            restricted.direct_max = access_offset.checked_sub(1).unwrap();
            assert_eq!(
                plan_frame(&placement, restricted).err(),
                Some(FrameError::UnsupportedDisplacement(access_offset))
            );

            restricted.materialization = Some((i32::MIN as i64, i32::MAX as i64, 2));
            assert_eq!(
                plan_frame(&placement, restricted).err(),
                Some(FrameError::UndeclaredAddressScratch(facts.store_site))
            );
        },
    );
}

#[test]
fn object_mode_frame_products_reject_stale_selected_and_placement_identities() {
    for_sources(
        "fn main() -> i64 { var first: i64 = 0; var second: i64 = 1; return first + second; }",
        |context, lower| {
            let first = object_mode_body(context, lower);
            let second = object_mode_body(context, lower);
            let first_placement = place_native_baseline(&first).unwrap();
            let second_placement = place_native_baseline(&second).unwrap();
            assert_eq!(
                first_placement.require_selected(&second),
                Err(PlacementError::WrongSnapshot)
            );

            let frame = super::super::super::super::plan_native_frame(&first_placement).unwrap();
            assert_eq!(
                frame.require_placement(&second_placement),
                Err(FrameError::WrongPlacement)
            );
        },
    );
}

#[test]
fn value_mode_placement_and_frame_presentation_remain_deterministic() {
    for_sources(
        "fn main() -> i64 { var value: i64 = 0; value = 7; return value; }",
        |context, lower| {
            let body = select(context, lower).unwrap();
            let placement = place_native_baseline(&body).unwrap();
            let frame = super::super::super::super::plan_native_frame(&placement).unwrap();

            let mut placement_first = String::new();
            let mut placement_second = String::new();
            placement
                .dump_presentation(&mut placement_first, false)
                .unwrap();
            placement
                .dump_presentation(&mut placement_second, false)
                .unwrap();
            assert_eq!(placement_first, placement_second);

            let mut frame_first = String::new();
            let mut frame_second = String::new();
            frame.dump_presentation(&mut frame_first, false).unwrap();
            frame.dump_presentation(&mut frame_second, false).unwrap();
            assert_eq!(frame_first, frame_second);
        },
    );
}
