use regalloc2::{Block, Inst, OperandConstraint, PReg, ProgPoint, RegClass, SpillSlot, VReg};
use std::fmt;

const MAX_REGISTER_CLASS: usize = RegClass::Vector as usize;
const MAX_PHYSICAL_REGISTER: usize = PReg::MAX - 1;
const MAX_VIRTUAL_REGISTER: usize = VReg::MAX - 1;
const MAX_BLOCK: usize = u32::MAX as usize - 1;
// ProgPoint reserves one low position bit and preserves the sign bit so the
// all-ones invalid instruction sentinel round-trips through arithmetic shift.
const MAX_INSTRUCTION: usize = (i32::MAX as usize) >> 1;
const MAX_OPERAND_COUNT: usize = u16::MAX as usize;
const MAX_REUSE_INPUT: usize = 0b1_1111;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum DependencyLimit {
    RegisterClass,
    PhysicalRegister,
    VirtualRegister,
    VirtualRegisterCount,
    Block,
    BlockCount,
    Instruction,
    InstructionCount,
    OperandCount,
    ReuseInput,
    SpillSlot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) struct LimitError {
    pub(super) limit: DependencyLimit,
    pub(super) value: usize,
    pub(super) maximum: usize,
}

impl fmt::Display for LimitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "register-allocation {:?} value {} exceeds {}",
            self.limit, self.value, self.maximum
        )
    }
}

impl std::error::Error for LimitError {}

pub(super) fn register_class(index: usize) -> Result<RegClass, LimitError> {
    ensure(DependencyLimit::RegisterClass, index, MAX_REGISTER_CLASS)?;
    Ok(match index {
        0 => RegClass::Int,
        1 => RegClass::Float,
        2 => RegClass::Vector,
        _ => unreachable!("register-class bound checked above"),
    })
}

pub(super) fn physical_register(encoding: usize, class: RegClass) -> Result<PReg, LimitError> {
    ensure(
        DependencyLimit::PhysicalRegister,
        encoding,
        MAX_PHYSICAL_REGISTER,
    )?;
    Ok(PReg::new(encoding, class))
}

pub(super) fn virtual_register(index: usize, class: RegClass) -> Result<VReg, LimitError> {
    ensure(
        DependencyLimit::VirtualRegister,
        index,
        MAX_VIRTUAL_REGISTER,
    )?;
    Ok(VReg::new(index, class))
}

pub(super) fn expanded_virtual_register_count(
    selected: usize,
    synthetic: usize,
) -> Result<usize, LimitError> {
    expanded_count(
        DependencyLimit::VirtualRegisterCount,
        selected,
        synthetic,
        MAX_VIRTUAL_REGISTER + 1,
    )
}

pub(super) fn block(index: usize) -> Result<Block, LimitError> {
    ensure(DependencyLimit::Block, index, MAX_BLOCK)?;
    Ok(Block::new(index))
}

pub(super) fn expanded_block_count(selected: usize, synthetic: usize) -> Result<usize, LimitError> {
    expanded_count(
        DependencyLimit::BlockCount,
        selected,
        synthetic,
        MAX_BLOCK + 1,
    )
}

pub(super) fn instruction(index: usize) -> Result<Inst, LimitError> {
    ensure(DependencyLimit::Instruction, index, MAX_INSTRUCTION)?;
    let instruction = Inst::new(index);
    debug_assert_eq!(ProgPoint::before(instruction).inst(), instruction);
    debug_assert_eq!(ProgPoint::after(instruction).inst(), instruction);
    Ok(instruction)
}

pub(super) fn expanded_instruction_count(
    selected: usize,
    synthetic: usize,
) -> Result<usize, LimitError> {
    expanded_count(
        DependencyLimit::InstructionCount,
        selected,
        synthetic,
        MAX_INSTRUCTION + 1,
    )
}

pub(super) fn operand_count(count: usize) -> Result<u16, LimitError> {
    ensure(DependencyLimit::OperandCount, count, MAX_OPERAND_COUNT)?;
    Ok(count as u16)
}

pub(super) fn reuse_input(index: usize) -> Result<OperandConstraint, LimitError> {
    ensure(DependencyLimit::ReuseInput, index, MAX_REUSE_INPUT)?;
    Ok(OperandConstraint::Reuse(index))
}

pub(super) fn spill_slot(index: usize) -> Result<SpillSlot, LimitError> {
    ensure(DependencyLimit::SpillSlot, index, SpillSlot::MAX)?;
    Ok(SpillSlot::new(index))
}

fn expanded_count(
    limit: DependencyLimit,
    selected: usize,
    synthetic: usize,
    maximum: usize,
) -> Result<usize, LimitError> {
    let value = selected.checked_add(synthetic).ok_or(LimitError {
        limit,
        value: usize::MAX,
        maximum,
    })?;
    ensure(limit, value, maximum)?;
    Ok(value)
}

fn ensure(limit: DependencyLimit, value: usize, maximum: usize) -> Result<(), LimitError> {
    if value <= maximum {
        Ok(())
    } else {
        Err(LimitError {
            limit,
            value,
            maximum,
        })
    }
}
