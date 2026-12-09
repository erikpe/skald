use super::*;
use crate::{
    resolve::resolve_module_graph,
    test_support::load_module_sources_with_standard_library_overrides,
};

fn certification(source: &str) -> Option<Intrinsic> {
    let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
        "app",
        &[(
            "app.ska",
            "import std::math; fn main() -> i64 { return 0; }",
        )],
        &[("std/math.ska", source)],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let wrapper = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "abs")
        .unwrap();
    certified_intrinsic(&resolved.program, wrapper.id)
}

#[test]
fn accepts_only_the_exact_forwarding_body() {
    let prefix = "intrinsic fn _abs(value: f64) -> f64; ";
    assert_eq!(
        certification(&format!(
            "{prefix}public fn abs(x: f64) -> f64 {{ return _abs(x); }}"
        )),
        Some(Intrinsic::MathAbs)
    );
    for wrapper in [
        "public fn abs(x: f64) -> f64 { return x; }",
        "public fn abs(x: f64) -> u64 { return _abs(x); }",
        "public fn abs(x: u64) -> f64 { return _abs(x); }",
        "public fn abs(x: f64) -> f64 { return _abs(x, x); }",
        "public fn abs(x: f64) -> f64 { return _abs(-x); }",
        "public fn abs(x: f64) -> f64 { return _abs(1.0); }",
        "public fn abs(x: f64) -> f64 { var y: f64 = x; return _abs(y); }",
        "public fn abs(x: f64) -> f64 { x = 1.0; return _abs(x); }",
        "public fn abs(x: f64, y: f64) -> f64 { return _abs(y); }",
        "public fn abs(ref x: f64) -> f64 { return _abs(x); }",
        "fn abs(x: f64) -> f64 { return _abs(x); }",
        "public fn abs(x: f64) -> f64 { return abs(x); }",
    ] {
        assert_eq!(
            certification(&format!("{prefix}{wrapper}")),
            None,
            "{wrapper}"
        );
    }
}

#[test]
fn direct_forwarders_lower_to_primitives_while_bodies_remain_addressable() {
    use crate::{
        hir::{HirExpressionKind, HirReturnValue, HirStatement},
        test_support::load_module_sources_with_standard_library,
        typeck::type_check,
    };
    let (_workspace, graph) = load_module_sources_with_standard_library(
        "app",
        &[(
            "app.ska",
            concat!(
                "from std::math import abs; from std::f64 import to_bits, from_bits; ",
                "fn apply(x: f64) -> u64 { return to_bits(abs(x)); } ",
                "fn main() -> i64 { var f: fn(f64) -> f64 = abs; ",
                "var g: fn(f64) -> u64 = to_bits; var h: fn(u64) -> f64 = from_bits; ",
                "var x: u64 = g(f(h(0u))); return 0; }"
            ),
        )],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let hir = checked.hir.unwrap();
    for (name, intrinsic) in [
        ("abs", Intrinsic::MathAbs),
        ("to_bits", Intrinsic::F64ToBits),
        ("from_bits", Intrinsic::F64FromBits),
    ] {
        let declaration = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == name)
            .unwrap();
        assert_eq!(
            certified_intrinsic(&resolved.program, declaration.id),
            Some(intrinsic)
        );
        assert!(hir.definitions.get(declaration.id).is_some());
    }
    let apply = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "apply")
        .unwrap();
    let body = &hir.definitions.get(apply.id).unwrap().body;
    let [HirStatement::Return(result)] = body.statements.as_slice() else {
        panic!("expected one return")
    };
    let Some(HirReturnValue::Scalar(expression)) = &result.value else {
        panic!("expected scalar return")
    };
    fn contains_call(expression: &crate::hir::HirExpression) -> bool {
        match &expression.kind {
            HirExpressionKind::PrimitiveCast { operand, .. } => contains_call(operand),
            HirExpressionKind::Binary { left, right, .. } => {
                contains_call(left) || contains_call(right)
            }
            HirExpressionKind::Binding(_) | HirExpressionKind::U64(_) => false,
            _ => true,
        }
    }
    assert!(
        !contains_call(expression),
        "direct forwarding must contain only bit primitives"
    );
}

