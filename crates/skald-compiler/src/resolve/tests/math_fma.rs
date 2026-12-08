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
fn rejects_malformed_fma_declarations() {
    let declaration = "intrinsic fn _fma(x: f64, y: f64, z: f64) -> f64;";
    assert!(CANONICAL_MATH_SOURCE.contains(declaration));
    for replacement in [
        format!("public {declaration}"),
        declaration.replace("-> f64", "-> i64"),
        declaration.replace("z: f64", "z: u64"),
        declaration.replace("y: f64", "ref y: f64"),
        declaration.replace("x: f64, y: f64, z: f64", "x: f64, y: f64"),
        "class _fma { init() {} }".into(),
        "fn _fma(x: f64, y: f64, z: f64) -> f64 { return z; }".into(),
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
fn fma_remains_one_typed_operation_and_rejects_malformed_results_and_operands() {
    let (_workspace, graph) = load_module_sources_with_standard_library("app", &[("app.ska",
        "import std::math; fn main()->i64{var f:fn(f64,f64,f64)->f64=std::math::fma;var value:f64=f(1.0,2.0,3.0);return 0;}")]);
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let hir = checked.hir.unwrap();
    assert!(crate::hir::dump_hir(&hir).contains("FusedMultiplyAdd : f64"));
    let mir = lower_hir_to_final_mir(&hir);
    verify_mir(&mir).unwrap();
    let assembly = emit_assembly_without_runtime_trace(Target::X86_64SysV, &mir).unwrap();
    assert!(assembly.contains("call ska_rt_math_fma"));
    let function = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "fma")
        .unwrap()
        .id;
    for corrupt_result in [false, true] {
        let mut bad = mir.clone();
        let definition = bad.definitions.get_mut_for_test(function).unwrap();
        let result = definition
            .body
            .blocks
            .iter_mut()
            .flat_map(|b| &mut b.instructions)
            .find_map(|i| {
                if let MirInstruction::Assign(a) = i {
                    if matches!(a.rvalue.kind, MirRvalueKind::FusedMultiplyAdd { .. }) {
                        return Some(a);
                    }
                }
                None
            })
            .unwrap();
        if corrupt_result {
            result.rvalue.ty = MirType::I64;
        } else if let MirRvalueKind::FusedMultiplyAdd { operands } = result.rvalue.kind {
            definition.values[operands[2].index()].ty = MirType::U64;
        }
        assert!(verify_mir(&bad).is_err());
    }
}
