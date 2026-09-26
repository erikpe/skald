use super::model::ViewBuildError;
use crate::backend::selected::{
    AbiArea, AbiBinding, Constraint, OperandRole, Payload, Representation,
};
use regalloc2::{MachineEnv, OperandConstraint, OperandPos, PReg, PRegSet, RegClass};

#[derive(Clone, Copy)]
pub(super) struct MappedOperand {
    pub(super) value: usize,
    pub(super) role: OperandRole,
    pub(super) slot: usize,
    pub(super) constraint: OperandConstraint,
    pub(super) position: OperandPos,
    pub(super) abi_slot: Option<(AbiArea, usize)>,
}

#[derive(Clone, Copy)]
pub(super) struct MappedScratch {
    pub(super) class: RegClass,
    pub(super) register: PReg,
    pub(super) slot: usize,
}

pub(super) struct MappedInstruction {
    pub(super) operands: Vec<MappedOperand>,
    pub(super) scratches: Vec<MappedScratch>,
    pub(super) clobbers: PRegSet,
    pub(super) family: Option<&'static str>,
}

pub(super) trait Target<P: Payload> {
    fn entry_constraint(
        &self,
        representation: Representation,
        binding: Option<&AbiBinding>,
    ) -> Result<OperandConstraint, ViewBuildError>;

    fn instruction(&self, payload: &P) -> Result<MappedInstruction, ViewBuildError>;
}

pub(super) struct Neutral;

impl<P: Payload> Target<P> for Neutral {
    fn entry_constraint(
        &self,
        _representation: Representation,
        _binding: Option<&AbiBinding>,
    ) -> Result<OperandConstraint, ViewBuildError> {
        Ok(OperandConstraint::Any)
    }

    fn instruction(&self, payload: &P) -> Result<MappedInstruction, ViewBuildError> {
        let operands = payload
            .describe()
            .operands
            .iter()
            .enumerate()
            .map(|(slot, operand)| MappedOperand {
                value: operand.value.index(),
                role: operand.role,
                slot,
                constraint: OperandConstraint::Any,
                position: match operand.role {
                    OperandRole::Use => OperandPos::Early,
                    OperandRole::Definition => OperandPos::Late,
                },
                abi_slot: match operand.constraint {
                    Constraint::AbiSlot { area, index } => Some((area, index)),
                    _ => None,
                },
            })
            .collect();
        Ok(MappedInstruction {
            operands,
            scratches: vec![],
            clobbers: PRegSet::empty(),
            family: None,
        })
    }
}

pub(in crate::backend::allocation) struct TargetView<'p> {
    pub(in crate::backend::allocation) view: super::model::AllocationView<'p>,
    pub(in crate::backend::allocation) environment: MachineEnv,
    pub(in crate::backend::allocation) views: Vec<(crate::backend::selected::ViewId, PReg)>,
}
