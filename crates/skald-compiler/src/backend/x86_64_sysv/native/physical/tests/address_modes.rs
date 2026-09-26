use super::super::verify::Reason;
use super::*;
use crate::backend::{
    frame::{AddressRecipe, Base},
    placement::Site,
    plan::{LayoutDisposition, LayoutFact, ReturnShape, ScalarType},
    selected::{self, SelectedFact},
    x86_64_sysv::native::{
        check_native_physical, place_native_allocation, plan_native_frame, realize_native,
        selected::{
            for_test_sources, object_mode_draft, AddressMode, FixtureObject, FixtureSpec,
            FixtureValue, Opcode, Verifier,
        },
        Gpr,
    },
};
use std::collections::BTreeMap;

fn for_object_mode(
    source: &str,
    expected_return: ReturnShape,
    spec: FixtureSpec,
    mut check: impl for<'a, 'f, 's, 'p> FnMut(&PhysicalDraft<'a, 'f, 's, 'p>),
) {
    let mut matched = 0;
    for_test_sources(source, |context, lower| {
        let owner = lower.receipt().owner();
        if owner.signature().unwrap().returns != expected_return
            || !owner.signature().unwrap().inputs.is_empty()
        {
            return;
        }
        let verifier = Verifier::new(owner.context().profile()).unwrap();
        let selected =
            selected::verify_selected(object_mode_draft(context, lower, spec), &verifier).unwrap();
        let placement = place_native_allocation(&selected).unwrap();
        let frame = plan_native_frame(&placement).unwrap();
        let physical = realize_native(&selected, &placement, &frame).unwrap();
        check_native_physical(physical.clone(), &selected, &placement, &frame).unwrap();
        check(&physical);
        matched += 1;
    });
    assert_eq!(matched, 1, "fixture must select exactly one callable");
}

fn object_sites(body: &PhysicalDraft<'_, '_, '_, '_>) -> BTreeMap<Site, (bool, u16, FixtureValue)> {
    let mut sites = BTreeMap::new();
    body.frame
        .checked_placement()
        .selected()
        .visit(|fact| {
            if let SelectedFact::Instruction {
                block,
                ordinal,
                payload,
            } = fact
            {
                let site = Site::Instruction { block, ordinal };
                match payload.opcode() {
                    Opcode::Load {
                        address: AddressMode::Object { .. },
                        bytes,
                        out,
                        ..
                    } => {
                        let value = match (out.representation.bits(), out.representation.bank()) {
                            (8, selected::BankKind::Integer) => FixtureValue::U8,
                            (64, selected::BankKind::Float) => FixtureValue::F64,
                            (64, selected::BankKind::Integer) => FixtureValue::I64,
                            other => panic!("unexpected fixture representation {other:?}"),
                        };
                        sites.insert(site, (true, (*bytes * 8) as u16, value));
                    }
                    Opcode::Store {
                        address: AddressMode::Object { .. },
                        bytes,
                        value,
                        ..
                    } => {
                        let value = match (value.representation.bits(), value.representation.bank())
                        {
                            (8, selected::BankKind::Integer) => FixtureValue::U8,
                            (64, selected::BankKind::Float) => FixtureValue::F64,
                            (64, selected::BankKind::Integer) => FixtureValue::I64,
                            other => panic!("unexpected fixture representation {other:?}"),
                        };
                        sites.insert(site, (false, (*bytes * 8) as u16, value));
                    }
                    _ => {}
                }
            }
            Ok::<_, std::convert::Infallible>(())
        })
        .unwrap();
    assert_eq!(sites.len(), 2);
    sites
}

fn selected_group<'a>(body: &'a PhysicalDraft<'_, '_, '_, '_>, site: Site) -> &'a Group {
    body.blocks
        .iter()
        .flat_map(|block| &block.groups)
        .find(|group| group.origin == Origin::Selected(site))
        .expect("selected physical group")
}

fn selected_group_mut<'a>(
    body: &'a mut PhysicalDraft<'_, '_, '_, '_>,
    site: Site,
) -> &'a mut Group {
    body.blocks
        .iter_mut()
        .flat_map(|block| &mut block.groups)
        .find(|group| group.origin == Origin::Selected(site))
        .expect("selected physical group")
}

fn expected_memory(body: &PhysicalDraft<'_, '_, '_, '_>, site: Site) -> Operand {
    let access = body.frame.frame_access(site, 0).unwrap();
    assert_eq!(access.recipe, AddressRecipe::Direct);
    Operand::Memory {
        base: match access.region.base {
            Base::Frame => Gpr::Rbp,
            Base::Stack => Gpr::Rsp,
        },
        displacement: i32::try_from(access.region.offset).unwrap(),
    }
}