#[test]
fn binary_forwarding_requires_distinct_parameters_in_original_order() {
    use crate::{intrinsic::F64Representation, test_support::CANONICAL_F64_SOURCE};

    for (body, expected) in [
        (
            "return _total_cmp(a, b);",
            Some(Intrinsic::F64Representation(F64Representation::TotalCmp)),
        ),
        ("return _total_cmp(b, a);", None),
        ("return _total_cmp(a, a);", None),
        ("return _total_cmp(a, -b);", None),
        ("a = 0.0; return _total_cmp(a, b);", None),
    ] {
        let source = CANONICAL_F64_SOURCE.replace("return _total_cmp(a, b);", body);
        let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
            "app",
            &[("app.ska", "import std::f64; fn main() -> i64 { return 0; }")],
            &[("std/f64.ska", &source)],
        );
        let resolved = resolve_module_graph(&graph);
        assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
        let wrapper = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == "total_cmp")
            .unwrap();
        assert_eq!(
            certified_intrinsic(&resolved.program, wrapper.id),
            expected,
            "{body}"
        );
    }
}

#[test]
fn certifies_pure_selection_wrappers_but_never_clamp() {
    use crate::{
        intrinsic::MathSelection, test_support::load_module_sources_with_standard_library,
    };
    let (_workspace, graph) = load_module_sources_with_standard_library(
        "app",
        &[(
            "app.ska",
            "import std::math; fn main() -> i64 { return 0; }",
        )],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    for op in MathSelection::ALL {
        let wrapper = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == op.name())
            .unwrap();
        assert_eq!(
            certified_intrinsic(&resolved.program, wrapper.id),
            Some(Intrinsic::MathSelection(op))
        );
    }
    let clamp = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "clamp")
        .unwrap();
    assert_eq!(certified_intrinsic(&resolved.program, clamp.id), None);
}

#[test]
fn certifies_each_ordinary_rounding_forwarder() {
    use crate::{intrinsic::MathRounding, test_support::load_module_sources_with_standard_library};
    let (_workspace, graph) = load_module_sources_with_standard_library(
        "app",
        &[(
            "app.ska",
            "import std::math; fn main() -> i64 { return 0; }",
        )],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    for op in MathRounding::ALL {
        let wrapper = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == op.name())
            .unwrap();
        assert_eq!(
            certified_intrinsic(&resolved.program, wrapper.id),
            Some(Intrinsic::MathRounding(op))
        );
    }
}

#[test]
fn certifies_the_ordinary_square_root_wrapper() {
    use crate::test_support::load_module_sources_with_standard_library;
    let (_workspace, graph) = load_module_sources_with_standard_library(
        "app",
        &[(
            "app.ska",
            "import std::math; fn main() -> i64 { return 0; }",
        )],
    );
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let wrapper = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "sqrt")
        .unwrap();
    assert_eq!(
        certified_intrinsic(&resolved.program, wrapper.id),
        Some(Intrinsic::MathSqrt)
    );
}

#[test]
fn fma_certification_requires_all_three_original_bindings_in_order() {
    use crate::test_support::CANONICAL_MATH_SOURCE;
    for (body, expected) in [
        ("return _fma(x, y, z);", Some(Intrinsic::MathFma)),
        ("return _fma(z, y, x);", None),
        ("return _fma(x, x, z);", None),
        ("return _fma(x, y, -z);", None),
    ] {
        let source = CANONICAL_MATH_SOURCE.replace("return _fma(x, y, z);", body);
        let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
            "app",
            &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
            &[("std/math.ska", &source)],
        );
        let resolved = resolve_module_graph(&graph);
        assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
        let wrapper = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == "fma")
            .unwrap();
        assert_eq!(
            certified_intrinsic(&resolved.program, wrapper.id),
            expected,
            "{body}"
        );
    }
}

#[test]
fn remainder_certification_preserves_policy_and_operand_order() {
    use crate::test_support::CANONICAL_MATH_SOURCE;
    for (name, other, intrinsic) in [
        ("rem_trunc", "remainder_nearest", Intrinsic::MathRemTrunc),
        (
            "remainder_nearest",
            "rem_trunc",
            Intrinsic::MathRemainderNearest,
        ),
    ] {
        let original = format!("return _{name}(x, y);");
        for (body, expected) in [
            (original.clone(), Some(intrinsic)),
            (format!("return _{name}(y, x);"), None),
            (format!("return _{name}(x, x);"), None),
            (format!("return _{other}(x, y);"), None),
        ] {
            let source = CANONICAL_MATH_SOURCE.replace(&original, &body);
            let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
                "app",
                &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
                &[("std/math.ska", &source)],
            );
            let resolved = resolve_module_graph(&graph);
            assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
            let wrapper = resolved
                .program
                .declarations
                .iter()
                .find(|f| f.name == name)
                .unwrap();
            assert_eq!(
                certified_intrinsic(&resolved.program, wrapper.id),
                expected,
                "{body}"
            );
        }
    }
}

