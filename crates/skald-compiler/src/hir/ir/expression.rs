//! Typed scalar expressions, calls, and their arguments.

use crate::{
    identity::{
        BindingId, CallableId, CopyConstructorId, FunctionId, FunctionTypeId, InterfaceId,
        InterfaceRequirementId, MethodId, VirtualFamilyId, VirtualSlotId,
    },
    source::Span,
};

pub use crate::primitive_comparison::PrimitiveComparisonPredicate as HirComparisonPredicate;

use super::{
    object::{
        HirCheckedObjectView, HirFieldPlace, HirMethodReceiver, HirObjectPlace, HirObjectSource,
        HirObjectView, HirSelectedCopyOperation, HirViewTarget,
    },
    HirOptionalOperand, HirOptionalSource, HirPresenceTestKind, HirSharedPlace, HirSharedTransfer,
    Type,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HirExpression {
    pub kind: HirExpressionKind,
    pub ty: Type,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HirExpressionKind {
    Binding(BindingId),
    FunctionReference(HirFunctionReference),
    IndirectCall(Box<HirIndirectCall>),
    I64(i64),
    U64(u64),
    U8(u8),
    /// IEEE-754 binary64 payload, kept as raw bits for deterministic HIR.
    F64Bits(u64),
    Boolean(bool),
    Unary {
        operation: HirUnaryOperation,
        operand: Box<HirExpression>,
    },
    Binary {
        operation: HirBinaryOperation,
        left: Box<HirExpression>,
        right: Box<HirExpression>,
    },
    CheckedIntegerDivision(Box<super::HirCheckedIntegerDivision>),
    CheckedShift(Box<super::HirCheckedShift>),
    /// Structured short-circuit selection, deliberately distinct from eager
    /// scalar binary operations.
    Logical(Box<HirLogicalExpression>),
    PrimitiveComparison {
        operation: HirPrimitiveComparison,
        left: Box<HirExpression>,
        right: Box<HirExpression>,
    },
    PrimitiveCast {
        operation: super::HirPrimitiveCast,
        operand: Box<HirExpression>,
    },
    ScalePow2 {
        value: Box<HirExpression>,
        exponent: Box<HirExpression>,
    },
    FusedMultiplyAdd {
        operands: Box<[HirExpression; 3]>,
    },
    MathRounding {
        operation: crate::intrinsic::MathRounding,
        operand: Box<HirExpression>,
    },
    MathSelection {
        operation: crate::intrinsic::MathSelection,
        operands: Vec<HirExpression>,
    },
    F64Representation {
        operation: crate::intrinsic::F64Representation,
        operands: Vec<HirExpression>,
    },
    Io(Box<super::HirIoOperation>),
    DirectCall {
        function: FunctionId,
        arguments: Vec<HirCallArgument>,
    },
    StaticCall {
        method: MethodId,
        arguments: Vec<HirCallArgument>,
    },
    FieldRead(HirFieldPlace),
    StaticRead(super::HirStaticPlace),
    MethodCall {
        receiver: HirMethodReceiver,
        target: HirMethodCallTarget,
        arguments: Vec<HirCallArgument>,
    },
    InterfaceCall {
        receiver: HirInterfaceReceiver,
        target: HirInterfaceCallTarget,
        arguments: Vec<HirCallArgument>,
    },
    TypeTest(HirTypeTest),
    PresenceTest {
        source: HirOptionalOperand,
        kind: HirPresenceTestKind,
    },
    OptionalBoxPresence(super::HirOptionalBoxPresence),
    Unwrap(HirOptionalOperand),
    NestedOptionalUnwrap(Box<super::HirNestedOptionalUnwrap>),
    OptionalArrayUnwrap(Box<super::HirOptionalArrayUnwrap>),
    Grouped(Box<HirExpression>),
    ArrayConstruction(Box<super::HirArrayConstruction>),
    ArrayLength(Box<super::HirArrayLength>),
    ArrayElement(Box<super::HirArrayElementPlace>),
    ArraySlice(Box<super::HirArraySlice>),
}

/// A capture-free function value with its exact callable target and canonical
/// signature identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HirFunctionReference {
    pub target: CallableId,
    pub function_type: FunctionTypeId,
}

/// One completely checked receiverless call through a capture-free function
/// value. Field order records the semantic callee-before-arguments contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HirIndirectCall {
    pub callee: Box<HirExpression>,
    pub function_type: FunctionTypeId,
    pub arguments: Vec<HirCallArgument>,
    pub result: Type,
    pub span: Span,
}

impl HirIndirectCall {
    pub fn new(
        callee: HirExpression,
        function_type: FunctionTypeId,
        arguments: Vec<HirCallArgument>,
        result: Type,
        span: Span,
    ) -> Self {
        assert_eq!(
            callee.ty,
            Type::Function(function_type),
            "indirect callee must have its declared canonical function type"
        );
        Self {
            callee: Box::new(callee),
            function_type,
            arguments,
            result,
            span,
        }
    }

