//! Rendering from checked typed products. No text is parsed back into authority.
use super::super::{
    format,
    model::{BlockId, Condition, Instruction},
    verify::VerifiedPhysicalCallable,
};
use crate::backend::{
    lir::{DataDefinition, DataInitializer},
    plan::{ArtifactId, LirCallableId},
};
use std::fmt::{self, Write};

pub(super) fn callable(
    body: &VerifiedPhysicalCallable<'_, '_, '_, '_>,
    symbol: &impl Fn(ArtifactId) -> String,
    comment: Option<&str>,
) -> Result<String, fmt::Error> {
    let draft = body.draft();
    let owner = body.receipt().parent().key();
    let name = symbol(ArtifactId::Callable(owner));
    let mut out = String::from("\n");
    if let Some(comment) = comment {
        writeln!(out, "# {comment}")?;
    }
    if owner == LirCallableId::Entry {
        writeln!(out, ".globl {name}")?;
    }
    writeln!(out, ".type {name}, @function")?;
    writeln!(out, "{name}:")?;
    debug_assert_eq!(draft.entry.0, 0);
    for (block_index, block) in draft.blocks.iter().enumerate() {
        writeln!(out, "{}:", block_label(owner, &name, block.id))?;
        let terminal = block
            .groups
            .iter()
            .enumerate()
            .rev()
            .find_map(|(group, body)| {
                body.instructions
                    .len()
                    .checked_sub(1)
                    .map(|instruction| (group, instruction))
            });
        let next = draft.blocks.get(block_index + 1).map(|next| next.id);
        for (group_index, group) in block.groups.iter().enumerate() {
            let mut instruction_index = 0;
            while let Some(instruction) = group.instructions.get(instruction_index) {
                let inverted = inverted_fallthrough(
                    &group.instructions,
                    group_index,
                    instruction_index,
                    terminal,
                    next,
                );
                if inverted.is_none()
                    && is_fallthrough(
                        instruction,
                        (group_index, instruction_index),
                        terminal,
                        next,
                    )
                {
                    instruction_index += 1;
                    continue;
                }
                out.push_str("    ");
                format::format_instruction(
                    &mut out,
                    inverted.as_ref().unwrap_or(instruction),
                    symbol,
                    |id| block_label(owner, &name, id),
                )?;
                out.push('\n');
                instruction_index += if inverted.is_some() { 2 } else { 1 };
            }
        }
    }
    writeln!(out, ".size {name}, .-{name}")?;
    Ok(out)
}

// Rendering may invert this verified two-edge recipe; the physical CFG and
// its receipt remain unchanged. Both instructions must be the terminal pair.
fn inverted_fallthrough(
    instructions: &[Instruction],
    group: usize,
    index: usize,
    terminal: Option<(usize, usize)>,
    next: Option<BlockId>,
) -> Option<Instruction> {
    if Some((group, index.checked_add(1)?)) != terminal {
        return None;
    }
    let (
        Instruction::JumpIf {
            condition,
            destination: true_target,
        },
        Instruction::Jump(false_target),
    ) = (instructions.get(index)?, instructions.get(index + 1)?)
    else {
        return None;
    };
    if Some(*true_target) != next || true_target == false_target {
        return None;
    }
    Some(Instruction::JumpIf {
        condition: complementary_integer_condition(*condition)?,
        destination: *false_target,
    })
}

fn complementary_integer_condition(condition: Condition) -> Option<Condition> {
    Some(match condition {
        Condition::Equal => Condition::NotEqual,
        Condition::NotEqual => Condition::Equal,
        Condition::Less => Condition::GreaterEqual,
        Condition::LessEqual => Condition::Greater,
        Condition::Greater => Condition::LessEqual,
        Condition::GreaterEqual => Condition::Less,
        Condition::Below => Condition::AboveEqual,
        Condition::BelowEqual => Condition::Above,
        Condition::Above => Condition::BelowEqual,
        Condition::AboveEqual => Condition::Below,
        Condition::Parity | Condition::NotParity => return None,
    })
}