#[test]
fn scaling_certification_preserves_the_original_mixed_type_bindings() {
    use crate::test_support::CANONICAL_MATH_SOURCE;
    for (body, expected) in [
        (
            "return _scale_pow2(x, exponent);",
            Some(Intrinsic::MathScalePow2),
        ),
        ("return _scale_pow2(x, exponent + 1);", None),
        ("return _scale_pow2(x, 0);", None),
        ("return _scale_pow2(-x, exponent);", None),
    ] {
        let source = CANONICAL_MATH_SOURCE.replace("return _scale_pow2(x, exponent);", body);
        let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
            "app",
            &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
            &[("std/math.ska", &source)],
        );
        let resolved = resolve_module_graph(&graph);
        assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
        let wrapper = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == "scale_pow2")
            .unwrap();
        assert_eq!(
            certified_intrinsic(&resolved.program, wrapper.id),
            expected,
            "{body}"
        );
    }
}

#[test]
fn exp_log_certification_requires_each_exact_leaf_and_original_operand() {
    use crate::{intrinsic::MathExpLog, test_support::CANONICAL_MATH_SOURCE};
    for op in MathExpLog::ALL {
        let name = op.name();
        let original = format!("return _{name}(x);");
        for (body, expected) in [
            (original.clone(), Some(Intrinsic::MathExpLog(op))),
            (format!("return _{name}(-x);"), None),
            (
                format!("return _{}(x);", if name == "exp" { "ln" } else { "exp" }),
                None,
            ),
        ] {
            let source = CANONICAL_MATH_SOURCE.replace(&original, &body);
            let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
                "app",
                &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
                &[("std/math.ska", &source)],
            );
            let resolved = resolve_module_graph(&graph);
            assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
            let wrapper = resolved
                .program
                .declarations
                .iter()
                .find(|f| f.name == name)
                .unwrap();
            assert_eq!(
                certified_intrinsic(&resolved.program, wrapper.id),
                expected,
                "{name}: {body}"
            );
        }
    }
}

#[test]
fn root_magnitude_and_power_forwarders_require_their_exact_leaf_and_binding_order() {
    use crate::test_support::CANONICAL_MATH_SOURCE;
    for (name, original, changed, intrinsic) in [
        (
            "cbrt",
            "return _cbrt(x);",
            "return _sqrt(x);",
            Intrinsic::MathCbrt,
        ),
        (
            "hypot",
            "return _hypot(x, y);",
            "return _hypot(y, x);",
            Intrinsic::MathHypot,
        ),
        (
            "pow",
            "return _pow(base, exponent);",
            "return _pow(exponent, base);",
            Intrinsic::MathPow,
        ),
    ] {
        for (body, expected) in [(original, Some(intrinsic)), (changed, None)] {
            let source = CANONICAL_MATH_SOURCE.replace(original, body);
            let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
                "app",
                &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
                &[("std/math.ska", &source)],
            );
            let resolved = resolve_module_graph(&graph);
            assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
            let wrapper = resolved
                .program
                .declarations
                .iter()
                .find(|f| f.name == name)
                .unwrap();
            assert_eq!(
                certified_intrinsic(&resolved.program, wrapper.id),
                expected,
                "{name}: {body}"
            );
        }
    }
}

