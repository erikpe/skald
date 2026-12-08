//! Shared checked primitive builders for binary64 bit algorithms.

use super::*;
use crate::{
    mir::{
        MirComparisonOperand, MirComparisonPredicate as Predicate,
        MirIntegerBitwiseOperation as Bit, MirPrimitiveCast, MirPrimitiveComparison,
        MirPrimitiveType,
    },
    source::Span,
};

impl BodyLowerer<'_> {
    pub(super) fn bits_constant(&mut self, value: u64, span: Span) -> ValueId {
        self.assign(MirRvalueKind::ConstantU64(value), MirType::U64, span)
    }

    pub(super) fn scalar_cast(
        &mut self,
        value: ValueId,
        operation: MirPrimitiveCast,
        span: Span,
    ) -> ValueId {
        self.assign(
            MirRvalueKind::PrimitiveCast {
                operation,
                operand: value,
            },
            operation.result_type(),
            span,
        )
    }

    pub(super) fn scalar_binary(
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

    pub(super) fn bits_binary(
        &mut self,
        operation: Bit,
        a: ValueId,
        b: ValueId,
        span: Span,
    ) -> ValueId {
        self.scalar_binary(
            MirBinaryOperation::IntegerBitwise {
                operation,
                operand: MirIntegerType::U64,
            },
            a,
            b,
            span,
        )
    }

    pub(super) fn bits_mask(&mut self, value: ValueId, mask: u64, span: Span) -> ValueId {
        let mask = self.bits_constant(mask, span);
        self.bits_binary(Bit::And, value, mask, span)
    }

    pub(super) fn bits_compare(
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
    pub(super) fn bits_select(
        &mut self,
        condition: ValueId,
        yes: ValueId,
        no: ValueId,
        span: Span,
    ) -> ValueId {
        let flag = self.scalar_cast(
            condition,
            MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::U64),
            span,
        );
        let zero = self.bits_constant(0, span);
        let mask = self.scalar_binary(MirBinaryOperation::SubtractU64, zero, flag, span);
        let inverse = self.bits_constant(u64::MAX, span);
        let inverse = self.bits_binary(Bit::Xor, mask, inverse, span);
        let yes = self.bits_binary(Bit::And, yes, mask, span);
        let no = self.bits_binary(Bit::And, no, inverse, span);
        self.bits_binary(Bit::Or, yes, no, span)
    }

    // XOR with all bits for negatives, or only SIGN for nonnegatives:
    // equivalent to ~bits / bits ^ SIGN without selecting two full words.
    pub(super) fn bits_order_key(&mut self, bits: ValueId, span: Span) -> ValueId {
        let sign = self.bits_constant(0x8000_0000_0000_0000, span);
        let negative = self.bits_compare(Predicate::GreaterEqual, bits, sign, span);
        let flag = self.scalar_cast(
            negative,
            MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::U64),
            span,
        );
        let zero = self.bits_constant(0, span);
        let mask = self.scalar_binary(MirBinaryOperation::SubtractU64, zero, flag, span);
        let mask = self.bits_binary(Bit::Or, mask, sign, span);
        self.bits_binary(Bit::Xor, bits, mask, span)
    }
}
