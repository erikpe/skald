use super::{
    invoke::invoke_allocator,
    limits::{
        block, expanded_block_count, expanded_instruction_count, expanded_virtual_register_count,
        instruction, operand_count, physical_register, register_class, reuse_input, spill_slot,
        virtual_register, DependencyLimit, LimitError,
    },
};
use regalloc2::{InstPosition, OperandConstraint, PReg, ProgPoint, RegClass, SpillSlot, VReg};
use std::panic::panic_any;

fn assert_limit<T: std::fmt::Debug>(
    result: Result<T, LimitError>,
    limit: DependencyLimit,
    value: usize,
    maximum: usize,
) {
    assert_eq!(
        result.unwrap_err(),
        LimitError {
            limit,
            value,
            maximum,
        }
    );
}

#[test]
fn checked_dependency_ids_accept_their_largest_safe_values() {
    assert_eq!(register_class(2).unwrap(), RegClass::Vector);

    let physical = physical_register(PReg::MAX - 1, RegClass::Int).unwrap();
    assert_eq!(physical.hw_enc(), PReg::MAX - 1);
    assert_eq!(physical.class(), RegClass::Int);
    assert!(physical.as_valid().is_some());

    let virtual_register = virtual_register(VReg::MAX - 1, RegClass::Float).unwrap();
    assert_eq!(virtual_register.vreg(), VReg::MAX - 1);
    assert_eq!(virtual_register.class(), RegClass::Float);
    assert_ne!(virtual_register, VReg::invalid());

    let block = block(u32::MAX as usize - 1).unwrap();
    assert_eq!(block.index(), u32::MAX as usize - 1);
    assert!(block.is_valid());

    let maximum_instruction = (i32::MAX as usize) >> 1;
    let instruction = instruction(maximum_instruction).unwrap();
    assert_eq!(instruction.index(), maximum_instruction);
    for position in [InstPosition::Before, InstPosition::After] {
        assert_eq!(ProgPoint::new(instruction, position).inst(), instruction);
    }

    assert_eq!(operand_count(u16::MAX as usize).unwrap(), u16::MAX);
    assert_eq!(reuse_input(31).unwrap(), OperandConstraint::Reuse(31));
    assert_eq!(spill_slot(SpillSlot::MAX).unwrap().index(), SpillSlot::MAX);
}

#[test]
fn checked_dependency_ids_reject_truncation_and_reserved_sentinels() {
    assert_limit(register_class(3), DependencyLimit::RegisterClass, 3, 2);
    assert_limit(
        physical_register(PReg::MAX, RegClass::Int),
        DependencyLimit::PhysicalRegister,
        PReg::MAX,
        PReg::MAX - 1,
    );
    assert_limit(
        virtual_register(VReg::MAX, RegClass::Int),
        DependencyLimit::VirtualRegister,
        VReg::MAX,
        VReg::MAX - 1,
    );
    assert_limit(
        block(u32::MAX as usize),
        DependencyLimit::Block,
        u32::MAX as usize,
        u32::MAX as usize - 1,
    );

    let first_unrepresentable_instruction = ((i32::MAX as usize) >> 1) + 1;
    assert_limit(
        instruction(first_unrepresentable_instruction),
        DependencyLimit::Instruction,
        first_unrepresentable_instruction,
        (i32::MAX as usize) >> 1,
    );
    assert_limit(
        operand_count(u16::MAX as usize + 1),
        DependencyLimit::OperandCount,
        u16::MAX as usize + 1,
        u16::MAX as usize,
    );
    assert_limit(reuse_input(32), DependencyLimit::ReuseInput, 32, 31);
    assert_limit(
        spill_slot(SpillSlot::MAX + 1),
        DependencyLimit::SpillSlot,
        SpillSlot::MAX + 1,
        SpillSlot::MAX,
    );
}

#[test]
fn synthetic_count_expansion_is_checked_before_dependency_ids_are_built() {
    let maximum_virtual_register_count = VReg::MAX;
    assert_eq!(
        expanded_virtual_register_count(maximum_virtual_register_count - 1, 1),
        Ok(maximum_virtual_register_count)
    );
    assert_limit(
        expanded_virtual_register_count(maximum_virtual_register_count, 1),
        DependencyLimit::VirtualRegisterCount,
        maximum_virtual_register_count + 1,
        maximum_virtual_register_count,
    );

    let maximum_block_count = u32::MAX as usize;
    assert_eq!(
        expanded_block_count(maximum_block_count - 1, 1),
        Ok(maximum_block_count)
    );
    assert_limit(
        expanded_block_count(maximum_block_count, 1),
        DependencyLimit::BlockCount,
        maximum_block_count + 1,
        maximum_block_count,
    );

    let maximum_instruction_count = ((i32::MAX as usize) >> 1) + 1;
    assert_eq!(
        expanded_instruction_count(maximum_instruction_count - 2, 2),
        Ok(maximum_instruction_count)
    );
    assert_limit(
        expanded_instruction_count(maximum_instruction_count, 1),
        DependencyLimit::InstructionCount,
        maximum_instruction_count + 1,
        maximum_instruction_count,
    );
    assert_limit(
        expanded_instruction_count(usize::MAX, 1),
        DependencyLimit::InstructionCount,
        usize::MAX,
        maximum_instruction_count,
    );
}

#[test]
fn allocator_invocation_returns_success_without_conferring_authority() {
    assert_eq!(invoke_allocator(|| 42), Ok(42));
}

#[test]
fn allocator_invocation_converts_string_panics_to_typed_failures() {
    let failure = invoke_allocator(|| panic!("invalid allocator fixture")).unwrap_err();
    assert_eq!(
        failure.message.as_deref(),
        Some("invalid allocator fixture")
    );
    assert_eq!(
        failure.to_string(),
        "register allocator panicked: invalid allocator fixture"
    );
}

#[test]
fn allocator_invocation_handles_non_string_panic_payloads() {
    let failure = invoke_allocator(|| panic_any(7_u32)).unwrap_err();
    assert_eq!(failure.message, None);
    assert_eq!(
        failure.to_string(),
        "register allocator panicked with a non-string payload"
    );
}
