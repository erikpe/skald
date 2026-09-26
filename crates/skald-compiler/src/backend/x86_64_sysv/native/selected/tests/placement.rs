//! A genuine native selected callable can be checked without stack homes.
use super::*;
use crate::backend::{
    placement::{
        Assignment, CheckReason, Location, PlacementDraft, Site as PlacementSite, Storage,
        StorageLifetime, StoragePurpose, Transfer, TransferKind, TransferPoint, TransferValue,
    },
    x86_64_sysv::native::{
        check_native_placement,
        resources::{Gpr, NativeResources},
    },
};
#[test]
fn native_register_placement_is_checked_against_canonical_target_facts() {
    let mut facts = plan::test_fixtures::facts();
    facts.signatures[0].returns = plan::ReturnShape::Scalar(plan::ScalarType::I64);
    facts.signatures[0].results = vec![plan::Component {
        ty: plan::ScalarType::I64,
        role: plan::ComponentRole::Result,
    }];
    let plan = plan::CheckedPlan::check(facts).unwrap();
    let catalog = TargetDeclarations::new(plan.view()).freeze().unwrap();
    let context = selection_context(&catalog).unwrap();
    let mut lower = lir::DraftBuilder::new(
        plan.view()
            .callable(plan::test_fixtures::source(0))
            .unwrap(),
    )
    .unwrap();
    let entry = lower.reserve_block().unwrap();
    lower.define_block(entry, &[]).unwrap();
    lower.set_entry(entry).unwrap();
    let value = lower
        .append(entry, lir::Operation::Constant(lir::Constant::I64(7)))
        .unwrap()[0];
    lower
        .terminate(entry, lir::Terminator::Return(vec![value]))
        .unwrap();
    let lower = lir::verify_callable(lower.finish()).unwrap();
    let selected = select(&context, &lower).unwrap();
    let resources = NativeResources::for_profile(plan.view().profile()).unwrap();
    for register in [Gpr::Rax, Gpr::Rbx, Gpr::Rsp] {
        let mut draft = PlacementDraft::new(&selected);
        selected
            .visit(|fact| {
                match fact {
                    SelectedFact::Instruction {
                        block,
                        ordinal,
                        payload,
                    } => {
                        for slot in 0..payload.describe().operands.len() {
                            draft
                                .assign(
                                    Assignment::Operand {
                                        site: PlacementSite::Instruction { block, ordinal },
                                        slot,
                                    },
                                    Location::Resource(resources.gpr(register, 64)?),
                                )
                                .unwrap();
                        }
                    }
                    SelectedFact::Terminal {
                        block,
                        payload: Some(payload),
                        ..
                    } => {
                        for slot in 0..payload.describe().operands.len() {
                            draft
                                .assign(
                                    Assignment::Operand {
                                        site: PlacementSite::Terminal(block),
                                        slot,
                                    },
                                    Location::Resource(resources.gpr(Gpr::Rax, 64)?),
                                )
                                .unwrap();
                        }
                    }
                    _ => {}
                }
                Ok::<_, selected::ResourceError>(())
            })
            .unwrap();
        let result = check_native_placement(draft);
        match register {
            Gpr::Rax => {
                let checked = result.unwrap();
                let frame =
                    crate::backend::x86_64_sysv::native::plan_native_frame(&checked).unwrap();
                assert_eq!(frame.bytes(), 0);
                let physical = crate::backend::x86_64_sysv::native::realize_native(
                    &selected, &checked, &frame,
                )
                .unwrap();
                crate::backend::x86_64_sysv::native::check_native_physical(
                    physical, &selected, &checked, &frame,
                )
                .unwrap();
            }
            Gpr::Rsp => assert_eq!(result.err().unwrap().reason, CheckReason::Reserved),
            Gpr::Rbx => assert_eq!(result.err().unwrap().reason, CheckReason::MissingValue),
            _ => unreachable!(),
        }
    }
}