#[test]
fn trig_forwarders_require_their_leaf_and_compositions_remain_ordinary() {
    use crate::test_support::CANONICAL_MATH_SOURCE;
    for (name, intrinsic) in [
        ("sin", Intrinsic::MathSin),
        ("cos", Intrinsic::MathCos),
        ("tan", Intrinsic::MathTan),
    ] {
        let original = format!("return _{name}(x);");
        for (body, expected) in [
            (original.clone(), Some(intrinsic)),
            (format!("return _{name}(-x);"), None),
            (
                format!("return _{}(x);", if name == "sin" { "cos" } else { "sin" }),
                None,
            ),
        ] {
            let source = CANONICAL_MATH_SOURCE.replace(&original, &body);
            let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
                "app",
                &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
                &[("std/math.ska", &source)],
            );
            let resolved = resolve_module_graph(&graph);
            assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
            let wrapper = resolved
                .program
                .declarations
                .iter()
                .find(|f| f.name == name)
                .unwrap();
            assert_eq!(
                certified_intrinsic(&resolved.program, wrapper.id),
                expected,
                "{name}: {body}"
            );
            for name in ["sin_cos", "to_radians", "to_degrees", "powi"] {
                let ordinary = resolved
                    .program
                    .declarations
                    .iter()
                    .find(|f| f.name == name)
                    .unwrap();
                assert_eq!(certified_intrinsic(&resolved.program, ordinary.id), None);
            }
        }
    }
}
#[test]
fn inverse_angle_forwarders_require_their_exact_leaf_and_original_operand() {
    use crate::test_support::CANONICAL_MATH_SOURCE;
    for (name, intrinsic) in [
        ("asin", Intrinsic::MathAsin),
        ("acos", Intrinsic::MathAcos),
        ("atan", Intrinsic::MathAtan),
    ] {
        let original = format!("return _{name}(x);");
        for (body, expected) in [
            (original.clone(), Some(intrinsic)),
            (format!("return _{name}(-x);"), None),
            (
                format!("return _{}(x);", if name == "sin" { "cos" } else { "sin" }),
                None,
            ),
        ] {
            let source = CANONICAL_MATH_SOURCE.replace(&original, &body);
            let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
                "app",
                &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
                &[("std/math.ska", &source)],
            );
            let resolved = resolve_module_graph(&graph);
            assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
            let wrapper = resolved
                .program
                .declarations
                .iter()
                .find(|f| f.name == name)
                .unwrap();
            assert_eq!(
                certified_intrinsic(&resolved.program, wrapper.id),
                expected,
                "{name}: {body}"
            );
        }
    }
}

#[test]
fn atan2_forwarder_certification_preserves_y_then_x() {
    use crate::test_support::CANONICAL_MATH_SOURCE;
    for (body, expected) in [
        ("return _atan2(y, x);", Some(Intrinsic::MathAtan2)),
        ("return _atan2(x, y);", None),
        ("return _atan2(-y, x);", None),
        ("return _atan2(y, y);", None),
    ] {
        let source = CANONICAL_MATH_SOURCE.replace("return _atan2(y, x);", body);
        let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
            "app",
            &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
            &[("std/math.ska", &source)],
        );
        let resolved = resolve_module_graph(&graph);
        assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
        let wrapper = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == "atan2")
            .unwrap();
        assert_eq!(
            certified_intrinsic(&resolved.program, wrapper.id),
            expected,
            "{body}"
        );
    }
}

#[test]
fn hyperbolic_certification_requires_each_exact_leaf_and_original_operand() {
    use crate::{intrinsic::MathHyperbolic, test_support::CANONICAL_MATH_SOURCE};
    for op in MathHyperbolic::ALL {
        let name = op.name();
        let original = format!("return _{name}(x);");
        for (body, expected) in [
            (original.clone(), Some(Intrinsic::MathHyperbolic(op))),
            (format!("return _{name}(-x);"), None),
            (
                format!(
                    "return _{}(x);",
                    if name == "sinh" { "cosh" } else { "sinh" }
                ),
                None,
            ),
        ] {
            let source = CANONICAL_MATH_SOURCE.replace(&original, &body);
            let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
                "app",
                &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
                &[("std/math.ska", &source)],
            );
            let resolved = resolve_module_graph(&graph);
            assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
            let wrapper = resolved
                .program
                .declarations
                .iter()
                .find(|f| f.name == name)
                .unwrap();
            assert_eq!(
                certified_intrinsic(&resolved.program, wrapper.id),
                expected,
                "{name}: {body}"
            );
        }
    }
}

#[test]
fn error_function_certification_requires_each_exact_leaf_and_original_operand() {
    use crate::test_support::CANONICAL_MATH_SOURCE;
    for (name, intrinsic) in [("erf", Intrinsic::MathErf), ("erfc", Intrinsic::MathErfc)] {
        let original = format!("return _{name}(x);");
        for (body, expected) in [
            (original.clone(), Some(intrinsic)),
            (format!("return _{name}(-x);"), None),
            (
                format!("return _{}(x);", if name == "erf" { "erfc" } else { "erf" }),
                None,
            ),
        ] {
            let source = CANONICAL_MATH_SOURCE.replace(&original, &body);
            let (_workspace, graph) = load_module_sources_with_standard_library_overrides(
                "app",
                &[("app.ska", "import std::math; fn main()->i64{return 0;}")],
                &[("std/math.ska", &source)],
            );
            let resolved = resolve_module_graph(&graph);
            assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
            let wrapper = resolved
                .program
                .declarations
                .iter()
                .find(|f| f.name == name)
                .unwrap();
            assert_eq!(
                certified_intrinsic(&resolved.program, wrapper.id),
                expected,
                "{name}: {body}"
            );
        }
    }
}
