use super::*;
use crate::{
    backend::Target,
    intrinsic::Intrinsic,
    mir::{verify_mir, MirInstruction, MirRvalueKind, MirType, MirUnaryOperation},
    test_support::{
        emit_assembly_without_runtime_trace, load_module_sources_with_standard_library,
        load_module_sources_with_standard_library_overrides, lower_hir_to_final_mir,
        CANONICAL_MATH_SOURCE,
    },
    typeck::type_check,
};

#[test]
fn rejects_malformed_square_root_leaves() {
    let declaration = "intrinsic fn _sqrt(x: f64) -> f64;";
    assert!(CANONICAL_MATH_SOURCE.contains(declaration));
    for replacement in [
        format!("public {declaration}"),
        declaration.replace("-> f64", "-> u64"),
        declaration.replace("x: f64", "x: i64"),
        declaration.replace("x: f64", "ref x: f64"),
        declaration.replace("x: f64", ""),
        declaration.replace("x: f64", "x: f64, y: f64"),
        "class _sqrt { init() {} }".into(),
        "fn _sqrt(x: f64) -> f64 { return x; }".into(),
    ] {
        let source = CANONICAL_MATH_SOURCE.replace(declaration, &replacement);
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

#[test]
fn square_root_has_typed_unary_lowering_and_an_ordinary_addressable_wrapper() {
    let (_workspace, graph) = load_module_sources_with_standard_library("app", &[("app.ska",
        "import std::math as m; fn root(x:f64)->f64{return m::sqrt(x);} fn main()->i64{var f:fn(f64)->f64=m::sqrt;var result:f64=f(4.0);return 0;}")]);
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let leaf = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "_sqrt")
        .unwrap();
    assert_eq!(
        leaf.linkage,
        ResolvedFunctionLinkage::Intrinsic {
            intrinsic: Intrinsic::MathSqrt
        }
    );
    let wrapper = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "sqrt")
        .unwrap();
    assert_eq!(wrapper.linkage, ResolvedFunctionLinkage::Internal);
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let hir = checked.hir.unwrap();
    assert!(hir.definitions.get(wrapper.id).is_some());
    assert!(crate::hir::dump_hir(&hir).contains("SqrtF64"));
    let mut mir = lower_hir_to_final_mir(&hir);
    verify_mir(&mir).unwrap();
    let assembly = emit_assembly_without_runtime_trace(Target::X86_64SysV, &mir).unwrap();
    assert!(assembly.contains("sqrtsd "));
    assert!(!assembly.contains("ska_rt_math_sqrt"));
    let definition = mir.definitions.get_mut_for_test(wrapper.id).unwrap();
    let assignment = definition
        .body
        .blocks
        .iter_mut()
        .flat_map(|b| &mut b.instructions)
        .find_map(|i| {
            if let MirInstruction::Assign(a) = i {
                if matches!(
                    a.rvalue.kind,
                    MirRvalueKind::Unary {
                        operation: MirUnaryOperation::SqrtF64,
                        ..
                    }
                ) {
                    return Some(a);
                }
            }
            None
        })
        .unwrap();
    assignment.rvalue.ty = MirType::I64;
    assert!(verify_mir(&mir).is_err());
}
