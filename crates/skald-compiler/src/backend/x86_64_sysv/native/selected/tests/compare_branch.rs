//! Synthetic selected form: production selection deliberately retains the old pair.
use super::*;
use crate::backend::{
    placement::{Assignment, CheckReason, Location, Site as PlacementSite},
    selected::{
        EditablePayload, Flow, OperandRole, Representation, RepresentationKind, SelectedBuilder,
    },
    x86_64_sysv::native::{
        check_native_placement, place_native_allocation, produce_native_allocation_draft,
        resources::Gpr,
    },
};
use crate::primitive_comparison::PrimitiveComparisonPredicate as Predicate;

#[test]
fn synthetic_compare_branch_is_verified_described_editable_and_allocatable() {
    for (operand_type, left_constant, right_constant) in [
        (
            plan::ScalarType::I64,
            lir::Constant::I64(1),
            lir::Constant::I64(2),
        ),
        (
            plan::ScalarType::U64,
            lir::Constant::U64(1),
            lir::Constant::U64(2),
        ),
        (
            plan::ScalarType::U8,
            lir::Constant::U8(1),
            lir::Constant::U8(2),
        ),
    ] {
        synthetic_case(operand_type, left_constant, right_constant);
    }
}

fn synthetic_case(
    operand_type: plan::ScalarType,
    left_constant: lir::Constant,
    right_constant: lir::Constant,
) {
    let mut facts = plan::test_fixtures::facts();
    facts.signatures[0].returns = plan::ReturnShape::Scalar(operand_type);
    facts.signatures[0].results = vec![plan::Component {
        ty: operand_type,
        role: plan::ComponentRole::Result,
    }];
    let plan = plan::CheckedPlan::check(facts).unwrap();
    let catalog = TargetDeclarations::new(plan.view()).freeze().unwrap();
    let context = selection_context(&catalog).unwrap();
    let mut lower_builder = lir::DraftBuilder::new(
        plan.view()
            .callable(plan::test_fixtures::source(0))
            .unwrap(),
    )
    .unwrap();
    let entry = lower_builder.reserve_block().unwrap();
    let yes = lower_builder.reserve_block().unwrap();
    let no = lower_builder.reserve_block().unwrap();
    for block in [entry, yes, no] {
        lower_builder.define_block(block, &[]).unwrap();
    }
    lower_builder.set_entry(entry).unwrap();
    let left = lower_builder
        .append(entry, lir::Operation::Constant(left_constant))
        .unwrap()[0];
    let right = lower_builder
        .append(entry, lir::Operation::Constant(right_constant))
        .unwrap()[0];
    let condition = lower_builder
        .append(
            entry,
            lir::Operation::Compare {
                predicate: Predicate::LessThan,
                left,
                right,
            },
        )
        .unwrap()[0];
    lower_builder
        .terminate(
            entry,
            lir::Terminator::Branch {
                condition,
                true_edge: lir::Edge {
                    target: yes,
                    arguments: vec![],
                },
                false_edge: lir::Edge {
                    target: no,
                    arguments: vec![],
                },
            },
        )
        .unwrap();
    lower_builder
        .terminate(yes, lir::Terminator::Return(vec![left]))
        .unwrap();
    lower_builder
        .terminate(no, lir::Terminator::Return(vec![right]))
        .unwrap();
    let lower = lir::verify_callable(lower_builder.finish()).unwrap();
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
    let mut builder = SelectedBuilder::new(&context, owner.key(), Some(&lower)).unwrap();
    let rep = Representation::from_scalar(operand_type, 64).unwrap();
    let left_value = builder.value(rep, None).unwrap();
    let right_value = builder.value(rep, None).unwrap();
    builder.map_origin(&lower, left.id(), left_value).unwrap();
    builder.map_origin(&lower, right.id(), right_value).unwrap();
    let selected_entry = builder.block(&[], None).unwrap();
    let selected_yes = builder.block(&[], None).unwrap();
    let selected_no = builder.block(&[], None).unwrap();
    for (source, target) in [
        (entry, selected_entry),
        (yes, selected_yes),
        (no, selected_no),
    ] {
        builder
            .map_block_origin(&lower, source.id(), target, None)
            .unwrap();
    }
    builder.entry(selected_entry, &[], bindings).unwrap();
    let value = |id| ValueRef {
        value: id,
        representation: rep,
    };
    for (ordinal, (constant, out)) in [(left_constant, left_value), (right_constant, right_value)]
        .into_iter()
        .enumerate()
    {
        builder
            .append(
                selected_entry,
                Instruction::new(
                    Opcode::Constant {
                        constant,
                        out: value(out.id()),
                    },
                    Origin {
                        site: Site::Instruction {
                            block: entry.id(),
                            ordinal,
                        },
                        span: None,
                    },
                    &verifier.resources,
                ),
            )
            .unwrap();
    }
    let terminal = Instruction::new(
        Opcode::IntegerCompareBranch {
            condition: if operand_type == plan::ScalarType::I64 {
                model::IntegerCondition::Less
            } else {
                model::IntegerCondition::Below
            },
            predicate: Predicate::LessThan,
            signed: operand_type == plan::ScalarType::I64,
            operand_type,
            left: value(left_value.id()),
            right: value(right_value.id()),
            compare_site: Site::Instruction {
                block: entry.id(),
                ordinal: 2,
            },
            compare_span: None,
        },
        Origin {
            site: Site::Terminator(entry.id()),
            span: None,
        },
        &verifier.resources,
    );
    let description = terminal.describe();
    assert_eq!(
        (description.flow, description.successors),
        (Flow::Branch, 2)
    );
    assert!(matches!(description.bundle, Some(Bundle::Atomic)));
    assert!(description.ties.is_empty());
    assert_eq!(description.operands.len(), 2);
    assert!(description.operands.iter().all(|operand| {
        operand.role == OperandRole::Use
            && operand.timing == Timing::Early
            && matches!(
                operand.constraint,
                Constraint::Resources { memory: false, .. }
            )
    }));
    assert_eq!(
        description.clobbers,
        [(Timing::Late, verifier.resources.flags())]
    );
    assert!(description.effects.iter().next().is_none());
    assert!(verifier.verify_payload(&terminal, true).is_ok());
    assert!(verifier.verify_payload(&terminal, false).is_err());

    let mut malformed = terminal.clone();
    if let Opcode::IntegerCompareBranch { condition, .. } = &mut malformed.opcode {
        *condition = model::IntegerCondition::Greater;
    }
    assert!(verifier.verify_payload(&malformed, true).is_err());
    let mut malformed = terminal.clone();
    if let Opcode::IntegerCompareBranch { signed, .. } = &mut malformed.opcode {
        *signed = !*signed;
    }
    assert!(verifier.verify_payload(&malformed, true).is_err());
    let mut malformed = terminal.clone();
    if let Opcode::IntegerCompareBranch { operand_type, .. } = &mut malformed.opcode {
        *operand_type = plan::ScalarType::Bool;
    }
    assert!(verifier.verify_payload(&malformed, true).is_err());
    let mut malformed = terminal.clone();
    if let Opcode::IntegerCompareBranch { left, .. } = &mut malformed.opcode {
        left.representation = Representation::new(
            RepresentationKind::Bits,
            if rep.bits() == 8 { 64 } else { 8 },
        )
        .unwrap();
    }
    malformed.refresh();
    assert!(verifier.verify_payload(&malformed, true).is_err());
    let mut malformed = terminal.clone();
    if let Opcode::IntegerCompareBranch { compare_site, .. } = &mut malformed.opcode {
        *compare_site = Site::Terminator(entry.id());
    }
    assert!(verifier.verify_payload(&malformed, true).is_err());
    let mut malformed = terminal.clone();
    malformed.origin.site = Site::Terminator(yes.id());
    assert!(verifier.verify_payload(&malformed, true).is_err());
    let mut malformed = terminal.clone();
    malformed.clobbers.clear();
    assert!(verifier.verify_payload(&malformed, true).is_err());
    let mut edited = terminal.clone();
    edited.replace_use(0, right_value.id()).unwrap();
    assert_eq!(edited.operands()[0].0.value, right_value.id());
    assert!(edited.replace_use(2, left_value.id()).is_err());

    assert!(builder
        .terminate(selected_entry, terminal.clone(), &[(selected_yes, vec![])])
        .is_err());
    builder
        .terminate(
            selected_entry,
            terminal,
            &[(selected_yes, vec![]), (selected_no, vec![])],
        )
        .unwrap();
    let results = abi.entry().results().to_vec();
    for (block, source, result) in [
        (selected_yes, yes, left_value),
        (selected_no, no, right_value),
    ] {
        builder
            .terminate(
                block,
                Instruction::new(
                    Opcode::Return {
                        values: vec![value(result.id())],
                        bindings: results.clone(),
                    },
                    Origin {
                        site: Site::Terminator(source.id()),
                        span: None,
                    },
                    &verifier.resources,
                ),
                &[],
            )
            .unwrap();
    }
    let selected = selected::verify_selected(builder.finish(), &verifier).unwrap();
    let mut dump = String::new();
    selected.dump(&mut dump).unwrap();
    assert!(dump.contains("IntegerCompareBranch") && dump.contains("compare_site"));
    let placed = place_native_allocation(&selected).unwrap();
    assert!(placed.assignments().count() >= 2);
    let frame = crate::backend::x86_64_sysv::native::plan_native_frame(&placed).unwrap();
    let physical =
        crate::backend::x86_64_sysv::native::realize_native(&selected, &placed, &frame).unwrap();
    crate::backend::x86_64_sysv::native::physical::check_fused_fixture(
        &physical,
        rep.bits(),
        operand_type == plan::ScalarType::I64,
    );
    let mut allocation = produce_native_allocation_draft(&selected).unwrap();
    allocation
        .replace_assignment(
            Assignment::Operand {
                site: PlacementSite::Terminal(selected_entry.id()),
                slot: 0,
            },
            Location::Resource(verifier.resources.gpr(Gpr::Rsp, rep.bits()).unwrap()),
        )
        .unwrap();
    assert_eq!(
        check_native_placement(allocation)
            .err()
            .expect("reserved operand rejected")
            .reason,
        CheckReason::Reserved
    );

    let editor = selected.into_editor();
    let mut values = editor.values().collect::<Vec<_>>();
    values.reverse();
    let mut blocks = editor.blocks().collect::<Vec<_>>();
    blocks.reverse();
    let (editor, _) = editor.rebuild(&values, &blocks, &[]).unwrap();
    let rebuilt = editor.finish(&verifier).unwrap();
    let mut rebuilt_dump = String::new();
    rebuilt.dump(&mut rebuilt_dump).unwrap();
    assert!(rebuilt_dump.contains("IntegerCompareBranch"));
}

