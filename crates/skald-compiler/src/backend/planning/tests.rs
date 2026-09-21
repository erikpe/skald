use super::*;
use crate::{
    backend::{plan::*, BackendInput, BackendRequiredRuntimeEntity, RuntimeTracePolicy},
    mir::*,
    test_support::{
        lower_source_to_complete_final_mir_with_sources, lower_source_to_final_mir_with_sources,
    },
};

fn fixture(source: &str) -> crate::test_support::FinalMirWithSources {
    lower_source_to_complete_final_mir_with_sources("planning.ska", source)
}

#[test]
fn complete_plan_retires_defaults_whose_constructor_body_was_removed() {
    let fixture = lower_source_to_final_mir_with_sources(
        "inactive-array-default.ska",
        "class Element { init() {} } fn dead() -> unit { var values: shared Element[] = new Element[](1u); } fn main() -> i64 { return 0; }",
    );
    let plan = plan_program(BackendInput::without_runtime_trace(&fixture.mir)).unwrap();
    let array = plan
        .plan()
        .view()
        .semantic()
        .arrays
        .iter()
        .find(|array| matches!(array.element, SemanticType::Class(_)))
        .expect("the complete plan retains the inactive array declaration");
    assert!(array.default.is_none());

    let active = lower_source_to_final_mir_with_sources(
        "active-array-default.ska",
        "class Element { init() {} } fn main() -> i64 { var values: shared Element[] = new Element[](1u); return 0; }",
    );
    let active = plan_program(BackendInput::without_runtime_trace(&active.mir)).unwrap();
    let array = active
        .plan()
        .view()
        .semantic()
        .arrays
        .iter()
        .find(|array| matches!(array.element, SemanticType::Class(_)))
        .expect("the active array declaration must be planned");
    assert!(matches!(
        array.default,
        Some(ArrayDefaultElementFact::Class { .. })
    ));
}

#[test]
fn complete_plan_retires_calls_to_removed_class_lifecycle_bodies() {
    let class = concat!(
        "class Item { value: i64; init(value: i64) { self.value = value; } ",
        "copy(ref other: Item) { self.value = other.value; } destroy {} } ",
    );
    for (body, retained) in [
        (
            "fn dead() -> unit { var first: Item[] = Item[]{Item(7)}; \
             var second: Item[] = first; } fn main() -> i64 { return 0; }",
            false,
        ),
        (
            "fn main() -> i64 { var first: Item[] = Item[]{Item(7)}; \
             var second: Item[] = first; return second[0].value; }",
            true,
        ),
    ] {
        let fixture = lower_source_to_final_mir_with_sources(
            "class-lifecycle-retention.ska",
            format!("{class}{body}"),
        );
        let program = fixture.mir.program();
        let declaration = program.classes.iter().next().unwrap();
        let MirCopyCapability::User(copy) = &declaration.copy_constructor else {
            panic!("fixture must have a user copy constructor");
        };
        assert_eq!(
            program.has_executable_definition(copy.operation.into()),
            retained
        );
        let plan = plan_program(BackendInput::without_runtime_trace(&fixture.mir)).unwrap();
        let view = plan.plan().view();
        let class = view.semantic().class(declaration.id).unwrap();
        assert_eq!(
            class
                .destruction
                .iter()
                .any(|step| matches!(step, DestructionStepFact::UserBody(_))),
            retained
        );
        let raw_copy = view
            .resources()
            .generated
            .iter()
            .find(|fact| {
                matches!(fact.callable,
                    LirCallableId::Helper(key) if key.family == HelperFamily::RawClassCopy)
            })
            .expect("array copies retain a raw-copy helper");
        assert_eq!(
            raw_copy
                .dependencies
                .contains(&ArtifactId::Callable(LirCallableId::Source(
                    copy.operation.into()
                ))),
            retained
        );
    }
}

#[test]
fn reachable_plan_retains_descriptor_for_physically_present_optional_box_publication() {
    let fixture = fixture(
        "class Item { init() {} } \
         fn dead() -> unit { var owner: shared Item? = new Item?(Item()); } \
         fn main() -> i64 { return 0; }",
    );
    let input = BackendInput::without_runtime_trace(&fixture.mir);
    let box_type = fixture
        .mir
        .program()
        .optional_box_types
        .iter()
        .find(|box_type| box_type.exact_optional.is_some())
        .expect("fixture declares an exact optional box")
        .id;
    let entity = BackendRequiredRuntimeEntity::OptionalBoxLayout(box_type);
    assert!(!input
        .required_runtime_entities()
        .any(|required| required == entity));
    assert!(input
        .retained_resources()
        .unwrap()
        .runtime_entities
        .contains(&entity));

    let planned = plan_program(input.with_reachable_artifacts_only()).unwrap();
    assert!(planned
        .plan()
        .view()
        .resources()
        .data
        .iter()
        .any(|fact| fact.key == DataKey::OptionalBoxDescriptor(box_type)));
}