fn rejection(
    body: &PhysicalDraft<'_, '_, '_, '_>,
    mutate: impl FnOnce(&mut PhysicalDraft<'_, '_, '_, '_>),
) -> Reason {
    let mut bad = body.clone();
    mutate(&mut bad);
    let frame = body.frame;
    let placement = frame.checked_placement();
    check_native_physical(bad, placement.selected(), placement, frame)
        .err()
        .expect("forged object-mode draft was published")
        .reason
}

fn assert_direct_object_moves(
    body: &PhysicalDraft<'_, '_, '_, '_>,
    expected_base: Base,
    expected_displacement: i32,
) {
    for (site, (load, bits, value)) in object_sites(body) {
        let access = body.frame.frame_access(site, 0).unwrap();
        assert_eq!(access.region.base, expected_base);
        assert_eq!(access.region.offset, i64::from(expected_displacement));
        assert_eq!(body.frame.frame_access(site, 1), None);

        let group = selected_group(body, site);
        assert_eq!(group.instructions.len(), 1);
        let Instruction::Move {
            kind,
            bits: actual_bits,
            source,
            destination,
        } = group.instructions[0]
        else {
            panic!("object access must realize as one move");
        };
        assert_eq!(actual_bits, bits);
        assert_eq!(
            kind,
            if matches!(value, FixtureValue::F64) {
                MoveKind::Float
            } else {
                MoveKind::Integer
            }
        );
        let memory = expected_memory(body, site);
        if load {
            assert_eq!(source, memory);
            assert!(matches!(destination, Operand::Register(_)));
        } else {
            assert!(matches!(source, Operand::Register(_)));
            assert_eq!(destination, memory);
        }
        assert!(!group
            .instructions
            .iter()
            .any(|instruction| matches!(instruction, Instruction::Lea { .. })));
    }

    let placement = body.frame.checked_placement();
    let verified =
        check_native_physical(body.clone(), placement.selected(), placement, body.frame).unwrap();
    let mut dump = String::new();
    verified.inspect(&mut dump).unwrap();
    let base = match expected_base {
        Base::Frame => "rbp",
        Base::Stack => "rsp",
    };
    assert!(dump.contains(&format!("[{base}")), "{dump}");
    super::assemble(&verified);
}

#[test]
fn direct_object_modes_cover_integer_float_byte_boolean_and_frame_offsets() {
    let cases = [
        (
            "fn main()->i64{var first:i64=0;var second:i64=1;return first+second;}",
            ReturnShape::Scalar(ScalarType::I64),
            FixtureValue::I64,
        ),
        (
            concat!(
                "fn value()->u8{var first:u8=0u8;var second:u8=1u8;return first;}",
                "fn main()->i64{return 0;}",
            ),
            ReturnShape::Scalar(ScalarType::U8),
            FixtureValue::U8,
        ),
        (
            concat!(
                "fn value()->bool{var first:bool=false;var second:bool=true;return first;}",
                "fn main()->i64{return 0;}",
            ),
            ReturnShape::Scalar(ScalarType::Bool),
            FixtureValue::Bool,
        ),
        (
            concat!(
                "fn value()->f64{var first:f64=0.0;var second:f64=1.0;return first;}",
                "fn main()->i64{return 0;}",
            ),
            ReturnShape::Scalar(ScalarType::F64),
            FixtureValue::F64,
        ),
    ];
    for (source, returns, value) in cases {
        for_object_mode(source, returns, FixtureSpec::value(value), |body| {
            let first_site = *object_sites(body).keys().next().unwrap();
            let displacement = expected_memory(body, first_site);
            let Operand::Memory { displacement, .. } = displacement else {
                unreachable!()
            };
            assert!(displacement < 0);
            assert_direct_object_moves(body, Base::Frame, displacement);
        });
    }
}

#[test]
fn outgoing_object_modes_cover_zero_and_positive_stack_offsets() {
    let source = concat!(
        "fn sink(a:i64,b:i64,c:i64,d:i64,e:i64,f:i64,g:i64,h:i64,i:i64)->i64{return i;}",
        "fn main()->i64{var first:i64=0;var second:i64=1;return first+second;}",
    );
    for displacement in [0, 8] {
        for_object_mode(
            source,
            ReturnShape::Scalar(ScalarType::I64),
            FixtureSpec {
                displacement,
                object: FixtureObject::Outgoing,
                ..FixtureSpec::VALID
            },
            |body| {
                assert_direct_object_moves(body, Base::Stack, displacement as i32);
            },
        );
    }
}

