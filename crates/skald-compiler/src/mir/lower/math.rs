//! Pure ternary numerical operations with left-to-right argument snapshots.
use super::*;

impl BodyLowerer<'_> {
    pub(super) fn lower_fma(
        &mut self,
        expression: &HirExpression,
        operands: &[HirExpression; 3],
    ) -> ValueId {
        let (a, b) =
            self.lower_binary_operands(&operands[0], &operands[1], MirType::F64, expression);
        let saved =
            super::control_effect::expression_contains_control_effect(&operands[2]).then(|| {
                (
                    self.spill_scalar(a, MirType::F64, operands[0].span).0,
                    self.spill_scalar(b, MirType::F64, operands[1].span).0,
                )
            });
        let c = self.lower_expression(&operands[2]).expect("f64 addend");
        let (a, b) = saved
            .map(|(a, b)| {
                (
                    self.assign(
                        MirRvalueKind::Load(a.into()),
                        MirType::F64,
                        operands[0].span,
                    ),
                    self.assign(
                        MirRvalueKind::Load(b.into()),
                        MirType::F64,
                        operands[1].span,
                    ),
                )
            })
            .unwrap_or((a, b));
        self.assign(
            MirRvalueKind::FusedMultiplyAdd {
                operands: [a, b, c],
            },
            MirType::F64,
            expression.span,
        )
    }
}
