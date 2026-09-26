use super::*;
use crate::backend::{
    effects::{Effects, MemoryRegion},
    lir::Constant,
    plan::{LayoutDisposition, ScalarType},
    selected::{ObjectRole, Representation},
};

#[derive(Clone, Copy)]
pub(in crate::backend::x86_64_sysv::native) struct FixtureSpec {
    pub displacement: usize,
    pub bytes: usize,
    pub alignment: usize,
    pub region: RegionChoice,
    pub cache: CacheCorruption,
    pub address_object: Option<crate::backend::graph::SelectedObjectId>,
    pub object_layout: Option<crate::backend::plan::LayoutFact>,
    pub value: FixtureValue,
    pub object: FixtureObject,
}

#[derive(Clone, Copy)]
pub(in crate::backend::x86_64_sysv::native) enum FixtureObject {
    Semantic,
    Outgoing,
}

#[derive(Clone, Copy)]
pub(in crate::backend::x86_64_sysv::native) enum FixtureValue {
    I64,
    U8,
    Bool,
    F64,
}

impl FixtureValue {
    fn scalar(self) -> ScalarType {
        match self {
            Self::I64 => ScalarType::I64,
            Self::U8 => ScalarType::U8,
            Self::Bool => ScalarType::Bool,
            Self::F64 => ScalarType::F64,
        }
    }

    fn constant(self) -> Constant {
        match self {
            Self::I64 => Constant::I64(7),
            Self::U8 => Constant::U8(7),
            Self::Bool => Constant::Bool(true),
            Self::F64 => Constant::F64(7.0f64.to_bits()),
        }
    }

    pub fn access(self) -> (usize, usize) {
        match self {
            Self::I64 | Self::F64 => (8, 8),
            Self::U8 | Self::Bool => (1, 1),
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::backend::x86_64_sysv::native) enum RegionChoice {
    Exact,
    Unknown,
    OtherObject,
}

#[derive(Clone, Copy)]
pub(in crate::backend::x86_64_sysv::native) enum CacheCorruption {
    None,
    Effects,
    Objects,
    FrameAccesses,
}

impl FixtureSpec {
    pub const VALID: Self = Self {
        displacement: 0,
        bytes: 8,
        alignment: 8,
        region: RegionChoice::Exact,
        cache: CacheCorruption::None,
        address_object: None,
        object_layout: None,
        value: FixtureValue::I64,
        object: FixtureObject::Semantic,
    };

    pub fn value(value: FixtureValue) -> Self {
        let (bytes, alignment) = value.access();
        Self {
            bytes,
            alignment,
            value,
            ..Self::VALID
        }
    }
}

pub(in crate::backend::x86_64_sysv::native) fn object_mode_draft<'p>(
    context: &'p selected::SelectionContext<'p>,
    lower: &lir::VerifiedCallable<'p>,
    spec: FixtureSpec,
) -> selected::SelectedDraft<'p, Instruction> {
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

    let mut builder = selected::SelectedBuilder::new(context, owner.key(), Some(lower)).unwrap();
    let objects = lower
        .draft()
        .objects()
        .filter(|(_, object)| object.layout.disposition == LayoutDisposition::Addressable)
        .enumerate()
        .map(|(index, (lower_object, lower_object_fact))| {
            let object = builder
                .object(
                    if index == 0 {
                        spec.object_layout.unwrap_or(lower_object_fact.layout)
                    } else {
                        lower_object_fact.layout
                    },
                    ObjectRole::Semantic,
                    lower_object_fact.origin,
                )
                .unwrap();
            builder
                .map_object_origin(lower, lower_object, object)
                .unwrap();
            object
        })
        .collect::<Vec<_>>();
    let object = match spec.object {
        FixtureObject::Semantic => objects[0],
        FixtureObject::Outgoing => {
            let required = spec
                .displacement
                .checked_add(spec.bytes)
                .expect("fixture access extent");
            let (signature, layout) = context
                .catalog()
                .plan()
                .signatures_with_ids()
                .find_map(|(signature, _)| {
                    context
                        .abi_layout(signature, selected::AbiArea::Outgoing)
                        .filter(|layout| layout.bytes >= required)
                        .map(|layout| (signature, layout))
                })
                .expect("fixture requires an outgoing stack area");
            builder
                .object(
                    crate::backend::plan::LayoutFact {
                        size: layout.bytes,
                        alignment: layout.alignment,
                        disposition: LayoutDisposition::Addressable,
                    },
                    ObjectRole::Abi {
                        area: selected::AbiArea::Outgoing,
                        signature,
                    },
                    None,
                )
                .unwrap()
        }
    };
    let region_object = match spec.region {
        RegionChoice::Exact => object,
        RegionChoice::OtherObject => objects[1],
        RegionChoice::Unknown => object,
    };
    let region = match spec.region {
        RegionChoice::Unknown => MemoryRegion::Unknown,
        RegionChoice::Exact | RegionChoice::OtherObject => MemoryRegion::Object(region_object.id()),
    };
    let address_object = spec.address_object.unwrap_or(object.id());
    let block = builder.block(&[], None).unwrap();
    builder
        .map_block_origin(lower, lower_block, block, None)
        .unwrap();
    builder.entry(block, &[], bindings).unwrap();

