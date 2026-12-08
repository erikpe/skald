use super::*;
use crate::{
    backend::Target,
    intrinsic::MathSelection,
    mir::verify_mir,
    test_support::{
        emit_assembly_without_runtime_trace, load_module_sources_with_standard_library,
        load_module_sources_with_standard_library_overrides, lower_hir_to_final_mir,
        CANONICAL_MATH_SOURCE,
    },
    typeck::type_check,
};

#[test]
fn rejects_malformed_sign_and_selection_leaves() {
    for op in MathSelection::ALL {
        let parameters = if op.arity() == 1 {
            "x: f64"
        } else if op == MathSelection::Copysign {
            "x: f64, sign: f64"
        } else {
            "a: f64, b: f64"
        };
        let declaration = format!("intrinsic fn _{}({parameters}) -> f64;", op.name());
        assert!(CANONICAL_MATH_SOURCE.contains(&declaration));
        for replacement in [
            format!("public {declaration}"),
            declaration.replace("-> f64", "-> bool"),
            declaration.replace(parameters, "x: u64"),
            declaration.replace(parameters, "ref x: f64"),
            declaration.replace(parameters, ""),
            format!("class _{} {{ init() {{}} }}", op.name()),
            format!("fn _{}({parameters}) -> f64 {{ return 0.0; }}", op.name()),
        ] {
            let source = CANONICAL_MATH_SOURCE.replace(&declaration, &replacement);
            let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
                "app",
                &[(
                    "app.ska",
                    "import std::math; fn main() -> i64 { return 0; }",
                )],
                &[("std/math.ska", &source)],
            );
            let output = resolve_module_graph(&graph);
            assert!(
                output
                    .diagnostics
                    .iter()
                    .any(|d| d.code == INVALID_INTRINSIC_DECLARATION),
                "expected intrinsic diagnostic for {replacement}: {:?}",
                output.diagnostics
            );
        }
    }
}

#[test]
fn sign_and_selection_normalize_while_clamp_remains_an_ordinary_call() {
    let mut source = String::from("import std::math as m; fn probe(x: f64, y: f64) -> f64 {\n");
    for op in MathSelection::ALL {
        let arguments = if op.arity() == 1 { "x" } else { "x, y" };
        source.push_str(&format!(
            "var result_{}: f64 = m::{}({arguments});\n",
            op.name(),
            op.name()
        ));
    }
    source.push_str("return m::clamp(x, x, y); } fn main() -> i64 { var result: f64 = probe(0.0, 1.0); return 0; }");
    let (_workspace, graph) =
        load_module_sources_with_standard_library("app", &[("app.ska", &source)]);
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let hir = checked.hir.unwrap();
    let dump = crate::hir::dump_hir(&hir);
    for op in MathSelection::ALL {
        assert!(dump.contains(&format!("MathSelection {} : f64", op.name())));
    }
    let probe = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "probe")
        .unwrap();
    let body = &hir.definitions.get(probe.id).unwrap().body;
    let crate::hir::HirStatement::Return(result) = body.statements.last().unwrap() else {
        panic!("return");
    };
    let Some(crate::hir::HirReturnValue::Scalar(value)) = &result.value else {
        panic!("scalar");
    };
    assert!(matches!(
        value.kind,
        crate::hir::HirExpressionKind::DirectCall { .. }
    ));
    let mut mir = lower_hir_to_final_mir(&hir);
    verify_mir(&mir).unwrap();
    emit_assembly_without_runtime_trace(Target::X86_64SysV, &mir).unwrap();
    // Normalized algorithms remain subject to ordinary primitive verification.
    let wrapper = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "copysign")
        .unwrap();
    let body = &mut mir.definitions.get_mut_for_test(wrapper.id).unwrap().body;
    let cast = body
        .blocks
        .iter_mut()
        .flat_map(|b| b.instructions.iter_mut())
        .find_map(|i| {
            if let crate::mir::MirInstruction::Assign(a) = i {
                if let crate::mir::MirRvalueKind::PrimitiveCast { operation, .. } =
                    &mut a.rvalue.kind
                {
                    return Some(operation);
                }
            }
            None
        })
        .unwrap();
    cast.set_kind_for_test(crate::mir::MirPrimitiveCastKind::ToBool);
    assert!(verify_mir(&mir).is_err());
}