#[test]
fn direct_object_modes_accept_a_near_signed_displacement_boundary() {
    let layout_bytes = i32::MAX as usize - 95;
    for_object_mode(
        "fn main()->i64{var first:i64=0;var second:i64=1;return first+second;}",
        ReturnShape::Scalar(ScalarType::I64),
        FixtureSpec {
            object_layout: Some(LayoutFact {
                size: layout_bytes,
                alignment: 8,
                disposition: LayoutDisposition::Addressable,
            }),
            ..FixtureSpec::VALID
        },
        |body| {
            let site = *object_sites(body).keys().next().unwrap();
            let Operand::Memory { displacement, .. } = expected_memory(body, site) else {
                unreachable!()
            };
            assert!(displacement < i32::MIN + 128);
            for site in object_sites(body).keys().copied() {
                assert_eq!(selected_group(body, site).instructions.len(), 1);
            }
        },
    );
}

#[test]
fn independent_verification_rejects_every_object_memory_recipe_field() {
    for_object_mode(
        "fn main()->i64{var first:i64=0;var second:i64=1;return first+second;}",
        ReturnShape::Scalar(ScalarType::I64),
        FixtureSpec::VALID,
        |body| {
            let sites = object_sites(body);
            let load = sites
                .iter()
                .find_map(|(&site, &(load, _, _))| load.then_some(site))
                .unwrap();
            let store = sites
                .iter()
                .find_map(|(&site, &(load, _, _))| (!load).then_some(site))
                .unwrap();

            for corrupt in [
                0usize, // base
                1,      // displacement
                2,      // width
                3,      // move kind
                4,      // direction
            ] {
                assert!(matches!(
                    rejection(body, |bad| {
                        let instruction = &mut selected_group_mut(bad, load).instructions[0];
                        let Instruction::Move {
                            kind,
                            bits,
                            source,
                            destination,
                        } = instruction
                        else {
                            unreachable!()
                        };
                        match corrupt {
                            0 => {
                                let Operand::Memory { base, .. } = source else {
                                    unreachable!()
                                };
                                *base = if *base == Gpr::Rbp {
                                    Gpr::Rsp
                                } else {
                                    Gpr::Rbp
                                };
                            }
                            1 => {
                                let Operand::Memory { displacement, .. } = source else {
                                    unreachable!()
                                };
                                *displacement = displacement.checked_add(1).unwrap();
                            }
                            2 => *bits = 32,
                            3 => *kind = MoveKind::Float,
                            4 => std::mem::swap(source, destination),
                            _ => unreachable!(),
                        }
                    }),
                    Reason::Recipe | Reason::Encoding
                ));
            }

            assert_eq!(
                rejection(body, |bad| {
                    let Instruction::Move { source, .. } =
                        &mut selected_group_mut(bad, load).instructions[0]
                    else {
                        unreachable!()
                    };
                    *source = Operand::Memory {
                        base: Gpr::Rax,
                        displacement: 0,
                    };
                }),
                Reason::Recipe
            );

            assert_eq!(
                rejection(body, |bad| {
                    selected_group_mut(bad, store).instructions.clear();
                }),
                Reason::Recipe
            );
            assert_eq!(
                rejection(body, |bad| {
                    let instruction = selected_group(bad, store).instructions[0].clone();
                    selected_group_mut(bad, store)
                        .instructions
                        .push(instruction);
                }),
                Reason::Recipe
            );
            assert_eq!(
                rejection(body, |bad| {
                    selected_group_mut(bad, load).origin = Origin::Prologue;
                }),
                Reason::Topology
            );
        },
    );
}

#[test]
fn object_mode_physical_publication_rejects_stale_selected_and_frame_receipts() {
    let mut checked = false;
    for_test_sources(
        "fn main()->i64{var first:i64=0;var second:i64=1;return first+second;}",
        |context, lower| {
            let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
            let first = selected::verify_selected(
                object_mode_draft(context, lower, FixtureSpec::VALID),
                &verifier,
            )
            .unwrap();
            let replacement = selected::verify_selected(
                object_mode_draft(context, lower, FixtureSpec::VALID),
                &verifier,
            )
            .unwrap();
            let first_placement = place_native_allocation(&first).unwrap();
            let first_frame = plan_native_frame(&first_placement).unwrap();
            let physical = realize_native(&first, &first_placement, &first_frame).unwrap();
            let replacement_placement = place_native_allocation(&replacement).unwrap();
            let replacement_frame = plan_native_frame(&replacement_placement).unwrap();

            assert_eq!(
                check_native_physical(
                    physical.clone(),
                    &replacement,
                    &first_placement,
                    &first_frame,
                )
                .err()
                .unwrap()
                .reason,
                Reason::Provenance
            );
            assert_eq!(
                check_native_physical(
                    physical,
                    &first,
                    &replacement_placement,
                    &replacement_frame,
                )
                .err()
                .unwrap()
                .reason,
                Reason::Provenance
            );
            checked = true;
        },
    );
    assert!(checked);
}