fn is_fallthrough(
    instruction: &super::super::model::Instruction,
    position: (usize, usize),
    terminal: Option<(usize, usize)>,
    next: Option<super::super::model::BlockId>,
) -> bool {
    Some(position) == terminal
        && matches!(instruction, super::super::model::Instruction::Jump(target) if Some(*target) == next)
}

pub(super) fn data(
    out: &mut String,
    definition: &DataDefinition,
    symbol: &impl Fn(ArtifactId) -> String,
    comment: Option<&str>,
) -> fmt::Result {
    let id = ArtifactId::Data(definition.key);
    let name = symbol(id);
    out.push('\n');
    if let Some(comment) = comment {
        writeln!(out, "# {comment}")?;
    }
    writeln!(out, ".p2align 3\n{name}:")?;
    let mut initializers = definition.initializers.iter().peekable();
    while let Some(initializer) = initializers.next() {
        match initializer {
            DataInitializer::Bytes(bytes) => super::printable_bytes::render(out, bytes)?,
            DataInitializer::U64(value) => writeln!(out, "    .quad {value}")?,
            DataInitializer::Zero(bytes) => {
                let mut total = *bytes;
                while let Some(DataInitializer::Zero(next)) = initializers.peek() {
                    total = total.checked_add(*next).ok_or(fmt::Error)?;
                    initializers.next();
                }
                if total != 0 {
                    writeln!(out, "    .zero {total}")?;
                }
            }
            DataInitializer::Address { target, addend, .. } => {
                let target = symbol(*target);
                if *addend == 0 {
                    writeln!(out, "    .quad {target}")?;
                } else {
                    writeln!(out, "    .quad {target}{addend:+}")?;
                }
            }
        }
    }
    Ok(())
}

pub(super) fn data_section(definition: &DataDefinition) -> &'static str {
    if matches!(definition.key, crate::backend::plan::DataKey::Static(_)) {
        return ".section .bss\n";
    }
    if definition
        .initializers
        .iter()
        .any(|initializer| matches!(initializer, DataInitializer::Address { .. }))
    {
        ".section .data.rel.ro.local,\"aw\",@progbits\n"
    } else {
        ".section .rodata\n"
    }
}

fn block_label(owner: LirCallableId, symbol: &str, block: super::super::model::BlockId) -> String {
    let prefix = if owner == LirCallableId::Entry {
        ".Lska_main"
    } else {
        symbol
    };
    format!("{prefix}_b{}", block.0)
}

#[cfg(test)]
mod tests {
    use super::super::super::model::{BlockId, Condition, Instruction};
    use super::{
        block_label, complementary_integer_condition, inverted_fallthrough, is_fallthrough,
    };
    use crate::backend::plan::LirCallableId;
    use crate::identity::{CallableId, FunctionId};

    #[test]
    fn block_labels_use_the_unique_callable_symbol_and_physical_id() {
        assert_eq!(
            block_label(
                LirCallableId::Source(CallableId::Function(FunctionId::new(0))),
                ".Lska_fn_example_f0",
                BlockId(2),
            ),
            ".Lska_fn_example_f0_b2"
        );
        assert_eq!(
            block_label(LirCallableId::Entry, "main", BlockId(0)),
            ".Lska_main_b0"
        );
    }

    #[test]
    fn unsigned_fields_render_as_quads_while_equal_width_payloads_remain_bytes() {
        use crate::backend::{
            lir::{DataDefinition, DataInitializer},
            plan::DataKey,
        };

        let definition = DataDefinition {
            key: DataKey::Table(0),
            initializers: vec![
                DataInitializer::U64(0),
                DataInitializer::U64(300),
                DataInitializer::U64(u64::MAX),
                DataInitializer::Bytes(vec![0, 1, 2, 3, 4, 5, 6, 7]),
            ],
        };
        let mut assembly = String::from(".section .rodata\n");
        super::data(&mut assembly, &definition, &|_| ".Ltest".to_owned(), None).unwrap();
        assert!(assembly.contains("    .quad 0\n    .quad 300\n    .quad 18446744073709551615\n"));
        assert!(assembly.contains("    .byte 0,1,2,3,4,5,6,7\n"));
        crate::test_support::assert_system_assembler_accepts(&assembly);
    }

