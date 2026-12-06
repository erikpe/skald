use super::*;

#[test]
fn selected_operator_output_uses_the_produced_receiver_carrier() {
    let hir = check_operator_source(
        "from std::ops import OpAdd;\n\
         class Output { init() {} fn read() -> i64 { return 42; } }\n\
         class Right { init() {} }\n\
         class Left implements OpAdd<Right, Output> {\n\
           init() {}\n\
           fn op_add(ref rhs: Right) -> Output { return Output(); }\n\
         }\n\
         fn read(ref left: Left, ref right: Right) -> i64 { return (left + right).read(); }\n\
         fn main() -> i64 { return 0; }\n",
    );
    assert!(dump_hir(&hir).contains("ProducedMethodReceiver"));
    let mir = crate::mir::lower_hir(&hir);
    crate::mir::verify_mir(&mir).expect("operator-produced receivers must verify");
}

#[test]
fn unary_and_binary_results_keep_readonly_views_through_projection_and_chaining() {
    let hir = check_operator_source(
        r#"
from std::ops import OpAdd, OpNeg;
class Root {
    number: i64;
    init(number: i64) { self.number = number; }
    virtual fn read() -> i64 { return self.number; }
}
class Output extends Root {
    init(number: i64) { super(number); }
    override fn read() -> i64 { return self.number + 1; }
    fn next() -> Output { return Output(self.number + 1); }
}
class Input implements OpAdd<Input, Output>, OpNeg<Output> {
    init() {}
    fn op_add(ref rhs: Input) -> Output { return Output(40); }
    fn op_neg() -> Output { return Output(41); }
}
fn read(ref left: Input, ref right: Input) -> i64 {
    return ((left + right)).next().read() + (-left).read() + (left + right).number;
}
fn main() -> i64 { return 0; }
"#,
    );
    let dump = dump_hir(&hir);
    assert!(dump.contains("ProducedMethodReceiver"));
    crate::mir::verify_mir(&crate::mir::lower_hir(&hir)).unwrap();
}

#[test]
fn operator_results_cannot_call_mutable_methods() {
    let source = r#"
from std::ops import OpAdd, OpNeg;
class Value implements OpAdd<Value, Value>, OpNeg<Value> {
    init() {}
    fn op_add(ref rhs: Value) -> Value { return Value(); }
    fn op_neg() -> Value { return Value(); }
    mut fn edit() -> unit {}
}
fn main() -> i64 { var value: Value = Value(); (value + value).edit(); (-value).edit(); return 0; }
"#;
    let resolved = resolve_operator_source(source);
    assert!(
        resolved.diagnostics.is_empty(),
        "{:?}",
        resolved.diagnostics
    );
    let checked = crate::typeck::type_check(&resolved.program);
    assert!(checked.hir.is_none());
    assert_eq!(checked.diagnostics.len(), 2);
    assert!(checked
        .diagnostics
        .iter()
        .all(|diagnostic| diagnostic.code == crate::typeck::READ_ONLY_RECEIVER));
}

#[test]
fn nonclass_operator_outputs_keep_explicit_carrier_boundaries() {
    for (output, body, code) in [
        ("i64", "return 1;", crate::resolve::INVALID_MEMBER_SELECTION),
        (
            "Value?",
            "return none;",
            crate::resolve::INVALID_MEMBER_SELECTION,
        ),
        (
            "Value[]",
            "return Value[]{};",
            crate::resolve::INVALID_MEMBER_SELECTION,
        ),
        (
            "shared Value",
            "return new Value();",
            crate::resolve::IMPLICIT_SHARED_DEREFERENCE,
        ),
    ] {
        let source = format!("from std::ops import OpAdd; class Value {{ init() {{}} fn read() -> i64 {{ return 1; }} }} \
            class Input implements OpAdd<Input, {output}> {{ init() {{}} fn op_add(ref rhs: Input) -> {output} {{ {body} }} }} \
            fn bad(ref value: Input) -> i64 {{ return (value + value).read(); }} fn main() -> i64 {{ return 0; }}");
        let resolved = resolve_operator_source(&source);
        assert_eq!(
            resolved.diagnostics.len(),
            1,
            "{output}: {:?}",
            resolved.diagnostics
        );
        assert_eq!(
            resolved.diagnostics.iter().next().unwrap().code,
            code,
            "{output}"
        );
    }
}

#[test]
fn unselected_unary_operator_does_not_inherit_the_operand_receiver_class() {
    let resolved = resolve_operator_source(
        "class Value { init() {} fn read() -> i64 { return 1; } } \
         fn invalid(ref value: Value) -> i64 { return (!value).read(); } \
         fn main() -> i64 { return 0; }",
    );
    assert_eq!(resolved.diagnostics.len(), 1, "{:?}", resolved.diagnostics);
    assert_eq!(
        resolved.diagnostics.iter().next().unwrap().code,
        crate::resolve::INVALID_MEMBER_SELECTION
    );
}