#[test]
fn reachable_array_element_resources_include_the_element_class() {
    let fixture = fixture(
        "class Item { init(value: i64) {} } \
         class State { static items: Item[]; init() {} } \
         fn main() -> i64 { var length: u64 = State.items.len(); return 0; }",
    );
    let item = fixture
        .mir
        .program()
        .classes
        .iter()
        .find(|class| class.name == "Item")
        .unwrap()
        .id;
    let planned = plan_program(
        BackendInput::without_runtime_trace(&fixture.mir).with_reachable_artifacts_only(),
    )
    .unwrap();
    let view = planned.plan().view();
    let layout = view.semantic().class(item).unwrap().complete_layout;
    assert!(view.resources().generated.iter().any(|fact| {
        matches!(fact.callable,
            LirCallableId::Helper(key)
                if key.family == HelperFamily::ClassFinalizer && key.layout == layout)
    }));
    assert!(view.resources().generated.iter().any(|fact| {
        matches!(fact.callable,
            LirCallableId::Helper(key)
                if key.family == HelperFamily::RawClassCopy && key.layout == layout)
    }));
}

#[test]
fn scalar_optional_cleanup_does_not_claim_an_inherited_call_boundary() {
    let fixture = fixture(
        "class Holder { value: i64??; init() { self.value = some(none); } } fn main() -> i64 { var holder: Holder = Holder(); return 0; }",
    );
    let plan = plan_program(BackendInput::without_runtime_trace(&fixture.mir)).unwrap();
    let finalizer = plan
        .plan()
        .view()
        .resources()
        .generated
        .iter()
        .find(|fact| {
            matches!(
                fact.callable,
                LirCallableId::Helper(key) if key.family == HelperFamily::ClassFinalizer
            )
        })
        .expect("class finalizer must be declared");
    assert!(finalizer.dependencies.is_empty());
    crate::backend::lowering::lower_program(&plan, |_| Ok(())).unwrap();
}

fn imported_base_fixture(import: &str, base: &str) -> crate::passes::VerifiedFinalMirProgram {
    let (_workspace, graph) = crate::test_support::load_module_sources(
        "app",
        &[
            (
                "app.ska",
                &format!(
                    "{import}\nclass Derived extends {base} {{ init() {{ super(); }} }}\nfn main() -> i64 {{ return 0; }}\n"
                ),
            ),
            ("dep.ska", "public class Base { init() {} }\n"),
        ],
    );
    let resolved = crate::resolve::resolve_module_graph(&graph);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
    let checked = crate::typeck::type_check(&resolved.program);
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    let mir = crate::test_support::lower_hir_to_final_mir(
        &checked.hir.expect("valid imported base must produce HIR"),
    );
    crate::passes::verify_final_mir(mir).expect("imported base fixture must produce final MIR")
}

#[test]
fn scalar_and_higher_order_signatures_have_complete_checked_pools() {
    let fixture = fixture("fn add(value: i64) -> i64 { return value + 1; } fn choose() -> fn(i64) -> i64 { return add; } fn invoke(callback: fn(i64) -> i64) -> i64 { return callback(4); } fn main() -> i64 { var callback: fn(i64) -> i64 = choose(); return invoke(callback); }");
    let plan = plan_program(BackendInput::without_runtime_trace(&fixture.mir)).unwrap();
    assert_eq!(plan.program().executable_definitions().count(), 4);
    let view = plan.plan().view();
    assert_eq!(view.runtime_trace(), RuntimeTracePolicy::Omitted);
    assert_eq!(
        view.callables()
            .filter(|c| c.body == BodyDisposition::Required)
            .count(),
        5
    );
    for ty in [
        MirType::I64,
        MirType::U64,
        MirType::U8,
        MirType::Bool,
        MirType::F64,
        MirType::Unit,
    ] {
        let id = plan.layout(ty).unwrap();
        let fact = view.layout(view.layout_id(id.index()).unwrap()).unwrap();
        assert_eq!(
            fact.size,
            if ty == MirType::Unit {
                0
            } else if matches!(ty, MirType::U8 | MirType::Bool) {
                1
            } else {
                8
            }
        );
    }
    assert_ne!(plan.layout(MirType::I64), plan.layout(MirType::U64));
    for id in plan.function_types.keys() {
        assert!(plan.function_type(*id).is_some());
    }
    assert!(plan.trace().requests.is_empty());
    assert!(view.artifacts().all(|a| !matches!(
        a.key,
        ArtifactId::TraceTls
            | ArtifactId::Data(
                DataKey::TraceBytes(_) | DataKey::TraceContext(_) | DataKey::TraceLocation(_)
            )
    )));
}