#[test]
fn genuine_native_call_results_are_established_after_caller_clobbers() {
    let resources = NativeResources::new().unwrap();
    let rax = resources.gpr(Gpr::Rax, 64).unwrap();
    let mut calls = 0;
    for_sources(
        "fn main() -> i64 { return 7; } fn invoke() -> i64 { return main(); }",
        |context, lower| {
            let selected = select(context, lower).unwrap();
            let mut draft = PlacementDraft::new(&selected);
            selected
                .visit(|fact| {
                    match fact {
                        SelectedFact::Instruction {
                            block,
                            ordinal,
                            payload,
                        } => {
                            if matches!(payload.opcode(), Opcode::Call(_)) {
                                calls += 1;
                            }
                            for slot in 0..payload.describe().operands.len() {
                                draft
                                    .assign(
                                        Assignment::Operand {
                                            site: PlacementSite::Instruction { block, ordinal },
                                            slot,
                                        },
                                        Location::Resource(rax),
                                    )
                                    .unwrap();
                            }
                        }
                        SelectedFact::Terminal {
                            block,
                            payload: Some(payload),
                            ..
                        } => {
                            for slot in 0..payload.describe().operands.len() {
                                draft
                                    .assign(
                                        Assignment::Operand {
                                            site: PlacementSite::Terminal(block),
                                            slot,
                                        },
                                        Location::Resource(rax),
                                    )
                                    .unwrap();
                            }
                        }
                        _ => {}
                    }
                    Ok::<_, std::convert::Infallible>(())
                })
                .unwrap();
            assert!(check_native_placement(draft).is_ok());
        },
    );
    assert_eq!(calls, 1);
}