#[test]
fn direct_integer_branch_omits_comparison_value_and_retest() {
    let mut fused = 0;
    for_sources(
        "fn main() -> i64 { var value: i64 = 2; if (value < 3) { return 1; } return 0; }",
        |context, lower| {
            let selected = select(context, lower).unwrap();
            super::super::compare_branch::check_selected(lower, selected.draft()).unwrap();
            selected
                .visit(|fact| {
                    if let SelectedFact::Terminal {
                        payload: Some(payload),
                        ..
                    } = fact
                    {
                        if let Opcode::IntegerCompareBranch { .. } = payload.opcode() {
                            fused += 1;
                        }
                    }
                    Ok::<_, std::convert::Infallible>(())
                })
                .unwrap();
        },
    );
    assert!(fused > 0);
}

#[test]
fn lower_derivation_rejects_corrupted_selected_claims() {
    use super::super::compare_branch::{check_selected, Failure};

    for_sources(
        "fn main() -> i64 { var value: i64 = 2; if (value < 3) { return 1; } return 0; }",
        |context, lower| {
            for corruption in 0..7 {
                let selected = select(context, lower).unwrap();
                let mut editor = selected.into_editor();
                let mut fused = None;
                editor
                    .draft()
                    .visit(|fact| {
                        if let SelectedFact::Terminal {
                            block,
                            payload: Some(payload),
                            ..
                        } = fact
                        {
                            if let Opcode::IntegerCompareBranch {
                                compare_site:
                                    Site::Instruction {
                                        block: lower_block,
                                        ordinal,
                                    },
                                left,
                                ..
                            } = payload.opcode()
                            {
                                fused = Some((block, *lower_block, *ordinal, left.value));
                            }
                        }
                        Ok::<_, std::convert::Infallible>(())
                    })
                    .unwrap();
                let Some((block, lower_block, ordinal, left_value)) = fused else {
                    continue;
                };
                let result = lower.draft().block_by_id(lower_block).unwrap().instructions[ordinal]
                    .results[0];
                match corruption {
                    0 => editor.corrupt_terminal(block, |payload, _| {
                        if let Opcode::IntegerCompareBranch { compare_site, .. } =
                            &mut payload.opcode
                        {
                            *compare_site = Site::Instruction {
                                block: lower_block,
                                ordinal: 0,
                            };
                        }
                    }),
                    1 => editor.corrupt_terminal(block, |payload, _| {
                        if let Opcode::IntegerCompareBranch { predicate, .. } = &mut payload.opcode
                        {
                            *predicate = Predicate::Equal;
                        }
                    }),
                    2 => editor.corrupt_terminal(block, |payload, _| {
                        if let Opcode::IntegerCompareBranch { signed, .. } = &mut payload.opcode {
                            *signed = false;
                        }
                    }),
                    3 => editor.corrupt_terminal(block, |payload, _| {
                        if let Opcode::IntegerCompareBranch { operand_type, .. } =
                            &mut payload.opcode
                        {
                            *operand_type = plan::ScalarType::U64;
                        }
                    }),
                    4 => editor.corrupt_terminal(block, |payload, _| {
                        if let Opcode::IntegerCompareBranch { right, .. } = &mut payload.opcode {
                            right.value = left_value;
                        }
                    }),
                    5 => editor.corrupt_terminal(block, |_, edges| edges.swap(0, 1)),
                    6 => editor.corrupt_value_origin(result, left_value),
                    _ => unreachable!(),
                }
                let failure =
                    check_selected(lower, editor.draft()).expect_err("forged fusion rejected");
                assert!(
                    matches!(
                        failure,
                        Failure::WrongSite
                            | Failure::WrongSelected
                            | Failure::WrongBranch
                            | Failure::WrongType
                            | Failure::RetainedResult
                            | Failure::WrongComparison
                    ),
                    "{failure:?}"
                );
            }
        },
    );
}

