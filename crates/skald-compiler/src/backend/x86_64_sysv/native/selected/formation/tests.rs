use super::*;
use crate::backend::lir::Terminator;
use crate::backend::{
    lir::{
        verify_callable, AddressStride, DraftBuilder, Edge, LifetimeDisposition,
        MemoryRepresentation, Object, ObjectRole, ScalarDomainEvidence,
    },
    plan::{
        test_fixtures::{facts, source},
        CheckedPlan, Component, ComponentRole, LayoutFact, ReturnShape, ScalarType,
    },
};

fn object(size: usize) -> Object {
    Object {
        layout: LayoutFact {
            size,
            alignment: 8,
            disposition: LayoutDisposition::Addressable,
        },
        role: ObjectRole::SemanticStorage,
        lifetime: LifetimeDisposition::WholeCallable,
        origin: None,
    }
}

fn unit_builder(plan: &CheckedPlan) -> (DraftBuilder<'_>, crate::backend::lir::BlockHandle<'_>) {
    let mut builder = DraftBuilder::new(plan.view().callable(source(0)).unwrap()).unwrap();
    let entry = builder.reserve_block().unwrap();
    builder.define_block(entry, &[]).unwrap();
    builder.set_entry(entry).unwrap();
    (builder, entry)
}

fn memory() -> crate::backend::lir::MemoryRepresentation {
    MemoryRepresentation {
        scalar: ScalarType::U64,
        bytes: 8,
        alignment: 8,
    }
}

#[test]
fn constant_offset_and_identity_slice_forms_and_is_pruned_to_a_fixed_point() {
    let plan = CheckedPlan::check(facts()).unwrap();
    let (mut builder, entry) = unit_builder(&plan);
    let object = builder.declare_object(object(32)).unwrap();
    let root = builder
        .append(entry, Operation::ObjectAddress(object))
        .unwrap()[0];
    let offset = builder
        .append(entry, Operation::Constant(Constant::U64(8)))
        .unwrap()[0];
    let displaced = builder
        .append(entry, Operation::ByteOffset { base: root, offset })
        .unwrap()[0];
    let identity = builder
        .append(
            entry,
            Operation::Convert {
                conversion: Conversion::Identity,
                value: displaced,
                target: ScalarType::DataAddress,
                evidence: None,
            },
        )
        .unwrap()[0];
    let stored = builder
        .append(entry, Operation::Constant(Constant::U64(7)))
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Store {
                address: identity,
                value: stored,
                representation: memory(),
            },
        )
        .unwrap();
    builder
        .append(
            entry,
            Operation::Load {
                address: identity,
                representation: memory(),
            },
        )
        .unwrap();
    builder
        .terminate(entry, Terminator::Return(vec![]))
        .unwrap();
    let body = verify_callable(builder.finish()).unwrap();
    let plan = FormationPlan::analyze(&body);
    for ordinal in [5, 6] {
        assert_eq!(
            plan.address(Site::Instruction {
                block: entry.id(),
                ordinal,
            }),
            AddressDecision::Object {
                object: object.id(),
                displacement: 8,
            }
        );
    }
    assert_eq!(
        plan.omitted_values(),
        &[root.id(), offset.id(), displaced.id(), identity.id()]
            .into_iter()
            .collect()
    );
    assert!(!plan.omits(stored.id()));
    assert_eq!(
        plan.metrics(),
        FormationMetrics {
            eligible_accesses: 2,
            formed_accesses: 2,
            ..FormationMetrics::default()
        }
    );
}

#[test]
fn escaping_formed_address_retains_its_complete_producer_slice() {
    let mut supplied = facts();
    supplied.signatures[0].returns = ReturnShape::Scalar(ScalarType::DataAddress);
    supplied.signatures[0].results = vec![Component {
        ty: ScalarType::DataAddress,
        role: ComponentRole::Result,
    }];
    let plan = CheckedPlan::check(supplied).unwrap();
    let (mut builder, entry) = unit_builder(&plan);
    let object = builder.declare_object(object(16)).unwrap();
    let root = builder
        .append(entry, Operation::ObjectAddress(object))
        .unwrap()[0];
    let value = builder
        .append(entry, Operation::Constant(Constant::U64(1)))
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Store {
                address: root,
                value,
                representation: memory(),
            },
        )
        .unwrap();
    builder
        .terminate(entry, Terminator::Return(vec![root]))
        .unwrap();
    let body = verify_callable(builder.finish()).unwrap();
    let formation = FormationPlan::analyze(&body);
    assert!(matches!(
        formation.address(Site::Instruction {
            block: entry.id(),
            ordinal: 2,
        }),
        AddressDecision::Object { .. }
    ));
    assert!(!formation.omits(root.id()));
}

#[test]
fn edge_arguments_retain_a_formed_address_root_without_cfg_rewriting() {
    let plan = CheckedPlan::check(facts()).unwrap();
    let (mut builder, entry) = unit_builder(&plan);
    let exit = builder.reserve_block().unwrap();
    let parameter = builder
        .reserve_value(ScalarType::DataAddress, None)
        .unwrap();
    builder.define_block(exit, &[parameter]).unwrap();
    let object = builder.declare_object(object(8)).unwrap();
    let root = builder
        .append(entry, Operation::ObjectAddress(object))
        .unwrap()[0];
    let value = builder
        .append(entry, Operation::Constant(Constant::U64(3)))
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Store {
                address: root,
                value,
                representation: memory(),
            },
        )
        .unwrap();
    builder
        .terminate(
            entry,
            Terminator::Jump(Edge {
                target: exit,
                arguments: vec![root],
            }),
        )
        .unwrap();
    builder.terminate(exit, Terminator::Return(vec![])).unwrap();
    let body = verify_callable(builder.finish()).unwrap();
    let formation = FormationPlan::analyze(&body);
    assert!(matches!(
        formation.address(Site::Instruction {
            block: entry.id(),
            ordinal: 2,
        }),
        AddressDecision::Object { .. }
    ));
    assert!(!formation.omits(root.id()));
    assert!(!formation.omits(parameter.id()));
}

