//! Canonical scalar intrinsic-family signature validation.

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
                parameters: if op.arity() == 1 {
                    &[ResolvedTypeKind::F64]
                } else {
                    &[ResolvedTypeKind::F64, ResolvedTypeKind::F64]
                },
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
                parameters: if op.arity() == 1 {
                    &[ResolvedTypeKind::F64]
                } else {
                    &[ResolvedTypeKind::F64, ResolvedTypeKind::F64]
                },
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
                parameters: &[ResolvedTypeKind::F64, ResolvedTypeKind::F64],
                result: ResolvedTypeKind::F64,
            },
        );
    }
    for op in crate::intrinsic::MathExpLog::ALL {
        validate_leaf(
            modules,
            declarations,
            functions,
            diagnostics,
            LeafSignature {
                module: CanonicalModule::Math,
                name: op.name(),
                intrinsic: Intrinsic::MathExpLog(op),
                parameters: &[ResolvedTypeKind::F64],
                result: ResolvedTypeKind::F64,
            },
        );
    }
    for op in crate::intrinsic::MathHyperbolic::ALL {
        validate_leaf(
            modules,
            declarations,
            functions,
            diagnostics,
            LeafSignature {
                module: CanonicalModule::Math,
                name: op.name(),
                intrinsic: Intrinsic::MathHyperbolic(op),
                parameters: &[ResolvedTypeKind::F64],
                result: ResolvedTypeKind::F64,
            },
        );
    }
    for (name, intrinsic, parameters) in [
        ("cbrt", Intrinsic::MathCbrt, &[ResolvedTypeKind::F64][..]),
        (
            "hypot",
            Intrinsic::MathHypot,
            &[ResolvedTypeKind::F64, ResolvedTypeKind::F64][..],
        ),
        (
            "pow",
            Intrinsic::MathPow,
            &[ResolvedTypeKind::F64, ResolvedTypeKind::F64][..],
        ),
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
                parameters,
                result: ResolvedTypeKind::F64,
            },
        );
    }
    for (name, intrinsic) in [
        ("sin", Intrinsic::MathSin),
        ("erf", Intrinsic::MathErf),
        ("erfc", Intrinsic::MathErfc),
        ("cos", Intrinsic::MathCos),
        ("tan", Intrinsic::MathTan),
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
                parameters: &[ResolvedTypeKind::F64],
                result: ResolvedTypeKind::F64,
            },
        );
    }
    for (name, intrinsic, parameters) in [
        ("asin", Intrinsic::MathAsin, &[ResolvedTypeKind::F64][..]),
        ("acos", Intrinsic::MathAcos, &[ResolvedTypeKind::F64][..]),
        ("atan", Intrinsic::MathAtan, &[ResolvedTypeKind::F64][..]),
        (
            "atan2",
            Intrinsic::MathAtan2,
            &[ResolvedTypeKind::F64, ResolvedTypeKind::F64][..],
        ),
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
                parameters,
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
                parameters: &[ResolvedTypeKind::F64],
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
            parameters: &[ResolvedTypeKind::F64],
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
            name: "scale_pow2",
            intrinsic: Intrinsic::MathScalePow2,
            parameters: &[ResolvedTypeKind::F64, ResolvedTypeKind::I64],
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
            parameters: &[
                ResolvedTypeKind::F64,
                ResolvedTypeKind::F64,
                ResolvedTypeKind::F64,
            ],
            result: ResolvedTypeKind::F64,
        },
    );
}

struct LeafSignature {
    module: CanonicalModule,
    name: &'static str,
    intrinsic: Intrinsic,
    parameters: &'static [ResolvedTypeKind],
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
        && declaration.parameters.len() == signature.parameters.len()
        && declaration
            .parameters
            .iter()
            .zip(signature.parameters)
            .all(|(p, expected)| {
                p.binding_mode == ResolvedParameterBindingMode::Value
                    && p.type_syntax.kind == *expected
            });
    if !valid {
        diagnostics.push(
            Diagnostic::error(
                INVALID_INTRINSIC_DECLARATION,
                "invalid scalar family intrinsic signature",
            )
            .with_primary_label(
                declaration.span,
                "expected private by-value operands and the canonical parameter/result types",
            ),
        );
    }
}
