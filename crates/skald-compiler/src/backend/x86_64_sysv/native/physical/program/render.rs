//! Rendering from checked typed products. No text is parsed back into authority.
use super::super::{format, verify::VerifiedPhysicalCallable};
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
            for (instruction_index, instruction) in group.instructions.iter().enumerate() {
                if is_fallthrough(
                    instruction,
                    (group_index, instruction_index),
                    terminal,
                    next,
                ) {
                    continue;
                }
                out.push_str("    ");
                format::format_instruction(&mut out, instruction, symbol, |id| {
                    block_label(owner, &name, id)
                })?;
                out.push('\n');
            }
        }
    }
    writeln!(out, ".size {name}, .-{name}")?;
    Ok(out)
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
    use super::{block_label, is_fallthrough};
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
