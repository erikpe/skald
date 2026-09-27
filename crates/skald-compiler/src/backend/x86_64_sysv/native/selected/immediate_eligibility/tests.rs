use super::*;
use crate::backend::x86_64_sysv::native::selected::uses::operation_uses;
use crate::backend::{
    lir::{verify_callable, DraftBuilder, Edge, Terminator},
    plan::{
        test_fixtures::{facts, source},
        CheckedPlan,
    },
};

#[test]
fn encoding_boundaries_preserve_exact_64_bit_pattern() {
    for value in [i32::MIN as i64, i32::MAX as i64, -1] {
        assert!(encodable(Constant::I64(value)));
        assert!(encodable(Constant::U64(value as u64)));
    }
    for value in [i32::MIN as i64 - 1, i32::MAX as i64 + 1] {
        assert!(!encodable(Constant::I64(value)));
        assert!(!encodable(Constant::U64(value as u64)));
    }
    assert!(encodable(Constant::U8(255)));
    assert!(!encodable(Constant::U64(0x8000_0000)));
    assert!(!encodable(Constant::Bool(true)));
}

fn builder(plan: &CheckedPlan) -> (DraftBuilder<'_>, crate::backend::lir::BlockHandle<'_>) {
    let mut builder = DraftBuilder::new(plan.view().callable(source(0)).unwrap()).unwrap();
    let entry = builder.reserve_block().unwrap();
    builder.define_block(entry, &[]).unwrap();
    builder.set_entry(entry).unwrap();
    (builder, entry)
}

#[test]
fn counts_only_single_use_right_hand_constants_and_retains_edge_uses() {
    let plan = CheckedPlan::check(facts()).unwrap();
    let (mut builder, entry) = builder(&plan);
    let exit = builder.reserve_block().unwrap();
    let parameter = builder.reserve_value(ScalarType::U64, None).unwrap();
    builder.define_block(exit, &[parameter]).unwrap();
    let left = builder
        .append(entry, Operation::Constant(Constant::U64(2)))
        .unwrap()[0];
    let reused = builder
        .append(entry, Operation::Constant(Constant::U64(3)))
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Binary {
                operation: BinaryOperation::Add,
                left,
                right: reused,
            },
        )
        .unwrap();
    let shared = builder
        .append(entry, Operation::Constant(Constant::U64(4)))
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Binary {
                operation: BinaryOperation::Subtract,
                left,
                right: shared,
            },
        )
        .unwrap();
    let large = builder
        .append(entry, Operation::Constant(Constant::U64(0x8000_0000)))
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Compare {
                predicate: crate::primitive_comparison::PrimitiveComparisonPredicate::Equal,
                left,
                right: large,
            },
        )
        .unwrap();
    builder
        .append(
            entry,
            Operation::Binary {
                operation: BinaryOperation::Multiply,
                left,
                right: reused,
            },
        )
        .unwrap();
    builder
        .append(
            entry,
            Operation::Shift {
                direction: crate::backend::lir::ShiftDirection::Left,
                value: left,
                count: reused,
                evidence: crate::backend::lir::ScalarDomainEvidence::ExactConstant(reused),
            },
        )
        .unwrap();
    builder
        .terminate(
            entry,
            Terminator::Jump(Edge {
                target: exit,
                arguments: vec![shared],
            }),
        )
        .unwrap();
    builder.terminate(exit, Terminator::Return(vec![])).unwrap();
    let mut shift_uses = Vec::new();
    operation_uses(
        &Operation::Shift {
            direction: crate::backend::lir::ShiftDirection::Left,
            value: left.id(),
            count: reused.id(),
            evidence: crate::backend::lir::ScalarDomainEvidence::ExactConstant(reused.id()),
        },
        false,
        |value| shift_uses.push(value),
    );
    assert_eq!(shift_uses, [left.id(), reused.id(), reused.id()]);
    let body = verify_callable(builder.finish()).unwrap();
    let metrics = measure(&body);
    assert_eq!(metrics.add, 0);
    assert_eq!(metrics.retained_multiple_use, 2);
    assert_eq!(metrics.retained_unencodable, 1);
    assert_eq!(metrics.candidates(), 3);
}

#[test]
fn counts_one_use_u8_right_operand() {
    let plan = CheckedPlan::check(facts()).unwrap();
    let (mut builder, entry) = builder(&plan);
    let left = builder
        .append(entry, Operation::Constant(Constant::U8(7)))
        .unwrap()[0];
    let right = builder
        .append(entry, Operation::Constant(Constant::U8(255)))
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Binary {
                operation: BinaryOperation::Add,
                left,
                right,
            },
        )
        .unwrap();
    builder
        .terminate(entry, Terminator::Return(vec![]))
        .unwrap();
    let body = verify_callable(builder.finish()).unwrap();
    let metrics = measure(&body);
    assert_eq!(metrics.add, 1);
    assert_eq!(metrics.candidates(), 1);
}

#[test]
fn cross_block_constant_is_retained_even_with_one_use() {
    let plan = CheckedPlan::check(facts()).unwrap();
    let (mut builder, entry) = builder(&plan);
    let exit = builder.reserve_block().unwrap();
    builder.define_block(exit, &[]).unwrap();
    let left = builder
        .append(entry, Operation::Constant(Constant::U64(1)))
        .unwrap()[0];
    let right = builder
        .append(entry, Operation::Constant(Constant::U64(2)))
        .unwrap()[0];
    builder
        .terminate(
            entry,
            Terminator::Jump(Edge {
                target: exit,
                arguments: vec![],
            }),
        )
        .unwrap();
    builder
        .append(
            exit,
            Operation::Binary {
                operation: BinaryOperation::Add,
                left,
                right,
            },
        )
        .unwrap();
    builder.terminate(exit, Terminator::Return(vec![])).unwrap();
    let body = verify_callable(builder.finish()).unwrap();
    let metrics = measure(&body);
    assert_eq!(metrics.retained_cross_block, 1);
    assert_eq!(metrics.eligible(), 0);
}
