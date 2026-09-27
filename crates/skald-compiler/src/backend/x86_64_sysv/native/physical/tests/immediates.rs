//! Synthetic selected immediates must survive allocation, placement, and physical checks.
use super::super::verify::Reason;
use super::*;
use crate::backend::{
    placement::{Assignment, Site},
    selected::{Payload, SelectedFact, VerifiedSelectedCallable},
    x86_64_sysv::native::{
        check_native_physical, check_native_placement, place_native_allocation, plan_native_frame,
        produce_native_allocation_draft, realize_native,
        selected::{Instruction as SelectedInstruction, Opcode},
        Gpr,
    },
};

pub(in crate::backend::x86_64_sysv::native) fn check_immediate_physical(
    selected: &VerifiedSelectedCallable<'_, SelectedInstruction>,
) {
    let placement = place_native_allocation(selected).unwrap();
    let frame = plan_native_frame(&placement).unwrap();
    let draft = realize_native(selected, &placement, &frame).unwrap();
    let checked = check_native_physical(draft.clone(), selected, &placement, &frame).unwrap();
    let mut dump = String::new();
    checked.inspect(&mut dump).unwrap();
    super::assemble(&checked);

    let mut forms = 0;
    let mut first_immediate = None;
    selected
        .visit(|fact| {
            if let SelectedFact::Instruction {
                block,
                ordinal,
                payload,
            } = fact
            {
                let immediate = match payload.opcode() {
                    Opcode::AluImmediate { immediate, .. }
                    | Opcode::IntegerCompareImmediate { immediate, .. } => immediate,
                    _ => return Ok::<_, std::convert::Infallible>(()),
                };
                forms += 1;
                let site = Site::Instruction { block, ordinal };
                first_immediate.get_or_insert(site);
                assert_eq!(payload.describe().operands.len(), 2);
                let left = placement
                    .assignment(Assignment::Operand { site, slot: 0 })
                    .unwrap();
                let output = placement
                    .assignment(Assignment::Operand { site, slot: 1 })
                    .unwrap();
                assert!(placement
                    .assignment(Assignment::Operand { site, slot: 2 })
                    .is_none());
                assert!(placement
                    .assignment(Assignment::Scratch {
                        site,
                        group: 0,
                        slot: 0,
                    })
                    .is_none());
                let group = draft
                    .blocks
                    .iter()
                    .flat_map(|b| &b.groups)
                    .find(|g| g.origin == Origin::Selected(site))
                    .unwrap();
                match payload.opcode() {
                    Opcode::AluImmediate { .. } => {
                        assert_eq!(left, output, "tied arithmetic operands");
                        assert_eq!(group.instructions.len(), 1);
                        assert!(matches!(group.instructions[0], Instruction::Alu {
                            source: Operand::Immediate(bits), ..
                        } if bits == immediate.bits()));
                        assert_eq!(
                            rejection(&draft, selected, &placement, &frame, site, |code| {
                                let Instruction::Alu { source, .. } = &mut code[0] else {
                                    unreachable!()
                                };
                                *source = Operand::Immediate(immediate.bits() ^ 1);
                            }),
                            Reason::Recipe
                        );
                        assert_eq!(
                            rejection(&draft, selected, &placement, &frame, site, |code| {
                                let Instruction::Alu { op, .. } = &mut code[0] else {
                                    unreachable!()
                                };
                                *op = if *op == Alu::Add {
                                    Alu::Subtract
                                } else {
                                    Alu::Add
                                };
                            }),
                            Reason::Recipe
                        );
                        assert_eq!(
                            rejection(&draft, selected, &placement, &frame, site, |code| {
                                let Instruction::Alu { destination, .. } = &mut code[0] else {
                                    unreachable!()
                                };
                                *destination = if *destination == Register::Gpr(Gpr::Rax) {
                                    Register::Gpr(Gpr::Rbx)
                                } else {
                                    Register::Gpr(Gpr::Rax)
                                };
                            }),
                            Reason::Recipe
                        );
                    }
                    Opcode::IntegerCompareImmediate { .. } => {
                        assert_eq!(group.instructions.len(), 2);
                        assert!(matches!(group.instructions[0], Instruction::Compare {
                            right: Operand::Immediate(bits), ..
                        } if bits == immediate.bits()));
                        assert!(matches!(group.instructions[1], Instruction::Set { .. }));
                        assert_eq!(
                            rejection(&draft, selected, &placement, &frame, site, |code| {
                                let Instruction::Compare { right, .. } = &mut code[0] else {
                                    unreachable!()
                                };
                                *right = Operand::Immediate(immediate.bits() ^ 1);
                            }),
                            Reason::Recipe
                        );
                        assert_eq!(
                            rejection(&draft, selected, &placement, &frame, site, |code| {
                                let Instruction::Compare { left, right, .. } = &mut code[0] else {
                                    unreachable!()
                                };
                                std::mem::swap(left, right);
                            }),
                            Reason::Encoding
                        );
                        assert_eq!(
                            rejection(&draft, selected, &placement, &frame, site, |code| {
                                let Instruction::Set { condition, .. } = &mut code[1] else {
                                    unreachable!()
                                };
                                *condition = if *condition == Condition::Equal {
                                    Condition::NotEqual
                                } else {
                                    Condition::Equal
                                };
                            }),
                            Reason::Recipe
                        );
                        assert_eq!(
                            rejection(&draft, selected, &placement, &frame, site, |code| {
                                code.swap(0, 1);
                            }),
                            Reason::Recipe
                        );
                    }
                    _ => unreachable!(),
                }
                assert!(matches!(
                    rejection(&draft, selected, &placement, &frame, site, |code| {
                        let width = match &mut code[0] {
                            Instruction::Alu { bits, .. } | Instruction::Compare { bits, .. } => {
                                bits
                            }
                            _ => unreachable!(),
                        };
                        *width = if *width == 8 { 16 } else { 8 };
                    }),
                    Reason::Recipe | Reason::Encoding
                ));
                assert_eq!(
                    rejection(&draft, selected, &placement, &frame, site, |code| {
                        let operand = match &mut code[0] {
                            Instruction::Alu { source, .. } => source,
                            Instruction::Compare { right, .. } => right,
                            _ => unreachable!(),
                        };
                        *operand = Operand::Immediate(
                            if payload.describe().operands[0].representation.bits() == 8 {
                                256
                            } else {
                                0x8000_0000
                            },
                        );
                    }),
                    Reason::Encoding
                );
            }
            Ok::<_, std::convert::Infallible>(())
        })
        .unwrap();
    assert_eq!(forms, 4);
    assert!(dump.contains("cmp"));
    let site = first_immediate.unwrap();
    let mut extra_operand = produce_native_allocation_draft(selected).unwrap();
    extra_operand
        .assign(
            Assignment::Operand { site, slot: 2 },
            placement
                .assignment(Assignment::Operand { site, slot: 0 })
                .unwrap(),
        )
        .unwrap();
    assert!(check_native_placement(extra_operand).is_err());
}

fn rejection(
    draft: &PhysicalDraft<'_, '_, '_, '_>,
    selected: &VerifiedSelectedCallable<'_, SelectedInstruction>,
    placement: &crate::backend::placement::CheckedPlacement<'_, '_, SelectedInstruction>,
    frame: &crate::backend::frame::FramePlan<'_, '_, '_, SelectedInstruction>,
    site: Site,
    mutate: impl FnOnce(&mut Vec<Instruction>),
) -> Reason {
    let mut bad = draft.clone();
    let group = bad
        .blocks
        .iter_mut()
        .flat_map(|b| &mut b.groups)
        .find(|g| g.origin == Origin::Selected(site))
        .unwrap();
    mutate(&mut group.instructions);
    check_native_physical(bad, selected, placement, frame)
        .err()
        .expect("forged immediate recipe must be rejected")
        .reason
}