#[test]
fn arithmetic_checks_and_all_primitive_cells_are_planned() {
    let fixture = fixture("fn compute(x: i64, y: u64, z: u8, f: f64, b: bool) -> i64 { var n: i64 = (i64) f; var count: u64 = 1u; while (count < 3u) { n = n + (x << count); count = count + 1u; } if (b) { return n / x + n % x; } return ((i64) y) + ((i64) z); } fn main() -> i64 { return compute(2, 3u, 4u8, 5.0, true); }");
    let plan = plan_program(BackendInput::without_runtime_trace(&fixture.mir)).unwrap();
    assert!(plan
        .plan()
        .view()
        .artifacts()
        .any(|a| a.key == ArtifactId::Runtime(RuntimeService::Panic)));
}

#[test]
fn static_storage_is_planned_under_both_artifact_policies() {
    let fixture = lower_source_to_complete_final_mir_with_sources(
        "excluded.ska",
        "class State { static count: i64; init() {} } fn main() -> i64 { return State.count; }",
    );
    for input in [
        BackendInput::without_runtime_trace(&fixture.mir),
        BackendInput::without_runtime_trace(&fixture.mir).with_reachable_artifacts_only(),
    ] {
        let planned = plan_program(input).expect("static storage is supported");
        assert!(planned
            .plan()
            .view()
            .resources()
            .statics
            .iter()
            .any(|fact| fact.disposition == StaticStorageDisposition::Active));
    }
}

#[test]
fn imported_bases_remain_in_the_canonical_class_domain_regardless_of_publication_order() {
    for (import, base) in [
        ("from dep import Base;", "Base"),
        ("import dep;", "dep::Base"),
    ] {
        let fixture = imported_base_fixture(import, base);
        let planned = plan_program(BackendInput::without_runtime_trace(&fixture))
            .expect("imported base identities are valid planning-domain members");
        let derived = planned
            .plan()
            .view()
            .semantic()
            .class(crate::identity::ClassId::new(0))
            .expect("entry-module derived class is retained");
        assert_eq!(
            derived.base.map(|base| base.class),
            Some(crate::identity::ClassId::new(1))
        );
    }
}

#[test]
fn static_field_types_are_part_of_the_canonical_layout_domain() {
    let fixture = fixture(concat!(
        "interface Marker { fn mark() -> i64; }\n",
        "class Base { value: i64; init(value: i64) { self.value = value; } virtual fn mark() -> i64 { return self.value; } }\n",
        "class Derived extends Base implements Marker { init(value: i64) { super(value); } override fn mark() -> i64 { return self.value + 1; } }\n",
        "class State {\n",
        "  private static exact: shared Derived? = new Derived?(Derived(20));\n",
        "  static base: shared Base? = State.exact;\n",
        "  static marker: shared Marker? = State.exact;\n",
        "  static absent: shared? Marker?;\n",
        "  init() {}\n",
        "}\n",
        "fn main() -> i64 { if (State.absent is some) { return 1; } return (*State.base)!.mark() + (*State.marker)!.mark(); }\n",
    ));
    let planned = plan_program(BackendInput::without_runtime_trace(&fixture.mir))
        .expect("static-only owner and object-view types must have layouts");
    let view = planned.plan().view();
    assert_eq!(view.resources().statics.len(), 4);
    for storage in &view.resources().statics {
        assert_eq!(view.semantic().layout(storage.ty), Some(storage.layout));
    }
}

