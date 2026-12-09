use super::{context::Lowerer, LowerError};
use crate::{
    backend::{
        lir::{
            BinaryOperation, BlockHandle, Constant, LifetimeMarker, ObjectHandle, Operation,
            UnaryOperation, ValueHandle,
        },
        plan::{ArtifactId, LirCallableId, PlanError, RuntimeService, ScalarType},
    },
    mir::{
        BlockId, MirBinaryOperation, MirInstruction, MirIntegerBitwiseOperation, MirRvalueKind,
        MirUnaryOperation,
    },
};

pub(super) type ScalarOperation<'p> = Operation<ValueHandle<'p>, ObjectHandle<'p>, BlockHandle<'p>>;

impl<'plan> Lowerer<'plan, '_> {
    pub(super) fn instruction(
        &mut self,
        block: BlockId,
        instruction: &MirInstruction,
    ) -> Result<(), LowerError> {
        match instruction {
            MirInstruction::StorageLive(live) => {
                self.lifetime(block, live.storage, LifetimeMarker::Start)?
            }
            MirInstruction::StorageDead(dead) => {
                self.lifetime(block, dead.storage, LifetimeMarker::End)?
            }
            MirInstruction::Store(store) => {
                let address = self.place_address(block, &store.destination)?;
                let representation = self.place_representation(&store.destination)?;
                self.builder.append(
                    self.active_blocks[block.index()],
                    Operation::Store {
                        address,
                        value: self.values[store.value.index()],
                        representation,
                    },
                )?;
            }
            MirInstruction::EndFullExpression(end) => self.end_full_expression(block, end)?,
            MirInstruction::Cleanup(cleanup) => self.cleanup(block, cleanup)?,
            MirInstruction::Assign(assign) => {
                if self
                    .guards
                    .get(&block)
                    .is_some_and(|guard| guard.value == assign.result)
                {
                    return Ok(()); // The secured load is defined by the predecessor check.
                }
                if let MirRvalueKind::TypeTest { source, target } = &assign.rvalue.kind {
                    self.type_test(block, assign.result, source, *target)?;
                    return Ok(());
                }
                if let MirRvalueKind::OptionalPresence { source, kind } = &assign.rvalue.kind {
                    let operation = self.optional_presence(block, source, *kind)?;
                    self.builder.append_into(
                        self.active_blocks[block.index()],
                        operation,
                        &[self.values[assign.result.index()]],
                    )?;
                    return Ok(());
                }
                if let MirRvalueKind::OptionalBoxPresence {
                    owner,
                    target,
                    layer,
                    kind,
                } = &assign.rvalue.kind
                {
                    let operation =
                        self.optional_box_presence(block, *owner, *target, *layer, *kind)?;
                    self.builder.append_into(
                        self.active_blocks[block.index()],
                        operation,
                        &[self.values[assign.result.index()]],
                    )?;
                    return Ok(());
                }
                if let MirRvalueKind::ArrayLength { source, .. } = &assign.rvalue.kind {
                    self.array_length(block, assign.result, source)?;
                    return Ok(());
                }
                let operation = self.rvalue(block, &assign.rvalue.kind)?;
                self.builder.append_into(
                    self.active_blocks[block.index()],
                    operation,
                    &[self.values[assign.result.index()]],
                )?;
            }
            MirInstruction::Call(call) => self.call(block, call)?,
            MirInstruction::Initialize(initialize) => self.initialize(block, initialize)?,
            MirInstruction::CopyConstruct(copy) => self.copy_construct(block, copy)?,
            MirInstruction::CopyAssign(copy) => self.copy_assign(block, copy)?,
            MirInstruction::BindCheckedView(binding) => self.bind_checked_view(block, binding)?,
            MirInstruction::EndCheckedView(_) => {}
            MirInstruction::SharedAllocate(allocation) => {
                self.shared_allocate(block, allocation)?
            }
            MirInstruction::SharedInitialize(initialize) => {
                self.shared_initialize(block, initialize)?
            }
            MirInstruction::SharedPublish(publish) => self.shared_publish(block, publish)?,
            MirInstruction::SharedStatic(static_owner) => {
                self.shared_static(block, static_owner)?
            }
            MirInstruction::StringInitialize(initialize) => {
                self.string_initialize(block, initialize)?
            }
            MirInstruction::SharedAdopt(adopt) => self.shared_adopt(block, adopt)?,
            MirInstruction::SharedCopy(copy) => self.shared_copy(block, copy)?,
            MirInstruction::SharedFieldCopy(copy) => self.shared_field_copy(block, copy)?,
            MirInstruction::SharedCast(cast) => self.shared_cast(block, cast)?,
            MirInstruction::SharedMove(transfer) => self.shared_move(block, transfer)?,
            MirInstruction::SharedRelease(release) => self.shared_release(block, release)?,
            MirInstruction::SharedFieldInitialize(initialize) => {
                self.shared_field_initialize(block, initialize)?
            }
            MirInstruction::SharedFieldReplace(replace) => {
                self.shared_field_replace(block, replace)?
            }
            MirInstruction::OptionalInitialize(initialize) => {
                self.optional_initialize(block, initialize)?
            }
            MirInstruction::OptionalAssign(assign) => self.optional_assign(block, assign)?,
            MirInstruction::OptionalSharedInitialize(initialize) => {
                self.optional_shared_initialize(block, initialize)?
            }
            MirInstruction::OptionalSharedAssign(assign) => {
                self.optional_shared_assign(block, assign)?
            }
            MirInstruction::OptionalSharedCleanup(cleanup) => {
                self.optional_shared_cleanup(block, cleanup)?
            }
            MirInstruction::AggregateOptionalInitialize(initialize) => {
                self.aggregate_optional_initialize(block, initialize)?
            }
            MirInstruction::AggregateOptionalAssign(assign) => {
                self.aggregate_optional_assign(block, assign)?
            }
            MirInstruction::AggregateOptionalPublish(publish) => {
                self.aggregate_optional_publish(block, publish)?
            }
            MirInstruction::AggregateOptionalCleanup(cleanup) => {
                self.aggregate_optional_cleanup(block, cleanup)?
            }
            MirInstruction::ClassOptionalInitialize(initialize) => {
                self.class_optional_initialize(block, initialize)?
            }
            MirInstruction::ClassOptionalAssign(assign) => {
                self.class_optional_assign(block, assign)?
            }
            MirInstruction::ClassOptionalPublish(publish) => {
                self.class_optional_publish(block, publish)?
            }
            MirInstruction::ClassOptionalCleanup(cleanup) => {
                self.class_optional_cleanup(block, cleanup)?
            }
            MirInstruction::EndOptionalView(end) => self.end_optional_view(block, end)?,
            MirInstruction::EndOptionalBoxView(end) => self.end_optional_box_view(block, end)?,
            MirInstruction::Array(instruction) => self.array_instruction(block, instruction)?,
            MirInstruction::Io(instruction) => self.io_instruction(block, instruction)?,
        }
        Ok(())
    }
    fn rvalue(
        &mut self,
        block: BlockId,
        kind: &MirRvalueKind,
    ) -> Result<ScalarOperation<'plan>, LowerError> {
        Ok(match kind {
            MirRvalueKind::ConstantI64(value) => Operation::Constant(Constant::I64(*value)),
            MirRvalueKind::ConstantU64(value) => Operation::Constant(Constant::U64(*value)),
            MirRvalueKind::ConstantU8(value) => Operation::Constant(Constant::U8(*value)),
            MirRvalueKind::ConstantBool(value) => Operation::Constant(Constant::Bool(*value)),
            MirRvalueKind::ConstantF64Bits(bits) => Operation::Constant(Constant::F64(*bits)),
            MirRvalueKind::CallableAddress(address) => Operation::SymbolAddress {
                symbol: ArtifactId::Callable(LirCallableId::Source(address.target)),
                ty: ScalarType::CodeAddress(
                    self.planned
                        .function_type(address.function_type)
                        .ok_or(PlanError::UnknownDeclaration)?,
                ),
            },
            MirRvalueKind::Load(place) => Operation::Load {
                address: self.place_address(block, place)?,
                representation: self.place_representation(place)?,
            },
            MirRvalueKind::PathCondition(condition) => Operation::Load {
                address: self.address(block, condition.activation)?,
                representation: self.representation(condition.activation)?,
            },
            MirRvalueKind::Unary { operation, operand } => match operation {
                MirUnaryOperation::AsinF64 => {
                    self.math_call(RuntimeService::MathAsin, &[*operand])?
                }
                MirUnaryOperation::AcosF64 => {
                    self.math_call(RuntimeService::MathAcos, &[*operand])?
                }
                MirUnaryOperation::SinhF64 => {
                    self.math_call(RuntimeService::MathSinh, &[*operand])?
                }
                MirUnaryOperation::CoshF64 => {
                    self.math_call(RuntimeService::MathCosh, &[*operand])?
                }
                MirUnaryOperation::TanhF64 => {
                    self.math_call(RuntimeService::MathTanh, &[*operand])?
                }
                MirUnaryOperation::AsinhF64 => {
                    self.math_call(RuntimeService::MathAsinh, &[*operand])?
                }
                MirUnaryOperation::AcoshF64 => {
                    self.math_call(RuntimeService::MathAcosh, &[*operand])?
                }
                MirUnaryOperation::AtanhF64 => {
                    self.math_call(RuntimeService::MathAtanh, &[*operand])?
                }
                MirUnaryOperation::AtanF64 => {
                    self.math_call(RuntimeService::MathAtan, &[*operand])?
                }

                MirUnaryOperation::SinF64 => {
                    self.math_call(RuntimeService::MathSin, &[*operand])?
                }
                MirUnaryOperation::CosF64 => {
                    self.math_call(RuntimeService::MathCos, &[*operand])?
                }
                MirUnaryOperation::TanF64 => {
                    self.math_call(RuntimeService::MathTan, &[*operand])?
                }

                MirUnaryOperation::ErfF64 => {
                    self.math_call(RuntimeService::MathErf, &[*operand])?
                }
                MirUnaryOperation::ErfcF64 => {
                    self.math_call(RuntimeService::MathErfc, &[*operand])?
                }
                MirUnaryOperation::CbrtF64 => {
                    self.math_call(RuntimeService::MathCbrt, &[*operand])?
                }
                MirUnaryOperation::ExpF64 => {
                    self.math_call(RuntimeService::MathExp, &[*operand])?
                }
                MirUnaryOperation::Exp2F64 => {
                    self.math_call(RuntimeService::MathExp2, &[*operand])?
                }
                MirUnaryOperation::ExpM1F64 => {
                    self.math_call(RuntimeService::MathExpM1, &[*operand])?
                }
                MirUnaryOperation::LnF64 => self.math_call(RuntimeService::MathLn, &[*operand])?,
                MirUnaryOperation::Log2F64 => {
                    self.math_call(RuntimeService::MathLog2, &[*operand])?
                }
                MirUnaryOperation::Log10F64 => {
                    self.math_call(RuntimeService::MathLog10, &[*operand])?
                }
                MirUnaryOperation::Ln1pF64 => {
                    self.math_call(RuntimeService::MathLn1p, &[*operand])?
                }
                _ => Operation::Unary {
                    operation: unary(*operation)?,
                    value: self.values[operand.index()],
                },
            },
            MirRvalueKind::Binary {
                operation,
                left,
                right,
            } => match operation {
                MirBinaryOperation::Atan2F64 => {
                    self.math_call(RuntimeService::MathAtan2, &[*left, *right])?
                }
                MirBinaryOperation::HypotF64 => {
                    self.math_call(RuntimeService::MathHypot, &[*left, *right])?
                }
                MirBinaryOperation::PowF64 => {
                    self.math_call(RuntimeService::MathPow, &[*left, *right])?
                }
                MirBinaryOperation::RemTruncF64 => {
                    self.math_call(RuntimeService::MathRemTrunc, &[*left, *right])?
                }
                MirBinaryOperation::RemainderNearestF64 => {
                    self.math_call(RuntimeService::MathRemainderNearest, &[*left, *right])?
                }
                _ => Operation::Binary {
                    operation: binary(*operation)?,
                    left: self.values[left.index()],
                    right: self.values[right.index()],
                },
            },
            MirRvalueKind::ScalePow2 { value, exponent } => {
                self.math_call(RuntimeService::MathScalePow2, &[*value, *exponent])?
            }
            MirRvalueKind::FusedMultiplyAdd { operands } => {
                self.math_call(RuntimeService::MathFma, operands)?
            }
            MirRvalueKind::PrimitiveComparison {
                operation,
                left,
                right,
            } => Operation::Compare {
                predicate: operation.predicate,
                left: self.values[left.index()],
                right: self.values[right.index()],
            },
            MirRvalueKind::IntegerDivision { .. }
            | MirRvalueKind::Shift { .. }
            | MirRvalueKind::PrimitiveCast { .. }
            | MirRvalueKind::CheckedF64ToInteger { .. } => {
                return self.guarded_operation(block, kind)
            }
            _ => return Err(PlanError::InvalidDomain.into()),
        })
    }
}

