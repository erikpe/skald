//! Pure sign/selection policies expressed with exact checked integer operations.

use super::*;
use crate::{
    hir::HirExpression,
    intrinsic::MathSelection as Op,
    mir::{
        MirComparisonPredicate as Predicate, MirIntegerBitwiseOperation as Bit, MirPrimitiveCast,
        MirPrimitiveType,
    },
};

impl BodyLowerer<'_> {
    pub(super) fn lower_math_selection(
        &mut self,
        expression: &HirExpression,
        op: Op,
        operands: &[HirExpression],
    ) -> ValueId {
        assert_eq!(operands.len(), op.arity(), "typed selection arity");
        let span = expression.span;
        let (first, second) = if op == Op::Signum {
            (
                self.lower_expression(&operands[0]).expect("f64 operand"),
                None,
            )
        } else {
            let (a, b) =
                self.lower_binary_operands(&operands[0], &operands[1], MirType::F64, expression);
            (a, Some(b))
        };
        let cast =
            MirPrimitiveCast::bit_reinterpretation(MirPrimitiveType::F64, MirPrimitiveType::U64);
        let a = self.scalar_cast(first, cast, span);
        let magnitude = self.bits_mask(a, 0x7fff_ffff_ffff_ffff, span);
        let result = if op == Op::Signum {
            let sign = self.bits_mask(a, 0x8000_0000_0000_0000, span);
            let one = self.bits_constant(0x3ff0_0000_0000_0000, span);
            let signed_one = self.bits_binary(Bit::Or, sign, one, span);
            let zero = self.bits_constant(0, span);
            let is_zero = self.bits_compare(Predicate::Equal, magnitude, zero, span);
            let result = self.bits_select(is_zero, a, signed_one, span);
            let infinity = self.bits_constant(0x7ff0_0000_0000_0000, span);
            let nan = self.bits_compare(Predicate::GreaterThan, magnitude, infinity, span);
            self.bits_select(nan, a, result, span)
        } else {
            let b = self.scalar_cast(second.expect("binary operand"), cast, span);
            if op == Op::Copysign {
                let sign = self.bits_mask(b, 0x8000_0000_0000_0000, span);
                self.bits_binary(Bit::Or, magnitude, sign, span)
            } else {
                // The representation order agrees with numerical order on every
                // non-NaN and also gives the required -0/+0 tie policy. NaNs are
                // handled explicitly afterwards; no hardware min/max NaN policy
                // or floating-environment behavior enters this algorithm.
                let key_a = self.bits_order_key(a, span);
                let key_b = self.bits_order_key(b, span);
                let predicate = match op {
                    Op::Min | Op::MinNumber => Predicate::LessThan,
                    Op::Max | Op::MaxNumber => Predicate::GreaterThan,
                    _ => unreachable!("sign operations already handled"),
                };
                let choose_a = self.bits_compare(predicate, key_a, key_b, span);
                let selected = self.bits_select(choose_a, a, b, span);
                let magnitude_b = self.bits_mask(b, 0x7fff_ffff_ffff_ffff, span);
                let infinity = self.bits_constant(0x7ff0_0000_0000_0000, span);
                let nan_a = self.bits_compare(Predicate::GreaterThan, magnitude, infinity, span);
                let nan_b = self.bits_compare(Predicate::GreaterThan, magnitude_b, infinity, span);
                let (on_a_nan, on_b_nan) = match op {
                    Op::Min | Op::Max => (a, b),
                    Op::MinNumber | Op::MaxNumber => (b, a),
                    _ => unreachable!("sign operations already handled"),
                };
                let selected = self.bits_select(nan_b, on_b_nan, selected, span);
                self.bits_select(nan_a, on_a_nan, selected, span)
            }
        };
        self.scalar_cast(
            result,
            MirPrimitiveCast::bit_reinterpretation(MirPrimitiveType::U64, MirPrimitiveType::F64),
            span,
        )
    }
}