#[test]
fn sparse_domains_preserve_absent_declarations_and_never_resurrect_bodies() {
    use crate::mir::retain::{prepare_reachable_definition_retention, MirDefinitionRetention};
    let fixture = lower_source_to_complete_final_mir_with_sources(
        "sparse.ska",
        "fn dead() -> i64 { return 4; } fn main() -> i64 { return 0; }",
    );
    let MirDefinitionRetention::Changed(retention) =
        prepare_reachable_definition_retention(fixture.mir.program(), fixture.mir.reachability())
            .unwrap()
    else {
        panic!("expected sparse rewrite")
    };
    let sparse =
        crate::passes::verify_final_mir(retention.apply(fixture.mir.program().clone()).program)
            .unwrap();
    for reachable in [false, true] {
        let mut input = BackendInput::without_runtime_trace(&sparse);
        if reachable {
            input = input.with_reachable_artifacts_only();
        }
        let plan = plan_program(input).unwrap();
        let view = plan.plan().view();
        assert_eq!(
            view.callables()
                .filter(|c| matches!(c.key, LirCallableId::Source(_))
                    && c.body == BodyDisposition::Required)
                .count(),
            1
        );
        assert_eq!(
            view.callables()
                .filter(|c| c.body == BodyDisposition::Absent)
                .count(),
            1
        );
        assert_eq!(
            view.artifact_policy(),
            if reachable {
                ArtifactPolicy::Reachable
            } else {
                ArtifactPolicy::Complete
            }
        );
    }
}

#[test]
fn enabled_trace_facts_are_owned_and_omitted_never_looks_up_sources() {
    let fixture = lower_source_to_complete_final_mir_with_sources(
        "trace.ska",
        "fn main() -> i64 { var x: i64 = 2; return x; }",
    );
    let enabled = plan_program(BackendInput::with_runtime_trace(
        &fixture.mir,
        &fixture.sources,
    ))
    .unwrap();
    assert!(!enabled.trace().strings.is_empty());
    assert_eq!(enabled.trace().contexts.len(), 1);
    let view = enabled.plan().view();
    assert_eq!(
        view.resources().tls.as_ref().unwrap().initializers,
        [DataInitializerFact::Zero(8)]
    );
    for request in &enabled.trace().requests {
        view.artifact_id(ArtifactId::Data(request.location))
            .unwrap();
        assert!(enabled
            .program()
            .has_executable_definition(request.callable));
        assert_eq!(request.span.source_id(), enabled.program().span.source_id());
    }
    for context in &enabled.trace().contexts {
        for key in [context.name, context.path] {
            view.artifact_id(ArtifactId::Data(key)).unwrap();
        }
    }
    for location in &enabled.trace().locations {
        view.artifact_id(ArtifactId::Data(location.context))
            .unwrap();
        assert!(location.line > 0 && location.column > 0);
    }
    let empty = crate::source::SourceDatabase::new();
    assert!(matches!(
        plan_program(BackendInput::with_runtime_trace(&fixture.mir, &empty)),
        Err(PlanningError::Backend(_))
    ));
    let omitted = plan_program(BackendInput::without_runtime_trace(&fixture.mir)).unwrap();
    assert!(omitted.trace().strings.is_empty());
    assert!(omitted.plan().view().resources().tls.is_none());
}

#[test]
fn static_lifecycle_is_planned_with_frozen_activation_authority() {
    let fixture = fixture(
        "class State { static count: i64 = 4; init() {} } fn main() -> i64 { return State.count; }",
    );
    for input in [
        BackendInput::without_runtime_trace(&fixture.mir),
        BackendInput::without_runtime_trace(&fixture.mir).with_reachable_artifacts_only(),
    ] {
        let planned = plan_program(input).expect("static lifecycle is supported");
        let resources = planned.plan().view().resources();
        assert_eq!(resources.activation.len(), 1);
        assert_eq!(resources.activation[0].field, resources.statics[0].field);
        assert_eq!(resources.shutdown.len(), 1);
        assert_eq!(resources.shutdown[0].field, resources.statics[0].field);
        assert_eq!(resources.shutdown[0].cleanup, StaticCleanupFact::None);
    }
}

#[test]
fn class_lifecycle_is_planned_under_both_artifact_policies() {
    for source in [
        "class Item { init() {} } fn dead(value: shared Item) -> i64 { return 0; } fn main() -> i64 { return 0; }",
        "class Item { init() {} fn value() -> i64 { return 1; } } fn main() -> i64 { var item: Item = Item(); return item.value(); }",
    ] {
        let fixture = fixture(source);
        for input in [
            BackendInput::without_runtime_trace(&fixture.mir),
            BackendInput::without_runtime_trace(&fixture.mir).with_reachable_artifacts_only(),
        ] {
            plan_program(input).expect("class lifecycle is complete under both artifact policies");
        }
    }
}

