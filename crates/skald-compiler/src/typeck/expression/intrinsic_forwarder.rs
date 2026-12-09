//! Conservative certification of canonical primitive intrinsic forwarders.
//!
//! This is structural lowering, not an optimization pass. Certification uses the
//! current immutable resolved program; no cache or persistent certificate is
//! published. Consumers reuse ordinary argument checking and typed lowering.

use crate::{
    identity::{BindingId, FunctionId},
    intrinsic::Intrinsic,
    resolve::{
        ResolvedExpression, ResolvedFunctionLinkage, ResolvedParameterBindingMode, ResolvedProgram,
        ResolvedStatement, ResolvedTypeKind, ResolvedVisibility,
    },
};

pub(super) fn certified_intrinsic(
    program: &ResolvedProgram,
    wrapper: FunctionId,
) -> Option<Intrinsic> {
    let wrapper = program.declarations.get(wrapper)?;
    if wrapper.visibility != ResolvedVisibility::Public
        || !matches!(wrapper.linkage, ResolvedFunctionLinkage::Internal)
    {
        return None;
    }
    let (module, expected) = match wrapper.name.as_str() {
        "abs" => ("std::math", Intrinsic::MathAbs),
        "sqrt" => ("std::math", Intrinsic::MathSqrt),
        "rem_trunc" => ("std::math", Intrinsic::MathRemTrunc),
        "remainder_nearest" => ("std::math", Intrinsic::MathRemainderNearest),
        "scale_pow2" => ("std::math", Intrinsic::MathScalePow2),
        "asin" => ("std::math", Intrinsic::MathAsin),
        "acos" => ("std::math", Intrinsic::MathAcos),
        "atan" => ("std::math", Intrinsic::MathAtan),
        "atan2" => ("std::math", Intrinsic::MathAtan2),
        "sin" => ("std::math", Intrinsic::MathSin),
        "erf" => ("std::math", Intrinsic::MathErf),
        "erfc" => ("std::math", Intrinsic::MathErfc),
        "cos" => ("std::math", Intrinsic::MathCos),
        "tan" => ("std::math", Intrinsic::MathTan),
        "cbrt" => ("std::math", Intrinsic::MathCbrt),
        "hypot" => ("std::math", Intrinsic::MathHypot),
        "pow" => ("std::math", Intrinsic::MathPow),
        "fma" => ("std::math", Intrinsic::MathFma),
        "to_bits" => ("std::f64", Intrinsic::F64ToBits),
        "from_bits" => ("std::f64", Intrinsic::F64FromBits),
        name => {
            if let Some(op) = crate::intrinsic::MathExpLog::ALL
                .into_iter()
                .find(|op| op.name() == name)
            {
                ("std::math", Intrinsic::MathExpLog(op))
            } else if let Some(op) = crate::intrinsic::MathHyperbolic::ALL
                .into_iter()
                .find(|op| op.name() == name)
            {
                ("std::math", Intrinsic::MathHyperbolic(op))
            } else if let Some(op) = crate::intrinsic::MathSelection::ALL
                .into_iter()
                .find(|op| op.name() == name)
            {
                ("std::math", Intrinsic::MathSelection(op))
            } else if let Some(op) = crate::intrinsic::MathRounding::ALL
                .into_iter()
                .find(|op| op.name() == name)
            {
                ("std::math", Intrinsic::MathRounding(op))
            } else {
                let op = crate::intrinsic::F64Representation::ALL
                    .into_iter()
                    .find(|op| op.name() == name)?;
                ("std::f64", Intrinsic::F64Representation(op))
            }
        }
    };
    if program
        .modules
        .get(wrapper.module)?
        .module_path()
        .to_string()
        != module
    {
        return None;
    }
    let definition = program.definitions.get(wrapper.id)?;
    if !definition.locals.is_empty() {
        return None;
    }
    let [ResolvedStatement::Return(result)] = definition.body.statements.as_slice() else {
        return None;
    };
    let Some(ResolvedExpression::DirectCall(call)) = &result.value else {
        return None;
    };
    let leaf = program.declarations.get(call.function)?;
    if leaf.module != wrapper.module
        || leaf.linkage
            != (ResolvedFunctionLinkage::Intrinsic {
                intrinsic: expected,
            })
        || leaf.return_type.kind != wrapper.return_type.kind
        || leaf.parameters.len() != wrapper.parameters.len()
        || call.arguments.len() != wrapper.parameters.len()
    {
        return None;
    }
    for ((parameter, target), argument) in wrapper
        .parameters
        .iter()
        .zip(&leaf.parameters)
        .zip(&call.arguments)
    {
        if parameter.binding_mode != ResolvedParameterBindingMode::Value
            || target.binding_mode != ResolvedParameterBindingMode::Value
            || parameter.type_syntax.kind != target.type_syntax.kind
            || !matches!(
                parameter.type_syntax.kind,
                ResolvedTypeKind::F64 | ResolvedTypeKind::U64 | ResolvedTypeKind::I64
            )
            || !matches!(argument, ResolvedExpression::Binding(binding) if binding.binding == BindingId::Parameter(parameter.id))
        {
            return None;
        }
    }
    Some(expected)
}

#[cfg(test)]
mod tests;
