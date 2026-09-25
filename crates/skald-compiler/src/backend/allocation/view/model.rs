use crate::backend::selected::{SelectedReceipt, VerifiedSelectedCallable};
use regalloc2::{Block, Inst, Operand, PRegSet, VReg};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct SelectedEdge {
    pub(super) source: usize,
    pub(super) slot: usize,
    pub(super) target: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BlockOrigin {
    Entry,
    Selected(usize),
    EntryRoute { target: usize },
    Edge(SelectedEdge),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum InstructionOrigin {
    EntryImport { input: usize, value: usize },
    Selected { block: usize, ordinal: usize },
    SelectedTerminal { block: usize },
    EntryRouteValue { target: usize, parameter: usize },
    EntryRoute { target: usize },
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
    pub(super) origin: InstructionOrigin,
    pub(super) clobbers: PRegSet,
    pub(super) family: Option<&'static str>,
    pub(super) branch: bool,
    pub(super) ret: bool,
}

#[derive(Clone, Debug)]
pub(super) struct BlockData {
    pub(super) first_instruction: usize,
    pub(super) instruction_count: usize,
    pub(super) successors: Vec<Block>,
    pub(super) predecessors: Vec<Block>,
    pub(super) parameters: Vec<VReg>,
    pub(super) branch_arguments: Vec<Vec<VReg>>,
    pub(super) origin: BlockOrigin,
}

pub(in crate::backend::allocation) struct AllocationView<'p> {
    pub(super) receipt: SelectedReceipt<'p>,
    pub(super) blocks: Vec<BlockData>,
    pub(in crate::backend::allocation) instructions: Vec<InstructionData>,
    pub(super) selected_values: Vec<VReg>,
    pub(super) selected_blocks: Vec<Block>,
    pub(super) selected_instructions: Vec<Vec<Inst>>,
    pub(super) selected_terminals: Vec<Inst>,
    pub(super) num_vregs: usize,
}

impl<'p> AllocationView<'p> {
    pub(super) fn matches<P>(&self, selected: &VerifiedSelectedCallable<'p, P>) -> bool {
        self.receipt.matches(selected)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend::allocation) enum ViewBuildError {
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
