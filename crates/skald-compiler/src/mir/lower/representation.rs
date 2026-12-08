//! Exact representation operations lower to checked integer MIR, never libm.

use super::*;
use crate::{
    hir::HirExpression,
    intrinsic::F64Representation as Op,
    mir::{MirComparisonPredicate as Predicate, MirPrimitiveCast, MirPrimitiveType},
};

impl BodyLowerer<'_> {
    pub(super) fn lower_representation(
        &mut self,
        expression: &HirExpression,
        op: Op,
        operands: &[HirExpression],
    ) -> ValueId {
        assert_eq!(operands.len(), op.arity(), "typed representation arity");
        let span = expression.span;
        let (first, second) = if op == Op::TotalCmp {
            let (a, b) =
                self.lower_binary_operands(&operands[0], &operands[1], MirType::F64, expression);
            (a, Some(b))
        } else {
            (
                self.lower_expression(&operands[0]).expect("f64 operand"),
                None,
            )
        };
        let bits = self.scalar_cast(
            first,
            MirPrimitiveCast::bit_reinterpretation(MirPrimitiveType::F64, MirPrimitiveType::U64),
            span,
        );
        if let Some(second) = second {
            let other = self.scalar_cast(
                second,
                MirPrimitiveCast::bit_reinterpretation(
                    MirPrimitiveType::F64,
                    MirPrimitiveType::U64,
                ),
                span,
            );
            let a = self.bits_order_key(bits, span);
            let b = self.bits_order_key(other, span);
            let less = self.bits_compare(Predicate::LessThan, a, b, span);
            let greater = self.bits_compare(Predicate::GreaterThan, a, b, span);
            let less = self.scalar_cast(
                less,
                MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::I64),
                span,
            );
            let greater = self.scalar_cast(
                greater,
                MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::I64),
                span,
            );
            return self.scalar_binary(MirBinaryOperation::SubtractI64, greater, less, span);
        }
        // Classification and adjacency use integer bits throughout, including
        // for signaling NaNs. Never introduce a floating comparison here.
        if matches!(op, Op::IsSignNegative | Op::IsSignPositive) {
            let sign = self.bits_constant(0x8000_0000_0000_0000, span);
            let predicate = if op == Op::IsSignNegative {
                Predicate::GreaterEqual
            } else {
                Predicate::LessThan
            };
            return self.bits_compare(predicate, bits, sign, span);
        }
        let magnitude = self.bits_mask(bits, 0x7fff_ffff_ffff_ffff, span);
        if matches!(op, Op::NextUp | Op::NextDown) {
            let zero = self.bits_constant(0, span);
            let one = self.bits_constant(1, span);
            let sign = self.bits_mask(bits, 0x8000_0000_0000_0000, span);
            let negative = self.bits_compare(Predicate::NotEqual, sign, zero, span);
            let negative = self.scalar_cast(
                negative,
                MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::U64),
                span,
            );
            // Positive encodings increase numerically with their bits;
            // negative encodings run in the opposite direction. Unsigned
            // subtraction produces a wrapping +1/-1 step without branches.
            let twice = self.scalar_binary(MirBinaryOperation::AddU64, negative, negative, span);
            let (a, b) = if op == Op::NextUp {
                (one, twice)
            } else {
                (twice, one)
            };
            let step = self.scalar_binary(MirBinaryOperation::SubtractU64, a, b, span);
            let candidate = self.scalar_binary(MirBinaryOperation::AddU64, bits, step, span);
            let is_zero = self.bits_compare(Predicate::Equal, magnitude, zero, span);
            let replacement = self.bits_constant(
                if op == Op::NextUp {
                    1
                } else {
                    0x8000_0000_0000_0001
                },
                span,
            );
            let candidate = self.bits_select(is_zero, replacement, candidate, span);
            let infinity = self.bits_constant(0x7ff0_0000_0000_0000, span);
            let nan = self.bits_compare(Predicate::GreaterThan, magnitude, infinity, span);
            let endpoint = self.bits_constant(
                if op == Op::NextUp {
                    0x7ff0_0000_0000_0000
                } else {
                    0xfff0_0000_0000_0000
                },
                span,
            );
            let fixed = self.bits_compare(Predicate::Equal, bits, endpoint, span);
            let candidate = self.bits_select(fixed, bits, candidate, span);
            let result = self.bits_select(nan, bits, candidate, span);
            return self.scalar_cast(
                result,
                MirPrimitiveCast::bit_reinterpretation(
                    MirPrimitiveType::U64,
                    MirPrimitiveType::F64,
                ),
                span,
            );
        }
        let (value, threshold, predicate) = match op {
            Op::IsNan => (magnitude, 0x7ff0_0000_0000_0000, Predicate::GreaterThan),
            Op::IsInfinite => (magnitude, 0x7ff0_0000_0000_0000, Predicate::Equal),
            Op::IsFinite => (magnitude, 0x7ff0_0000_0000_0000, Predicate::LessThan),
            Op::IsZero => (magnitude, 0, Predicate::Equal),
            Op::IsNormal | Op::IsSubnormal => {
                // Subtracting one excludes zero by unsigned wraparound. The
                // upper bound excludes all nonfinite (or normal) encodings.
                let value = if op == Op::IsNormal {
                    self.bits_mask(bits, 0x7ff0_0000_0000_0000, span)
                } else {
                    magnitude
                };
                let one = self.bits_constant(1, span);
                let value = self.scalar_binary(MirBinaryOperation::SubtractU64, value, one, span);
                (
                    value,
                    if op == Op::IsNormal {
                        0x7fe0_0000_0000_0000
                    } else {
                        0x000f_ffff_ffff_ffff
                    },
                    Predicate::LessThan,
                )
            }
            _ => unreachable!("sign, navigation and ordering already lowered"),
        };
        let limit = self.bits_constant(threshold, span);
        self.bits_compare(predicate, value, limit, span)
    }
}
