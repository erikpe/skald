//! Exact binary64 rounding from exponent/fraction bits, with no integer conversion.

use super::*;
use crate::{
    hir::HirExpression,
    intrinsic::MathRounding as Op,
    mir::{
        MirComparisonPredicate as Predicate, MirIntegerBitwiseOperation as Bit, MirPrimitiveCast,
        MirPrimitiveType, MirShiftDirection, MirShiftOperation,
    },
    source::Span,
};

const SIGN: u64 = 0x8000_0000_0000_0000;
const ABS: u64 = SIGN - 1;
const ONE: u64 = 0x3ff0_0000_0000_0000;
const HALF: u64 = 0x3fe0_0000_0000_0000;
const INTEGRAL_LIMIT: u64 = 0x4330_0000_0000_0000; // 2^52
const INFINITY: u64 = 0x7ff0_0000_0000_0000;

impl BodyLowerer<'_> {
    pub(super) fn lower_math_rounding(
        &mut self,
        expression: &HirExpression,
        op: Op,
        operand: &HirExpression,
    ) -> ValueId {
        let span = expression.span;
        let value = self
            .lower_expression(operand)
            .expect("f64 rounding operand");
        let bits = self.scalar_cast(
            value,
            MirPrimitiveCast::bit_reinterpretation(MirPrimitiveType::F64, MirPrimitiveType::U64),
            span,
        );
        // Checked shifts change blocks. Secure every value needed afterwards;
        // the surrounding expression also treats this node as a control effect.
        let (original, _) = self.spill_scalar(bits, MirType::U64, span);
        let count = self.bits_constant(52, span);
        let exponent = self.rounding_shift(bits, count, MirShiftDirection::Right, span);
        let exponent = self.bits_mask(exponent, 0x7ff, span);
        let count = self.rounding_fraction_count(exponent, span);
        let one = self.bits_constant(1, span);
        let unit = self.rounding_shift(one, count, MirShiftDirection::Left, span);
        let bits = self.rounding_load(original, span);
        let magnitude = self.bits_mask(bits, ABS, span);
        let sign = self.bits_mask(bits, SIGN, span);
        let zero = self.bits_constant(0, span);
        let one = self.bits_constant(1, span);
        let mask = self.scalar_binary(MirBinaryOperation::SubtractU64, unit, one, span);
        let discarded = self.bits_binary(Bit::And, bits, mask, span);
        let all = self.bits_constant(u64::MAX, span);
        let keep = self.bits_binary(Bit::Xor, mask, all, span);
        let truncated = self.bits_binary(Bit::And, bits, keep, span);
        let direction = if matches!(op, Op::Floor | Op::Ceil) {
            let sign_bit = self.bits_constant(SIGN, span);
            Some(self.bits_compare(
                if op == Op::Floor {
                    Predicate::GreaterEqual
                } else {
                    Predicate::LessThan
                },
                bits,
                sign_bit,
                span,
            ))
        } else {
            None
        };
        let middle = match op {
            Op::Trunc | Op::Fract => truncated,
            _ => {
                let increment = match op {
                    Op::Floor | Op::Ceil => {
                        let nonzero = self.bits_compare(Predicate::NotEqual, discarded, zero, span);
                        self.rounding_boolean(
                            Bit::And,
                            nonzero,
                            direction.expect("directed rounding"),
                            span,
                        )
                    }
                    Op::RoundTiesAway | Op::RoundTiesEven => {
                        // discarded < unit <= 2^63, so doubling is exact in
                        // u64 for every encoding, even outside the middle domain.
                        let twice = self.scalar_binary(
                            MirBinaryOperation::AddU64,
                            discarded,
                            discarded,
                            span,
                        );
                        if op == Op::RoundTiesAway {
                            self.bits_compare(Predicate::GreaterEqual, twice, unit, span)
                        } else {
                            let above =
                                self.bits_compare(Predicate::GreaterThan, twice, unit, span);
                            let tie = self.bits_compare(Predicate::Equal, twice, unit, span);
                            // The retained integer's low bit chooses which half tie
                            // advances. This also handles a carry into the exponent.
                            let low_bit = self.bits_binary(Bit::And, truncated, unit, span);
                            let odd = self.bits_compare(Predicate::NotEqual, low_bit, zero, span);
                            let tie_up = self.rounding_boolean(Bit::And, tie, odd, span);
                            self.rounding_boolean(Bit::Or, above, tie_up, span)
                        }
                    }
                    _ => unreachable!("truncation already handled"),
                };
                let increment = self.bits_select(increment, unit, zero, span);
                self.scalar_binary(MirBinaryOperation::AddU64, truncated, increment, span)
            }
        };
        // The general fraction-mask algorithm applies only for 1 <= |x| < 2^52.
        // Smaller magnitudes choose signed zero/one; larger encodings are already
        // integral or nonfinite and return unchanged. All intermediate shifts are
        // nevertheless valid for *every* encoding, not just this middle domain.
        let small_up = match op {
            Op::Trunc | Op::Fract => None,
            Op::Floor | Op::Ceil => {
                let nonzero = self.bits_compare(Predicate::NotEqual, magnitude, zero, span);
                Some(self.rounding_boolean(
                    Bit::And,
                    nonzero,
                    direction.expect("directed rounding"),
                    span,
                ))
            }
            Op::RoundTiesEven | Op::RoundTiesAway => {
                let half = self.bits_constant(HALF, span);
                Some(self.bits_compare(
                    if op == Op::RoundTiesEven {
                        Predicate::GreaterThan
                    } else {
                        Predicate::GreaterEqual
                    },
                    magnitude,
                    half,
                    span,
                ))
            }
        };
        let small = if let Some(up) = small_up {
            let one = self.bits_constant(ONE, span);
            let signed_one = self.bits_binary(Bit::Or, sign, one, span);
            self.bits_select(up, signed_one, sign, span)
        } else {
            sign
        };
        let one = self.bits_constant(ONE, span);
        let below_one = self.bits_compare(Predicate::LessThan, magnitude, one, span);
        let rounded = self.bits_select(below_one, small, middle, span);
        let limit = self.bits_constant(INTEGRAL_LIMIT, span);
        let integral = self.bits_compare(Predicate::GreaterEqual, magnitude, limit, span);
        let rounded = self.bits_select(integral, bits, rounded, span);
        let result = if op == Op::Fract {
            self.rounding_fraction(bits, magnitude, sign, rounded, span)
        } else {
            rounded
        };
        self.scalar_cast(
            result,
            MirPrimitiveCast::bit_reinterpretation(MirPrimitiveType::U64, MirPrimitiveType::F64),
            span,
        )
    }

    fn rounding_load(&mut self, storage: StorageId, span: Span) -> ValueId {
        self.assign(
            MirRvalueKind::Load(MirPlace::base(storage)),
            MirType::U64,
            span,
        )
    }

    fn rounding_fraction_count(&mut self, exponent: ValueId, span: Span) -> ValueId {
        let bias = self.bits_constant(1023 + 52, span);
        let count = self.scalar_binary(MirBinaryOperation::SubtractU64, bias, exponent, span);
        // In the middle domain 52 - (exponent - 1023) is 1..52.
        // Elsewhere the candidate is ignored. Masking keeps every count 0..63,
        // so the existing checked shift has no possible range failure.
        self.bits_mask(count, 63, span)
    }

    fn rounding_shift(
        &mut self,
        left: ValueId,
        count: ValueId,
        direction: MirShiftDirection,
        span: Span,
    ) -> ValueId {
        let (left, _) = self.spill_scalar(left, MirType::U64, span);
        let (count, _) = self.spill_scalar(count, MirType::U64, span);
        self.lower_secured_shift(
            MirShiftOperation {
                direction,
                left: MirIntegerType::U64,
            },
            left,
            count,
            span,
            span,
            span,
        )
    }

    fn rounding_boolean(&mut self, operation: Bit, a: ValueId, b: ValueId, span: Span) -> ValueId {
        let cast = MirPrimitiveCast::new(MirPrimitiveType::Bool, MirPrimitiveType::U64);
        let a = self.scalar_cast(a, cast, span);
        let b = self.scalar_cast(b, cast, span);
        let result = self.bits_binary(operation, a, b, span);
        self.scalar_cast(
            result,
            MirPrimitiveCast::new(MirPrimitiveType::U64, MirPrimitiveType::Bool),
            span,
        )
    }

    fn rounding_fraction(
        &mut self,
        bits: ValueId,
        magnitude: ValueId,
        sign: ValueId,
        truncated: ValueId,
        span: Span,
    ) -> ValueId {
        let infinity = self.bits_constant(INFINITY, span);
        let finite = self.bits_compare(Predicate::LessThan, magnitude, infinity, span);
        // Avoid Inf-Inf and arithmetic on NaNs. Finite x-trunc(x) is exact;
        // restore the input sign explicitly when exact cancellation gives +0.
        let zero = self.bits_constant(0, span);
        let x = self.bits_select(finite, bits, zero, span);
        let truncated = self.bits_select(finite, truncated, zero, span);
        let cast =
            MirPrimitiveCast::bit_reinterpretation(MirPrimitiveType::U64, MirPrimitiveType::F64);
        let x = self.scalar_cast(x, cast, span);
        let truncated = self.scalar_cast(truncated, cast, span);
        let fraction = self.scalar_binary(MirBinaryOperation::SubtractF64, x, truncated, span);
        let fraction = self.scalar_cast(
            fraction,
            MirPrimitiveCast::bit_reinterpretation(MirPrimitiveType::F64, MirPrimitiveType::U64),
            span,
        );
        let fraction = self.bits_binary(Bit::Or, fraction, sign, span);
        let nan = self.bits_constant(0x7ff8_0000_0000_0000, span);
        self.bits_select(finite, fraction, nan, span)
    }
}
