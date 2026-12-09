use super::*;
use crate::{
    intrinsic::Intrinsic,
    mir::{
        verify_mir, MirBinaryOperation, MirInstruction, MirRvalueKind, MirType, MirUnaryOperation,
    },
    test_support::{
        load_module_sources_with_standard_library,
        load_module_sources_with_standard_library_overrides, lower_hir_to_final_mir,
        CANONICAL_MATH_SOURCE,
    },
    typeck::type_check,
};

#[test]
fn rejects_malformed_inverse_angle_leaves() {
    for (name, parameters) in [
        ("asin", "x: f64"),
        ("acos", "x: f64"),
        ("atan", "x: f64"),
        ("atan2", "y: f64, x: f64"),
    ] {
        let declaration = format!("intrinsic fn _{name}({parameters}) -> f64;");
        assert!(CANONICAL_MATH_SOURCE.contains(&declaration));
        for replacement in [
            format!("public {declaration}"),
            declaration.replace("-> f64", "-> i64"),
            declaration.replacen(": f64", ": i64", 1),
            declaration.replace(parameters, &format!("ref {parameters}")),
            declaration.replace(parameters, ""),
            declaration.replace(parameters, &format!("{parameters}, extra: f64")),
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
fn inverse_angles_use_typed_operations_and_verify_both_atan2_operands() {
    let (_workspace, graph) = load_module_sources_with_standard_library(
        "app",
        &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    for (name, intrinsic) in [
        ("asin", Intrinsic::MathAsin),
        ("acos", Intrinsic::MathAcos),
        ("atan", Intrinsic::MathAtan),
        ("atan2", Intrinsic::MathAtan2),
    ] {
        let leaf = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == format!("_{name}"))
            .unwrap();
        assert_eq!(
            leaf.linkage,
            ResolvedFunctionLinkage::Intrinsic { intrinsic }
        );
    }
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let mir = lower_hir_to_final_mir(&checked.hir.unwrap());
    verify_mir(&mir).unwrap();
    for name in ["asin", "acos", "atan", "atan2"] {
        let wrapper = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == name)
            .unwrap();
        assert_eq!(wrapper.linkage, ResolvedFunctionLinkage::Internal);
        for corruption in 0..if name == "atan2" { 3 } else { 2 } {
            let mut bad = mir.clone();
            let definition = bad.definitions.get_mut_for_test(wrapper.id).unwrap();
            let result = definition
                .body
                .blocks
                .iter_mut()
                .flat_map(|b| &mut b.instructions)
                .find_map(|i| match i {
                    MirInstruction::Assign(a)
                        if matches!(
                            a.rvalue.kind,
                            MirRvalueKind::Unary {
                                operation: MirUnaryOperation::AsinF64
                                    | MirUnaryOperation::AcosF64
                                    | MirUnaryOperation::AtanF64,
                                ..
                            } | MirRvalueKind::Binary {
                                operation: MirBinaryOperation::Atan2F64,
                                ..
                            }
                        ) =>
                    {
                        Some(a)
                    }
                    _ => None,
                })
                .unwrap();
            if corruption == 0 {
                result.rvalue.ty = MirType::I64;
            } else {
                let operand = match result.rvalue.kind {
                    MirRvalueKind::Unary { operand, .. } => operand,
                    MirRvalueKind::Binary { left, right, .. } => {
                        if corruption == 1 {
                            left
                        } else {
                            right
                        }
                    }
                    _ => unreachable!(),
                };
                definition.values[operand.index()].ty = MirType::I64;
            }
            assert!(verify_mir(&bad).is_err());
        }
    }
}
