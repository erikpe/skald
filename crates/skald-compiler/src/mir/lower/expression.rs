//! Exhaustive scalar-expression dispatch and primitive operations.

use super::*;
use crate::hir::{
    HirBinaryOperation, HirComparisonOperand, HirExpression, HirExpressionKind,
    HirIntegerBitwiseOperation, HirIntegerType, HirPrimitiveComparison, HirUnaryOperation,
};

impl BodyLowerer<'_> {
    pub(super) fn lower_expression(&mut self, expression: &HirExpression) -> Option<ValueId> {
        match &expression.kind {
            HirExpressionKind::FunctionReference(reference) => Some(self.assign(
                MirRvalueKind::CallableAddress(MirCallableAddress {
                    target: reference.target,
                    function_type: reference.function_type,
                }),
                MirType::Function(reference.function_type),
                expression.span,
            )),
            HirExpressionKind::IndirectCall(call) => self.lower_indirect_call(expression, call),
            HirExpressionKind::Binding(binding) => Some(self.assign(
                MirRvalueKind::Load(self.lower_binding_place(*binding)),
                self.lower_type(expression.ty),
                expression.span,
            )),
            HirExpressionKind::I64(value) => Some(self.assign(
                MirRvalueKind::ConstantI64(*value),
                self.lower_type(expression.ty),
                expression.span,
            )),
            HirExpressionKind::U64(value) => Some(self.assign(
                MirRvalueKind::ConstantU64(*value),
                self.lower_type(expression.ty),
                expression.span,
            )),
            HirExpressionKind::U8(value) => Some(self.assign(
                MirRvalueKind::ConstantU8(*value),
                self.lower_type(expression.ty),
                expression.span,
            )),
            HirExpressionKind::F64Bits(bits) => Some(self.assign(
                MirRvalueKind::ConstantF64Bits(*bits),
                self.lower_type(expression.ty),
                expression.span,
            )),
            HirExpressionKind::Boolean(value) => Some(self.assign(
                MirRvalueKind::ConstantBool(*value),
                self.lower_type(expression.ty),
                expression.span,
            )),
            HirExpressionKind::Unary { operation, operand } => {
                self.lower_unary(expression, *operation, operand)
            }
            HirExpressionKind::Binary {
                operation,
                left,
                right,
            } => self.lower_binary(expression, *operation, left, right),
            HirExpressionKind::CheckedShift(shift) => {
                Some(self.lower_checked_shift(expression, shift))
            }
            HirExpressionKind::CheckedIntegerDivision(division) => {
                Some(self.lower_checked_integer_division(expression, division))
            }
            HirExpressionKind::Logical(logical) => Some(self.lower_logical(expression, logical)),
            HirExpressionKind::PrimitiveComparison {
                operation,
                left,
                right,
            } => self.lower_primitive_comparison(expression, *operation, left, right),
            HirExpressionKind::PrimitiveCast { operation, operand } => {
                self.lower_primitive_cast(expression, *operation, operand)
            }
            HirExpressionKind::ScalePow2 { value, exponent } => {
                let (value, exponent) =
                    self.lower_binary_operands(value, exponent, MirType::F64, expression);
                Some(self.assign(
                    MirRvalueKind::ScalePow2 { value, exponent },
                    MirType::F64,
                    expression.span,
                ))
            }
            HirExpressionKind::FusedMultiplyAdd { operands } => {
                Some(self.lower_fma(expression, operands))
            }
            HirExpressionKind::MathRounding { operation, operand } => {
                Some(self.lower_math_rounding(expression, *operation, operand))
            }
            HirExpressionKind::MathSelection {
                operation,
                operands,
            } => Some(self.lower_math_selection(expression, *operation, operands)),
            HirExpressionKind::F64Representation {
                operation,
                operands,
            } => Some(self.lower_representation(expression, *operation, operands)),
            HirExpressionKind::Io(operation) => Some(self.lower_io(operation, expression.span)),
            HirExpressionKind::DirectCall {
                function,
                arguments,
            } => self.lower_direct_call(expression, *function, arguments),
            HirExpressionKind::StaticCall { method, arguments } => {
                self.lower_static_call(expression, *method, arguments)
            }
            HirExpressionKind::Grouped(inner) => self.lower_expression(inner),
            HirExpressionKind::FieldRead(place) => {
                let optional_mark = self.optional_view_mark();
                let place = self.lower_field_place(place);
                let result = self.assign(
                    MirRvalueKind::Load(place),
                    self.lower_type(expression.ty),
                    expression.span,
                );
                self.end_optional_views_from(optional_mark, expression.span);
                Some(result)
            }
            HirExpressionKind::StaticRead(place) => Some(self.assign(
                MirRvalueKind::Load(MirPlace::static_field(place.field)),
                self.lower_type(expression.ty),
                expression.span,
            )),
            HirExpressionKind::MethodCall {
                receiver,
                target,
                arguments,
            } => self.lower_method_call(expression, receiver, *target, arguments),
            HirExpressionKind::InterfaceCall {
                receiver,
                target,
                arguments,
            } => self.lower_interface_call(expression, receiver, *target, arguments),
            HirExpressionKind::TypeTest(test) => Some(self.lower_type_test(expression, test)),
            HirExpressionKind::PresenceTest { source, kind } => {
                Some(self.lower_presence_test(expression, source, *kind))
            }
            HirExpressionKind::OptionalBoxPresence(presence) => {
                Some(self.lower_optional_box_presence(expression, presence))
            }
            HirExpressionKind::Unwrap(source) => {
                Some(self.lower_optional_unwrap(expression, source))
            }
            HirExpressionKind::NestedOptionalUnwrap(_)
            | HirExpressionKind::OptionalArrayUnwrap(_) => None,
            HirExpressionKind::ArrayLength(length) => Some(self.lower_array_length(length)),
            HirExpressionKind::ArrayElement(element)
                if matches!(
                    expression.ty,
                    crate::hir::Type::I64
                        | crate::hir::Type::U64
                        | crate::hir::Type::U8
                        | crate::hir::Type::F64
                        | crate::hir::Type::Bool
                ) =>
            {
                let place = self.lower_array_element_place(element);
                Some(self.assign(
                    MirRvalueKind::Load(place),
                    self.lower_type(expression.ty),
                    expression.span,
                ))
            }
            HirExpressionKind::ArrayConstruction(_)
            | HirExpressionKind::ArrayElement(_)
            | HirExpressionKind::ArraySlice(_) => None,
        }
    }

    fn lower_unary(
        &mut self,
        expression: &HirExpression,
        operation: HirUnaryOperation,
        operand: &HirExpression,
    ) -> Option<ValueId> {
        let operand = self
            .lower_expression(operand)
            .expect("typed unary operand must produce a value");
        Some(self.assign(
            MirRvalueKind::Unary {
                operation: match operation {
                    HirUnaryOperation::NegateI64 => MirUnaryOperation::NegateI64,
                    HirUnaryOperation::NegateF64 => MirUnaryOperation::NegateF64,
                    HirUnaryOperation::AsinF64 => MirUnaryOperation::AsinF64,
                    HirUnaryOperation::AcosF64 => MirUnaryOperation::AcosF64,
                    HirUnaryOperation::AtanF64 => MirUnaryOperation::AtanF64,
                    HirUnaryOperation::SinhF64 => MirUnaryOperation::SinhF64,
                    HirUnaryOperation::CoshF64 => MirUnaryOperation::CoshF64,
                    HirUnaryOperation::TanhF64 => MirUnaryOperation::TanhF64,
                    HirUnaryOperation::AsinhF64 => MirUnaryOperation::AsinhF64,
                    HirUnaryOperation::AcoshF64 => MirUnaryOperation::AcoshF64,
                    HirUnaryOperation::AtanhF64 => MirUnaryOperation::AtanhF64,
                    HirUnaryOperation::SinF64 => MirUnaryOperation::SinF64,
                    HirUnaryOperation::CosF64 => MirUnaryOperation::CosF64,
                    HirUnaryOperation::TanF64 => MirUnaryOperation::TanF64,
                    HirUnaryOperation::ErfF64 => MirUnaryOperation::ErfF64,
                    HirUnaryOperation::ErfcF64 => MirUnaryOperation::ErfcF64,
                    HirUnaryOperation::CbrtF64 => MirUnaryOperation::CbrtF64,
                    HirUnaryOperation::SqrtF64 => MirUnaryOperation::SqrtF64,
                    HirUnaryOperation::ExpF64 => MirUnaryOperation::ExpF64,
                    HirUnaryOperation::Exp2F64 => MirUnaryOperation::Exp2F64,
                    HirUnaryOperation::ExpM1F64 => MirUnaryOperation::ExpM1F64,
                    HirUnaryOperation::LnF64 => MirUnaryOperation::LnF64,
                    HirUnaryOperation::Log2F64 => MirUnaryOperation::Log2F64,
                    HirUnaryOperation::Log10F64 => MirUnaryOperation::Log10F64,
                    HirUnaryOperation::Ln1pF64 => MirUnaryOperation::Ln1pF64,

                    HirUnaryOperation::LogicalNotBool => MirUnaryOperation::LogicalNotBool,
                    HirUnaryOperation::BitwiseComplement(integer) => {
                        MirUnaryOperation::BitwiseComplement(lower_integer_type(integer))
                    }
                },
                operand,
            },
            self.lower_type(expression.ty),
            expression.span,
        ))
    }

    fn lower_binary(
        &mut self,
        expression: &HirExpression,
        operation: HirBinaryOperation,
        left: &HirExpression,
        right: &HirExpression,
    ) -> Option<ValueId> {
        let (left, right) = self.lower_binary_operands(
            left,
            right,
            self.lower_type(operation.operand_type()),
            expression,
        );
        Some(self.assign(
            MirRvalueKind::Binary {
                operation: match operation {
                    HirBinaryOperation::AddI64 => MirBinaryOperation::AddI64,
                    HirBinaryOperation::SubtractI64 => MirBinaryOperation::SubtractI64,
                    HirBinaryOperation::MultiplyI64 => MirBinaryOperation::MultiplyI64,
                    HirBinaryOperation::AddU64 => MirBinaryOperation::AddU64,
                    HirBinaryOperation::SubtractU64 => MirBinaryOperation::SubtractU64,
                    HirBinaryOperation::MultiplyU64 => MirBinaryOperation::MultiplyU64,
                    HirBinaryOperation::AddU8 => MirBinaryOperation::AddU8,
                    HirBinaryOperation::SubtractU8 => MirBinaryOperation::SubtractU8,
                    HirBinaryOperation::MultiplyU8 => MirBinaryOperation::MultiplyU8,
                    HirBinaryOperation::AddF64 => MirBinaryOperation::AddF64,
                    HirBinaryOperation::SubtractF64 => MirBinaryOperation::SubtractF64,
                    HirBinaryOperation::MultiplyF64 => MirBinaryOperation::MultiplyF64,
                    HirBinaryOperation::Atan2F64 => MirBinaryOperation::Atan2F64,
                    HirBinaryOperation::HypotF64 => MirBinaryOperation::HypotF64,
                    HirBinaryOperation::PowF64 => MirBinaryOperation::PowF64,
                    HirBinaryOperation::DivideF64 => MirBinaryOperation::DivideF64,
                    HirBinaryOperation::RemTruncF64 => MirBinaryOperation::RemTruncF64,
                    HirBinaryOperation::RemainderNearestF64 => {
                        MirBinaryOperation::RemainderNearestF64
                    }
                    HirBinaryOperation::IntegerBitwise { operation, operand } => {
                        MirBinaryOperation::IntegerBitwise {
                            operation: match operation {
                                HirIntegerBitwiseOperation::And => MirIntegerBitwiseOperation::And,
                                HirIntegerBitwiseOperation::Or => MirIntegerBitwiseOperation::Or,
                                HirIntegerBitwiseOperation::Xor => MirIntegerBitwiseOperation::Xor,
                            },
                            operand: lower_integer_type(operand),
                        }
                    }
                },
                left,
                right,
            },
            self.lower_type(expression.ty),
            expression.span,
        ))
    }

    fn lower_primitive_comparison(
        &mut self,
        expression: &HirExpression,
        operation: HirPrimitiveComparison,
        left: &HirExpression,
        right: &HirExpression,
    ) -> Option<ValueId> {
        let operation = MirPrimitiveComparison {
            predicate: operation.predicate,
            operand: match operation.operand {
                HirComparisonOperand::Integer(integer) => {
                    MirComparisonOperand::Integer(lower_integer_type(integer))
                }
                HirComparisonOperand::F64 => MirComparisonOperand::F64,
                HirComparisonOperand::Bool => MirComparisonOperand::Bool,
            },
        };
        let (left, right) =
            self.lower_binary_operands(left, right, operation.operand_type(), expression);
        Some(self.assign(
            MirRvalueKind::PrimitiveComparison {
                operation,
                left,
                right,
            },
            operation.result_type(),
            expression.span,
        ))
    }

    pub(super) fn lower_binary_operands(
        &mut self,
        left: &HirExpression,
        right: &HirExpression,
        left_type: MirType,
        expression: &HirExpression,
    ) -> (ValueId, ValueId) {
        // This order is semantic: left is fully lowered before right.
        let left = self
            .lower_expression(left)
            .expect("typed binary operand must produce a value");
        let preserved_left = super::control_effect::expression_contains_control_effect(right)
            .then(|| self.preserve_scalar(left, left_type, expression.span));
        let right = self
            .lower_expression(right)
            .expect("typed binary operand must produce a value");
        let left = preserved_left
            .map(|(storage, ty)| {
                self.assign(MirRvalueKind::Load(storage.into()), ty, expression.span)
            })
            .unwrap_or(left);
        (left, right)
    }

    /// Secures a block-local scalar across control-flow-producing evaluation.
    ///
    /// A checked result already has a compiler-owned carrier whose lifetime
    /// spans the full expression. Reusing it avoids a redundant unclassified
    /// preservation spill while retaining the original value snapshot.
    fn preserve_scalar(
        &mut self,
        value: ValueId,
        ty: MirType,
        span: crate::source::Span,
    ) -> (StorageId, MirType) {
        self.scalar_result_homes
            .get(&value)
            .copied()
            .filter(|storage| self.storage[storage.index()].ty == ty)
            .map(|storage| (storage, ty))
            .unwrap_or_else(|| self.spill_scalar(value, ty, span))
    }

    pub(super) fn load_checked_scalar_result(
        &mut self,
        storage: StorageId,
        ty: MirType,
        span: crate::source::Span,
    ) -> ValueId {
        let value = self.assign(MirRvalueKind::Load(MirPlace::base(storage)), ty, span);
        self.scalar_result_homes.insert(value, storage);
        value
    }

    pub(super) fn spill_scalar(
        &mut self,
        value: ValueId,
        ty: MirType,
        span: crate::source::Span,
    ) -> (StorageId, MirType) {
        debug_assert!(ty.is_scalar_value());
        let storage = self.new_scalar_spill_storage("spill", ty, span);
        self.emit(MirInstruction::Store(MirStore {
            destination: storage.into(),
            value,
            authorization: None,
            final_authorization: None,
            span,
        }));
        (storage, ty)
    }

    pub(super) fn new_scalar_spill_storage(
        &mut self,
        name: &str,
        ty: MirType,
        span: crate::source::Span,
    ) -> StorageId {
        debug_assert!(ty.is_scalar_value());
        let storage = StorageId::new(self.input.callable, self.storage.len());
        self.storage.push(MirStorage {
            id: storage,
            source: None,
            name: format!("{name}{}", storage.index()),
            kind: MirStorageKind::ScalarSpill,
            ty,
            span,
        });
        self.track_full_expression_storage(storage, span);
        storage
    }

    pub(super) fn assign(
        &mut self,
        kind: MirRvalueKind,
        ty: MirType,
        span: crate::source::Span,
    ) -> ValueId {
        let result = self.new_value(ty, span);
        self.emit(MirInstruction::Assign(MirAssignment {
            result,
            rvalue: MirRvalue { kind, ty },
            span,
        }));
        result
    }
}

pub(super) const fn lower_integer_type(ty: HirIntegerType) -> MirIntegerType {
    match ty {
        HirIntegerType::I64 => MirIntegerType::I64,
        HirIntegerType::U64 => MirIntegerType::U64,
        HirIntegerType::U8 => MirIntegerType::U8,
    }
}
