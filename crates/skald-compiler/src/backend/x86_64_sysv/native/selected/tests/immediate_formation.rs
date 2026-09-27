use super::*;
use crate::backend::lir::BinaryOperation;

#[test]
fn production_forms_only_single_use_right_hand_arithmetic_constants() {
    let source = r#"
        fn add(a: u64) -> u64 { return a + 7u; }
        fn subtract(a: i64) -> i64 { return a - 3; }
        fn byte(a: u8) -> u8 { return a + 255u8; }
        fn large(a: u64) -> u64 { return a + 2147483648u; }
        fn multiply(a: u64) -> u64 { return a * 7u; }
        fn reused(a: u64) -> u64 { var c: u64 = 7u; return a + c + c; }
        fn left(a: u64) -> u64 { return 7u + a; }
        fn main() -> i64 { return 0; }
    "#;
    let mut forms = Vec::new();
    let mut ordinary = 0;
    for_sources(source, |context, lower| {
        let plan = super::super::formation::FormationPlan::analyze(lower);
        let body = select(context, lower).unwrap();
        body.visit(|fact| {
            if let SelectedFact::Instruction { payload, .. } = fact {
                match payload.opcode() {
                    Opcode::AluImmediate {
                        operation,
                        immediate,
                        ..
                    } => {
                        forms.push((*operation, immediate.scalar(), immediate.bits()));
                        assert!(plan.immediate(payload.origin().site).is_some());
                    }
                    Opcode::Alu {
                        operation: BinaryOperation::Add,
                        ..
                    } => ordinary += 1,
                    _ => {}
                }
            }
            Ok::<_, std::convert::Infallible>(())
        })
        .unwrap();
    });
    assert!(forms.contains(&(BinaryOperation::Add, plan::ScalarType::U64, 7)));
    assert!(forms.contains(&(BinaryOperation::Subtract, plan::ScalarType::I64, 3)));
    assert!(forms.contains(&(BinaryOperation::Add, plan::ScalarType::U8, 255)));
    assert!(!forms.iter().any(|(_, _, bits)| *bits == 2_147_483_648));
    assert!(ordinary >= 3);
}

#[test]
fn derivation_rejects_a_literal_that_differs_from_the_live_lower_producer() {
    for_sources(
        "fn add(a: u64) -> u64 { return a + 7u; } fn main() -> i64 { return 0; }",
        |context, lower| {
            let lower_block = lower.draft().entry().unwrap();
            let block = lower.draft().block_by_id(lower_block).unwrap();
            let Some((ordinal, left, right, result)) = block
                .instructions
                .iter()
                .enumerate()
                .find_map(|(ordinal, instruction)| {
                    let crate::backend::lir::Operation::Binary {
                        operation: BinaryOperation::Add,
                        left,
                        right,
                    } = instruction.operation
                    else {
                        return None;
                    };
                    Some((ordinal, left, right, *instruction.results.first()?))
                })
            else {
                return;
            };
            let representation =
                selected::Representation::from_scalar(plan::ScalarType::U64, 64).unwrap();
            for (bits, valid) in [(7, true), (8, false)] {
                let mut builder = selected::SelectedBuilder::new(
                    context,
                    lower.receipt().owner().key(),
                    Some(lower),
                )
                .unwrap();
                let selected_block = builder.block(&[], None).unwrap();
                builder
                    .map_block_origin(lower, lower_block, selected_block, None)
                    .unwrap();
                let left_selected = builder.value(representation, None).unwrap();
                let out_selected = builder.value(representation, None).unwrap();
                builder.map_origin(lower, left, left_selected).unwrap();
                builder.map_origin(lower, result, out_selected).unwrap();
                let origin = super::super::Origin {
                    site: super::super::Site::Instruction {
                        block: lower_block,
                        ordinal,
                    },
                    span: lower.draft().value_by_id(result).unwrap().origin,
                };
                let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
                builder
                    .append(
                        selected_block,
                        super::super::Instruction::new(
                            Opcode::AluImmediate {
                                operation: BinaryOperation::Add,
                                left: super::super::ValueRef {
                                    value: left_selected.id(),
                                    representation,
                                },
                                immediate: super::super::EncodableInteger::new(
                                    crate::backend::lir::Constant::U64(bits),
                                    representation,
                                )
                                .unwrap(),
                                out: super::super::ValueRef {
                                    value: out_selected.id(),
                                    representation,
                                },
                            },
                            origin,
                            &verifier.resources,
                        ),
                    )
                    .unwrap();
                // A synthetic draft can pass target opcode checks while its literal
                // disagrees with the actual lower producer.
                assert_eq!(
                    super::super::derivation::check(lower, &builder.finish()).is_ok(),
                    valid
                );
            }
            assert_ne!(left, right);
        },
    );
}

