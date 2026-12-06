use super::*;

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
fn explicit_elements_need_no_default_constructor_in_either_artifact_policy() {
    for (element, value) in [
        ("Element", "Element(7)"),
        ("(shared Element)", "new Element(7)"),
    ] {
        let source = format!(
            "class Element {{ number: i64; init() {{ self.number = 0; }} \
             init(number: i64) {{ self.number = number; }} }} \
             fn main() -> i64 {{ var values: {element}[] = {element}[]{{{value}}}; return 0; }}"
        );
        let fixture = lower_source_to_final_mir_with_sources("explicit-default.ska", source);
        for reachable in [false, true] {
            let mut input = BackendInput::without_runtime_trace(&fixture.mir);
            if reachable {
                input = input.with_reachable_artifacts_only();
            }
            let planned =
                plan_program(input).expect("explicit elements do not require default construction");
            let array = planned
                .plan()
                .view()
                .semantic()
                .arrays
                .iter()
                .find(|array| {
                    matches!(
                        array.element,
                        SemanticType::Class(_) | SemanticType::Shared(_)
                    )
                })
                .unwrap();
            assert!(array.default.is_none());
        }
    }
}

#[test]
fn reachable_plan_does_not_resurrect_retained_but_unused_default_bodies() {
    let fixture = fixture(
        "class Element { number: i64; init() { self.number = 0; } \
         init(number: i64) { self.number = number; } } \
         fn main() -> i64 { var values: Element[] = Element[]{Element(7)}; return 0; }",
    );
    for reachable in [false, true] {
        let mut input = BackendInput::without_runtime_trace(&fixture.mir);
        if reachable {
            input = input.with_reachable_artifacts_only();
        }
        let planned = plan_program(input).unwrap();
        let array = planned
            .plan()
            .view()
            .semantic()
            .arrays
            .iter()
            .find(|array| matches!(array.element, SemanticType::Class(_)))
            .unwrap();
        assert_eq!(array.default.is_some(), !reachable);
    }
}

#[test]
fn retained_body_cleanup_requires_helpers_without_rooting_unrelated_classes() {
    let fixture = fixture(
        "class Payload { init() {} } class Unused { init() {} } \
         fn dead(value: Payload) -> unit {} fn main() -> i64 { return 0; }",
    );
    let payload = fixture
        .mir
        .program()
        .classes
        .iter()
        .find(|class| class.name == "Payload")
        .unwrap()
        .id;
    let unused = fixture
        .mir
        .program()
        .classes
        .iter()
        .find(|class| class.name == "Unused")
        .unwrap()
        .id;
    let input = BackendInput::without_runtime_trace(&fixture.mir).with_reachable_artifacts_only();
    let entities = input.retained_resources().unwrap().runtime_entities;
    assert!(entities.contains(&BackendRequiredRuntimeEntity::ClassDispatch(payload)));
    assert!(!entities.contains(&BackendRequiredRuntimeEntity::ClassDispatch(unused)));
    let planned = plan_program(input).unwrap();
    let view = planned.plan().view();
    let layout = view.semantic().class(payload).unwrap().complete_layout;
    assert!(view.resources().generated.iter().any(|fact| matches!(fact.callable,
        LirCallableId::Helper(key) if key.family == HelperFamily::ClassFinalizer && key.layout == layout)));
}
