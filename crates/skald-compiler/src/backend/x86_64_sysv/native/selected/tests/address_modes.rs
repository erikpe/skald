use super::*;
use crate::backend::{
    effects::{Effects, MemoryRegion},
    lir::Constant,
    plan::{LayoutDisposition, ScalarType},
    selected::{ObjectRole, Representation},
};

#[derive(Clone, Copy)]
struct FixtureSpec {
    displacement: usize,
    bytes: usize,
    alignment: usize,
    region: RegionChoice,
    cache: CacheCorruption,
    address_object: Option<crate::backend::graph::SelectedObjectId>,
    object_layout: Option<crate::backend::plan::LayoutFact>,
}

#[derive(Clone, Copy)]
enum RegionChoice {
    Exact,
    Unknown,
    OtherObject,
}

#[derive(Clone, Copy)]
enum CacheCorruption {
    None,
    Effects,
    Objects,
    FrameAccesses,
}

impl FixtureSpec {
    const VALID: Self = Self {
        displacement: 0,
        bytes: 8,
        alignment: 8,
        region: RegionChoice::Exact,
        cache: CacheCorruption::None,
        address_object: None,
        object_layout: None,
    };
}

fn object_mode_draft<'p>(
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
    let object = objects[0];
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

    let representation = Representation::from_scalar(ScalarType::I64, 64).unwrap();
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
                    constant: Constant::I64(7),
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

fn object_mode_body<'p>(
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

            let placement = super::super::super::place_native_baseline(&body).unwrap();
            let frame = super::super::super::plan_native_frame(&placement).unwrap();
            assert!(matches!(
                super::super::super::realize_native(&body, &placement, &frame),
                Err(super::super::super::physical::RealizeError::UnsupportedRecipe(_))
            ));
            tested = true;
        },
    );
    assert!(tested);
}

#[test]
fn production_selection_retains_value_address_modes() {
    for_sources(
        "fn main() -> i64 { var value: i64 = 0; value = 7; return value; }",
        |context, lower| {
            let body = select(context, lower).unwrap();
            body.visit(|fact| {
                if let SelectedFact::Instruction { payload, .. } = fact {
                    match payload.opcode() {
                        Opcode::Load { address, .. } | Opcode::Store { address, .. } => {
                            assert!(matches!(address, AddressMode::Value(_)))
                        }
                        _ => {}
                    }
                }
                Ok::<_, std::convert::Infallible>(())
            })
            .unwrap();
            let mut dump = String::new();
            body.dump(&mut dump).unwrap();
            assert!(dump.contains("address: ValueRef {"), "{dump}");
            assert!(!dump.contains("address: Value("), "{dump}");
        },
    );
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
