//! Construct typed unary math operations and exact bit normalization.

use super::*;
use crate::{
    hir::{
        HirBinaryOperation, HirCallArgument, HirIntegerBitwiseOperation, HirIntegerType,
        HirPrimitiveCast, HirPrimitiveType,
    },
    resolve::{ResolvedDirectCallExpr, ResolvedFunctionDeclaration},
};

impl CallableChecker<'_, '_> {
    pub(super) fn check_math_abs_intrinsic_call(
        &mut self,
        call: &ResolvedDirectCallExpr,
        target: &ResolvedFunctionDeclaration,
    ) -> Option<HirExpression> {
        let value = self.check_math_unary_operand(call, target)?;

        // The operand occurs once. No floating comparison/arithmetic may touch
        // signaling NaNs; both casts preserve bits, and the mask clears only sign.
        let bits = reinterpret(value, HirPrimitiveType::F64, HirPrimitiveType::U64);
        let masked = HirExpression {
            kind: HirExpressionKind::Binary {
                operation: HirBinaryOperation::IntegerBitwise {
                    operation: HirIntegerBitwiseOperation::And,
                    operand: HirIntegerType::U64,
                },
                left: Box::new(bits),
                right: Box::new(HirExpression {
                    kind: HirExpressionKind::U64(0x7fff_ffff_ffff_ffff),
                    ty: Type::U64,
                    span: call.span,
                }),
            },
            ty: Type::U64,
            span: call.span,
        };
        Some(reinterpret(
            masked,
            HirPrimitiveType::U64,
            HirPrimitiveType::F64,
        ))
    }

    pub(super) fn check_math_sqrt_intrinsic_call(
        &mut self,
        call: &ResolvedDirectCallExpr,
        target: &ResolvedFunctionDeclaration,
    ) -> Option<HirExpression> {
        let operand = self.check_math_unary_operand(call, target)?;
        Some(HirExpression {
            kind: HirExpressionKind::Unary {
                operation: crate::hir::HirUnaryOperation::SqrtF64,
                operand: Box::new(operand),
            },
            ty: Type::F64,
            span: call.span,
        })
    }

    fn check_math_unary_operand(
        &mut self,
        call: &ResolvedDirectCallExpr,
        target: &ResolvedFunctionDeclaration,
    ) -> Option<HirExpression> {
        let arguments = self.check_arguments(
            &call.arguments,
            &target.parameters,
            call.callee_span,
            if matches!(
                target.linkage,
                crate::resolve::ResolvedFunctionLinkage::Intrinsic { .. }
            ) {
                "math intrinsic"
            } else {
                "function"
            },
            Some(&target.name),
            Some(target.name_span),
        )?;
        let mut arguments = arguments.into_iter();
        let Some(HirCallArgument::Value(value)) = arguments.next() else {
            unreachable!("validated unary math leaf requires one value argument");
        };
        debug_assert!(arguments.next().is_none());

        Some(value)
    }
}

fn reinterpret(
    value: HirExpression,
    source: HirPrimitiveType,
    target: HirPrimitiveType,
) -> HirExpression {
    let span = value.span;
    let operation = HirPrimitiveCast::bit_reinterpretation(source, target);
    HirExpression {
        kind: HirExpressionKind::PrimitiveCast {
            operation,
            operand: Box::new(value),
        },
        ty: operation.result_type(),
        span,
    }
}