    let representation = Representation::from_scalar(spec.value.scalar(), 64).unwrap();
    let stored = builder.value(representation, None).unwrap();
    let loaded = builder.value(representation, None).unwrap();
    let value = |value| ValueRef {
        value,
        representation,
    };
    let origin = |ordinal| Origin {
        site: Site::Instruction {
            block: lower_block,
            ordinal,
        },
        span: None,
    };
    builder
        .append(
            block,
            Instruction::new(
                Opcode::Constant {
                    constant: spec.value.constant(),
                    out: value(stored.id()),
                },
                origin(0),
                &verifier.resources,
            ),
        )
        .unwrap();
    builder
        .append(
            block,
            Instruction::new(
                Opcode::Store {
                    address: AddressMode::Object {
                        object: address_object,
                        displacement: spec.displacement,
                    },
                    value: value(stored.id()),
                    bytes: spec.bytes,
                    alignment: spec.alignment,
                    region,
                },
                origin(1),
                &verifier.resources,
            ),
        )
        .unwrap();
    let mut load = Instruction::new(
        Opcode::Load {
            address: AddressMode::Object {
                object: address_object,
                displacement: spec.displacement,
            },
            out: value(loaded.id()),
            bytes: spec.bytes,
            alignment: spec.alignment,
            region,
        },
        origin(2),
        &verifier.resources,
    );
    match spec.cache {
        CacheCorruption::None => {}
        CacheCorruption::Effects => load.effects = Effects::default(),
        CacheCorruption::Objects => load.objects.clear(),
        CacheCorruption::FrameAccesses => load.frame_accesses.clear(),
    }
    builder.append(block, load).unwrap();
    builder
        .terminate(
            block,
            Instruction::new(
                Opcode::Return {
                    values: vec![value(loaded.id())],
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
    builder.finish()
}

pub(in crate::backend::x86_64_sysv::native) fn object_mode_body<'p>(
    context: &'p selected::SelectionContext<'p>,
    lower: &lir::VerifiedCallable<'p>,
) -> selected::VerifiedSelectedCallable<'p, Instruction> {
    let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
    selected::verify_selected(
        object_mode_draft(context, lower, FixtureSpec::VALID),
        &verifier,
    )
    .unwrap()
}

#[test]
fn object_modes_are_closed_verified_descriptors_without_address_operands() {
    let mut tested = false;
    for_sources(
        "fn main() -> i64 { var first: i64 = 0; var second: i64 = 1; return first + second; }",
        |context, lower| {
            let body = object_mode_body(context, lower);
            let mut accesses = 0;
            body.visit(|fact| {
                if let SelectedFact::Instruction { payload, .. } = fact {
                    match payload.opcode() {
                        Opcode::Store {
                            address: AddressMode::Object { object, .. },
                            value,
                            ..
                        } => {
                            let description = payload.describe();
                            assert_eq!(description.operands.len(), 1);
                            assert_eq!(description.operands[0].value, value.value);
                            assert_eq!(description.objects, [*object]);
                            assert_eq!(description.frame_accesses.len(), 1);
                            accesses += 1;
                        }
                        Opcode::Load {
                            address: AddressMode::Object { object, .. },
                            out,
                            ..
                        } => {
                            let description = payload.describe();
                            assert_eq!(description.operands.len(), 1);
                            assert_eq!(description.operands[0].value, out.value);
                            assert_eq!(description.objects, [*object]);
                            assert_eq!(description.frame_accesses.len(), 1);
                            accesses += 1;
                        }
                        _ => {}
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
            assert_eq!(accesses, 2);
            assert_eq!(oracle::run(&body, &[]), Ok(oracle::Value::Bits(7)));

            let mut dump = String::new();
            body.dump(&mut dump).unwrap();
            assert!(dump.contains("Load { address: Object { object:"), "{dump}");
            assert!(dump.contains("Store { address: Object { object:"), "{dump}");

            let placement = super::super::super::place_native_allocation(&body).unwrap();
            let frame = super::super::super::plan_native_frame(&placement).unwrap();
            let physical = super::super::super::realize_native(&body, &placement, &frame).unwrap();
            super::super::super::check_native_physical(physical, &body, &placement, &frame)
                .unwrap();
            tested = true;
        },
    );
    assert!(tested);
}

#[test]
fn production_selection_forms_object_modes_and_prunes_dead_address_values() {
    let mut accesses = 0;
    for_sources(
        "fn main() -> i64 { var value: i64 = 0; value = 7; return value; }",
        |context, lower| {
            let body = select(context, lower).unwrap();
            let mut object_addresses = 0;
            body.visit(|fact| {
                if let SelectedFact::Instruction { payload, .. } = fact {
                    match payload.opcode() {
                        Opcode::Load {
                            address: AddressMode::Object { .. },
                            ..
                        }
                        | Opcode::Store {
                            address: AddressMode::Object { .. },
                            ..
                        } => accesses += 1,
                        Opcode::ObjectAddress { .. } => object_addresses += 1,
                        _ => {}
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
            assert_eq!(object_addresses, 0);
            let mut dump = String::new();
            body.dump(&mut dump).unwrap();
            assert!(dump.contains("address: Object {"), "{dump}");
        },
    );
    assert!(accesses > 0);
}

#[test]
fn measured_u64_while_witness_forms_all_thirteen_exact_accesses() {
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/benchmarks/range_loop/u64_while.ska"
    ));
    let mut object_accesses = 0;
    let mut object_addresses = 0;
    let mut physical_address_leas = 0;
    super::calls::complete(source, false, |context, lower| {
        let body = select(context, lower).unwrap();
        body.visit(|fact| {
            if let SelectedFact::Instruction { payload, .. } = fact {
                match payload.opcode() {
                    Opcode::Load {
                        address: AddressMode::Object { .. },
                        ..
                    }
                    | Opcode::Store {
                        address: AddressMode::Object { .. },
                        ..
                    } => object_accesses += 1,
                    Opcode::ObjectAddress { .. } => object_addresses += 1,
                    _ => {}
                }
            }
            Ok::<_, std::convert::Infallible>(())
        })
        .unwrap();
        let placement = super::super::super::place_native_allocation(&body).unwrap();
        let frame = super::super::super::plan_native_frame(&placement).unwrap();
        let draft = super::super::super::realize_native(&body, &placement, &frame).unwrap();
        let physical =
            super::super::super::check_native_physical(draft, &body, &placement, &frame).unwrap();
        let mut dump = String::new();
        physical.inspect(&mut dump).unwrap();
        physical_address_leas += dump
            .lines()
            .filter(|line| line.trim_start().starts_with("lea "))
            .count();
    });
    assert_eq!(object_accesses, 13);
    assert_eq!(object_addresses, 0);
    assert_eq!(physical_address_leas, 0);
}

#[test]
fn static_memory_keeps_the_value_address_fallback() {
    let mut value_accesses = 0;
    let mut object_accesses = 0;
    for_sources(
        concat!(
            "class State { static value: i64 = 0; init() {} }",
            "fn main() -> i64 { State.value = 7; return State.value; }",
        ),
        |context, lower| {
            let body = select(context, lower).unwrap();
            body.visit(|fact| {
                if let SelectedFact::Instruction { payload, .. } = fact {
                    match payload.opcode() {
                        Opcode::Load {
                            address: AddressMode::Value(_),
                            region: MemoryRegion::Static(_),
                            ..
                        }
                        | Opcode::Store {
                            address: AddressMode::Value(_),
                            region: MemoryRegion::Static(_),
                            ..
                        } => value_accesses += 1,
                        Opcode::Load {
                            address: AddressMode::Object { .. },
                            ..
                        }
                        | Opcode::Store {
                            address: AddressMode::Object { .. },
                            ..
                        } => object_accesses += 1,
                        _ => {}
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
        },
    );
    assert!(value_accesses > 0);
    assert_eq!(object_accesses, 0);
}

#[test]
fn malformed_object_modes_fail_independent_publication_checks() {
    let mut tested = false;
    for_sources(
        "fn main() -> i64 { var first: i64 = 0; var second: i64 = 1; return first + second; }",
        |context, lower| {
            let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
            let invalid = [
                FixtureSpec {
                    region: RegionChoice::Unknown,
                    ..FixtureSpec::VALID
                },
                FixtureSpec {
                    region: RegionChoice::OtherObject,
                    ..FixtureSpec::VALID
                },
                FixtureSpec {
                    displacement: usize::MAX,
                    ..FixtureSpec::VALID
                },
                FixtureSpec {
                    displacement: 8,
                    ..FixtureSpec::VALID
                },
                FixtureSpec {
                    alignment: 16,
                    ..FixtureSpec::VALID
                },
                FixtureSpec {
                    bytes: 4,
                    ..FixtureSpec::VALID
                },
                FixtureSpec {
                    cache: CacheCorruption::Effects,
                    ..FixtureSpec::VALID
                },
                FixtureSpec {
                    cache: CacheCorruption::Objects,
                    ..FixtureSpec::VALID
                },
                FixtureSpec {
                    cache: CacheCorruption::FrameAccesses,
                    ..FixtureSpec::VALID
                },
            ];
            for spec in invalid {
                assert!(
                    selected::verify_selected(object_mode_draft(context, lower, spec), &verifier)
                        .is_err(),
                    "malformed object mode was published"
                );
            }
            tested = true;
        },
    );
    assert!(tested);
}

#[test]
fn object_mode_object_identity_is_remapped_with_its_descriptors() {
    let mut tested = false;
    for_sources(
        "fn main() -> i64 { var first: i64 = 0; var second: i64 = 1; return first + second; }",
        |context, lower| {
            let body = object_mode_body(context, lower);
            let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
            let mut before = None;
            body.visit(|fact| {
                if let SelectedFact::Instruction { payload, .. } = fact {
                    if let Opcode::Load {
                        address: AddressMode::Object { object, .. },
                        ..
                    } = payload.opcode()
                    {
                        before = Some(*object);
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();

            let editor = body.into_editor();
            let values = editor.values().collect::<Vec<_>>();
            let blocks = editor.blocks().collect::<Vec<_>>();
            let mut objects = editor.objects().collect::<Vec<_>>();
            objects.reverse();
            let (editor, _) = editor.rebuild(&values, &blocks, &objects).unwrap();
            let body = editor.finish(&verifier).unwrap();
            let mut after = None;
            body.visit(|fact| {
                if let SelectedFact::Instruction { payload, .. } = fact {
                    if let Opcode::Load {
                        address: AddressMode::Object { object, .. },
                        region: MemoryRegion::Object(region),
                        ..
                    } = payload.opcode()
                    {
                        assert_eq!(object, region);
                        assert_eq!(payload.describe().objects, [*object]);
                        assert_eq!(payload.describe().frame_accesses[0].object, *object);
                        after = Some(*object);
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
            assert_ne!(before, after);
            assert_eq!(oracle::run(&body, &[]), Ok(oracle::Value::Bits(7)));
            tested = true;
        },
    );
    assert!(tested);
}

#[test]
fn foreign_object_modes_are_rejected() {
    let source = concat!(
        "fn helper() -> i64 { var a: i64 = 0; var b: i64 = 1; return a + b; }",
        "fn main() -> i64 { var a: i64 = 0; var b: i64 = 1; return a + b; }",
    );
    let mut foreign = None;
    let mut rejected = false;
    for_sources(source, |context, lower| {
        let verifier = Verifier::new(lower.receipt().owner().context().profile()).unwrap();
        let Some(foreign_object) = foreign else {
            let body = object_mode_body(context, lower);
            body.visit(|fact| {
                if let SelectedFact::Object { id, .. } = fact {
                    foreign.get_or_insert(id);
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
            return;
        };
        let spec = FixtureSpec {
            address_object: Some(foreign_object),
            ..FixtureSpec::VALID
        };
        assert!(
            selected::verify_selected(object_mode_draft(context, lower, spec), &verifier).is_err()
        );
        rejected = true;
    });
    assert!(rejected, "fixture did not compare two callable owners");
}

mod placement_frame;
