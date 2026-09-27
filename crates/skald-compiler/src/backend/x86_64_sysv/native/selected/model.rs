use super::super::NativeResources;
use crate::{
    backend::{
        effects::{Effect, Effects, MemoryRegion},
        graph::{LoweredBlockId, SelectedObjectId, SelectedValueId},
        lir::{BinaryOperation, Constant, LifetimeMarker, UnaryOperation},
        plan::{ArtifactCategory, ArtifactId},
        selected::{
            AbiBinding, BankKind, FrameAccess, FrameAccessKind, Representation, UnitId, ViewId,
        },
    },
    primitive_comparison::PrimitiveComparisonPredicate,
    source::Span,
};

#[derive(Clone, Copy, Debug)]
pub(in crate::backend) struct ValueRef {
    pub value: SelectedValueId,
    pub representation: Representation,
}
#[derive(Clone, Copy, Debug)]
pub(in crate::backend) enum AddressMode {
    Value(ValueRef),
    Object {
        object: SelectedObjectId,
        displacement: usize,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum TraceRecordField {
    Previous,
    Location,
}
impl TraceRecordField {
    pub(super) const fn displacement(self) -> usize {
        match self {
            Self::Previous => 0,
            Self::Location => 8,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum Site {
    Instruction {
        block: LoweredBlockId,
        ordinal: usize,
    },
    Terminator(LoweredBlockId),
    Edge {
        block: LoweredBlockId,
        slot: usize,
    },
}
#[derive(Clone, Copy, Debug)]
pub(in crate::backend) struct Origin {
    pub site: Site,
    pub span: Option<Span>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum IntegerCondition {
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Below,
    BelowEqual,
    Above,
    AboveEqual,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum FloatCondition {
    EqualOrdered,
    NotEqualOrUnordered,
    BelowOrdered,
    BelowEqualOrdered,
    Above,
    AboveEqual,
}
impl FloatCondition {
    pub(in crate::backend) fn parity(self) -> bool {
        !matches!(self, Self::Above | Self::AboveEqual)
    }
}

/// No frame offsets, value homes, MIR operands, or mutable descriptor tables.
#[derive(Clone, Debug)]
pub(in crate::backend) enum Opcode {
    Call(Box<super::calls::NativeCall>),
    TraceTlsLoad {
        out: ValueRef,
    },
    TraceTlsStore {
        value: ValueRef,
    },
    TraceRecordLoad {
        record: SelectedObjectId,
        field: TraceRecordField,
        out: ValueRef,
    },
    TraceRecordStore {
        record: SelectedObjectId,
        field: TraceRecordField,
        value: ValueRef,
    },
    HardTrap,
    Numeric(super::numeric::Numeric),
    CheckBranch {
        condition: ValueRef,
        relation: crate::backend::lir::ScalarCheck<SelectedValueId>,
    },
    Failure {
        reason: crate::backend::failure::FailureMessage,
        signature: crate::backend::plan::SignatureId,
        arguments: Vec<ValueRef>,
        bindings: Vec<AbiBinding>,
        attribution: crate::backend::lir::CallAttribution,
    },
    Constant {
        constant: Constant,
        out: ValueRef,
    },
    Unary {
        operation: UnaryOperation,
        input: ValueRef,
        out: ValueRef,
    },
    #[cfg_attr(not(test), allow(dead_code))]
    AluImmediate {
        operation: BinaryOperation,
        left: ValueRef,
        immediate: super::EncodableInteger,
        out: ValueRef,
    },
    Alu {
        operation: BinaryOperation,
        left: ValueRef,
        right: ValueRef,
        out: ValueRef,
    },
    #[cfg_attr(not(test), allow(dead_code))]
    IntegerCompareImmediate {
        condition: IntegerCondition,
        predicate: PrimitiveComparisonPredicate,
        signed: bool,
        left: ValueRef,
        immediate: super::EncodableInteger,
        out: ValueRef,
    },
    IntegerCompare {
        condition: IntegerCondition,
        predicate: PrimitiveComparisonPredicate,
        signed: bool,
        left: ValueRef,
        right: ValueRef,
        out: ValueRef,
    },
    FloatCompare {
        condition: FloatCondition,
        predicate: PrimitiveComparisonPredicate,
        left: ValueRef,
        right: ValueRef,
        out: ValueRef,
    },
    SymbolAddress {
        symbol: ArtifactId,
        out: ValueRef,
    },
    ObjectAddress {
        object: SelectedObjectId,
        out: ValueRef,
    },
    ByteOffset {
        base: ValueRef,
        offset: ValueRef,
        out: ValueRef,
    },
    Load {
        address: AddressMode,
        out: ValueRef,
        bytes: usize,
        alignment: usize,
        region: MemoryRegion<SelectedObjectId>,
    },
    Store {
        address: AddressMode,
        value: ValueRef,
        bytes: usize,
        alignment: usize,
        region: MemoryRegion<SelectedObjectId>,
    },
    Lifetime {
        object: SelectedObjectId,
        marker: LifetimeMarker,
        site: usize,
        sites: usize,
    },
    Jump,
    Branch {
        condition: ValueRef,
    },
    Return {
        values: Vec<ValueRef>,
        bindings: Vec<AbiBinding>,
    },
}

#[derive(Clone)]
pub(in crate::backend) struct Instruction {
    pub(super) opcode: Opcode,
    pub(super) origin: Origin,
    pub(super) resources: std::sync::Arc<NativeResources>,
    pub(super) effects: Effects<SelectedObjectId>,
    pub(super) artifacts: Vec<(ArtifactId, ArtifactCategory)>,
    pub(super) objects: Vec<SelectedObjectId>,
    pub(super) frame_accesses: Vec<FrameAccess>,
    pub(super) clobbers: Vec<(crate::backend::selected::Timing, UnitId)>,
}
impl Instruction {
    pub(in crate::backend) fn new(
        opcode: Opcode,
        origin: Origin,
        resources: &std::sync::Arc<NativeResources>,
    ) -> Self {
        let mut instruction = Self {
            opcode,
            origin,
            resources: resources.clone(),
            effects: Effects::default(),
            artifacts: vec![],
            objects: vec![],
            frame_accesses: vec![],
            clobbers: vec![],
        };
        instruction.refresh();
        instruction
    }
    pub(in crate::backend) fn opcode(&self) -> &Opcode {
        &self.opcode
    }
    pub(in crate::backend) fn origin(&self) -> Origin {
        self.origin
    }

    pub(super) fn views(&self, representation: Representation) -> &[ViewId] {
        self.resources
            .allocatable(representation.bank(), representation.bits())
    }

    pub(super) fn refresh(&mut self) {
        self.effects = match self.opcode {
            Opcode::TraceTlsLoad { .. } => {
                Effects::new([Effect::Read(MemoryRegion::Unknown), Effect::TraceState])
            }
            Opcode::Call(ref call) => call.effects(),
            Opcode::HardTrap => Effects::new([Effect::HardTrap]),
            Opcode::TraceTlsStore { .. } => {
                Effects::new([Effect::Write(MemoryRegion::Unknown), Effect::TraceState])
            }
            Opcode::TraceRecordLoad { record, .. } => Effects::new([
                Effect::Read(MemoryRegion::Object(record)),
                Effect::TraceState,
            ]),
            Opcode::TraceRecordStore { record, .. } => Effects::new([
                Effect::Write(MemoryRegion::Object(record)),
                Effect::TraceState,
            ]),
            Opcode::Failure { .. } => Effects::new([
                Effect::Call,
                Effect::Read(MemoryRegion::Unknown),
                Effect::Report,
                Effect::TraceState,
                Effect::HardTrap,
            ]),
            Opcode::Load { region, .. } => Effects::new([Effect::Read(region)]),
            Opcode::Store { region, .. } => Effects::new([Effect::Write(region)]),
            _ => Effects::default(),
        };
        self.artifacts = match self.opcode {
            Opcode::Call(ref call) => call.artifacts(),
            Opcode::TraceTlsLoad { .. }
            | Opcode::TraceTlsStore { .. }
            | Opcode::TraceRecordLoad { .. }
            | Opcode::TraceRecordStore { .. } => {
                vec![(ArtifactId::TraceTls, ArtifactCategory::Tls)]
            }
            Opcode::Failure {
                reason,
                ref attribution,
                ..
            } => {
                let panic = ArtifactId::Runtime(crate::backend::plan::RuntimeService::Panic);
                let message =
                    ArtifactId::Data(crate::backend::plan::DataKey::FailureMessage(reason));
                let mut refs = vec![(panic, panic.category()), (message, message.category())];
                if let Some(artifact) = super::calls::attribution_artifact(attribution) {
                    refs.push((artifact, artifact.category()));
                }
                refs
            }
            Opcode::SymbolAddress { symbol, .. } => vec![(symbol, symbol.category())],
            _ => vec![],
        };
        self.objects = match self.opcode {
            Opcode::TraceRecordLoad { record: object, .. }
            | Opcode::TraceRecordStore { record: object, .. } => vec![object],
            Opcode::ObjectAddress { object, .. } | Opcode::Lifetime { object, .. } => vec![object],
            Opcode::Load {
                address, region, ..
            }
            | Opcode::Store {
                address, region, ..
            } => {
                let mut objects = vec![];
                if let AddressMode::Object { object, .. } = address {
                    objects.push(object);
                }
                if let MemoryRegion::Object(object) = region {
                    if !objects.contains(&object) {
                        objects.push(object);
                    }
                }
                objects
            }
            _ => vec![],
        };
        self.frame_accesses = match self.opcode {
            Opcode::TraceRecordLoad { record, field, .. }
            | Opcode::TraceRecordStore { record, field, .. } => vec![FrameAccess {
                object: record,
                displacement: field.displacement(),
                kind: FrameAccessKind::Memory {
                    bytes: 8,
                    alignment: 8,
                },
            }],
            Opcode::ObjectAddress { object, .. } => vec![FrameAccess {
                object,
                displacement: 0,
                kind: FrameAccessKind::Address,
            }],
            Opcode::Load {
                address:
                    AddressMode::Object {
                        object,
                        displacement,
                    },
                bytes,
                alignment,
                ..
            }
            | Opcode::Store {
                address:
                    AddressMode::Object {
                        object,
                        displacement,
                    },
                bytes,
                alignment,
                ..
            } => vec![FrameAccess {
                object,
                displacement,
                kind: FrameAccessKind::Memory { bytes, alignment },
            }],
            _ => vec![],
        };
        self.clobbers = if matches!(self.opcode, Opcode::Failure { .. } | Opcode::Call(_)) {
            self.resources
                .caller_clobbers()
                .iter()
                .map(|u| (crate::backend::selected::Timing::Late, *u))
                .collect()
        } else if self.writes_flags() {
            vec![(
                crate::backend::selected::Timing::Late,
                self.resources.flags(),
            )]
        } else {
            vec![]
        };
    }
    pub(super) fn writes_flags(&self) -> bool {
        match self.opcode {
            Opcode::CheckBranch { .. }
            | Opcode::Numeric(
                super::numeric::Numeric::Divide { .. }
                | super::numeric::Numeric::Shift { .. }
                | super::numeric::Numeric::ShiftOne { .. },
            ) => true,
            Opcode::Alu { left, .. } | Opcode::AluImmediate { left, .. } => {
                left.representation.bank() == BankKind::Integer
            }
            Opcode::Unary {
                operation: UnaryOperation::Negate,
                input,
                ..
            } => {
                input.representation.bank() == BankKind::Integer
                    || input.representation.bank() == BankKind::Float
            }
            Opcode::Unary {
                operation: UnaryOperation::LogicalNot,
                ..
            }
            | Opcode::IntegerCompare { .. }
            | Opcode::IntegerCompareImmediate { .. }
            | Opcode::FloatCompare { .. }
            | Opcode::Branch { .. }
            | Opcode::ByteOffset { .. } => true,
            _ => false,
        }
    }
    /// Stable descriptor positions derived solely from opcode fields.
    pub(super) fn operands(&self) -> Vec<(ValueRef, bool)> {
        match &self.opcode {
            Opcode::Call(call) => call.operands(),
            Opcode::TraceTlsLoad { out } => vec![(*out, true)],
            Opcode::TraceTlsStore { value } => vec![(*value, false)],
            Opcode::TraceRecordLoad { out, .. } => vec![(*out, true)],
            Opcode::TraceRecordStore { value, .. } => vec![(*value, false)],
            Opcode::HardTrap => vec![],
            Opcode::Numeric(n) => n.operands(),
            Opcode::CheckBranch { condition, .. } => vec![(*condition, false)],
            Opcode::Failure { arguments, .. } => arguments.iter().map(|v| (*v, false)).collect(),
            Opcode::Constant { out, .. }
            | Opcode::SymbolAddress { out, .. }
            | Opcode::ObjectAddress { out, .. } => vec![(*out, true)],
            Opcode::Unary { input, out, .. } => {
                vec![(*input, false), (*out, true)]
            }
            Opcode::Alu {
                left, right, out, ..
            }
            | Opcode::IntegerCompare {
                left, right, out, ..
            }
            | Opcode::FloatCompare {
                left, right, out, ..
            } => vec![(*left, false), (*right, false), (*out, true)],
            Opcode::AluImmediate { left, out, .. }
            | Opcode::IntegerCompareImmediate { left, out, .. } => {
                vec![(*left, false), (*out, true)]
            }
            Opcode::ByteOffset { base, offset, out } => {
                vec![(*base, false), (*offset, false), (*out, true)]
            }
            Opcode::Load { address, out, .. } => match address {
                AddressMode::Value(address) => vec![(*address, false), (*out, true)],
                AddressMode::Object { .. } => vec![(*out, true)],
            },
            Opcode::Store { address, value, .. } => match address {
                AddressMode::Value(address) => vec![(*address, false), (*value, false)],
                AddressMode::Object { .. } => vec![(*value, false)],
            },
            Opcode::Branch { condition } => vec![(*condition, false)],
            Opcode::Return { values, .. } => values.iter().map(|v| (*v, false)).collect(),
            Opcode::Lifetime { .. } | Opcode::Jump => vec![],
        }
    }
}