    pub fn into_expression(self) -> HirExpression {
        let ty = self.result;
        let span = self.span;
        HirExpression {
            kind: HirExpressionKind::IndirectCall(Box::new(self)),
            ty,
            span,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HirLogicalExpression {
    pub operation: HirLogicalOperation,
    pub left: Box<HirExpression>,
    pub right: Box<HirExpression>,
}

impl HirLogicalExpression {
    pub fn new(operation: HirLogicalOperation, left: HirExpression, right: HirExpression) -> Self {
        assert_eq!(
            left.ty,
            Type::Bool,
            "typed logical left operand must have exact type `bool`"
        );
        assert_eq!(
            right.ty,
            Type::Bool,
            "typed logical right operand must have exact type `bool`"
        );
        Self {
            operation,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    pub fn validate(&self, result_type: Type) {
        assert_eq!(
            self.left.ty,
            Type::Bool,
            "typed logical left operand must have exact type `bool`"
        );
        assert_eq!(
            self.right.ty,
            Type::Bool,
            "typed logical right operand must have exact type `bool`"
        );
        assert_eq!(
            result_type,
            Type::Bool,
            "typed logical expression must have exact result type `bool`"
        );
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HirLogicalOperation {
    And,
    Or,
}

impl HirLogicalOperation {
    pub const fn result_type(self) -> Type {
        Type::Bool
    }

    pub const fn fixed_short_result(self) -> bool {
        match self {
            Self::And => false,
            Self::Or => true,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HirInterfaceReceiver {
    View(HirObjectView),
    Checked(Box<HirCheckedObjectView>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HirTypeTest {
    pub source: HirObjectView,
    pub target: HirViewTarget,
    pub kind: HirTypeTestKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HirTypeTestKind {
    StaticSuccess,
    StaticFailure,
    Runtime,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HirInterfaceCallTarget {
    pub interface: InterfaceId,
    pub requirement: InterfaceRequirementId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HirMethodCallTarget {
    Direct(MethodId),
    Virtual {
        family: VirtualFamilyId,
        slot: VirtualSlotId,
        selected: MethodId,
    },
}

impl HirMethodCallTarget {
    pub const fn selected(self) -> MethodId {
        match self {
            Self::Direct(method)
            | Self::Virtual {
                selected: method, ..
            } => method,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HirCallArgument {
    Value(HirExpression),
    Optional {
        source: HirOptionalSource,
        payload: super::HirPrimitiveType,
    },
    ClassOptional(super::HirClassOptionalInitialize),
    OptionalShared(super::HirOptionalSharedInitialize),
    AggregateOptional(super::HirOptionalValue),
    OptionalPlace(super::HirOptionalAliasPlace),
    OptionalSharedPlace(super::HirOptionalSharedPlace),
    Place(HirObjectPlace),
    View(HirObjectView),
    CheckedView(Box<HirCheckedObjectView>),
    Copy(HirCopyArgument),
    Shared(HirSharedTransfer),
    SharedPlace(HirSharedPlace),
    Array(super::HirArrayInitialize),
    ArrayAlias(super::HirArrayAliasArgument),
    PrimitivePlace(super::HirPrimitivePlace),
    /// One checked primitive value materialized into caller-owned storage for
    /// a read-only alias argument.
    ProducedPrimitiveAlias(HirExpression),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HirCopyArgument {
    pub source: HirObjectSource,
    pub operation: HirSelectedCopyOperation<CopyConstructorId>,
    pub span: Span,
}

impl HirCallArgument {
    pub const fn span(&self) -> Span {
        match self {
            Self::Value(expression) => expression.span,
            Self::Optional { source, .. } => source.span(),
            Self::ClassOptional(value) => value.span,
            Self::OptionalShared(value) => value.span,
            Self::AggregateOptional(value) => value.span,
            Self::OptionalPlace(place) => place.span(),
            Self::OptionalSharedPlace(place) => place.span,
            Self::Place(place) => place.span(),
            Self::View(view) => view.span,
            Self::CheckedView(view) => view.span,
            Self::Copy(copy) => copy.span,
            Self::Shared(value) => value.span,
            Self::SharedPlace(place) => place.span(),
            Self::Array(value) => value.span,
            Self::ArrayAlias(value) => value.span,
            Self::PrimitivePlace(place) => place.span(),
            Self::ProducedPrimitiveAlias(expression) => expression.span,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HirUnaryOperation {
    NegateI64,
    NegateF64,
    SqrtF64,
    CbrtF64,
    SinF64,
    AsinF64,
    AcosF64,
    AtanF64,
    SinhF64,
    CoshF64,
    TanhF64,
    AsinhF64,
    AcoshF64,
    AtanhF64,

    CosF64,
    TanF64,
    ErfF64,
    ErfcF64,

    ExpF64,
    Exp2F64,
    ExpM1F64,
    LnF64,
    Log2F64,
    Log10F64,
    Ln1pF64,

    LogicalNotBool,
    BitwiseComplement(HirIntegerType),
}

impl HirUnaryOperation {
    pub const fn operand_type(self) -> Type {
        match self {
            Self::NegateI64 => Type::I64,
            Self::NegateF64
            | Self::SqrtF64
            | Self::CbrtF64
            | Self::SinF64
            | Self::AsinF64
            | Self::AcosF64
            | Self::AtanF64
            | Self::SinhF64
            | Self::CoshF64
            | Self::TanhF64
            | Self::AsinhF64
            | Self::AcoshF64
            | Self::AtanhF64
            | Self::CosF64
            | Self::TanF64
            | Self::ErfF64
            | Self::ErfcF64
            | Self::ExpF64
            | Self::Exp2F64
            | Self::ExpM1F64
            | Self::LnF64
            | Self::Log2F64
            | Self::Log10F64
            | Self::Ln1pF64 => Type::F64,
            Self::LogicalNotBool => Type::Bool,
            Self::BitwiseComplement(integer) => integer.operand_type(),
        }
    }

    pub const fn result_type(self) -> Type {
        self.operand_type()
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HirIntegerType {
    I64,
    U64,
    U8,
}

impl HirIntegerType {
    pub const fn from_type(ty: Type) -> Option<Self> {
        match ty {
            Type::I64 => Some(Self::I64),
            Type::U64 => Some(Self::U64),
            Type::U8 => Some(Self::U8),
            _ => None,
        }
    }

    pub const fn operand_type(self) -> Type {
        match self {
            Self::I64 => Type::I64,
            Self::U64 => Type::U64,
            Self::U8 => Type::U8,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::I64 => "i64",
            Self::U64 => "u64",
            Self::U8 => "u8",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HirComparisonOperand {
    Integer(HirIntegerType),
    F64,
    Bool,
}

impl HirComparisonOperand {
    pub const fn operand_type(self) -> Type {
        match self {
            Self::Integer(integer) => integer.operand_type(),
            Self::F64 => Type::F64,
            Self::Bool => Type::Bool,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Integer(integer) => integer.name(),
            Self::F64 => "f64",
            Self::Bool => "bool",
        }
    }

    pub const fn supports_predicate(self, predicate: HirComparisonPredicate) -> bool {
        match self {
            Self::Integer(_) | Self::F64 => true,
            Self::Bool => predicate.is_equality(),
        }
    }
}

impl From<HirIntegerType> for HirComparisonOperand {
    fn from(integer: HirIntegerType) -> Self {
        Self::Integer(integer)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct HirPrimitiveComparison {
    pub predicate: HirComparisonPredicate,
    pub operand: HirComparisonOperand,
}

impl HirPrimitiveComparison {
    pub const fn operand_type(self) -> Type {
        self.operand.operand_type()
    }

    pub const fn result_type(self) -> Type {
        Type::Bool
    }

    pub const fn is_valid(self) -> bool {
        self.operand.supports_predicate(self.predicate)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HirBinaryOperation {
    AddI64,
    SubtractI64,
    MultiplyI64,
    AddU64,
    SubtractU64,
    MultiplyU64,
    AddU8,
    SubtractU8,
    MultiplyU8,
    AddF64,
    SubtractF64,
    MultiplyF64,
    DivideF64,
    HypotF64,
    Atan2F64,
    PowF64,
    RemTruncF64,
    RemainderNearestF64,
    IntegerBitwise {
        operation: HirIntegerBitwiseOperation,
        operand: HirIntegerType,
    },
}

impl HirBinaryOperation {
    pub const fn operand_type(self) -> Type {
        match self {
            Self::AddI64 | Self::SubtractI64 | Self::MultiplyI64 => Type::I64,
            Self::AddU64 | Self::SubtractU64 | Self::MultiplyU64 => Type::U64,
            Self::AddU8 | Self::SubtractU8 | Self::MultiplyU8 => Type::U8,
            Self::AddF64
            | Self::SubtractF64
            | Self::MultiplyF64
            | Self::DivideF64
            | Self::HypotF64
            | Self::Atan2F64
            | Self::PowF64
            | Self::RemTruncF64
            | Self::RemainderNearestF64 => Type::F64,
            Self::IntegerBitwise { operand, .. } => operand.operand_type(),
        }
    }

    pub const fn result_type(self) -> Type {
        self.operand_type()
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HirIntegerBitwiseOperation {
    And,
    Or,
    Xor,
}

impl HirIntegerBitwiseOperation {
    pub const fn mnemonic(self) -> &'static str {
        match self {
            Self::And => "and",
            Self::Or => "or",
            Self::Xor => "xor",
        }
    }
}