#[test]
fn optional_abi_and_planning_cover_recursive_storage() {
    let supported = fixture(concat!(
        "class Value { init(){} }",
        "fn tagged(value:i64?)->i64?{return value;}",
        "fn nullable(value:shared? Value)->shared? Value{return value;}",
        "fn aggregate(value:Value?,nested:i64??)->Value?{return value;}",
        "fn main()->i64{return 0;}",
    ));
    for input in [
        BackendInput::without_runtime_trace(&supported.mir),
        BackendInput::without_runtime_trace(&supported.mir).with_reachable_artifacts_only(),
    ] {
        let planned = plan_program(input).expect("recursive non-array optionals are supported");
        let view = planned.plan().view();
        let signature = |name| {
            let function = planned
                .program()
                .declarations
                .iter()
                .find(|declaration| declaration.name == name)
                .unwrap()
                .id;
            let callable = view
                .callables()
                .find(|callable| callable.key == LirCallableId::Source(function.into()))
                .unwrap();
            view.signature(view.signature_id(callable.signature.index()).unwrap())
                .unwrap()
        };
        assert!(matches!(
            signature("tagged").returns,
            ReturnShape::Aggregate(_)
        ));
        assert!(matches!(
            signature("nullable").returns,
            ReturnShape::Scalar(ScalarType::DataAddress)
        ));
        assert_eq!(
            signature("nullable").inputs,
            vec![Component {
                ty: ScalarType::DataAddress,
                role: ComponentRole::Parameter(0),
            }]
        );
    }

    let inline_array = fixture("fn main()->i64{var value:i64[]?=none;return 0;}");
    for input in [
        BackendInput::without_runtime_trace(&inline_array.mir),
        BackendInput::without_runtime_trace(&inline_array.mir).with_reachable_artifacts_only(),
    ] {
        plan_program(input).expect("inline-array optional lifecycle is supported");
    }
}

#[test]
fn extern_cells_are_projected_without_changing_public_emission() {
    let fixture = fixture("extern fn foreign(a: i64, b: u64, c: u8, d: f64, e: bool) -> i64; fn main() -> i64 { return foreign(1, 2u, 3u8, 4.0, true); }");
    let plan = plan_program(BackendInput::without_runtime_trace(&fixture.mir)).unwrap();
    assert_eq!(
        plan.plan()
            .view()
            .artifacts()
            .filter(|a| matches!(a.key, ArtifactId::External(_)))
            .count(),
        1
    );
    let assembly = crate::backend::emit_assembly(
        crate::backend::Target::X86_64SysV,
        BackendInput::without_runtime_trace(&fixture.mir),
    )
    .unwrap();
    assert!(assembly.contains("call foreign"));
}

#[test]
fn normalized_intrinsics_and_user_panic_cross_the_planning_boundary() {
    for source in [
        "import std::f64; extern fn input() -> f64; fn main() -> i64 { return (i64) std::f64::from_bits(std::f64::to_bits(input())); }",
        "import std::io; fn main() -> i64 { std::io::println_i64(1); return 0; }",
    ] {
        let (_directory, graph) = crate::test_support::load_module_sources_with_standard_library("app", &[("app.ska", source)]);
        let resolved = crate::resolve::resolve_module_graph(&graph);
        assert!(resolved.diagnostics.is_empty(), "{:?}", resolved.diagnostics);
        let checked = crate::typeck::type_check(&resolved.program);
        assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
        let program = crate::test_support::lower_hir_to_final_mir(&checked.hir.unwrap());
        let verified = crate::passes::run_mir_pipeline(program).unwrap();
        plan_program(BackendInput::without_runtime_trace(&verified).with_reachable_artifacts_only())
            .unwrap_or_else(|error| panic!("{source}: {error}"));
    }
    let fixture = crate::mir::test_fixtures::verified_io_fixture_with_sources(
        "import std::error; fn main()->i64{std::error::panic(\"failure\");}",
        "",
    );
    plan_program(BackendInput::without_runtime_trace(&fixture.mir)).unwrap();
}

