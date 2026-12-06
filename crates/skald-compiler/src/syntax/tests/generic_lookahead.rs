use super::*;

#[test]
fn comparison_operands_cannot_be_scanned_as_generic_arguments() {
    for expression in [
        "left < 10 && right > (value)",
        "left < limit && right > (value)",
        "left < limit || right > (value)",
        "left < limit & mask && right > (value)",
        "left < limit + 1 && right > (value)",
        "left < (limit + 1) && right > ((value))",
        "left < call(first, second) && right > (value)",
        "left < owner->limit && right > (value)",
        "left < limit && right > (value << 2) + tail",
        "(left < limit && right > (value))",
    ] {
        let source = format!("fn main() -> bool {{ return {expression}; }}");
        let (_, output) = parse_text(&source);
        assert!(
            !output.has_errors(),
            "{expression}: {:?}",
            output.diagnostics
        );
        let dump = dump_ast(&output.ast);
        assert!(dump.contains("Binary LessThan"), "{dump}");
        assert!(dump.contains("Binary GreaterThan"), "{dump}");
        assert!(!dump.contains("GenericTypeApplication"), "{dump}");
    }
}

#[test]
fn original_division_condition_parses_without_restructuring() {
    let (_, output) = parse_text(
        "fn main() -> i64 { var residual: u64 = 0u; var estimate: u64 = 1u; \
         var data: shared u64[] = new u64[](2u); \
         while (residual < 0x100000000u && estimate * data->[0] > (residual << 32u) + data->[1]) \
         { break; } return 0; }",
    );
    assert!(!output.has_errors(), "{:?}", output.diagnostics);
    assert!(matches!(
        function(&output.ast, 0).body.statements[3],
        Statement::While(_)
    ));
}

#[test]
fn generic_heads_keep_nested_function_shared_optional_and_array_arguments() {
    for expression in [
        "Box<i64>()",
        "dep::Outer<Inner<i64>>.make()",
        "Outer<Inner<i64>, u64>()",
        "Box<(shared Item)[]?>()",
        "Box<fn(ref Item, mut ref i64) -> u64>()",
        "Box<(fn() -> Inner<i64>)[]>()",
        "(Outer<Inner<i64>>) value",
        "Box<Inner<i64>>?[]()",
        "new Box<Inner<i64>>()",
    ] {
        let (_, output) = parse_text(&format!("fn use() -> unit {{ {expression}; return; }}"));
        assert!(
            !output.has_errors(),
            "{expression}: {:?}",
            output.diagnostics
        );
    }
}

#[test]
fn ambiguous_type_shaped_call_heads_keep_generic_precedence() {
    let (_, output) = parse_text("fn use() -> unit { left < Type > (value); return; }");
    assert!(!output.has_errors(), "{:?}", output.diagnostics);
    let Statement::Expression(statement) = &function(&output.ast, 0).body.statements[0] else {
        panic!("expected a call statement");
    };
    let Expression::Call(call) = &statement.expression else {
        panic!("expected a generic construction head");
    };
    assert!(matches!(
        call.callee.as_ref(),
        Expression::GenericTypeApplication(_)
    ));
}

#[test]
fn malformed_generic_heads_keep_focused_diagnostics_and_recovery() {
    for expression in [
        "Box<>()",
        "Box<i64,>()",
        "Box<i64 u64>()",
        "Outer<Inner<>>()",
    ] {
        let source = format!(
            "fn broken() -> unit {{ {expression}; return; }} fn recovered() -> i64 {{ return 0; }}"
        );
        let (_, output) = parse_text(&source);
        assert!(
            output
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == INVALID_GENERIC_SYNTAX),
            "{expression}: {:?}",
            output.diagnostics
        );
        assert!(output
            .ast
            .declarations
            .iter()
            .any(|declaration| declaration.name().text == "recovered"));
        let (_, repeated) = parse_text(&source);
        assert_eq!(dump_ast(&output.ast), dump_ast(&repeated.ast));
    }
}

#[test]
fn generic_lookahead_preserves_the_type_nesting_limit() {
    let nested = format!(
        "{}i64{}",
        "Box<".repeat(MAX_SYNTAX_NESTING + 1),
        ">".repeat(MAX_SYNTAX_NESTING + 1)
    );
    let (_, output) = parse_text(&format!("fn use() -> unit {{ {nested}(); return; }}"));
    assert!(
        output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == EXCESSIVE_NESTING),
        "{:?}",
        output.diagnostics
    );
}

#[test]
fn suffixes_after_combined_closers_belong_to_the_outer_generic_type() {
    let (_, output) = parse_text("class Use { value: Outer<Inner<i64>>?[]; }");
    assert!(!output.has_errors(), "{:?}", output.diagnostics);
    let TopLevelDeclaration::Class(class) = &output.ast.declarations[0] else {
        panic!("expected class");
    };
    let ClassMember::Field(field) = &class.members[0] else {
        panic!("expected field");
    };
    let TypeKind::Array { element, .. } = &field.type_syntax.kind else {
        panic!("expected outer array");
    };
    let TypeKind::Optional { payload, .. } = &element.kind else {
        panic!("expected outer optional");
    };
    let TypeKind::Named(outer) = &payload.kind else {
        panic!("expected outer generic");
    };
    let TypeKind::Named(inner) = &outer.arguments.as_ref().unwrap().arguments[0].kind else {
        panic!("expected plain inner generic");
    };
    assert!(matches!(
        inner.arguments.as_ref().unwrap().arguments[0].kind,
        TypeKind::I64
    ));
}