    #[test]
    fn adjacent_zero_initializers_render_as_one_run_within_a_data_record() {
        use crate::backend::{
            lir::{DataDefinition, DataInitializer},
            plan::DataKey,
        };

        let definition = DataDefinition {
            key: DataKey::Table(0),
            initializers: vec![
                DataInitializer::Zero(8),
                DataInitializer::Zero(0),
                DataInitializer::Zero(16),
                DataInitializer::U64(42),
                DataInitializer::Zero(4),
                DataInitializer::Bytes(vec![0, 0, 0, 0]),
                DataInitializer::Zero(8),
            ],
        };
        let mut assembly = String::from(".section .rodata\n");
        super::data(&mut assembly, &definition, &|_| ".Lrecord".to_owned(), None).unwrap();
        assert!(assembly
            .contains("    .zero 24\n    .quad 42\n    .zero 4\n    .byte 0,0,0,0\n    .zero 8\n"));
        assert_eq!(assembly.matches("    .zero ").count(), 3);
        crate::test_support::assert_system_assembler_accepts(&assembly);

        let overflowing = DataDefinition {
            key: DataKey::Table(1),
            initializers: vec![DataInitializer::Zero(usize::MAX), DataInitializer::Zero(1)],
        };
        assert!(super::data(
            &mut String::new(),
            &overflowing,
            &|_| ".Loverflow".to_owned(),
            None
        )
        .is_err());
    }

    #[test]
    fn address_initializers_omit_zero_addends_and_keep_nonzero_signs() {
        use crate::backend::{
            lir::{DataDefinition, DataInitializer},
            plan::{ArtifactCategory, ArtifactId, DataKey},
        };

        let target = ArtifactId::Data(DataKey::Table(1));
        let definition = DataDefinition {
            key: DataKey::Table(0),
            initializers: [0, 4, -4]
                .into_iter()
                .map(|addend| DataInitializer::Address {
                    target,
                    category: ArtifactCategory::Data,
                    addend,
                })
                .collect(),
        };
        let mut assembly =
            String::from(".section .data.rel.ro.local,\"aw\",@progbits\n.Ltarget:\n    .zero 8\n");
        super::data(
            &mut assembly,
            &definition,
            &|id| match id {
                ArtifactId::Data(DataKey::Table(0)) => ".Lrecord".to_owned(),
                _ => ".Ltarget".to_owned(),
            },
            None,
        )
        .unwrap();
        assert!(
            assembly.contains("    .quad .Ltarget\n    .quad .Ltarget+4\n    .quad .Ltarget-4\n")
        );
        crate::test_support::assert_system_assembler_accepts(&assembly);
    }

    #[test]
    fn terminal_true_successor_falls_through_with_inverted_condition() {
        let true_target = BlockId(4);
        let false_target = BlockId(7);
        let pair = [
            Instruction::JumpIf {
                condition: Condition::NotEqual,
                destination: true_target,
            },
            Instruction::Jump(false_target),
        ];
        let inverted = inverted_fallthrough(&pair, 2, 0, Some((2, 1)), Some(true_target));
        assert_eq!(
            inverted,
            Some(Instruction::JumpIf {
                condition: Condition::Equal,
                destination: false_target,
            })
        );
        let mut assembly = String::new();
        super::super::super::format::format_instruction(
            &mut assembly,
            &inverted.unwrap(),
            &|_| String::new(),
            |block| format!(".Lblock{}", block.0),
        )
        .unwrap();
        assert_eq!(assembly, "je .Lblock7");
    }

