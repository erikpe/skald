use super::*;
use crate::{
    backend::Target,
    mir::{verify_mir, MirBinaryOperation, MirInstruction, MirRvalueKind, MirType},
    test_support::{
        emit_assembly_without_runtime_trace, load_module_sources_with_standard_library,
        load_module_sources_with_standard_library_overrides, lower_hir_to_final_mir,
        CANONICAL_MATH_SOURCE,
    },
    typeck::type_check,
};

#[test]
fn rejects_malformed_remainder_leaves() {
    for name in ["rem_trunc", "remainder_nearest"] {
        let declaration = format!("intrinsic fn _{name}(x: f64, y: f64) -> f64;");
        assert!(CANONICAL_MATH_SOURCE.contains(&declaration));
        for replacement in [
            format!("public {declaration}"),
            declaration.replace("-> f64", "-> i64"),
            declaration.replace("x: f64", "x: i64"),
            declaration.replace("y: f64", "y: u64"),
            declaration.replace("y: f64", "ref y: f64"),
            declaration.replace("x: f64, y: f64", "x: f64"),
            declaration.replace("x: f64, y: f64", "x: f64, y: f64, z: f64"),
            format!("class _{name} {{ init() {{}} }}"),
            format!("fn _{name}(x: f64, y: f64) -> f64 {{ return x; }}"),
        ] {
            let source = CANONICAL_MATH_SOURCE.replace(&declaration, &replacement);
            let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
                "app",
                &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
                &[("std/math.ska", &source)],
            );
            let resolved = resolve_module_graph(&graph);
            assert!(
                resolved
                    .diagnostics
                    .iter()
                    .any(|d| d.code == INVALID_INTRINSIC_DECLARATION),
                "{replacement}: {:?}",
                resolved.diagnostics
            );
        }
    }
}

#[test]
fn remainder_policies_have_distinct_verified_binary_operations_and_callable_wrappers() {
    let (_workspace, graph) = load_module_sources_with_standard_library(
        "app",
        &[(
            "app.ska",
            r#"
import std::math;
fn main() -> i64 {
    var truncated: fn(f64, f64) -> f64 = std::math::rem_trunc;
    var nearest: fn(f64, f64) -> f64 = std::math::remainder_nearest;
    var x: f64 = truncated(7.0, 3.0) + nearest(7.0, 4.0);
    return 0;
}"#,
        )],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let hir = checked.hir.unwrap();
    let dump = crate::hir::dump_hir(&hir);
    assert!(dump.contains("RemTruncF64"));
    assert!(dump.contains("RemainderNearestF64"));
    let mir = lower_hir_to_final_mir(&hir);
    verify_mir(&mir).unwrap();
    let assembly = emit_assembly_without_runtime_trace(Target::X86_64SysV, &mir).unwrap();
    for (name, operation) in [
        ("rem_trunc", MirBinaryOperation::RemTruncF64),
        ("remainder_nearest", MirBinaryOperation::RemainderNearestF64),
    ] {
        assert!(assembly.contains(&format!("call ska_rt_math_{name}")));
        let wrapper = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == name)
            .unwrap();
        assert_eq!(wrapper.linkage, ResolvedFunctionLinkage::Internal);
        for corruption in 0..3 {
            let mut bad = mir.clone();
            let definition = bad.definitions.get_mut_for_test(wrapper.id).unwrap();
            let result = definition.body.blocks.iter_mut().flat_map(|b| &mut b.instructions)
                .find_map(|i| match i {
                    MirInstruction::Assign(a) if matches!(a.rvalue.kind, MirRvalueKind::Binary { operation: op, .. } if op == operation) => Some(a),
                    _ => None,
                }).unwrap();
            if corruption == 0 {
                result.rvalue.ty = MirType::I64;
            } else if let MirRvalueKind::Binary { left, right, .. } = result.rvalue.kind {
                let operand = if corruption == 1 { left } else { right };
                definition.values[operand.index()].ty = MirType::U64;
            }
            assert!(verify_mir(&bad).is_err());
        }
    }
}
