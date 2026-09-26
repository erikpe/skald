use crate::backend::selected::{SelectedReceipt, VerifiedSelectedCallable};
use regalloc2::{Block, Inst, Operand, PRegSet, VReg};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::backend::allocation) struct SelectedEdge {
    pub(in crate::backend::allocation) source: usize,
    pub(in crate::backend::allocation) slot: usize,
    pub(in crate::backend::allocation) target: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend::allocation) enum BlockOrigin {
    Entry,
    Selected(usize),
    EntryRoute { target: usize },
    Edge(SelectedEdge),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend::allocation) enum AbiProxyKind {
    Export,
    Import,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend::allocation) enum InstructionOrigin {
    EntryImport {
        input: usize,
        value: usize,
    },
    Selected {
        block: usize,
        ordinal: usize,
    },
    SelectedTerminal {
        block: usize,
    },
    FixedCopy {
        block: usize,
        instruction: Option<usize>,
        slot: usize,
        value: usize,
    },
    AbiProxy {
        block: usize,
        instruction: Option<usize>,
        slot: usize,
        value: usize,
        kind: AbiProxyKind,
    },
    EntryRouteValue {
        target: usize,
        parameter: usize,
    },
    EntryRoute {
        target: usize,
    },
    Edge(SelectedEdge),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend::allocation) enum OperandOrigin {
    EntryInput {
        input: usize,
        value: usize,
    },
    Selected {
        block: usize,
        instruction: Option<usize>,
        slot: usize,
    },
    EntryRouteParameter {
        target: usize,
        parameter: usize,
    },
    AbiProxy {
        block: usize,
        instruction: Option<usize>,
        slot: usize,
        value: usize,
        kind: AbiProxyKind,
    },
    FixedCopy {
        block: usize,
        instruction: Option<usize>,
        slot: usize,
        value: usize,
    },
    Scratch {
        block: usize,
        instruction: Option<usize>,
        slot: usize,
    },
}

#[derive(Clone, Debug)]
pub(in crate::backend::allocation) struct InstructionData {
    pub(in crate::backend::allocation) operands: Vec<Operand>,
    pub(in crate::backend::allocation) operand_origins: Vec<OperandOrigin>,
    pub(in crate::backend::allocation) origin: InstructionOrigin,
    pub(super) clobbers: PRegSet,
    pub(super) family: Option<&'static str>,
    pub(super) branch: bool,
    pub(super) ret: bool,
}

#[derive(Clone, Debug)]
pub(in crate::backend::allocation) struct BlockData {
    pub(in crate::backend::allocation) first_instruction: usize,
    pub(in crate::backend::allocation) instruction_count: usize,
    pub(in crate::backend::allocation) successors: Vec<Block>,
    pub(super) predecessors: Vec<Block>,
    pub(super) parameters: Vec<VReg>,
    pub(super) branch_arguments: Vec<Vec<VReg>>,
    pub(in crate::backend::allocation) origin: BlockOrigin,
}

pub(in crate::backend::allocation) struct AllocationView<'p> {
    pub(super) receipt: SelectedReceipt<'p>,
    pub(in crate::backend::allocation) blocks: Vec<BlockData>,
    pub(in crate::backend::allocation) instructions: Vec<InstructionData>,
    pub(super) selected_values: Vec<VReg>,
    pub(in crate::backend::allocation) fixed_copy_inputs: Vec<usize>,
    pub(super) selected_blocks: Vec<Block>,
    pub(super) selected_instructions: Vec<Vec<Inst>>,
    pub(super) selected_terminals: Vec<Inst>,
    pub(super) num_vregs: usize,
    pub(super) debug_value_labels: Vec<(VReg, Inst, Inst, u32)>,
}

impl<'p> AllocationView<'p> {
    pub(super) fn matches<P>(&self, selected: &VerifiedSelectedCallable<'p, P>) -> bool {
        self.receipt.matches(selected)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum ViewBuildError {
    InvalidSelectedGraph,
    MissingEntry,
    InvalidEntry,
    MissingTerminator {
        block: usize,
    },
    InvalidValue {
        value: usize,
    },
    DuplicateDefinition {
        value: usize,
    },
    MissingDefinition {
        value: usize,
    },
    DefinitionMismatch {
        value: usize,
    },
    InvalidTarget {
        block: usize,
        slot: usize,
    },
    EdgeArity {
        block: usize,
        slot: usize,
    },
    EdgeType {
        block: usize,
        slot: usize,
        operand: usize,
    },
    UnsupportedValueClass {
        value: usize,
    },
    InvalidTargetMapping(&'static str),
    DependencyLimit(super::super::limits::LimitError),
}

impl From<super::super::limits::LimitError> for ViewBuildError {
    fn from(error: super::super::limits::LimitError) -> Self {
        Self::DependencyLimit(error)
    }
}

impl fmt::Display for ViewBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "invalid register-allocation view: {self:?}")
    }
}

impl std::error::Error for ViewBuildError {}