#[test]
fn comparisons_with_other_uses_or_float_operands_keep_materialized_results() {
    let sources = [
        "fn test(a:i64,b:i64)->i64{var flag:bool=a<b;if(flag){return 1;}if(flag){return 2;}return 3;} fn main()->i64{return test(1,2);}",
        "fn test(a:f64,b:f64)->i64{if(a<b){return 1;}return 2;} fn main()->i64{return test(1.0,2.0);}",
    ];
    for source in sources {
        let mut materialized = 0;
        let mut ordinary_branches = 0;
        let mut fused = 0;
        for_sources(source, |context, lower| {
            let selected = select(context, lower).unwrap();
            selected
                .visit(|fact| {
                    match fact {
                        SelectedFact::Instruction { payload, .. }
                            if matches!(
                                payload.opcode(),
                                Opcode::IntegerCompare { .. } | Opcode::FloatCompare { .. }
                            ) =>
                        {
                            materialized += 1
                        }
                        SelectedFact::Terminal {
                            payload: Some(payload),
                            ..
                        } => match payload.opcode() {
                            Opcode::Branch { .. } => ordinary_branches += 1,
                            Opcode::IntegerCompareBranch { .. } => fused += 1,
                            _ => {}
                        },
                        _ => {}
                    }
                    Ok::<_, std::convert::Infallible>(())
                })
                .unwrap();
        });
        assert!(materialized > 0 && ordinary_branches > 0);
        assert_eq!(fused, 0);
    }
}
