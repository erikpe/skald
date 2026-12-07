//! Exact representation operations lower to checked integer MIR, never libm.

use super::*;
use crate::{
    hir::HirExpression,
    intrinsic::F64Representation as Op,
    mir::{
        MirComparisonOperand, MirComparisonPredicate as Predicate,
        MirIntegerBitwiseOperation as Bit, MirPrimitiveCast, MirPrimitiveComparison,
        MirPrimitiveType,
    },
    source::Span,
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
        let bits = self.repr_cast(
            first,
            MirPrimitiveCast::bit_reinterpretation(MirPrimitiveType::F64, MirPrimitiveType::U64),
            span,
        );
        if let Some(second) = second {
            let other = self.repr_cast(
                second,
                MirPrimitiveCast::bit_reinterpretation(
                    MirPrimitiveType::F64,
                    MirPrimitiveType::U64,
                ),
                span,
            );
            let a = self.repr_order_key(bits, span);
            let b = self.repr_order_key(other, span);
            let less = self.repr_compare(Predicate::LessThan, a, b, span);
            let greater = self.repr_compare(Predicate::GreaterThan, a, b, span);
            let less = self.repr_cast(
                less,
                MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::I64),
                span,
            );
            let greater = self.repr_cast(
                greater,
                MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::I64),
                span,
            );
            return self.repr_binary(MirBinaryOperation::SubtractI64, greater, less, span);
        }
        // Classification and adjacency use integer bits throughout, including
        // for signaling NaNs. Never introduce a floating comparison here.
        if matches!(op, Op::IsSignNegative | Op::IsSignPositive) {
            let sign = self.repr_constant(0x8000_0000_0000_0000, span);
            let predicate = if op == Op::IsSignNegative {
                Predicate::GreaterEqual
            } else {
                Predicate::LessThan
            };
            return self.repr_compare(predicate, bits, sign, span);
        }
        let magnitude = self.repr_mask(bits, 0x7fff_ffff_ffff_ffff, span);
        if matches!(op, Op::NextUp | Op::NextDown) {
            let zero = self.repr_constant(0, span);
            let one = self.repr_constant(1, span);
            let sign = self.repr_mask(bits, 0x8000_0000_0000_0000, span);
            let negative = self.repr_compare(Predicate::NotEqual, sign, zero, span);
            let negative = self.repr_cast(
                negative,
                MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::U64),
                span,
            );
            // Positive encodings increase numerically with their bits;
            // negative encodings run in the opposite direction. Unsigned
            // subtraction produces a wrapping +1/-1 step without branches.
            let twice = self.repr_binary(MirBinaryOperation::AddU64, negative, negative, span);
            let (a, b) = if op == Op::NextUp {
                (one, twice)
            } else {
                (twice, one)
            };
            let step = self.repr_binary(MirBinaryOperation::SubtractU64, a, b, span);
            let candidate = self.repr_binary(MirBinaryOperation::AddU64, bits, step, span);
            let is_zero = self.repr_compare(Predicate::Equal, magnitude, zero, span);
            let replacement = self.repr_constant(
                if op == Op::NextUp {
                    1
                } else {
                    0x8000_0000_0000_0001
                },
                span,
            );
            let candidate = self.repr_select(is_zero, replacement, candidate, span);
            let infinity = self.repr_constant(0x7ff0_0000_0000_0000, span);
            let nan = self.repr_compare(Predicate::GreaterThan, magnitude, infinity, span);
            let endpoint = self.repr_constant(
                if op == Op::NextUp {
                    0x7ff0_0000_0000_0000
                } else {
                    0xfff0_0000_0000_0000
                },
                span,
            );
            let fixed = self.repr_compare(Predicate::Equal, bits, endpoint, span);
            let candidate = self.repr_select(fixed, bits, candidate, span);
            let result = self.repr_select(nan, bits, candidate, span);
            return self.repr_cast(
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
                    self.repr_mask(bits, 0x7ff0_0000_0000_0000, span)
                } else {
                    magnitude
                };
                let one = self.repr_constant(1, span);
                let value = self.repr_binary(MirBinaryOperation::SubtractU64, value, one, span);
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
        let limit = self.repr_constant(threshold, span);
        self.repr_compare(predicate, value, limit, span)
    }

    fn repr_constant(&mut self, value: u64, span: Span) -> ValueId {
        self.assign(MirRvalueKind::ConstantU64(value), MirType::U64, span)
    }

    fn repr_cast(&mut self, value: ValueId, operation: MirPrimitiveCast, span: Span) -> ValueId {
        self.assign(
            MirRvalueKind::PrimitiveCast {
                operation,
                operand: value,
            },
            operation.result_type(),
            span,
        )
    }

    fn repr_binary(
        &mut self,
        operation: MirBinaryOperation,
        left: ValueId,
        right: ValueId,
        span: Span,
    ) -> ValueId {
        self.assign(
            MirRvalueKind::Binary {
                operation,
                left,
                right,
            },
            operation.result_type(),
            span,
        )
    }

    fn repr_bits(&mut self, operation: Bit, a: ValueId, b: ValueId, span: Span) -> ValueId {
        self.repr_binary(
            MirBinaryOperation::IntegerBitwise {
                operation,
                operand: MirIntegerType::U64,
            },
            a,
            b,
            span,
        )
    }

    fn repr_mask(&mut self, value: ValueId, mask: u64, span: Span) -> ValueId {
        let mask = self.repr_constant(mask, span);
        self.repr_bits(Bit::And, value, mask, span)
    }

    fn repr_compare(
        &mut self,
        predicate: Predicate,
        left: ValueId,
        right: ValueId,
        span: Span,
    ) -> ValueId {
        let operation = MirPrimitiveComparison {
            predicate,
            operand: MirComparisonOperand::Integer(MirIntegerType::U64),
        };
        self.assign(
            MirRvalueKind::PrimitiveComparison {
                operation,
                left,
                right,
            },
            MirType::Bool,
            span,
        )
    }

    // Integer selection preserves every payload bit in both alternatives.
    fn repr_select(
        &mut self,
        condition: ValueId,
        yes: ValueId,
        no: ValueId,
        span: Span,
    ) -> ValueId {
        let flag = self.repr_cast(
            condition,
            MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::U64),
            span,
        );
        let zero = self.repr_constant(0, span);
        let mask = self.repr_binary(MirBinaryOperation::SubtractU64, zero, flag, span);
        let inverse = self.repr_constant(u64::MAX, span);
        let inverse = self.repr_bits(Bit::Xor, mask, inverse, span);
        let yes = self.repr_bits(Bit::And, yes, mask, span);
        let no = self.repr_bits(Bit::And, no, inverse, span);
        self.repr_bits(Bit::Or, yes, no, span)
    }

    fn repr_order_key(&mut self, bits: ValueId, span: Span) -> ValueId {
        let sign = self.repr_constant(0x8000_0000_0000_0000, span);
        let negative = self.repr_compare(Predicate::GreaterEqual, bits, sign, span);
        let all = self.repr_constant(u64::MAX, span);
        let inverse = self.repr_bits(Bit::Xor, bits, all, span);
        let positive = self.repr_bits(Bit::Xor, bits, sign, span);
        self.repr_select(negative, inverse, positive, span)
    }
}
