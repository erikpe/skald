//! Canonical binary64 representation-leaf validation.

use super::*;

pub(super) fn validate(
    modules: &ProgramModuleTable,
    declarations: &ResolvedModuleDeclarationTable,
    functions: &ResolvedFunctionDeclarationTable,
    diagnostics: &mut Diagnostics,
) {
    let Some(module) = canonical_module(modules, CanonicalModule::F64) else {
        return;
    };
    for op in crate::intrinsic::F64Representation::ALL {
        let name = format!("_{}", op.name());
        // Original bit-only canonical fixture overrides may omit these leaves.
        let Some(entry) = declarations.get(module).and_then(|d| d.get(&name)) else {
            continue;
        };
        let declaration = match entry.declaration {
            ResolvedTopLevelId::Function(id) => functions.get(id),
            _ => None,
        };
        let Some(declaration) = declaration else {
            diagnostics.push(
                Diagnostic::error(
                    INVALID_INTRINSIC_DECLARATION,
                    "expected a binary64 representation intrinsic function",
                )
                .with_primary_label(entry.name_span, "reserved intrinsic name"),
            );
            continue;
        };
        let result = match op {
            crate::intrinsic::F64Representation::NextUp
            | crate::intrinsic::F64Representation::NextDown => ResolvedTypeKind::F64,
            crate::intrinsic::F64Representation::TotalCmp => ResolvedTypeKind::I64,
            _ => ResolvedTypeKind::Bool,
        };
        let valid = declaration.linkage
            == (ResolvedFunctionLinkage::Intrinsic {
                intrinsic: Intrinsic::F64Representation(op),
            })
            && declaration.visibility == ResolvedVisibility::Private
            && declaration.return_type.kind == result
            && declaration.parameters.len() == op.arity()
            && declaration.parameters.iter().all(|p| {
                p.binding_mode == ResolvedParameterBindingMode::Value
                    && p.type_syntax.kind == ResolvedTypeKind::F64
            });
        if !valid {
            diagnostics.push(
                Diagnostic::error(
                    INVALID_INTRINSIC_DECLARATION,
                    "invalid binary64 representation intrinsic signature",
                )
                .with_primary_label(
                    declaration.span,
                    "expected private by-value f64 operands and the canonical result type",
                ),
            );
        }
    }
}
