//! Canonical homogeneous binary64 intrinsic-family validation.

use super::*;

pub(super) fn validate(
    modules: &ProgramModuleTable,
    declarations: &ResolvedModuleDeclarationTable,
    functions: &ResolvedFunctionDeclarationTable,
    diagnostics: &mut Diagnostics,
) {
    use crate::intrinsic::{F64Representation, MathRounding, MathSelection};

    for op in F64Representation::ALL {
        let result = match op {
            F64Representation::NextUp | F64Representation::NextDown => ResolvedTypeKind::F64,
            F64Representation::TotalCmp => ResolvedTypeKind::I64,
            _ => ResolvedTypeKind::Bool,
        };
        validate_leaf(
            modules,
            declarations,
            functions,
            diagnostics,
            LeafSignature {
                module: CanonicalModule::F64,
                name: op.name(),
                intrinsic: Intrinsic::F64Representation(op),
                arity: op.arity(),
                result,
            },
        );
    }
    for op in MathSelection::ALL {
        validate_leaf(
            modules,
            declarations,
            functions,
            diagnostics,
            LeafSignature {
                module: CanonicalModule::Math,
                name: op.name(),
                intrinsic: Intrinsic::MathSelection(op),
                arity: op.arity(),
                result: ResolvedTypeKind::F64,
            },
        );
    }
    for (name, intrinsic) in [
        ("rem_trunc", Intrinsic::MathRemTrunc),
        ("remainder_nearest", Intrinsic::MathRemainderNearest),
    ] {
        validate_leaf(
            modules,
            declarations,
            functions,
            diagnostics,
            LeafSignature {
                module: CanonicalModule::Math,
                name,
                intrinsic,
                arity: 2,
                result: ResolvedTypeKind::F64,
            },
        );
    }
    for op in MathRounding::ALL {
        validate_leaf(
            modules,
            declarations,
            functions,
            diagnostics,
            LeafSignature {
                module: CanonicalModule::Math,
                name: op.name(),
                intrinsic: Intrinsic::MathRounding(op),
                arity: 1,
                result: ResolvedTypeKind::F64,
            },
        );
    }
    validate_leaf(
        modules,
        declarations,
        functions,
        diagnostics,
        LeafSignature {
            module: CanonicalModule::Math,
            name: "sqrt",
            intrinsic: Intrinsic::MathSqrt,
            arity: 1,
            result: ResolvedTypeKind::F64,
        },
    );
    validate_leaf(
        modules,
        declarations,
        functions,
        diagnostics,
        LeafSignature {
            module: CanonicalModule::Math,
            name: "fma",
            intrinsic: Intrinsic::MathFma,
            arity: 3,
            result: ResolvedTypeKind::F64,
        },
    );
}

struct LeafSignature {
    module: CanonicalModule,
    name: &'static str,
    intrinsic: Intrinsic,
    arity: usize,
    result: ResolvedTypeKind,
}

fn validate_leaf(
    modules: &ProgramModuleTable,
    declarations: &ResolvedModuleDeclarationTable,
    functions: &ResolvedFunctionDeclarationTable,
    diagnostics: &mut Diagnostics,
    signature: LeafSignature,
) {
    let Some(module) = canonical_module(modules, signature.module) else {
        return;
    };
    let name = format!("_{}", signature.name);
    // Minimal replacement-library fixtures may omit the newer family leaves.
    let Some(entry) = declarations.get(module).and_then(|d| d.get(&name)) else {
        return;
    };
    let declaration = match entry.declaration {
        ResolvedTopLevelId::Function(id) => functions.get(id),
        _ => None,
    };
    let Some(declaration) = declaration else {
        diagnostics.push(
            Diagnostic::error(
                INVALID_INTRINSIC_DECLARATION,
                "expected a scalar family intrinsic function",
            )
            .with_primary_label(entry.name_span, "reserved intrinsic name"),
        );
        return;
    };
    let valid = declaration.linkage
        == (ResolvedFunctionLinkage::Intrinsic {
            intrinsic: signature.intrinsic,
        })
        && declaration.visibility == ResolvedVisibility::Private
        && declaration.return_type.kind == signature.result
        && declaration.parameters.len() == signature.arity
        && declaration.parameters.iter().all(|p| {
            p.binding_mode == ResolvedParameterBindingMode::Value
                && p.type_syntax.kind == ResolvedTypeKind::F64
        });
    if !valid {
        diagnostics.push(
            Diagnostic::error(
                INVALID_INTRINSIC_DECLARATION,
                "invalid scalar family intrinsic signature",
            )
            .with_primary_label(
                declaration.span,
                "expected private by-value f64 operands and the canonical result type",
            ),
        );
    }
}