#[test]
fn sparse_receiverless_methods_share_canonical_code_signatures() {
    use crate::mir::retain::{prepare_reachable_definition_retention, MirDefinitionRetention};
    let fixture = fixture("class Math { init() {} static fn add(x: i64) -> i64 { return x + 1; } } fn invoke(callback: fn(i64) -> i64) -> i64 { return callback(4); } fn main() -> i64 { return invoke(Math.add); }");
    let MirDefinitionRetention::Changed(retention) =
        prepare_reachable_definition_retention(fixture.mir.program(), fixture.mir.reachability())
            .unwrap()
    else {
        panic!("unused initializer must be removed")
    };
    let sparse =
        crate::passes::verify_final_mir(retention.apply(fixture.mir.program().clone()).program)
            .unwrap();
    let plan =
        plan_program(BackendInput::without_runtime_trace(&sparse).with_reachable_artifacts_only())
            .unwrap();
    let method = sparse
        .program()
        .classes
        .iter()
        .next()
        .unwrap()
        .methods
        .iter()
        .find(|m| m.name == "add")
        .unwrap();
    let declaration = plan
        .plan()
        .view()
        .callables()
        .find(|c| c.key == LirCallableId::Source(method.id.into()))
        .unwrap();
    assert_eq!(declaration.body, BodyDisposition::Required);
    assert!(plan
        .function_types
        .values()
        .any(|id| *id == declaration.signature));
    assert!(plan
        .plan()
        .view()
        .callables()
        .any(|c| c.body == BodyDisposition::Absent));
    let complete = plan_program(BackendInput::without_runtime_trace(&sparse)).unwrap();
    assert!(complete
        .plan()
        .view()
        .resources()
        .generated
        .iter()
        .any(|fact| matches!(
            fact.callable,
            LirCallableId::Helper(key) if key.family == HelperFamily::ClassFinalizer
        )));
    assert!(complete
        .plan()
        .view()
        .resources()
        .generated
        .iter()
        .all(|fact| !matches!(
            fact.callable,
            LirCallableId::Helper(key) if key.family == HelperFamily::RawClassCopy
        )));
}

#[test]
fn absent_signatures_preserve_source_identity_despite_equal_physical_cells() {
    let fixture = fixture("fn read(ref x: i64) -> i64 { return x; } fn write(mut ref x: i64) -> i64 { return x; } fn ro(callback: fn(ref i64) -> i64) -> unit {} fn rw(callback: fn(mut ref i64) -> i64) -> unit {} fn main() -> i64 { return 0; }");
    let verified = crate::passes::run_mir_pipeline(fixture.mir.program().clone()).unwrap();
    let plan = plan_program(BackendInput::without_runtime_trace(&verified)).unwrap();
    let view = plan.plan().view();
    let signature = |name| {
        let id = plan
            .program()
            .declarations
            .iter()
            .find(|d| d.name == name)
            .unwrap()
            .id;
        view.callables()
            .find(|c| c.key == LirCallableId::Source(id.into()))
            .unwrap()
            .signature
    };
    let read = signature("read");
    let write = signature("write");
    assert_ne!(read, write);
    assert_eq!(
        view.signature(view.signature_id(read.index()).unwrap())
            .unwrap(),
        view.signature(view.signature_id(write.index()).unwrap())
            .unwrap()
    );
    for name in ["read", "write"] {
        let declaration = plan
            .program()
            .declarations
            .iter()
            .find(|d| d.name == name)
            .unwrap();
        let function_type = plan
            .program()
            .function_types
            .iter()
            .find(|t| t.parameters == declaration.parameters && t.result == declaration.return_type)
            .unwrap();
        assert_eq!(plan.function_type(function_type.id), Some(signature(name)));
    }
}

#[test]
fn scalar_io_intrinsic_is_planned_without_lifecycle_dependencies() {
    let (_directory, graph) =
        crate::test_support::load_module_sources_with_standard_library_overrides(
            "app",
            &[(
                "app.ska",
                "import std::io; fn main() -> i64 { return std::io::close(1); }",
            )],
            &[(
                "std/io.ska",
                concat!(
                "intrinsic fn _io_standard_handle(stream: u8) -> i64;",
                "intrinsic fn _io_open(ref path: u8[], mode: u8) -> i64;",
                "intrinsic fn _io_read(handle: i64, mut ref destination: u8[], offset: u64) -> i64;",
                "intrinsic fn _io_write(handle: i64, ref source: u8[], offset: u64) -> i64;",
                "intrinsic fn _io_close(handle: i64) -> i64;",
                "public fn close(handle: i64) -> i64 { return _io_close(handle); }",
            ),
            )],
        );
    let resolved = crate::resolve::resolve_module_graph(&graph);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
    let checked = crate::typeck::type_check(&resolved.program);
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    let program = crate::test_support::lower_hir_to_final_mir(&checked.hir.unwrap());
    let verified = crate::passes::run_mir_pipeline(program).unwrap();
    plan_program(BackendInput::without_runtime_trace(&verified).with_reachable_artifacts_only())
        .unwrap();
}