fn unary(operation: MirUnaryOperation) -> Result<UnaryOperation, LowerError> {
    Ok(match operation {
        MirUnaryOperation::NegateI64 | MirUnaryOperation::NegateF64 => UnaryOperation::Negate,
        MirUnaryOperation::LogicalNotBool => UnaryOperation::LogicalNot,
        MirUnaryOperation::SqrtF64 => UnaryOperation::SquareRoot,
        MirUnaryOperation::BitwiseComplement(_) => UnaryOperation::Complement,
        MirUnaryOperation::AsinF64
        | MirUnaryOperation::AcosF64
        | MirUnaryOperation::AtanF64
        | MirUnaryOperation::SinhF64
        | MirUnaryOperation::CoshF64
        | MirUnaryOperation::TanhF64
        | MirUnaryOperation::AsinhF64
        | MirUnaryOperation::AcoshF64
        | MirUnaryOperation::AtanhF64
        | MirUnaryOperation::SinF64
        | MirUnaryOperation::CosF64
        | MirUnaryOperation::TanF64
        | MirUnaryOperation::CbrtF64
        | MirUnaryOperation::ErfF64
        | MirUnaryOperation::ErfcF64
        | MirUnaryOperation::ExpF64
        | MirUnaryOperation::Exp2F64
        | MirUnaryOperation::ExpM1F64
        | MirUnaryOperation::LnF64
        | MirUnaryOperation::Log2F64
        | MirUnaryOperation::Log10F64
        | MirUnaryOperation::Ln1pF64 => return Err(PlanError::InvalidDomain.into()),
    })
}
fn binary(operation: MirBinaryOperation) -> Result<BinaryOperation, LowerError> {
    Ok(match operation {
        MirBinaryOperation::AddI64
        | MirBinaryOperation::AddU64
        | MirBinaryOperation::AddU8
        | MirBinaryOperation::AddF64 => BinaryOperation::Add,
        MirBinaryOperation::SubtractI64
        | MirBinaryOperation::SubtractU64
        | MirBinaryOperation::SubtractU8
        | MirBinaryOperation::SubtractF64 => BinaryOperation::Subtract,
        MirBinaryOperation::MultiplyI64
        | MirBinaryOperation::MultiplyU64
        | MirBinaryOperation::MultiplyU8
        | MirBinaryOperation::MultiplyF64 => BinaryOperation::Multiply,
        MirBinaryOperation::DivideF64 => BinaryOperation::FloatDivide,
        MirBinaryOperation::Atan2F64
        | MirBinaryOperation::HypotF64
        | MirBinaryOperation::PowF64
        | MirBinaryOperation::RemTruncF64
        | MirBinaryOperation::RemainderNearestF64 => return Err(PlanError::InvalidDomain.into()),
        MirBinaryOperation::IntegerBitwise { operation, .. } => match operation {
            MirIntegerBitwiseOperation::And => BinaryOperation::And,
            MirIntegerBitwiseOperation::Or => BinaryOperation::Or,
            MirIntegerBitwiseOperation::Xor => BinaryOperation::Xor,
        },
    })
}
