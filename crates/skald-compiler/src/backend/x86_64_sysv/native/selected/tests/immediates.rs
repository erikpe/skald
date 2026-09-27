use super::*;
use crate::backend::{
    lir::{BinaryOperation, Constant},
    plan::ScalarType,
    selected::{Bundle, EditablePayload, InspectPayload, Representation, RepresentationKind},
};
use crate::primitive_comparison::PrimitiveComparisonPredicate;

#[test]
fn synthetic_immediates_publish_with_only_left_and_output_operands() {
    let mut tested = 0;
    for_sources(
        "fn sample() -> u64 { return 2u + 3u; } fn main() -> i64 { return 0; }",
        |context, lower| {
            let owner = lower.receipt().owner();
            let verifier = Verifier::new(owner.context().profile()).unwrap();
            let abi = super::super::super::classify(
                owner.context(),
                owner.signature_id(),
                &verifier.resources,
                super::super::super::CallArity::Fixed,
            )
            .unwrap();
            let bindings = context
                .abi_bindings(
                    owner.signature_id(),
                    abi.entry().inputs().to_vec(),
                    abi.entry().results().to_vec(),
                )
                .unwrap();
            let lower_block = lower.draft().entry().unwrap();
            let mut builder =
                selected::SelectedBuilder::new(context, owner.key(), Some(lower)).unwrap();
            let block = builder.block(&[], None).unwrap();
            builder
                .map_block_origin(lower, lower_block, block, None)
                .unwrap();
            builder.entry(block, &[], bindings).unwrap();
            let integer = Representation::from_scalar(ScalarType::U64, 64).unwrap();
            let boolean = Representation::from_scalar(ScalarType::Bool, 64).unwrap();
            let left = ValueRef {
                value: builder.value(integer, None).unwrap().id(),
                representation: integer,
            };
            let result = ValueRef {
                value: builder.value(integer, None).unwrap().id(),
                representation: integer,
            };
            let compared = ValueRef {
                value: builder.value(boolean, None).unwrap().id(),
                representation: boolean,
            };
            let returned = ValueRef {
                value: builder.value(integer, None).unwrap().id(),
                representation: integer,
            };
            let origin = Origin {
                site: Site::Instruction {
                    block: lower_block,
                    ordinal: 0,
                },
                span: None,
            };
            let immediate = EncodableInteger::new(Constant::U64(3), integer).unwrap();
            for opcode in [
                Opcode::Constant {
                    constant: Constant::U64(2),
                    out: left,
                },
                Opcode::AluImmediate {
                    operation: BinaryOperation::Add,
                    left,
                    immediate,
                    out: result,
                },
                Opcode::IntegerCompareImmediate {
                    condition: IntegerCondition::Below,
                    predicate: PrimitiveComparisonPredicate::LessThan,
                    signed: false,
                    left: result,
                    immediate,
                    out: compared,
                },
                Opcode::Constant {
                    constant: Constant::U64(0),
                    out: returned,
                },
            ] {
                builder
                    .append(block, Instruction::new(opcode, origin, &verifier.resources))
                    .unwrap();
            }
            let byte = Representation::from_scalar(ScalarType::U8, 64).unwrap();
            let byte_left = ValueRef {
                value: builder.value(byte, None).unwrap().id(),
                representation: byte,
            };
            let byte_result = ValueRef {
                value: builder.value(byte, None).unwrap().id(),
                representation: byte,
            };
            let signed_left = ValueRef {
                value: builder.value(integer, None).unwrap().id(),
                representation: integer,
            };
            let signed_compared = ValueRef {
                value: builder.value(boolean, None).unwrap().id(),
                representation: boolean,
            };
            for opcode in [
                Opcode::Constant {
                    constant: Constant::U8(7),
                    out: byte_left,
                },
                Opcode::AluImmediate {
                    operation: BinaryOperation::Subtract,
                    left: byte_left,
                    immediate: EncodableInteger::new(Constant::U8(255), byte).unwrap(),
                    out: byte_result,
                },
                Opcode::Constant {
                    constant: Constant::I64(-2),
                    out: signed_left,
                },
                Opcode::IntegerCompareImmediate {
                    condition: IntegerCondition::Less,
                    predicate: PrimitiveComparisonPredicate::LessThan,
                    signed: true,
                    left: signed_left,
                    immediate: EncodableInteger::new(Constant::I64(-1), integer).unwrap(),
                    out: signed_compared,
                },
            ] {
                builder
                    .append(block, Instruction::new(opcode, origin, &verifier.resources))
                    .unwrap();
            }
            builder
                .terminate(
                    block,
                    Instruction::new(
                        Opcode::Return {
                            values: vec![returned],
                            bindings: abi.entry().results().to_vec(),
                        },
                        Origin {
                            site: Site::Terminator(lower_block),
                            span: None,
                        },
                        &verifier.resources,
                    ),
                    &[],
                )
                .unwrap();
            let byte = Representation::from_scalar(ScalarType::U8, 64).unwrap();
            let byte_ref = ValueRef {
                value: left.value,
                representation: byte,
            };
            let byte_immediate = EncodableInteger::new(Constant::U8(255), byte).unwrap();
            let byte_add = Instruction::new(
                Opcode::AluImmediate {
                    operation: BinaryOperation::Subtract,
                    left: byte_ref,
                    immediate: byte_immediate,
                    out: byte_ref,
                },
                origin,
                &verifier.resources,
            );
            verifier.verify_payload(&byte_add, false).unwrap();
            assert_eq!(byte_add.describe().operands.len(), 2);
            let signed_immediate = EncodableInteger::new(Constant::I64(-1), integer).unwrap();
            let signed_compare = Instruction::new(
                Opcode::IntegerCompareImmediate {
                    condition: IntegerCondition::Less,
                    predicate: PrimitiveComparisonPredicate::LessThan,
                    signed: true,
                    left,
                    immediate: signed_immediate,
                    out: compared,
                },
                origin,
                &verifier.resources,
            );
            verifier.verify_payload(&signed_compare, false).unwrap();
            let body = selected::verify_selected(builder.finish(), &verifier).unwrap();
            let mut forms = 0;
            body.visit(|fact| {
                if let SelectedFact::Instruction { payload, .. } = fact {
                    if matches!(
                        payload.opcode(),
                        Opcode::AluImmediate { .. } | Opcode::IntegerCompareImmediate { .. }
                    ) {
                        forms += 1;
                        assert_eq!(payload.describe().operands.len(), 2);
                        let mut dump = String::new();
                        payload.fmt_opcode(&mut dump).unwrap();
                        assert!(dump.contains("immediate:"));
                        let mut repeat = String::new();
                        payload.fmt_opcode(&mut repeat).unwrap();
                        assert_eq!(dump, repeat);
                        if matches!(payload.opcode(), Opcode::AluImmediate { .. }) {
                            assert_eq!(payload.describe().ties.len(), 1);
                            assert_eq!(payload.describe().ties[0].output, 1);
                            assert!(payload.describe().bundle.is_none());
                        } else {
                            assert!(payload.describe().ties.is_empty());
                            assert!(matches!(payload.describe().bundle, Some(Bundle::Atomic)));
                        }
                        let mut corrupt = payload.clone();
                        corrupt.clobbers.clear();
                        assert!(verifier.verify_payload(&corrupt, false).is_err());
                        let mut corrupt = payload.clone();
                        match &mut corrupt.opcode {
                            Opcode::AluImmediate { operation, .. } => {
                                *operation = BinaryOperation::Multiply
                            }
                            Opcode::IntegerCompareImmediate { condition, .. } => {
                                *condition = IntegerCondition::Equal
                            }
                            _ => unreachable!(),
                        }
                        corrupt.refresh();
                        assert!(verifier.verify_payload(&corrupt, false).is_err());
                        let mut corrupt = payload.clone();
                        match &mut corrupt.opcode {
                            Opcode::AluImmediate { immediate, .. }
                            | Opcode::IntegerCompareImmediate { immediate, .. } => {
                                immediate.bits = 0x8000_0000
                            }
                            _ => unreachable!(),
                        }
                        corrupt.refresh();
                        assert!(verifier.verify_payload(&corrupt, false).is_err());
                        let mut corrupt = payload.clone();
                        match &mut corrupt.opcode {
                            Opcode::AluImmediate { immediate, .. }
                            | Opcode::IntegerCompareImmediate { immediate, .. } => {
                                immediate.scalar = ScalarType::Bool
                            }
                            _ => unreachable!(),
                        }
                        corrupt.refresh();
                        assert!(verifier.verify_payload(&corrupt, false).is_err());
                        let mut corrupt = payload.clone();
                        match &mut corrupt.opcode {
                            Opcode::AluImmediate { left, out, .. } => {
                                left.representation =
                                    Representation::new(RepresentationKind::Bits, 16).unwrap();
                                out.representation = left.representation;
                            }
                            Opcode::IntegerCompareImmediate { signed, .. } => *signed = !*signed,
                            _ => unreachable!(),
                        }
                        corrupt.refresh();
                        assert!(verifier.verify_payload(&corrupt, false).is_err());
                        let mut edited = payload.clone();
                        edited.replace_use(0, left.value).unwrap();
                        assert!(edited.replace_use(1, left.value).is_err());
                        assert_eq!(edited.describe().operands.len(), 2);
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
            assert_eq!(forms, 4);
            super::super::super::physical::check_immediate_physical(&body);
            let editor = body.into_editor();
            let mut values = editor.values().collect::<Vec<_>>();
            values.reverse();
            let blocks = editor.blocks().collect::<Vec<_>>();
            let objects = editor.objects().collect::<Vec<_>>();
            let (editor, _) = editor.rebuild(&values, &blocks, &objects).unwrap();
            let rebuilt = editor.finish(&verifier).unwrap();
            let mut remapped = 0;
            rebuilt
                .visit(|fact| {
                    if let SelectedFact::Instruction { payload, .. } = fact {
                        if matches!(
                            payload.opcode(),
                            Opcode::AluImmediate { .. } | Opcode::IntegerCompareImmediate { .. }
                        ) {
                            remapped += 1;
                            assert_eq!(payload.describe().operands.len(), 2);
                        }
                    }
                    Ok::<_, std::convert::Infallible>(())
                })
                .unwrap();
            assert_eq!(remapped, 4);

            let mut malformed =
                selected::SelectedBuilder::new(context, owner.key(), Some(lower)).unwrap();
            let bad_block = malformed.block(&[], None).unwrap();
            malformed
                .map_block_origin(lower, lower_block, bad_block, None)
                .unwrap();
            let bindings = context
                .abi_bindings(
                    owner.signature_id(),
                    abi.entry().inputs().to_vec(),
                    abi.entry().results().to_vec(),
                )
                .unwrap();
            malformed.entry(bad_block, &[], bindings).unwrap();
            let bad_left = ValueRef {
                value: malformed.value(integer, None).unwrap().id(),
                representation: integer,
            };
            let bad_out = ValueRef {
                value: malformed.value(integer, None).unwrap().id(),
                representation: integer,
            };
            malformed
                .append(
                    bad_block,
                    Instruction::new(
                        Opcode::Constant {
                            constant: Constant::U64(2),
                            out: bad_left,
                        },
                        origin,
                        &verifier.resources,
                    ),
                )
                .unwrap();
            malformed
                .append(
                    bad_block,
                    Instruction::new(
                        Opcode::AluImmediate {
                            operation: BinaryOperation::Add,
                            left: bad_left,
                            immediate: EncodableInteger {
                                scalar: ScalarType::U64,
                                bits: 0x8000_0000,
                            },
                            out: bad_out,
                        },
                        origin,
                        &verifier.resources,
                    ),
                )
                .unwrap();
            malformed
                .terminate(
                    bad_block,
                    Instruction::new(
                        Opcode::Return {
                            values: vec![bad_out],
                            bindings: abi.entry().results().to_vec(),
                        },
                        Origin {
                            site: Site::Terminator(lower_block),
                            span: None,
                        },
                        &verifier.resources,
                    ),
                    &[],
                )
                .unwrap();
            assert!(selected::verify_selected(malformed.finish(), &verifier).is_err());
            tested += 1;
        },
    );
    assert!(tested > 0);
}