#[test]
fn semantic_catalog_freezes_layout_views_dispatch_and_recursive_aggregate_facts() {
    let fixture = fixture(concat!(
        "interface Readable { fn read() -> i64; }\n",
        "class Base { value: i64; init(value: i64) { self.value = value; } virtual fn read() -> i64 { return self.value; } }\n",
        "class Leaf extends Base implements Readable { tail: u8; init(value: i64) { super(value); self.tail = 1u8; } override fn read() -> i64 { return self.value + 1; } }\n",
        "fn aggregate(value: Leaf, values: i64[], maybe: i64??, boxed: shared Leaf?) -> Leaf { return value; }\n",
        "fn main() -> i64 { return 0; }",
    ));
    let plan = super::projection::project_semantic_catalog(BackendInput::without_runtime_trace(
        &fixture.mir,
    ))
    .unwrap();
    let semantic = plan.view().semantic();

    assert!(semantic.layout(SemanticType::I64).is_some());
    assert_eq!(semantic.classes.len(), 2);
    let leaf = semantic.class(crate::identity::ClassId::new(1)).unwrap();
    assert_eq!(leaf.base.unwrap().class, crate::identity::ClassId::new(0));
    assert_eq!(leaf.fields[0].offset, 8);
    assert_eq!(semantic.field(leaf.fields[0].field), Some(leaf.fields[0]));
    assert!(leaf.shared_allocation.byte_count >= 24);
    assert_eq!(semantic.interfaces.len(), 1);
    assert_eq!(semantic.conformances.len(), 1);
    assert_eq!(semantic.virtual_families.len(), 1);
    assert!(semantic
        .interface(semantic.interfaces[0].interface)
        .is_some());
    assert!(semantic
        .interface_requirement(semantic.interfaces[0].requirements[0].requirement)
        .is_some());
    assert!(semantic
        .conformance(
            semantic.conformances[0].class,
            semantic.conformances[0].interface,
        )
        .is_some());
    assert!(semantic
        .virtual_family(semantic.virtual_families[0].family)
        .is_some());
    assert!(semantic
        .method_slot(MethodSlot::Virtual(semantic.virtual_families[0].family))
        .is_some());
    assert_eq!(semantic.dispatch_tables.len(), 2);
    assert!(semantic
        .dispatch_table(crate::identity::ClassId::new(1))
        .is_some());
    assert!(semantic.arrays.iter().any(|array| {
        array.element == SemanticType::I64
            && array.stride == 8
            && semantic.array(array.array).is_some()
    }));
    assert!(semantic.optionals.len() >= 2);
    assert!(semantic.optional(semantic.optionals[0].optional).is_some());
    assert!(semantic
        .optional_boxes
        .iter()
        .any(|item| item.exact_optional.is_some()
            && item.allocation.is_some()
            && semantic.optional_box(item.optional_box).is_some()));
    let readable = semantic
        .object_views
        .iter()
        .find(|view| matches!(view.target, ObjectViewTarget::Interface(_)))
        .unwrap();
    assert_eq!(semantic.object_view(readable.target), Some(readable));
    assert_eq!(readable.members, [crate::identity::ClassId::new(1)]);
    assert_eq!(
        readable.components,
        [
            ObjectComponent::StaticAddress,
            ObjectComponent::CompleteAddress,
            ObjectComponent::DynamicMetadata,
        ]
    );

    use crate::mir::retain::{prepare_reachable_definition_retention, MirDefinitionRetention};
    let MirDefinitionRetention::Changed(retention) =
        prepare_reachable_definition_retention(fixture.mir.program(), fixture.mir.reachability())
            .unwrap()
    else {
        panic!("the scalar entry must leave aggregate declarations sparse")
    };
    let sparse =
        crate::passes::verify_final_mir(retention.apply(fixture.mir.program().clone()).program)
            .unwrap();
    let planned =
        plan_program(BackendInput::without_runtime_trace(&sparse).with_reachable_artifacts_only())
            .unwrap();
    let aggregate = sparse
        .program()
        .declarations
        .iter()
        .find(|declaration| declaration.name == "aggregate")
        .unwrap();
    let declaration = planned
        .plan()
        .view()
        .callables()
        .find(|declaration| declaration.key == LirCallableId::Source(aggregate.id.into()))
        .unwrap();
    assert_eq!(declaration.body, BodyDisposition::Absent);
    assert!(matches!(
        planned
            .plan()
            .view()
            .signature(
                planned
                    .plan()
                    .view()
                    .signature_id(declaration.signature.index())
                    .unwrap()
            )
            .unwrap()
            .returns,
        ReturnShape::Aggregate(_)
    ));
}

