use super::*;
use crate::backend::{
    lir::{verify_callable, Constant, DraftBuilder, Edge},
    plan::{
        test_fixtures::{facts, source},
        CheckedPlan,
    },
};
use crate::primitive_comparison::PrimitiveComparisonPredicate as Predicate;

#[derive(Clone, Copy)]
enum Case {
    Eligible,
    Nonterminal,
    CrossBlock,
    ExtraUse,
    OtherBranch,
    FormationConflict,
}

fn constant(ty: ScalarType) -> Constant {
    match ty {
        ScalarType::I64 => Constant::I64(4),
        ScalarType::U64 => Constant::U64(4),
        ScalarType::U8 => Constant::U8(4),
        ScalarType::Bool => Constant::Bool(true),
        _ => unreachable!(),
    }
}

fn fixture(ty: ScalarType, case: Case) -> Metrics {
    let plan = CheckedPlan::check(facts()).unwrap();
    let mut builder = DraftBuilder::new(plan.view().callable(source(0)).unwrap()).unwrap();
    let entry = builder.reserve_block().unwrap();
    let branch = builder.reserve_block().unwrap();
    let yes = builder.reserve_block().unwrap();
    let no = builder.reserve_block().unwrap();
    builder.define_block(entry, &[]).unwrap();
    builder.define_block(branch, &[]).unwrap();
    let forwarded = if matches!(case, Case::ExtraUse | Case::OtherBranch) {
        Some(builder.reserve_value(ScalarType::Bool, None).unwrap())
    } else {
        None
    };
    builder
        .define_block(yes, &forwarded.into_iter().collect::<Vec<_>>())
        .unwrap();
    builder.define_block(no, &[]).unwrap();
    builder.set_entry(entry).unwrap();
    let left = builder
        .append(entry, Operation::Constant(constant(ty)))
        .unwrap()[0];
    let right = builder
        .append(entry, Operation::Constant(constant(ty)))
        .unwrap()[0];
    let result = builder
        .append(
            entry,
            Operation::Compare {
                predicate: Predicate::Equal,
                left,
                right,
            },
        )
        .unwrap()[0];
    if matches!(case, Case::Nonterminal) {
        builder
            .append(entry, Operation::Constant(Constant::U8(0)))
            .unwrap();
    }
    let branch_block = if matches!(case, Case::CrossBlock) {
        builder
            .terminate(
                entry,
                Terminator::Jump(Edge {
                    target: branch,
                    arguments: vec![],
                }),
            )
            .unwrap();
        branch
    } else {
        entry
    };
    if matches!(case, Case::OtherBranch) {
        builder
            .terminate(
                branch_block,
                Terminator::Jump(Edge {
                    target: yes,
                    arguments: vec![result],
                }),
            )
            .unwrap();
    } else {
        builder
            .terminate(
                branch_block,
                Terminator::Branch {
                    condition: result,
                    true_edge: Edge {
                        target: yes,
                        arguments: if matches!(case, Case::ExtraUse) {
                            vec![result]
                        } else {
                            vec![]
                        },
                    },
                    false_edge: Edge {
                        target: no,
                        arguments: vec![],
                    },
                },
            )
            .unwrap();
    }
    if !matches!(case, Case::CrossBlock) {
        builder
            .terminate(branch, Terminator::Return(vec![]))
            .unwrap();
    }
    builder.terminate(yes, Terminator::Return(vec![])).unwrap();
    builder.terminate(no, Terminator::Return(vec![])).unwrap();
    let body = verify_callable(builder.finish()).unwrap();
    if matches!(case, Case::ExtraUse) {
        let witness = Witness {
            block: entry.id(),
            ordinal: 2,
            result: result.id(),
            left: left.id(),
            right: right.id(),
            predicate: Predicate::Equal,
            operand_type: ty,
            true_edge: Edge {
                target: yes.id(),
                arguments: vec![result.id()],
            },
            false_edge: Edge {
                target: no.id(),
                arguments: vec![],
            },
        };
        assert_eq!(
            derivation::Inspector::new(&body).check(&witness, true),
            Err(derivation::Failure::WrongUseCount)
        );
    }
    if matches!(case, Case::FormationConflict) {
        measure_with_omissions(&body, |value| value == result.id())
    } else {
        measure(&body)
    }
}

