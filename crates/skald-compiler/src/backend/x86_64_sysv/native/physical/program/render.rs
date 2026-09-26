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
        writeln!(out, ".Lnative_{}_{}:", ordinal(owner), block.id.0)?;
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
                    format!(".Lnative_{}_{}", ordinal(owner), id.0)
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
    for initializer in &definition.initializers {
        match initializer {
            DataInitializer::Bytes(bytes) => {
                for chunk in bytes.chunks(24) {
                    write!(out, "    .byte ")?;
                    for (index, byte) in chunk.iter().enumerate() {
                        if index != 0 {
                            out.push(',');
                        }
                        write!(out, "{byte}")?;
                    }
                    out.push('\n');
                }
            }
            DataInitializer::Zero(0) => {}
            DataInitializer::Zero(bytes) => writeln!(out, "    .zero {bytes}")?,
            DataInitializer::Address { target, addend, .. } => {
                writeln!(out, "    .quad {}{:+}", symbol(*target), addend)?;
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

fn ordinal(key: LirCallableId) -> String {
    format!("{:?}", key)
        .bytes()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::super::model::{BlockId, Condition, Instruction};
    use super::is_fallthrough;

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