#[test]
fn evidence_and_unsupported_address_graphs_keep_their_required_values() {
    let plan = CheckedPlan::check(facts()).unwrap();
    let (mut builder, entry) = unit_builder(&plan);
    let object = builder.declare_object(object(128)).unwrap();
    let root = builder
        .append(entry, Operation::ObjectAddress(object))
        .unwrap()[0];
    let offset = builder
        .append(entry, Operation::Constant(Constant::U64(8)))
        .unwrap()[0];
    let displaced = builder
        .append(entry, Operation::ByteOffset { base: root, offset })
        .unwrap()[0];
    let stored = builder
        .append(entry, Operation::Constant(Constant::U64(7)))
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Store {
                address: displaced,
                value: stored,
                representation: memory(),
            },
        )
        .unwrap();
    builder
        .append(
            entry,
            Operation::Shift {
                direction: crate::backend::lir::ShiftDirection::Left,
                value: stored,
                count: offset,
                evidence: ScalarDomainEvidence::ExactConstant(offset),
            },
        )
        .unwrap();
    let scaled = builder
        .append(
            entry,
            Operation::ScaledIndex {
                base: root,
                index: offset,
                stride: AddressStride::new(8, 1).unwrap(),
            },
        )
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Load {
                address: scaled,
                representation: memory(),
            },
        )
        .unwrap();
    builder
        .terminate(entry, Terminator::Return(vec![]))
        .unwrap();
    let body = verify_callable(builder.finish()).unwrap();
    let formation = FormationPlan::analyze(&body);
    assert!(matches!(
        formation.address(Site::Instruction {
            block: entry.id(),
            ordinal: 4,
        }),
        AddressDecision::Object {
            displacement: 8,
            ..
        }
    ));
    assert_eq!(
        formation.address(Site::Instruction {
            block: entry.id(),
            ordinal: 7,
        }),
        AddressDecision::Value(RetainedReason::UnsupportedGraph)
    );
    assert!(!formation.omits(root.id()));
    assert!(!formation.omits(offset.id()));
    assert!(formation.omits(displaced.id()));
    assert_eq!(
        formation.metrics(),
        FormationMetrics {
            eligible_accesses: 2,
            formed_accesses: 1,
            retained_accesses: 1,
            retained_unsupported_graph: 1,
            ..FormationMetrics::default()
        }
    );
}

#[test]
fn dynamic_and_out_of_target_range_addresses_have_stable_fallback_reasons() {
    let layout_size = i32::MAX as usize + 16;
    let plan = CheckedPlan::check(facts()).unwrap();
    let (mut builder, entry) = unit_builder(&plan);
    let object = builder.declare_object(object(layout_size)).unwrap();
    let root = builder
        .append(entry, Operation::ObjectAddress(object))
        .unwrap()[0];
    let left = builder
        .append(entry, Operation::Constant(Constant::U64(1)))
        .unwrap()[0];
    let right = builder
        .append(entry, Operation::Constant(Constant::U64(2)))
        .unwrap()[0];
    let dynamic = builder
        .append(
            entry,
            Operation::Binary {
                operation: crate::backend::lir::BinaryOperation::Add,
                left,
                right,
            },
        )
        .unwrap()[0];
    let unknown = builder
        .append(
            entry,
            Operation::ByteOffset {
                base: root,
                offset: dynamic,
            },
        )
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Load {
                address: unknown,
                representation: memory(),
            },
        )
        .unwrap();
    let far = builder
        .append(
            entry,
            Operation::Constant(Constant::U64(i32::MAX as u64 + 1)),
        )
        .unwrap()[0];
    let far_address = builder
        .append(
            entry,
            Operation::ByteOffset {
                base: root,
                offset: far,
            },
        )
        .unwrap()[0];
    builder
        .append(
            entry,
            Operation::Load {
                address: far_address,
                representation: memory(),
            },
        )
        .unwrap();
    builder
        .terminate(entry, Terminator::Return(vec![]))
        .unwrap();
    let body = verify_callable(builder.finish()).unwrap();
    let formation = FormationPlan::analyze(&body);
    assert_eq!(
        formation.address(Site::Instruction {
            block: entry.id(),
            ordinal: 5,
        }),
        AddressDecision::Value(RetainedReason::Unknown)
    );
    assert_eq!(
        formation.address(Site::Instruction {
            block: entry.id(),
            ordinal: 8,
        }),
        AddressDecision::Value(RetainedReason::UnrepresentableAccess)
    );
    assert_eq!(
        formation.metrics(),
        FormationMetrics {
            retained_accesses: 2,
            retained_unknown: 1,
            retained_unrepresentable: 1,
            formed_add_immediates: 1,
            ..FormationMetrics::default()
        }
    );
}
