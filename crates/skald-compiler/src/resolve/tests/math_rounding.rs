use super::*;
use crate::{
    backend::Target,
    intrinsic::MathRounding,
    mir::{verify_mir, MirInstruction, MirRvalueKind},
    test_support::{
        emit_assembly_without_runtime_trace, load_module_sources_with_standard_library,
        load_module_sources_with_standard_library_overrides, lower_hir_to_final_mir,
        CANONICAL_MATH_SOURCE,
    },
    typeck::type_check,
};

#[test]
fn rejects_malformed_rounding_leaves() {
    for op in MathRounding::ALL {
        let declaration = format!("intrinsic fn _{}(x: f64) -> f64;", op.name());
        assert!(CANONICAL_MATH_SOURCE.contains(&declaration));
        for replacement in [
            format!("public {declaration}"),
            declaration.replace("-> f64", "-> i64"),
            declaration.replace("x: f64", "x: u64"),
            declaration.replace("x: f64", "ref x: f64"),
            declaration.replace("x: f64", ""),
            declaration.replace("x: f64", "x: f64, y: f64"),
            format!("class _{} {{ init() {{}} }}", op.name()),
            format!("fn _{}(x: f64) -> f64 {{ return x; }}", op.name()),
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
fn rounding_uses_verified_shifts_and_never_float_to_integer_conversion() {
    let (_workspace, graph) = load_module_sources_with_standard_library("app", &[("app.ska",
        "import std::math as m; fn main() -> i64 { var result: f64 = m::floor(0.5) + m::fract(-0.5); return 0; }")]);
    let resolved = resolve_module_graph(&graph);
    assert!(!resolved.has_errors(), "{:?}", resolved.diagnostics);
    let checked = type_check(&resolved.program);
    assert!(!checked.has_errors(), "{:?}", checked.diagnostics);
    let hir = checked.hir.unwrap();
    let dump = crate::hir::dump_hir(&hir);
    for op in MathRounding::ALL {
        assert!(dump.contains(&format!("MathRounding {} : f64", op.name())));
    }
    let mut mir = lower_hir_to_final_mir(&hir);
    verify_mir(&mir).unwrap();
    emit_assembly_without_runtime_trace(Target::X86_64SysV, &mir).unwrap();
    for op in MathRounding::ALL {
        let function = resolved
            .program
            .declarations
            .iter()
            .find(|f| f.name == op.name())
            .unwrap();
        let definition = mir.definitions.get(function.id).unwrap();
        assert!(definition.body.blocks.iter().flat_map(|b| &b.instructions).any(|i| {
            matches!(i, MirInstruction::Assign(a) if matches!(a.rvalue.kind, MirRvalueKind::Shift { .. }))
        }));
        assert!(!definition.body.blocks.iter().flat_map(|b| &b.instructions).any(|i| {
            matches!(i, MirInstruction::Assign(a) if matches!(a.rvalue.kind, MirRvalueKind::CheckedF64ToInteger { .. }))
        }));
    }
    // Corrupt a normalized shift's exact type: the existing independent MIR
    // protocol verifier still rejects it rather than trusting a math producer.
    let floor = resolved
        .program
        .declarations
        .iter()
        .find(|f| f.name == "floor")
        .unwrap();
    let definition = mir.definitions.get_mut_for_test(floor.id).unwrap();
    let shift = definition
        .body
        .blocks
        .iter_mut()
        .flat_map(|b| &mut b.instructions)
        .find_map(|i| {
            if let MirInstruction::Assign(a) = i {
                if let MirRvalueKind::Shift { operation, .. } = &mut a.rvalue.kind {
                    return Some(operation);
                }
            }
            None
        })
        .unwrap();
    shift.left = crate::mir::MirIntegerType::U8;
    assert!(verify_mir(&mir).is_err());
}