#[test]
fn production_comparisons_preserve_predicate_signedness_and_fallbacks() {
    use crate::primitive_comparison::PrimitiveComparisonPredicate as Predicate;
    let source = r#"
        fn equal(a: u64) -> bool { return a == 7u; }
        fn signed(a: i64) -> bool { return a < 3; }
        fn byte(a: u8) -> bool { return a >= 255u8; }
        fn large(a: u64) -> bool { return a == 2147483648u; }
        fn left(a: u64) -> bool { return 7u == a; }
        fn reused(a: u64) -> bool { var c: u64 = 7u; return a == c && a != c; }
        fn float(a: f64) -> bool { return a < 3.0; }
        fn main() -> i64 { return 0; }
    "#;
    let mut forms = Vec::new();
    let mut ordinary = 0;
    let mut floating = 0;
    for_sources(source, |context, lower| {
        let plan = super::super::formation::FormationPlan::analyze(lower);
        let body = select(context, lower).unwrap();
        body.visit(|fact| {
            if let SelectedFact::Instruction { payload, .. } = fact {
                match payload.opcode() {
                    Opcode::IntegerCompareImmediate {
                        predicate,
                        signed,
                        condition,
                        immediate,
                        ..
                    } => {
                        forms.push((
                            *predicate,
                            *signed,
                            *condition,
                            immediate.scalar(),
                            immediate.bits(),
                        ));
                        assert_eq!(plan.immediate(payload.origin().site), Some(*immediate));
                    }
                    Opcode::IntegerCompare { .. } => ordinary += 1,
                    Opcode::FloatCompare { .. } => floating += 1,
                    _ => {}
                }
            }
            Ok::<_, std::convert::Infallible>(())
        })
        .unwrap();
    });
    use super::super::IntegerCondition as Condition;
    assert!(forms.contains(&(
        Predicate::Equal,
        false,
        Condition::Equal,
        plan::ScalarType::U64,
        7
    )));
    assert!(forms.contains(&(
        Predicate::LessThan,
        true,
        Condition::Less,
        plan::ScalarType::I64,
        3
    )));
    assert!(forms.contains(&(
        Predicate::GreaterEqual,
        false,
        Condition::AboveEqual,
        plan::ScalarType::U8,
        255
    )));
    assert!(!forms
        .iter()
        .any(|(_, _, _, _, bits)| *bits == 2_147_483_648));
    assert!(ordinary >= 3);
    assert!(floating >= 1);
}

#[test]
fn comparison_derivation_checks_predicate_condition_and_literal_against_lower() {
    use crate::primitive_comparison::PrimitiveComparisonPredicate as Predicate;
    for_sources(
        "fn compare(a: i64) -> bool { return a < 3; } fn main() -> i64 { return 0; }",
        |context, lower| {
            let lower_block = lower.draft().entry().unwrap();
            let block = lower.draft().block_by_id(lower_block).unwrap();
            let Some((ordinal, left, result)) =
                block
                    .instructions
                    .iter()
                    .enumerate()
                    .find_map(|(ordinal, instruction)| {
                        let crate::backend::lir::Operation::Compare { left, .. } =
                            instruction.operation
                        else {
                            return None;
                        };
                        Some((ordinal, left, *instruction.results.first()?))
                    })
            else {
                return;
            };
            let integer = selected::Representation::from_scalar(plan::ScalarType::I64, 64).unwrap();
            let boolean =
                selected::Representation::from_scalar(plan::ScalarType::Bool, 64).unwrap();
            let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
            for (predicate, condition, bits, valid) in [
                (
                    Predicate::LessThan,
                    super::super::IntegerCondition::Less,
                    3,
                    true,
                ),
                (
                    Predicate::GreaterThan,
                    super::super::IntegerCondition::Greater,
                    3,
                    false,
                ),
                (
                    Predicate::LessThan,
                    super::super::IntegerCondition::Greater,
                    3,
                    false,
                ),
                (
                    Predicate::LessThan,
                    super::super::IntegerCondition::Less,
                    4,
                    false,
                ),
            ] {
                let mut builder = selected::SelectedBuilder::new(
                    context,
                    lower.receipt().owner().key(),
                    Some(lower),
                )
                .unwrap();
                let selected_block = builder.block(&[], None).unwrap();
                builder
                    .map_block_origin(lower, lower_block, selected_block, None)
                    .unwrap();
                let left_selected = builder.value(integer, None).unwrap();
                let out_selected = builder.value(boolean, None).unwrap();
                builder.map_origin(lower, left, left_selected).unwrap();
                builder.map_origin(lower, result, out_selected).unwrap();
                let origin = super::super::Origin {
                    site: super::super::Site::Instruction {
                        block: lower_block,
                        ordinal,
                    },
                    span: lower.draft().value_by_id(result).unwrap().origin,
                };
                builder
                    .append(
                        selected_block,
                        super::super::Instruction::new(
                            Opcode::IntegerCompareImmediate {
                                predicate,
                                condition,
                                signed: true,
                                left: super::super::ValueRef {
                                    value: left_selected.id(),
                                    representation: integer,
                                },
                                immediate: super::super::EncodableInteger::new(
                                    crate::backend::lir::Constant::I64(bits),
                                    integer,
                                )
                                .unwrap(),
                                out: super::super::ValueRef {
                                    value: out_selected.id(),
                                    representation: boolean,
                                },
                            },
                            origin,
                            &verifier.resources,
                        ),
                    )
                    .unwrap();
                assert_eq!(
                    super::super::derivation::check(lower, &builder.finish()).is_ok(),
                    valid
                );
            }
        },
    );
}
