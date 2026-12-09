use super::*;
use crate::{
    backend::Target,
    mir::{verify_mir, MirInstruction, MirRvalueKind, MirType},
    test_support::{
        emit_assembly_without_runtime_trace, load_module_sources_with_standard_library,
        load_module_sources_with_standard_library_overrides, lower_hir_to_final_mir,
        CANONICAL_MATH_SOURCE,
    },
    typeck::type_check,
};

#[test]
fn rejects_malformed_mixed_type_scaling_leaves() {
    let declaration = "intrinsic fn _scale_pow2(x: f64, exponent: i64) -> f64;";
    assert!(CANONICAL_MATH_SOURCE.contains(declaration));
    for replacement in [
        format!("public {declaration}"),
        declaration.replace("-> f64", "-> i64"),
        declaration.replace("x: f64", "x: i64"),
        declaration.replace("exponent: i64", "exponent: f64"),
        declaration.replace("exponent: i64", "exponent: u64"),
        declaration.replace("exponent: i64", "ref exponent: i64"),
        declaration.replace("x: f64, exponent: i64", "x: f64"),
        declaration.replace("x: f64, exponent: i64", "x: f64, exponent: i64, extra: i64"),
        "class _scale_pow2 { init() {} }".into(),
        "fn _scale_pow2(x: f64, exponent: i64) -> f64 { return x; }".into(),
    ] {
        let source = CANONICAL_MATH_SOURCE.replace(declaration, &replacement);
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

#[test]
fn scaling_retains_i64_exponents_and_decomposition_uses_ordinary_inline_results() {
    let (_workspace, graph) = load_module_sources_with_standard_library(
        "app",
        &[(
            "app.ska",
            r#"
import std::math;
fn main() -> i64 {
    var scale: fn(f64, i64) -> f64 = std::math::scale_pow2;
    var split: fn(f64) -> std::math::ExponentParts = std::math::split_exponent;
    var parts: std::math::ExponentParts = split(1.5);
    var result: f64 = scale(parts.significand, parts.exponent);
    return 0;
}"#,
        )],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    for name in ["scale_pow2", "split_exponent"] {
        let declaration = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == name)
            .unwrap();
        assert_eq!(declaration.linkage, ResolvedFunctionLinkage::Internal);
    }
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let hir = checked.hir.unwrap();
    assert!(crate::hir::dump_hir(&hir).contains("ScalePow2 : f64"));
    let mir = lower_hir_to_final_mir(&hir);
    verify_mir(&mir).unwrap();
    let assembly = emit_assembly_without_runtime_trace(Target::X86_64SysV, &mir).unwrap();
    assert!(assembly.contains("call ska_rt_math_scale_pow2"));
    assert!(!assembly.contains("ska_rt_math_split_exponent"));
    let function = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "scale_pow2")
        .unwrap()
        .id;
    for corruption in 0..3 {
        let mut bad = mir.clone();
        let definition = bad.definitions.get_mut_for_test(function).unwrap();
        let result = definition
            .body
            .blocks
            .iter_mut()
            .flat_map(|b| &mut b.instructions)
            .find_map(|i| match i {
                MirInstruction::Assign(a)
                    if matches!(a.rvalue.kind, MirRvalueKind::ScalePow2 { .. }) =>
                {
                    Some(a)
                }
                _ => None,
            })
            .unwrap();
        if corruption == 0 {
            result.rvalue.ty = MirType::I64;
        } else if let MirRvalueKind::ScalePow2 { value, exponent } = result.rvalue.kind {
            let (operand, ty) = if corruption == 1 {
                (value, MirType::I64)
            } else {
                (exponent, MirType::F64)
            };
            definition.values[operand.index()].ty = ty;
        }
        assert!(verify_mir(&bad).is_err());
    }
}