#[test]
fn eligible_integer_widths_and_signedness_are_distinct() {
    assert_eq!(fixture(ScalarType::I64, Case::Eligible).eligible_i64, 1);
    assert_eq!(fixture(ScalarType::U64, Case::Eligible).eligible_u64, 1);
    assert_eq!(fixture(ScalarType::U8, Case::Eligible).eligible_u8, 1);
}

#[test]
fn rejects_nonterminal_cross_block_extra_use_and_wrong_branch() {
    assert_eq!(
        fixture(ScalarType::U64, Case::Nonterminal).retained_nonterminal,
        1
    );
    assert_eq!(
        fixture(ScalarType::U64, Case::CrossBlock).retained_cross_block,
        1
    );
    assert_eq!(
        fixture(ScalarType::U64, Case::ExtraUse).retained_extra_use,
        1
    );
    assert_eq!(
        fixture(ScalarType::U64, Case::OtherBranch).retained_branch_kind,
        1
    );
    assert_eq!(
        fixture(ScalarType::Bool, Case::Eligible).retained_other_type,
        1
    );
    // A verified numeric compare cannot currently be omitted by address
    // formation, so inject the competing omission to exercise this guard.
    assert_eq!(
        fixture(ScalarType::U64, Case::FormationConflict).retained_formation_conflict,
        1
    );
}

#[test]
fn independent_inspector_rejects_forged_lower_facts_and_retained_result() {
    let plan = CheckedPlan::check(facts()).unwrap();
    let mut builder = DraftBuilder::new(plan.view().callable(source(0)).unwrap()).unwrap();
    let entry = builder.reserve_block().unwrap();
    let yes = builder.reserve_block().unwrap();
    let no = builder.reserve_block().unwrap();
    for block in [entry, yes, no] {
        builder.define_block(block, &[]).unwrap();
    }
    builder.set_entry(entry).unwrap();
    let left = builder
        .append(entry, Operation::Constant(Constant::I64(1)))
        .unwrap()[0];
    let right = builder
        .append(entry, Operation::Constant(Constant::I64(2)))
        .unwrap()[0];
    let result = builder
        .append(
            entry,
            Operation::Compare {
                predicate: Predicate::LessThan,
                left,
                right,
            },
        )
        .unwrap()[0];
    let true_edge = Edge {
        target: yes,
        arguments: vec![],
    };
    let false_edge = Edge {
        target: no,
        arguments: vec![],
    };
    builder
        .terminate(
            entry,
            Terminator::Branch {
                condition: result,
                true_edge: true_edge.clone(),
                false_edge: false_edge.clone(),
            },
        )
        .unwrap();
    builder.terminate(yes, Terminator::Return(vec![])).unwrap();
    builder.terminate(no, Terminator::Return(vec![])).unwrap();
    let body = verify_callable(builder.finish()).unwrap();
    let witness = Witness {
        block: entry.id(),
        ordinal: 2,
        result: result.id(),
        left: left.id(),
        right: right.id(),
        predicate: Predicate::LessThan,
        operand_type: ScalarType::I64,
        true_edge: Edge {
            target: yes.id(),
            arguments: vec![],
        },
        false_edge: Edge {
            target: no.id(),
            arguments: vec![],
        },
    };
    let inspector = derivation::Inspector::new(&body);
    assert_eq!(inspector.check(&witness, true), Ok(()));
    assert_eq!(
        inspector.check(&witness, false),
        Err(derivation::Failure::RetainedResult)
    );
    let mut forged = witness.clone();
    forged.predicate = Predicate::Equal;
    assert_eq!(
        inspector.check(&forged, true),
        Err(derivation::Failure::WrongComparison)
    );
    forged = witness.clone();
    forged.operand_type = ScalarType::U64;
    assert_eq!(
        inspector.check(&forged, true),
        Err(derivation::Failure::WrongType)
    );
    forged = witness.clone();
    std::mem::swap(&mut forged.true_edge, &mut forged.false_edge);
    assert_eq!(
        inspector.check(&forged, true),
        Err(derivation::Failure::WrongBranch)
    );
    forged = witness;
    forged.ordinal = 1;
    assert_eq!(
        inspector.check(&forged, true),
        Err(derivation::Failure::WrongSite)
    );
}
