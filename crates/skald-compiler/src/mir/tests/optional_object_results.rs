use super::*;

const SOURCE: &str = r#"
class Value {
    number: i64;
    init(number: i64) { self.number = number; }
    static fn make() -> Value { return Value(1); }
    static fn maybe() -> Value? { return Value.make(); }
    fn duplicate() -> Value { return Value(self.number); }
    fn optional_duplicate() -> Value? { return (self.duplicate()); }
}
fn make() -> Value { return Value(2); }
fn maybe(present: bool) -> Value? {
    if (present) { return make(); }
    return none;
}
fn main() -> i64 {
    var first: Value = Value.maybe()!;
    var second: Value = first.optional_duplicate()!;
    var third: Value = maybe(true)!;
    return first.number + second.number + third.number;
}
"#;

#[test]
fn produced_objects_initialize_optional_return_payloads_before_publication() {
    let program = lower_text(SOURCE);
    verify_mir(&program).expect("object calls may initialize optional return payloads");
    let mut calls = 0;
    for function in program.executable_definitions() {
        let Some(destination) = function.return_storage() else {
            continue;
        };
        if !matches!(
            function.storage(destination).unwrap().ty,
            MirType::Optional(_)
        ) {
            continue;
        }
        for block in &function.body().blocks {
            for (index, instruction) in block.instructions.iter().enumerate() {
                let MirInstruction::Call(call) = instruction else {
                    continue;
                };
                let Some(place) = &call.destination else {
                    continue;
                };
                if place.base != MirPlace::base(destination).base
                    || !matches!(
                        place.projections.as_slice(),
                        [MirPlaceProjection::OptionalPayload(_)]
                    )
                {
                    continue;
                }
                calls += 1;
                assert!(matches!(
                    block.instructions[index - 1],
                    MirInstruction::ClassOptionalInitialize(ref initialize)
                        if initialize.destination == MirPlace::base(destination)
                            && matches!(initialize.source, MirClassOptionalSource::Absent)
                ));
                assert!(matches!(
                    block.instructions[index + 1],
                    MirInstruction::ClassOptionalPublish(ref publish)
                        if publish.destination == MirPlace::base(destination)
                ));
            }
        }
    }
    assert_eq!(calls, 3, "static, instance, and free-function producers");
}

#[test]
fn object_calls_cannot_initialize_the_optional_wrapper_itself() {
    let mut program = lower_text(SOURCE);
    let function = program
        .definitions
        .get_mut_for_test(FunctionId::new(1))
        .unwrap();
    let destination = function.return_storage.unwrap();
    let call = function
        .body
        .blocks
        .iter_mut()
        .flat_map(|block| &mut block.instructions)
        .find_map(|instruction| match instruction {
            MirInstruction::Call(call) => Some(call),
            _ => None,
        })
        .unwrap();
    call.destination = Some(MirPlace::base(destination));
    let errors = verify_mir(&program).unwrap_err().to_string();
    assert!(
        errors.contains("object-returning call requires complete exact-class"),
        "{errors}"
    );
}