    #[test]
    fn integer_terminal_pairs_invert_exactly_when_true_is_next() {
        use Condition::*;
        let complements = [
            (Equal, NotEqual),
            (NotEqual, Equal),
            (Less, GreaterEqual),
            (LessEqual, Greater),
            (Greater, LessEqual),
            (GreaterEqual, Less),
            (Below, AboveEqual),
            (BelowEqual, Above),
            (Above, BelowEqual),
            (AboveEqual, Below),
        ];
        let true_target = BlockId(4);
        let false_target = BlockId(7);
        let mut assembly = String::from(".intel_syntax noprefix\n.text\n.Lentry:\n");
        for (condition, complement) in complements {
            assert_eq!(complementary_integer_condition(condition), Some(complement));
            let pair = [
                Instruction::JumpIf {
                    condition,
                    destination: true_target,
                },
                Instruction::Jump(false_target),
            ];
            let inverse = Instruction::JumpIf {
                condition: complement,
                destination: false_target,
            };
            assert_eq!(
                inverted_fallthrough(&pair, 0, 0, Some((0, 1)), Some(true_target)),
                Some(inverse.clone())
            );
            assert_eq!(
                inverted_fallthrough(&pair, 0, 0, Some((0, 1)), Some(false_target)),
                None
            );
            super::super::super::format::format_instruction(
                &mut assembly,
                &inverse,
                &|_| String::new(),
                |block| format!(".Lblock{}", block.0),
            )
            .unwrap();
            assembly.push('\n');
        }
        assert_eq!(complementary_integer_condition(Parity), None);
        assert_eq!(complementary_integer_condition(NotParity), None);
        assembly.push_str(".Lblock4:\n    ret\n.Lblock7:\n    ret\n");
        crate::test_support::assert_system_assembler_accepts(&assembly);
    }

    #[test]
    fn fallthrough_inversion_requires_the_exact_terminal_pair_and_layout() {
        let true_target = BlockId(4);
        let false_target = BlockId(7);
        let pair = [
            Instruction::JumpIf {
                condition: Condition::NotEqual,
                destination: true_target,
            },
            Instruction::Jump(false_target),
        ];
        assert_eq!(
            inverted_fallthrough(&pair, 0, 0, Some((0, 1)), Some(true_target)),
            Some(Instruction::JumpIf {
                condition: Condition::Equal,
                destination: false_target,
            })
        );
        for (group, terminal, next) in [
            (0, Some((0, 0)), Some(true_target)),
            (0, Some((1, 1)), Some(true_target)),
            (0, Some((0, 1)), Some(false_target)),
            (0, Some((0, 1)), None),
        ] {
            assert_eq!(inverted_fallthrough(&pair, group, 0, terminal, next), None);
        }
        let parity_pair = [
            Instruction::JumpIf {
                condition: Condition::Parity,
                destination: true_target,
            },
            Instruction::Jump(false_target),
        ];
        assert_eq!(
            inverted_fallthrough(&parity_pair, 0, 0, Some((0, 1)), Some(true_target)),
            None
        );
        let intervening = [pair[0].clone(), Instruction::Return, pair[1].clone()];
        assert_eq!(
            inverted_fallthrough(&intervening, 0, 0, Some((0, 2)), Some(true_target)),
            None
        );
        let same_target = [pair[0].clone(), Instruction::Jump(true_target)];
        assert_eq!(
            inverted_fallthrough(&same_target, 0, 0, Some((0, 1)), Some(true_target)),
            None
        );
    }

    #[test]
    fn only_a_terminal_unconditional_jump_to_the_next_block_falls_through() {
        let next = Some(BlockId(4));
        let terminal = Some((2, 3));
        assert!(is_fallthrough(
            &Instruction::Jump(BlockId(4)),
            (2, 3),
            terminal,
            next
        ));
        assert!(!is_fallthrough(
            &Instruction::Jump(BlockId(4)),
            (2, 2),
            terminal,
            next
        ));
        assert!(!is_fallthrough(
            &Instruction::Jump(BlockId(5)),
            (2, 3),
            terminal,
            next
        ));
        assert!(!is_fallthrough(
            &Instruction::JumpIf {
                condition: Condition::Equal,
                destination: BlockId(4),
            },
            (2, 3),
            terminal,
            next
        ));
        assert!(!is_fallthrough(
            &Instruction::Jump(BlockId(4)),
            (2, 3),
            terminal,
            None
        ));
    }
}
