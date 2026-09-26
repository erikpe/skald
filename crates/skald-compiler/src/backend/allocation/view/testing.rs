use super::{
    build, build_x86_64,
    model::{BlockOrigin, InstructionOrigin, OperandOrigin, ViewBuildError},
};
use crate::backend::{
    allocation::{invoke::invoke_allocator, limits},
    selected::{Payload, VerifiedSelectedCallable},
};
use regalloc2::{
    checker::Checker, MachineEnv, OperandConstraint, OperandKind, OperandPos, PReg, PRegSet,
    RegClass, RegallocOptions,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::backend) struct ViewSummary {
    pub(in crate::backend) blocks: Vec<BlockSummary>,
    pub(in crate::backend) instructions: Vec<InstructionSummary>,
    pub(in crate::backend) selected_values: Vec<(usize, &'static str)>,
    pub(in crate::backend) selected_blocks: Vec<usize>,
    pub(in crate::backend) selected_instructions: Vec<Vec<usize>>,
    pub(in crate::backend) selected_terminals: Vec<usize>,
    pub(in crate::backend) vregs: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::backend) struct BlockSummary {
    pub(in crate::backend) origin: String,
    pub(in crate::backend) successors: Vec<usize>,
    pub(in crate::backend) predecessors: Vec<usize>,
    pub(in crate::backend) parameters: Vec<usize>,
    pub(in crate::backend) arguments: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::backend) struct InstructionSummary {
    pub(in crate::backend) origin: String,
    pub(in crate::backend) operands: usize,
    pub(in crate::backend) operand_origins: Vec<String>,
    pub(in crate::backend) operand_details: Vec<String>,
    pub(in crate::backend) clobbers: Vec<String>,
    pub(in crate::backend) family: Option<&'static str>,
    pub(in crate::backend) branch: bool,
    pub(in crate::backend) ret: bool,
}

pub(in crate::backend) fn checked_summary<P: Payload>(
    selected: &VerifiedSelectedCallable<'_, P>,
) -> Result<ViewSummary, String> {
    let view = build(selected).map_err(|error| error.to_string())?;
    let environment = neutral_environment().map_err(|error| error.to_string())?;
    check_upstream(&view, &environment)?;
    Ok(summarize(&view))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::backend) struct X86ViewSummary {
    pub(in crate::backend) view: ViewSummary,
    pub(in crate::backend) preferred: Vec<String>,
    pub(in crate::backend) non_preferred: Vec<String>,
    pub(in crate::backend) mapped_views: Vec<String>,
    pub(in crate::backend) fixed_stack_slots: usize,
    pub(in crate::backend) dedicated_scratch: usize,
}

pub(in crate::backend) fn x86_rejects_unexplained_subset(
    selected: &VerifiedSelectedCallable<'_, crate::backend::x86_64_sysv::SelectedInstruction>,
    representation: crate::backend::selected::Representation,
) -> Result<bool, String> {
    let target = super::x86_64::X86_64::new(selected).map_err(|error| error.to_string())?;
    Ok(target.rejects_unexplained_subset(representation))
}

pub(in crate::backend) fn checked_x86_summary(
    selected: &VerifiedSelectedCallable<'_, crate::backend::x86_64_sysv::SelectedInstruction>,
) -> Result<X86ViewSummary, String> {
    let target = build_x86_64(selected).map_err(|error| error.to_string())?;
    check_upstream(&target.view, &target.environment)?;
    Ok(X86ViewSummary {
        view: summarize(&target.view),
        preferred: environment_registers(&target.environment.preferred_regs_by_class),
        non_preferred: environment_registers(&target.environment.non_preferred_regs_by_class),
        mapped_views: target
            .views
            .iter()
            .map(|(view, register)| format!("{view:?}:{}", register_name(*register)))
            .collect(),
        fixed_stack_slots: target.environment.fixed_stack_slots.len(),
        dedicated_scratch: target.environment.scratch_by_class.iter().flatten().count(),
    })
}

fn summarize(view: &super::model::AllocationView<'_>) -> ViewSummary {
    ViewSummary {
        blocks: view
            .blocks
            .iter()
            .map(|block| BlockSummary {
                origin: block_origin(block.origin),
                successors: block.successors.iter().map(|block| block.index()).collect(),
                predecessors: block
                    .predecessors
                    .iter()
                    .map(|block| block.index())
                    .collect(),
                parameters: block.parameters.iter().map(|value| value.vreg()).collect(),
                arguments: block
                    .branch_arguments
                    .iter()
                    .map(|arguments| arguments.iter().map(|value| value.vreg()).collect())
                    .collect(),
            })
            .collect(),
        instructions: view
            .instructions
            .iter()
            .map(|instruction| InstructionSummary {
                origin: instruction_origin(instruction.origin),
                operands: instruction.operands.len(),
                operand_origins: instruction
                    .operand_origins
                    .iter()
                    .map(|&origin| operand_origin(origin))
                    .collect(),
                operand_details: instruction
                    .operands
                    .iter()
                    .map(|&operand| operand_detail(operand))
                    .collect(),
                clobbers: instruction
                    .clobbers
                    .into_iter()
                    .map(register_name)
                    .collect(),
                family: instruction.family,
                branch: instruction.branch,
                ret: instruction.ret,
            })
            .collect(),
        selected_values: view
            .selected_values
            .iter()
            .map(|value| (value.vreg(), class_name(value.class())))
            .collect(),
        selected_blocks: view
            .selected_blocks
            .iter()
            .map(|block| block.index())
            .collect(),
        selected_instructions: view
            .selected_instructions
            .iter()
            .map(|instructions| {
                instructions
                    .iter()
                    .map(|instruction| instruction.index())
                    .collect()
            })
            .collect(),
        selected_terminals: view
            .selected_terminals
            .iter()
            .map(|instruction| instruction.index())
            .collect(),
        vregs: view.num_vregs,
    }
}

pub(in crate::backend) fn view_matches<P: Payload, Q: Payload>(
    source: &VerifiedSelectedCallable<'_, P>,
    candidate: &VerifiedSelectedCallable<'_, Q>,
) -> Result<bool, String> {
    let view = build(source).map_err(|error| error.to_string())?;
    Ok(view.matches(candidate))
}

fn check_upstream(
    view: &super::model::AllocationView<'_>,
    environment: &MachineEnv,
) -> Result<(), String> {
    let options = RegallocOptions {
        validate_ssa: true,
        ..RegallocOptions::default()
    };
    let output = invoke_allocator(|| regalloc2::run(view, environment, &options))
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    let mut checker = Checker::new(view, environment);
    checker.prepare(&output);
    checker.run().map_err(|error| format!("{error:?}"))
}

fn neutral_environment() -> Result<MachineEnv, ViewBuildError> {
    let mut registers = [PRegSet::empty(), PRegSet::empty(), PRegSet::empty()];
    for class in [RegClass::Int, RegClass::Float] {
        for encoding in 0..8 {
            registers[class as usize].add(limits::physical_register(encoding, class)?);
        }
    }
    Ok(MachineEnv {
        preferred_regs_by_class: registers,
        non_preferred_regs_by_class: [PRegSet::empty(), PRegSet::empty(), PRegSet::empty()],
        scratch_by_class: [None; 3],
        fixed_stack_slots: vec![],
    })
}

fn environment_registers(classes: &[PRegSet; 3]) -> Vec<String> {
    classes
        .iter()
        .flat_map(|registers| registers.into_iter().map(register_name))
        .collect()
}

fn register_name(register: PReg) -> String {
    format!("{}:{}", class_name(register.class()), register.hw_enc())
}

fn operand_detail(operand: regalloc2::Operand) -> String {
    let kind = match operand.kind() {
        OperandKind::Use => "use",
        OperandKind::Def => "def",
    };
    let position = match operand.pos() {
        OperandPos::Early => "early",
        OperandPos::Late => "late",
    };
    let constraint = match operand.constraint() {
        OperandConstraint::Any => "any".to_owned(),
        OperandConstraint::Reg => "reg".to_owned(),
        OperandConstraint::Stack => "stack".to_owned(),
        OperandConstraint::FixedReg(register) => format!("fixed({})", register_name(register)),
        OperandConstraint::Reuse(input) => format!("reuse({input})"),
        OperandConstraint::Limit(limit) => format!("limit({limit})"),
    };
    format!(
        "{}:{}:{kind}:{position}:{constraint}",
        class_name(operand.vreg().class()),
        operand.vreg().vreg()
    )
}

fn block_origin(origin: BlockOrigin) -> String {
    match origin {
        BlockOrigin::Entry => "entry".to_owned(),
        BlockOrigin::Selected(block) => format!("selected:{block}"),
        BlockOrigin::EntryRoute { target } => format!("entry-route:{target}"),
        BlockOrigin::Edge(edge) => {
            format!("edge:{}:{}:{}", edge.source, edge.slot, edge.target)
        }
    }
}

fn instruction_origin(origin: InstructionOrigin) -> String {
    match origin {
        InstructionOrigin::EntryImport { input, value } => {
            format!("entry-import:{input}:{value}")
        }
        InstructionOrigin::Selected { block, ordinal } => {
            format!("selected:{block}:{ordinal}")
        }
        InstructionOrigin::SelectedTerminal { block } => format!("terminal:{block}"),
        InstructionOrigin::FixedCopy {
            block,
            instruction,
            slot,
            value,
        } => format!("fixed-copy:{block}:{instruction:?}:{slot}:{value}"),
        InstructionOrigin::AbiProxy {
            block,
            instruction,
            slot,
            value,
            kind,
        } => format!("abi-{kind:?}:{block}:{instruction:?}:{slot}:{value}"),
        InstructionOrigin::EntryRouteValue { target, parameter } => {
            format!("entry-route-value:{target}:{parameter}")
        }
        InstructionOrigin::EntryRoute { target } => format!("entry-route:{target}"),
        InstructionOrigin::Edge(edge) => {
            format!("edge:{}:{}:{}", edge.source, edge.slot, edge.target)
        }
    }
}

fn operand_origin(origin: OperandOrigin) -> String {
    match origin {
        OperandOrigin::EntryInput { input, value } => {
            format!("EntryInput {{ input: {input}, value: {value} }}")
        }
        OperandOrigin::Selected {
            block,
            instruction,
            slot,
        } => format!("Selected {{ block: {block}, instruction: {instruction:?}, slot: {slot} }}"),
        OperandOrigin::EntryRouteParameter { target, parameter } => {
            format!("EntryRouteParameter {{ target: {target}, parameter: {parameter} }}")
        }
        OperandOrigin::AbiProxy {
            block,
            instruction,
            slot,
            value,
            kind,
        } => format!(
            "AbiProxy {{ block: {block}, instruction: {instruction:?}, slot: {slot}, value: {value}, kind: {kind:?} }}"
        ),
        OperandOrigin::FixedCopy {
            block,
            instruction,
            slot,
            value,
        } => format!(
            "FixedCopy {{ block: {block}, instruction: {instruction:?}, slot: {slot}, value: {value} }}"
        ),
        OperandOrigin::Scratch {
            block,
            instruction,
            slot,
        } => format!("Scratch {{ block: {block}, instruction: {instruction:?}, slot: {slot} }}"),
    }
}

fn class_name(class: RegClass) -> &'static str {
    match class {
        RegClass::Int => "int",
        RegClass::Float => "float",
        RegClass::Vector => "vector",
    }
}