#[test]
fn resource_catalog_freezes_generated_metadata_services_and_data_deterministically() {
    let source = concat!(
        "interface Readable { fn read() -> i64; }\n",
        "class Item implements Readable { value: i64; init(value: i64) { self.value = value; } fn read() -> i64 { return self.value; } }\n",
        "fn retained(value: Item, values: i64[], boxed: shared Item?) -> i64 { return value.read(); }\n",
        "fn main() -> i64 { return 0; }",
    );
    let fixture = fixture(source);
    let input = BackendInput::without_runtime_trace(&fixture.mir);
    let first = super::projection::project_resource_catalog(input).unwrap();
    let second = super::projection::project_resource_catalog(input).unwrap();
    assert_eq!(first.view().resources(), second.view().resources());

    let resources = first.view().resources();
    assert!(resources.generated.iter().any(|fact| matches!(
        fact.callable,
        LirCallableId::Helper(_) | LirCallableId::Entry
    )));
    assert!(resources
        .data
        .iter()
        .any(|fact| matches!(fact.purpose, DataPurpose::ClassDispatch(_))));
    assert!(resources
        .data
        .iter()
        .any(|fact| matches!(fact.purpose, DataPurpose::ArrayDescriptor(_))));
    assert_eq!(
        resources
            .data
            .iter()
            .filter(|fact| fact.purpose == DataPurpose::FailureMessage)
            .count(),
        crate::backend::failure::FailureMessage::ALL.len()
    );
    assert_eq!(
        first
            .view()
            .artifacts()
            .filter(|artifact| matches!(artifact.key, ArtifactId::Runtime(_)))
            .count(),
        9
    );
}

#[test]
fn resource_catalog_separates_complete_inactive_storage_from_reachable_storage() {
    let fixture = fixture(
        "class State {\n\
           static live: i64 = 1;\n\
           static inactive: i64 = 2;\n\
           init() {}\n\
         }\n\
         fn dead() -> i64 { return State.inactive; }\n\
         fn main() -> i64 { return State.live; }",
    );
    let complete = super::projection::project_resource_catalog(
        BackendInput::without_runtime_trace(&fixture.mir),
    )
    .unwrap();
    let resources = complete.view().resources();
    assert_eq!(
        resources
            .statics
            .iter()
            .filter(|fact| fact.disposition == StaticStorageDisposition::Active)
            .count(),
        1
    );
    assert_eq!(
        resources
            .statics
            .iter()
            .filter(|fact| fact.disposition == StaticStorageDisposition::RetainedInactive)
            .count(),
        1
    );
    assert_eq!(resources.activation.len(), 1);
    assert_eq!(resources.shutdown.len(), 1);

    let reachable = super::projection::project_resource_catalog(
        BackendInput::without_runtime_trace(&fixture.mir).with_reachable_artifacts_only(),
    )
    .unwrap();
    let resources = reachable.view().resources();
    assert_eq!(resources.statics.len(), 2);
    assert_eq!(
        resources
            .statics
            .iter()
            .filter(|fact| fact.disposition == StaticStorageDisposition::RetainedInactive)
            .count(),
        1
    );
    assert_eq!(resources.activation.len(), 1);
    assert_eq!(resources.shutdown.len(), 1);

    use crate::mir::retain::{prepare_reachable_definition_retention, MirDefinitionRetention};
    let MirDefinitionRetention::Changed(retention) =
        prepare_reachable_definition_retention(fixture.mir.program(), fixture.mir.reachability())
            .unwrap()
    else {
        panic!("dead static access must be removed")
    };
    let sparse =
        crate::passes::verify_final_mir(retention.apply(fixture.mir.program().clone()).program)
            .unwrap();
    let reachable = super::projection::project_resource_catalog(
        BackendInput::without_runtime_trace(&sparse).with_reachable_artifacts_only(),
    )
    .unwrap();
    assert!(reachable
        .view()
        .resources()
        .statics
        .iter()
        .all(|fact| fact.disposition == StaticStorageDisposition::Active));
}