#[test]
fn native_memory_move_recipes_validate_scratch_and_kill_its_old_contents() {
    let resources = NativeResources::new().unwrap();
    let rax = resources.gpr(Gpr::Rax, 64).unwrap();
    for_sources("fn main() -> i64 { return 7; }", |context, lower| {
        let selected = select(context, lower).unwrap();
        let mut constant = None;
        selected
            .visit(|fact| {
                if let SelectedFact::Instruction {
                    block,
                    ordinal,
                    payload,
                } = fact
                {
                    if let Opcode::Constant { out, .. } = payload.opcode() {
                        constant = Some((block, ordinal, *out));
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
        let (block, ordinal, out) = constant.unwrap();
        for scratch in [None, Some(Gpr::R10), Some(Gpr::Rax), Some(Gpr::Rsp)] {
            let mut draft = PlacementDraft::new(&selected);
            draft
                .assign(
                    Assignment::Operand {
                        site: PlacementSite::Instruction { block, ordinal },
                        slot: 0,
                    },
                    Location::Resource(rax),
                )
                .unwrap();
            draft
                .assign(
                    Assignment::Operand {
                        site: PlacementSite::Terminal(block),
                        slot: 0,
                    },
                    Location::Resource(rax),
                )
                .unwrap();
            let home = Storage {
                representation: out.representation,
                bytes: 8,
                alignment: 8,
                purpose: StoragePurpose::Home(out.value),
                lifetime: StorageLifetime::WholeCallable,
            };
            let first = draft.storage(home.clone());
            let second = draft.storage(home);
            let point = TransferPoint::After(PlacementSite::Instruction { block, ordinal });
            let transfer = |source, destination, scratch| Transfer {
                value: TransferValue::Selected(out.value),
                source,
                destination,
                source_representation: out.representation,
                destination_representation: out.representation,
                kind: TransferKind::Copy,
                scratch,
            };
            draft.transfer(
                point,
                transfer(Location::Resource(rax), Location::Storage(first), vec![]),
            );
            draft.transfer(
                point,
                transfer(
                    Location::Storage(first),
                    Location::Storage(second),
                    scratch
                        .map(|register| resources.gpr(register, 64).unwrap())
                        .into_iter()
                        .collect(),
                ),
            );
            let result = check_native_placement(draft);
            match scratch {
                Some(Gpr::R10) => {
                    let checked = result.unwrap();
                    let frame =
                        crate::backend::x86_64_sysv::native::plan_native_frame(&checked).unwrap();
                    assert_eq!(frame.bytes(), 16);
                    assert_eq!(frame.storage(first).unwrap().offset, -8);
                    assert_eq!(frame.storage(second).unwrap().offset, -16);
                    crate::backend::x86_64_sysv::native::realize_native(
                        &selected, &checked, &frame,
                    )
                    .unwrap();
                }
                Some(Gpr::Rax) => {
                    assert_eq!(result.err().unwrap().reason, CheckReason::MissingValue)
                }
                _ => assert_eq!(result.err().unwrap().reason, CheckReason::Scratch),
            }
        }
    });
}

#[test]
fn baseline_accepts_complete_native_pipeline_with_calls_pressure_tracing_and_entry() {
    use crate::backend::x86_64_sysv::native::place_native_baseline;
    let sources=[
        "extern fn foreign(a:i64,b:f64)->i64; fn identity(a:i64)->i64{return a;} fn invoke(f:fn(i64)->i64,a:i64)->i64{return f(a)+a;} fn main()->i64{return foreign(invoke(identity,7),2.5);}",
        "fn calculate(a:i64,b:i64,c:u64,f:f64)->i64 {var remaining:i64=a; var result:i64=1; while(remaining>0){result=result/b + result%b; result=result<<c; result=result+(i64)f; remaining=remaining-1;} return result;} fn main()->i64{return 0;}",
        "fn compare(a:f64,b:f64)->bool{return a != b;} fn negate(a:f64)->f64{return -a;} fn byte(a:u8,b:u8)->u8{return a*b;} fn main()->i64{return 0;}",
        "fn ordinary(a:u64,b:u64)->u64{return ((a&b)|(a^b))+(a-b)*b;} fn float_math(a:f64,b:f64)->f64{return (a+b)*(a-b)/b;} fn divide(a:u8,b:u8)->u8{return a/b+a%b;} fn unsigned(a:u64,b:u64)->u64{return a/b+a%b;} fn logical(a:bool)->bool{return !a;} fn main()->i64{return 0;}",
        "fn pressure(a:i64,b:i64,c:i64,d:i64,e:i64,f:i64,g:i64,h:f64,i:f64,j:f64,k:f64,l:f64,m:f64,n:f64,o:f64,p:f64)->f64{return (f64)g+p;} fn main()->i64{return (i64)pressure(1,2,3,4,5,6,7,1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0);}",
        "extern fn pressure(a:i64,b:i64,c:i64,d:i64,e:i64,f:i64,g:i64,h:f64,i:f64,j:f64,k:f64,l:f64,m:f64,n:f64,o:f64,p:f64)->f64; fn main()->i64{return (i64)pressure(1,2,3,4,5,6,7,1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0);}",
    ];
    for source in sources {
        for trace in [false, true] {
            super::calls::complete(source, trace, |context, lower| {
                let selected = select(context, lower).unwrap();
                let checked =
                    place_native_baseline(&selected).unwrap_or_else(|e| panic!("{e:?}\n{source}"));
                checked.require_selected(&selected).unwrap();
                let homes: Vec<_> = checked
                    .storage()
                    .iter()
                    .filter_map(|s| {
                        if let StoragePurpose::Home(v) = s.purpose {
                            Some(v)
                        } else {
                            None
                        }
                    })
                    .collect();
                let unique: std::collections::BTreeSet<_> = homes.iter().collect();
                assert_eq!(homes.len(), unique.len());
            });
        }
    }
    for from in ["i64", "u64", "u8", "bool", "f64"] {
        for to in ["i64", "u64", "u8", "bool", "f64"] {
            let source = format!(
                "fn convert(value:{from})->{to}{{return ({to})value;}} fn main()->i64{{return 0;}}"
            );
            super::calls::complete(&source, false, |context, lower| {
                let selected = select(context, lower).unwrap();
                place_native_baseline(&selected).unwrap_or_else(|e| panic!("{e:?}: {from}->{to}"));
            });
        }
    }
}

#[test]
fn allocation_edit_corruption_has_no_authority_over_checked_placement() {
    use crate::backend::{
        allocation::{AllocationPilotError, IdentityCorruption},
        x86_64_sysv::native::{
            produce_native_allocation_pilot,
            produce_native_allocation_pilot_with_identity_corruption,
        },
    };

    let source = concat!(
        "fn pressure(a:i64,b:i64,c:i64,d:i64,e:i64,f:i64,g:i64,h:i64,",
        "i:i64,j:i64,k:i64,l:i64,m:i64,n:i64,o:i64,p:i64)->i64{",
        "return a+b+c+d+e+f+g+h+i+j+k+l+m+n+o+p;}",
        "fn main()->i64{return 0;}"
    );
    let resources = NativeResources::new().unwrap();
    let wrong_view = Location::Resource(resources.gpr(Gpr::Rax, 32).unwrap());
    let mut exercised = 0;
    for_sources(source, |context, lower| {
        let selected = select(context, lower).unwrap();
        let Ok(draft) = produce_native_allocation_pilot(&selected) else {
            return;
        };
        if draft.spill_slot_count() == 0 || draft.transfers(TransferPoint::Entry).len() < 2 {
            return;
        }
        check_native_placement(produce_native_allocation_pilot(&selected).unwrap()).unwrap();
        assert!(matches!(
            produce_native_allocation_pilot_with_identity_corruption(
                &selected,
                IdentityCorruption::Missing,
            ),
            Err(AllocationPilotError::MissingEditIdentity(_))
        ));
        let ambiguous = produce_native_allocation_pilot_with_identity_corruption(
            &selected,
            IdentityCorruption::Ambiguous,
        )
        .err()
        .expect("corruption must be rejected");
        assert!(
            matches!(
                ambiguous,
                AllocationPilotError::AmbiguousEditIdentity { .. }
            ),
            "{ambiguous:?}"
        );
        let first = draft.transfers(TransferPoint::Entry)[0].clone();

        let mut missing = produce_native_allocation_pilot(&selected).unwrap();
        assert!(missing.remove_transfer(TransferPoint::Entry, 0).is_some());
        assert!(check_native_placement(missing).is_err());

        let mut wrong_token = produce_native_allocation_pilot(&selected).unwrap();
        let replacement = wrong_token
            .transfers(TransferPoint::Entry)
            .iter()
            .map(|transfer| transfer.value)
            .find(|value| *value != first.value)
            .unwrap();
        let mut corrupt = first.clone();
        corrupt.value = replacement;
        wrong_token
            .replace_transfer(TransferPoint::Entry, 0, corrupt)
            .unwrap();
        assert!(check_native_placement(wrong_token).is_err());

        let mut wrong_width = produce_native_allocation_pilot(&selected).unwrap();
        let mut corrupt = first.clone();
        corrupt.destination = wrong_view;
        wrong_width
            .replace_transfer(TransferPoint::Entry, 0, corrupt)
            .unwrap();
        assert!(check_native_placement(wrong_width).is_err());

        exercised += 1;
    });
    assert!(exercised > 0);
}

#[test]
fn allocation_pilot_bridges_exact_abi_slots_and_derives_preservation() {
    use crate::backend::{
        placement::{StoragePurpose, TransferValue},
        selected::{AbiLocation, Constraint, OperandRole},
        x86_64_sysv::native::produce_native_allocation_pilot,
    };

    let source = concat!(
        "fn wide(a:i64,b:i64,c:i64,d:i64,e:i64,f:i64,g:i64,",
        "x1:f64,x2:f64,x3:f64,x4:f64,x5:f64,x6:f64,x7:f64,x8:f64,x9:f64)->i64{",
        "return a+b+c+d+e+f+g+(i64)(x1+x2+x3+x4+x5+x6+x7+x8+x9);}",
        "fn bump(value:i64)->i64{return value+1;}",
        "fn preserve(callback:fn(i64)->i64,value:i64)->i64{",
        "var a:i64=value+1;var b:i64=value+2;var c:i64=value+3;var d:i64=value+4;",
        "var called:i64=callback(value);return a+b+c+d+called;}",
        "fn main()->i64{return wide(1,2,3,4,5,6,7,1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0)",
        "+preserve(bump,2);}",
    );
    let mut stack_inputs = 0;
    let mut stack_operands = 0;
    let mut selective_preservation = false;
    let mut rejected_missing_bridge = false;
    for_sources(source, |context, lower| {
        let selected = select(context, lower).unwrap();
        let draft = produce_native_allocation_pilot(&selected).unwrap();
        let callable_signature = selected
            .draft()
            .context()
            .binding(selected.receipt().key())
            .unwrap()
            .signature_id();
        let abi = selected.draft().abi().unwrap();
        for (slot, binding) in abi.inputs().iter().enumerate() {
            if let AbiLocation::Slot { area, index } = binding.location {
                stack_inputs += 1;
                assert_eq!(
                    draft.assignment(Assignment::Input(slot)),
                    Some(Location::Abi {
                        signature: callable_signature,
                        area,
                        index,
                    })
                );
            }
        }
        selected
            .visit::<()>(|fact| {
                let (site, payload) = match fact {
                    SelectedFact::Instruction {
                        block,
                        ordinal,
                        payload,
                    } => (PlacementSite::Instruction { block, ordinal }, payload),
                    SelectedFact::Terminal {
                        block,
                        payload: Some(payload),
                        ..
                    } => (PlacementSite::Terminal(block), payload),
                    _ => return Ok(()),
                };
                let description = payload.describe();
                let signature = description.call_signature.unwrap_or(callable_signature);
                for (slot, operand) in description.operands.iter().enumerate() {
                    let Constraint::AbiSlot { area, index } = operand.constraint else {
                        continue;
                    };
                    stack_operands += 1;
                    let abi = Location::Abi {
                        signature,
                        area,
                        index,
                    };
                    assert_eq!(
                        draft.assignment(Assignment::Operand { site, slot }),
                        Some(abi)
                    );
                    let point = match operand.role {
                        OperandRole::Use => TransferPoint::Before(site),
                        OperandRole::Definition => TransferPoint::After(site),
                    };
                    assert!(draft.transfers(point).iter().any(|transfer| {
                        transfer.value == TransferValue::Selected(operand.value)
                            && match operand.role {
                                OperandRole::Use => transfer.destination == abi,
                                OperandRole::Definition => transfer.source == abi,
                            }
                    }));
                }
                Ok(())
            })
            .unwrap();
        let saved = draft
            .storage_requirements()
            .iter()
            .filter(|storage| matches!(storage.purpose, StoragePurpose::CalleeSave(_)))
            .count();
        let promised = NativeResources::new().unwrap().preserved_units().len();
        selective_preservation |= saved > 0 && saved < promised;

        if !rejected_missing_bridge {
            let mut corrupt = draft.clone_for_test();
            let mut removed = false;
            selected
                .visit::<()>(|fact| {
                    if removed {
                        return Ok(());
                    }
                    let (site, payload) = match fact {
                        SelectedFact::Instruction {
                            block,
                            ordinal,
                            payload,
                        } => (PlacementSite::Instruction { block, ordinal }, payload),
                        SelectedFact::Terminal {
                            block,
                            payload: Some(payload),
                            ..
                        } => (PlacementSite::Terminal(block), payload),
                        _ => return Ok(()),
                    };
                    if let Some(operand) =
                        payload.describe().operands.iter().find(|operand| {
                            matches!(operand.constraint, Constraint::AbiSlot { .. })
                        })
                    {
                        let point = match operand.role {
                            OperandRole::Use => TransferPoint::Before(site),
                            OperandRole::Definition => TransferPoint::After(site),
                        };
                        if let Some(index) = corrupt.transfers(point).iter().position(|transfer| {
                            transfer.value == TransferValue::Selected(operand.value)
                        }) {
                            corrupt.remove_transfer(point, index).unwrap();
                            removed = true;
                        }
                    }
                    Ok(())
                })
                .unwrap();
            if removed {
                assert!(check_native_placement(corrupt).is_err());
                rejected_missing_bridge = true;
            }
        }
        check_native_placement(draft).unwrap();
    });
    assert!(stack_inputs > 0);
    assert!(stack_operands > 0);
    assert!(selective_preservation);
    assert!(rejected_missing_bridge);
}

#[test]
fn allocation_pilot_places_traced_scratch_bundles() {
    use crate::backend::x86_64_sysv::native::produce_native_allocation_pilot;

    let source = concat!(
        "fn exercise(byte:u8,bits:u64,count:u64,value:f64)->i64{",
        "var product:u8=byte*3u8;var shifted:u64=bits<<count;",
        "var quotient:i64=(i64)shifted/2;var negative:f64=-value;",
        "if(negative<0.0){return quotient+(i64)product+(i64)negative;}return 0;}",
        "fn main()->i64{return exercise(8u8,10u,1u,2.5);}",
    );
    let mut scratch_assignments = 0;
    super::calls::complete(source, true, |context, lower| {
        let selected = select(context, lower).unwrap();
        let draft = produce_native_allocation_pilot(&selected)
            .unwrap_or_else(|error| panic!("{:?}: {error}", lower.receipt().owner().key()));
        selected
            .visit::<()>(|fact| {
                let (site, payload) = match fact {
                    SelectedFact::Instruction {
                        block,
                        ordinal,
                        payload,
                    } => (PlacementSite::Instruction { block, ordinal }, payload),
                    SelectedFact::Terminal {
                        block,
                        payload: Some(payload),
                        ..
                    } => (PlacementSite::Terminal(block), payload),
                    _ => return Ok(()),
                };
                if let Some(Bundle::Bounded { scratch, .. }) = payload.describe().bundle {
                    let mut resources = std::collections::BTreeSet::new();
                    for (group, request) in scratch.iter().enumerate() {
                        for slot in 0..usize::from(request.count.get()) {
                            let Some(Location::Resource(view)) =
                                draft.assignment(Assignment::Scratch { site, group, slot })
                            else {
                                panic!("bounded scratch must have a physical resource");
                            };
                            assert!(
                                resources.insert(view),
                                "scratch coordinates must be distinct"
                            );
                            scratch_assignments += 1;
                        }
                    }
                }
                Ok(())
            })
            .unwrap();
        check_native_placement(draft)
            .unwrap_or_else(|error| panic!("{:?}: {error:?}", lower.receipt().owner().key()));
    });
    assert!(scratch_assignments > 0);
}

#[test]
fn allocation_pilot_publishes_only_independently_checked_register_residences() {
    use crate::backend::x86_64_sysv::native::{
        check_native_physical, plan_native_frame, produce_native_allocation_pilot, realize_native,
    };

    for_sources(
        "fn identity(value:i64)->i64{return value;}fn main()->i64{return identity(7);}",
        |context, lower| {
            let selected = select(context, lower).unwrap();
            let draft = produce_native_allocation_pilot(&selected)
                .unwrap_or_else(|error| panic!("{:?}: {error}", lower.receipt().owner().key()));
            let checked = check_native_placement(draft).unwrap();
            assert!(
                checked
                    .storage()
                    .iter()
                    .all(|storage| !matches!(storage.purpose, StoragePurpose::Home(_))),
                "the pilot must not retain baseline general homes"
            );
            assert!(checked
                .assignments()
                .filter(|(assignment, _)| matches!(
                    assignment,
                    Assignment::Operand { .. } | Assignment::Parameter { .. }
                ))
                .all(|(_, location)| matches!(location, Location::Resource(_))));
            let frame = plan_native_frame(&checked).unwrap();
            let physical = realize_native(&selected, &checked, &frame).unwrap();
            check_native_physical(physical, &selected, &checked, &frame).unwrap();

            let replacement = select(context, lower).unwrap();
            assert!(produce_native_allocation_pilot(&selected)
                .unwrap()
                .require_selected(&replacement)
                .is_err());
        },
    );
}

#[test]
fn allocation_pilot_output_has_no_authority_after_assignment_corruption() {
    use crate::backend::x86_64_sysv::native::produce_native_allocation_pilot;

    let resources = NativeResources::new().unwrap();
    let rbx = resources.gpr(Gpr::Rbx, 64).unwrap();
    let eax = resources.gpr(Gpr::Rax, 32).unwrap();
    for_sources("fn main()->i64{return 7;}", |context, lower| {
        let selected = select(context, lower).unwrap();
        let mut terminal = None;
        selected
            .visit::<()>(|fact| {
                if let SelectedFact::Terminal { block, .. } = fact {
                    terminal = Some(Assignment::Operand {
                        site: PlacementSite::Terminal(block),
                        slot: 0,
                    });
                }
                Ok(())
            })
            .unwrap();
        let terminal = terminal.unwrap();

        let mut wrong_fixed = produce_native_allocation_pilot(&selected).unwrap();
        wrong_fixed
            .replace_assignment(terminal, Location::Resource(rbx))
            .unwrap();
        assert!(check_native_placement(wrong_fixed).is_err());

        let mut wrong_view = produce_native_allocation_pilot(&selected).unwrap();
        wrong_view
            .replace_assignment(terminal, Location::Resource(eax))
            .unwrap();
        assert!(check_native_placement(wrong_view).is_err());
    });
}

#[test]
fn allocation_pilot_ties_and_edges_remain_independently_checked() {
    use crate::backend::x86_64_sysv::native::produce_native_allocation_pilot;

    let resources = NativeResources::new().unwrap();
    let r10 = Location::Resource(resources.gpr(Gpr::R10, 64).unwrap());
    let r11 = Location::Resource(resources.gpr(Gpr::R11, 64).unwrap());

    let mut tied_corruptions = 0;
    for_sources(
        "fn double(value:i64)->i64{return value+value;}fn main()->i64{return double(7);}",
        |context, lower| {
            let selected = select(context, lower).unwrap();
            let mut tie = None;
            selected
                .visit::<()>(|fact| {
                    if let SelectedFact::Instruction {
                        block,
                        ordinal,
                        payload,
                    } = fact
                    {
                        if let Some(link) = payload.describe().ties.first() {
                            tie = Some((
                                Assignment::Operand {
                                    site: PlacementSite::Instruction { block, ordinal },
                                    slot: link.input,
                                },
                                Assignment::Operand {
                                    site: PlacementSite::Instruction { block, ordinal },
                                    slot: link.output,
                                },
                            ));
                        }
                    }
                    Ok(())
                })
                .unwrap();
            if let Some((input, output)) = tie {
                let mut draft = produce_native_allocation_pilot(&selected).unwrap();
                draft.replace_assignment(input, r10).unwrap();
                draft.replace_assignment(output, r11).unwrap();
                assert!(check_native_placement(draft).is_err());
                tied_corruptions += 1;
            }
        },
    );
    assert!(tied_corruptions > 0);

    let mut facts = plan::test_fixtures::facts();
    facts.signatures[0].returns = plan::ReturnShape::Scalar(plan::ScalarType::I64);
    facts.signatures[0].results = vec![plan::Component {
        ty: plan::ScalarType::I64,
        role: plan::ComponentRole::Result,
    }];
    let plan = plan::CheckedPlan::check(facts).unwrap();
    let key = plan::test_fixtures::source(0);
    let mut builder = lir::DraftBuilder::new(plan.view().callable(key).unwrap()).unwrap();
    let entry = builder.reserve_block().unwrap();
    let left = builder.reserve_block().unwrap();
    let right = builder.reserve_block().unwrap();
    let join = builder.reserve_block().unwrap();
    let parameter = builder.reserve_value(plan::ScalarType::I64, None).unwrap();
    for (block, parameters) in [
        (entry, vec![]),
        (left, vec![]),
        (right, vec![]),
        (join, vec![parameter]),
    ] {
        builder.define_block(block, &parameters).unwrap();
    }
    builder.set_entry(entry).unwrap();
    let condition = builder
        .append(entry, lir::Operation::Constant(lir::Constant::Bool(true)))
        .unwrap()[0];
    builder
        .terminate(
            entry,
            lir::Terminator::Branch {
                condition,
                true_edge: lir::Edge {
                    target: left,
                    arguments: vec![],
                },
                false_edge: lir::Edge {
                    target: right,
                    arguments: vec![],
                },
            },
        )
        .unwrap();
    let left_value = builder
        .append(left, lir::Operation::Constant(lir::Constant::I64(11)))
        .unwrap()[0];
    builder
        .terminate(
            left,
            lir::Terminator::Jump(lir::Edge {
                target: join,
                arguments: vec![left_value],
            }),
        )
        .unwrap();
    let right_value = builder
        .append(right, lir::Operation::Constant(lir::Constant::I64(22)))
        .unwrap()[0];
    builder
        .terminate(
            right,
            lir::Terminator::Jump(lir::Edge {
                target: join,
                arguments: vec![right_value],
            }),
        )
        .unwrap();
    builder
        .terminate(join, lir::Terminator::Return(vec![parameter]))
        .unwrap();
    let lower = lir::verify_callable(builder.finish()).unwrap();
    let catalog = TargetDeclarations::new(plan.view()).freeze().unwrap();
    let context = selection_context(&catalog).unwrap();
    let selected = select(&context, &lower).unwrap();
    let mut parameter_assignment = None;
    let mut edge_assignment = None;
    selected
        .visit::<()>(|fact| {
            match fact {
                SelectedFact::Block { id, parameters, .. } if !parameters.is_empty() => {
                    parameter_assignment = Some(Assignment::Parameter { block: id, slot: 0 });
                }
                SelectedFact::Terminal { block, edges, .. } => {
                    for (edge, (_, arguments)) in edges.iter().enumerate() {
                        if !arguments.is_empty() {
                            edge_assignment = Some(Assignment::EdgeArgument {
                                block,
                                edge,
                                slot: 0,
                            });
                        }
                    }
                }
                _ => {}
            }
            Ok(())
        })
        .unwrap();
    let mut draft = produce_native_allocation_pilot(&selected).unwrap();
    draft
        .replace_assignment(parameter_assignment.unwrap(), r10)
        .unwrap();
    draft
        .replace_assignment(edge_assignment.unwrap(), r11)
        .unwrap();
    assert!(check_native_placement(draft).is_err());
}

#[test]
fn repeated_fixed_uses_are_materialized_and_independently_checked() {
    use crate::backend::{
        allocation::checked_x86_summary, x86_64_sysv::native::produce_native_allocation_pilot,
    };

    let source = concat!(
        "class Counter{value:i64;init(value:i64){self.value=value;}}",
        "fn mixed(ref source:Counter,a:i64,b:i64,c:i64,d:i64,e:i64,",
        "x0:f64,x1:f64,x2:f64,x3:f64,x4:f64,x5:f64,x6:f64,x7:f64,",
        "mut ref destination:Counter,x8:f64,amount:i64)->unit{",
        "destination.value=destination.value+source.value+amount;}",
        "fn main()->i64{var source:Counter=Counter(2);",
        "var destination:Counter=Counter(3);",
        "mixed(source,10,20,30,40,50,1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,",
        "destination,9.5,7);return destination.value;}"
    );
    let mut exercised = 0;
    for_sources(source, |context, lower| {
        let selected = select(context, lower).unwrap();
        let summary = checked_x86_summary(&selected).unwrap();
        if !summary
            .view
            .instructions
            .iter()
            .any(|instruction| instruction.family == Some("fixed-copy"))
        {
            return;
        }
        let draft = produce_native_allocation_pilot(&selected).unwrap();
        check_native_placement(draft).unwrap();
        exercised += 1;
    });
    assert!(exercised > 0);
}

#[test]
fn long_lived_inputs_survive_critical_edge_merges() {
    use crate::backend::x86_64_sysv::native::produce_native_allocation_pilot;

    let source = concat!(
        "class Value{init(){}destroy{}}",
        "fn forward(value:Value?)->Value?{return value;}",
        "fn main()->i64{var result:Value?=forward(none);",
        "if(result is none){return 0;}return 1;}"
    );
    let mut exercised = 0;
    for_sources(source, |context, lower| {
        let selected = select(context, lower).unwrap();
        let draft = produce_native_allocation_pilot(&selected).unwrap();
        check_native_placement(draft).unwrap();
        exercised += 1;
    });
    assert!(exercised > 0);
}

#[test]
fn allocation_entry_imports_preserve_fixed_inputs_and_legalize_fixed_copy_homes() {
    use crate::backend::x86_64_sysv::native::produce_native_allocation_pilot;

    let source = concat!(
        "class Value{field:i64;init(field:i64){self.field=field;}",
        "copy(ref other:Value){self.field=other.field;}",
        "assign(ref other:Value){self.field=other.field;}destroy{}}",
        "fn crowded(a:i64,b:i64,c:i64,d:i64,e:i64,f:i64,value:Value,",
        "ref alias:Value,tail:i64)->i64{value=alias;",
        "return a+b+c+d+e+f+value.field+alias.field+tail;}",
        "fn main()->i64{var source:Value=Value(10);",
        "return crowded(1,2,3,4,5,6,source,source,7);}"
    );
    let mut fixed_home_transfers = 0;
    for_sources(source, |context, lower| {
        let selected = select(context, lower).unwrap();
        let draft = produce_native_allocation_pilot(&selected).unwrap();
        for transfer in draft.transfers(TransferPoint::Entry) {
            if matches!(transfer.destination, Location::Spill(_)) {
                assert!(matches!(transfer.source, Location::Resource(_)));
                fixed_home_transfers += 1;
            }
        }
        check_native_placement(draft).unwrap();
    });
    assert!(fixed_home_transfers > 0);
}
