use super::*;
use crate::backend::x86_64_sysv::native::Gpr;

#[test]
fn square_root_has_one_exact_register_recipe_with_independent_encoding_checks() {
    let fixture = crate::test_support::lower_standard_library_source_to_complete_final_mir_with_sources(
        "import std::math; fn root(x:f64)->f64{return std::math::sqrt(x);} fn main()->i64{var x:f64=root(2.0);return 0;}");
    let mut count = 0;
    let assembly = complete_fixture(&fixture, false, true, |draft| {
        for (block_index, block) in draft.blocks.iter().enumerate() {
            for (group_index, group) in block.groups.iter().enumerate() {
                for (instruction_index, instruction) in group.instructions.iter().enumerate() {
                    let Instruction::SquareRoot {
                        source,
                        destination,
                    } = instruction
                    else {
                        continue;
                    };
                    count += 1;
                    assert!(matches!(source, Register::Xmm(0..=15)));
                    assert!(matches!(destination, Register::Xmm(0..=15)));
                    assert_eq!(group.instructions.len(), 1);
                    let reject = |replacement: Instruction| {
                        let mut bad = draft.clone();
                        bad.blocks[block_index].groups[group_index].instructions
                            [instruction_index] = replacement;
                        assert!(
                            super::super::check_native_physical(
                                bad,
                                draft.frame.checked_placement().selected(),
                                draft.frame.checked_placement(),
                                draft.frame,
                            )
                            .is_err(),
                            "corrupt square-root recipe must be rejected"
                        );
                    };
                    reject(Instruction::SquareRoot {
                        source: Register::Gpr(Gpr::Rax),
                        destination: *destination,
                    });
                    reject(Instruction::SquareRoot {
                        source: *source,
                        destination: Register::Gpr(Gpr::Rax),
                    });
                    reject(Instruction::SquareRoot {
                        source: Register::Xmm(16),
                        destination: *destination,
                    });
                    let Register::Xmm(index) = *source else {
                        unreachable!()
                    };
                    reject(Instruction::SquareRoot {
                        source: Register::Xmm((index + 1) % 16),
                        destination: *destination,
                    });
                    let Register::Xmm(index) = *destination else {
                        unreachable!()
                    };
                    reject(Instruction::SquareRoot {
                        source: *source,
                        destination: Register::Xmm((index + 1) % 16),
                    });
                    // A valid but semantically different floating instruction is
                    // rejected by recipe derivation, independently of encoding.
                    reject(Instruction::Alu {
                        op: Alu::Multiply,
                        float: true,
                        bits: 64,
                        source: Operand::Register(*source),
                        destination: *destination,
                    });
                }
            }
        }
    });
    assert_eq!(count, 1);
    assert_eq!(assembly.matches("sqrtsd ").count(), 1);
    assert!(!assembly.contains("ska_rt_math"));
}
