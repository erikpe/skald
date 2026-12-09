use super::*;
use crate::{
    intrinsic::{Intrinsic, MathHyperbolic},
    mir::{verify_mir, MirInstruction, MirRvalueKind, MirType, MirUnaryOperation},
    test_support::{
        load_module_sources_with_standard_library,
        load_module_sources_with_standard_library_overrides, lower_hir_to_final_mir,
        CANONICAL_MATH_SOURCE,
    },
    typeck::type_check,
};

#[test]
fn rejects_malformed_hyperbolic_leaves() {
    for op in MathHyperbolic::ALL {
        let name = op.name();
        let declaration = format!("intrinsic fn _{name}(x: f64) -> f64;");
        assert!(CANONICAL_MATH_SOURCE.contains(&declaration));
        for replacement in [
            format!("public {declaration}"),
            declaration.replace("-> f64", "-> i64"),
            declaration.replace("x: f64", "x: i64"),
            declaration.replace("x: f64", "ref x: f64"),
            declaration.replace("x: f64", ""),
            declaration.replace("x: f64", "x: f64, y: f64"),
            format!("class _{name} {{ init() {{}} }}"),
            format!("fn _{name}(x: f64)->f64 {{return x;}}"),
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
fn hyperbolic_wrappers_lower_to_distinct_verified_unary_operations() {
    let (_workspace, graph) = load_module_sources_with_standard_library(
        "app",
        &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let mir = lower_hir_to_final_mir(&checked.hir.unwrap());
    verify_mir(&mir).unwrap();
    for (name, intrinsic, operation) in [
        ("sinh", MathHyperbolic::Sinh, MirUnaryOperation::SinhF64),
        ("cosh", MathHyperbolic::Cosh, MirUnaryOperation::CoshF64),
        ("tanh", MathHyperbolic::Tanh, MirUnaryOperation::TanhF64),
        ("asinh", MathHyperbolic::Asinh, MirUnaryOperation::AsinhF64),
        ("acosh", MathHyperbolic::Acosh, MirUnaryOperation::AcoshF64),
        ("atanh", MathHyperbolic::Atanh, MirUnaryOperation::AtanhF64),
    ] {
        let leaf = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == format!("_{name}"))
            .unwrap();
        assert_eq!(
            leaf.linkage,
            ResolvedFunctionLinkage::Intrinsic {
                intrinsic: Intrinsic::MathHyperbolic(intrinsic)
            }
        );
        let wrapper = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == name)
            .unwrap();
        assert_eq!(wrapper.linkage, ResolvedFunctionLinkage::Internal);
        for corrupt_result in [false, true] {
            let mut bad = mir.clone();
            let definition = bad.definitions.get_mut_for_test(wrapper.id).unwrap();
            let result = definition.body.blocks.iter_mut().flat_map(|b| &mut b.instructions).find_map(|i| match i {
                MirInstruction::Assign(a) if matches!(a.rvalue.kind, MirRvalueKind::Unary { operation: op, .. } if op == operation) => Some(a),
                _ => None,
            }).unwrap();
            if corrupt_result {
                result.rvalue.ty = MirType::I64;
            } else if let MirRvalueKind::Unary { operand, .. } = result.rvalue.kind {
                definition.values[operand.index()].ty = MirType::I64;
            }
            assert!(verify_mir(&bad).is_err());
        }
    }
}
