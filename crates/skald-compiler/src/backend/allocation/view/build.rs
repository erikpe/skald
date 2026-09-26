use super::{
    model::{
        AbiProxyKind, AllocationView, BlockData, BlockOrigin, InstructionData, InstructionOrigin,
        OperandOrigin, SelectedEdge, ViewBuildError,
    },
    order,
    target::{MappedInstruction, Neutral, Target},
};
use crate::backend::{
    allocation::limits,
    graph::{DefinitionSite, GraphDescription, GraphView, TypedUse},
    selected::{
        BankKind, OperandRole, Payload, Representation, SelectedFact, SelectedReceipt,
        VerifiedSelectedCallable,
    },
};
use regalloc2::{
    Block, Inst, Operand, OperandConstraint, OperandKind, OperandPos, PRegSet, RegClass, VReg,
};

struct PendingEdge {
    target: usize,
    arguments: Vec<VReg>,
    origin: Option<SelectedEdge>,
}

struct PendingBlock {
    origin: BlockOrigin,
    parameters: Vec<VReg>,
    instructions: Vec<InstructionData>,
    successors: Vec<PendingEdge>,
}

pub(super) fn build<'p, P: Payload>(
    selected: &VerifiedSelectedCallable<'p, P>,
) -> Result<AllocationView<'p>, ViewBuildError> {
    build_with(selected, &Neutral)
}

pub(super) fn build_with<'p, P: Payload, T: Target<P>>(
    selected: &VerifiedSelectedCallable<'p, P>,
    target: &T,
) -> Result<AllocationView<'p>, ViewBuildError> {
    if selected.analysis().is_err() {
        return Err(ViewBuildError::InvalidSelectedGraph);
    }
    let description = selected
        .draft()
        .describe()
        .map_err(|_| ViewBuildError::InvalidSelectedGraph)?;
    let operands = collect_operands(selected, description.blocks.len(), target)?;
    let bindings = selected
        .draft()
        .abi()
        .map(|abi| abi.inputs())
        .unwrap_or(&[]);
    let entry_constraints = description
        .inputs
        .iter()
        .enumerate()
        .map(|(input, &(_, representation))| {
            target.entry_constraint(representation, bindings.get(input))
        })
        .collect::<Result<Vec<_>, _>>()?;
    build_description(selected.receipt(), description, operands, entry_constraints)
}

fn entry_import_order(constraints: &[OperandConstraint]) -> Vec<usize> {
    let mut inputs = (0..constraints.len()).collect::<Vec<_>>();
    inputs.sort_by_key(|&input| {
        (
            !matches!(constraints[input], OperandConstraint::FixedReg(_)),
            input,
        )
    });
    inputs
}

fn build_description<'p>(
    receipt: SelectedReceipt<'p>,
    graph: GraphDescription<Representation>,
    selected_operands: SelectedOperands,
    entry_constraints: Vec<OperandConstraint>,
) -> Result<AllocationView<'p>, ViewBuildError> {
    validate(&graph)?;
    let entry = graph.entry.ok_or(ViewBuildError::MissingEntry)?;
    let successors = graph
        .blocks
        .iter()
        .map(|block| {
            block
                .terminal
                .as_ref()
                .expect("validated terminal")
                .1
                .iter()
                .map(|edge| edge.target)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let order = order::reverse_postorder(entry, &successors);

    let selected_values = graph
        .values
        .iter()
        .enumerate()
        .map(|(value, record)| {
            limits::virtual_register(value, register_class(record.ty, value)?)
                .map_err(ViewBuildError::from)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let fixed_copy_inputs = fixed_copy_inputs(&selected_operands, &graph);
    let routed_vregs =
        order
            .unreachable_roots
            .iter()
            .try_fold(selected_values.len(), |count, &root| {
                limits::expanded_virtual_register_count(
                    count,
                    graph.blocks[root]
                        .parameters
                        .as_ref()
                        .expect("validated parameters")
                        .len(),
                )
            })?;
    let num_vregs = selected_operands
        .instructions
        .iter()
        .flatten()
        .chain(&selected_operands.terminals)
        .try_fold(routed_vregs, |count, instruction| {
            limits::expanded_virtual_register_count(
                count,
                instruction.scratches.len() + fixed_copy_count(instruction),
            )
        })?;
    let mut next_vreg = selected_values.len();

    let mut blocks = vec![PendingBlock {
        origin: BlockOrigin::Entry,
        parameters: vec![],
        instructions: entry_import_order(&entry_constraints)
            .into_iter()
            .map(|input| {
                let (value, _) = graph.inputs[input];
                mapped_instruction_data(
                    vec![Operand::new(
                        selected_values[value],
                        entry_constraints[input],
                        OperandKind::Def,
                        OperandPos::Late,
                    )],
                    vec![OperandOrigin::EntryInput { input, value }],
                    InstructionOrigin::EntryImport { input, value },
                    PRegSet::empty(),
                    None,
                    false,
                    false,
                )
            })
            .collect::<Result<_, _>>()?,
        successors: vec![],
    }];

    let mut selected_blocks = vec![Block::invalid(); graph.blocks.len()];
    for &selected_block in &order.blocks {
        let adapter_block = limits::block(blocks.len())?;
        selected_blocks[selected_block] = adapter_block;
        blocks.push(PendingBlock {
            origin: BlockOrigin::Selected(selected_block),
            parameters: graph.blocks[selected_block]
                .parameters
                .as_ref()
                .expect("validated parameters")
                .iter()
                .map(|&value| selected_values[value])
                .collect(),
            instructions: vec![],
            successors: vec![],
        });
    }

    for &selected_block in &order.blocks {
        let adapter_block = selected_blocks[selected_block].index();
        let source = &graph.blocks[selected_block];
        let (_, edges) = source.terminal.as_ref().expect("validated terminal");
        for (ordinal, _) in source.instructions.iter().enumerate() {
            blocks[adapter_block]
                .instructions
                .extend(selected_instruction_data(
                    &selected_operands.instructions[selected_block][ordinal],
                    &selected_values,
                    &fixed_copy_inputs,
                    &mut next_vreg,
                    SelectedInstructionSite {
                        origin: InstructionOrigin::Selected {
                            block: selected_block,
                            ordinal,
                        },
                        instruction: Some(ordinal),
                        branch: false,
                        ret: false,
                    },
                )?);
        }
        blocks[adapter_block]
            .instructions
            .extend(selected_instruction_data(
                &selected_operands.terminals[selected_block],
                &selected_values,
                &fixed_copy_inputs,
                &mut next_vreg,
                SelectedInstructionSite {
                    origin: InstructionOrigin::SelectedTerminal {
                        block: selected_block,
                    },
                    instruction: None,
                    branch: !edges.is_empty(),
                    ret: edges.is_empty(),
                },
            )?);
        blocks[adapter_block].successors = edges
            .iter()
            .enumerate()
            .map(|(slot, edge)| PendingEdge {
                target: selected_blocks[edge.target].index(),
                arguments: edge
                    .arguments
                    .iter()
                    .map(|argument| selected_values[argument.value])
                    .collect(),
                origin: Some(SelectedEdge {
                    source: selected_block,
                    slot,
                    target: edge.target,
                }),
            })
            .collect();
    }

    let mut entry_successors = vec![PendingEdge {
        target: selected_blocks[entry].index(),
        arguments: vec![],
        origin: None,
    }];
    for &root in &order.unreachable_roots {
        let target = selected_blocks[root].index();
        let route_block = limits::block(blocks.len())?.index();
        let mut route_values = Vec::new();
        let mut instructions = Vec::new();
        for (parameter, &selected_value) in graph.blocks[root]
            .parameters
            .as_ref()
            .expect("validated parameters")
            .iter()
            .enumerate()
        {
            let class = selected_values[selected_value].class();
            let value = limits::virtual_register(next_vreg, class)?;
            next_vreg += 1;
            route_values.push(value);
            instructions.push(instruction_data(
                vec![],
                vec![value],
                vec![OperandOrigin::EntryRouteParameter {
                    target: root,
                    parameter,
                }],
                InstructionOrigin::EntryRouteValue {
                    target: root,
                    parameter,
                },
                false,
                false,
            )?);
        }
        instructions.push(instruction_data(
            vec![],
            vec![],
            vec![],
            InstructionOrigin::EntryRoute { target: root },
            true,
            false,
        )?);
        blocks.push(PendingBlock {
            origin: BlockOrigin::EntryRoute { target: root },
            parameters: vec![],
            instructions,
            successors: vec![PendingEdge {
                target,
                arguments: route_values,
                origin: None,
            }],
        });
        entry_successors.push(PendingEdge {
            target: route_block,
            arguments: vec![],
            origin: None,
        });
    }
    blocks[0].instructions.push(instruction_data(
        vec![],
        vec![],
        vec![],
        InstructionOrigin::EntryRoute { target: entry },
        true,
        false,
    )?);
    blocks[0].successors = entry_successors;
    debug_assert_eq!(next_vreg, num_vregs);

    split_critical_edges(&mut blocks)?;
    let block_remap = restore_reverse_postorder(&mut blocks)?;
    for block in &mut selected_blocks {
        *block = Block::new(block_remap[block.index()]);
    }
    finish(
        receipt,
        blocks,
        selected_values,
        fixed_copy_inputs,
        selected_blocks,
        num_vregs,
        graph.blocks.len(),
    )
}

struct SelectedOperands {
    instructions: Vec<Vec<MappedInstruction>>,
    terminals: Vec<MappedInstruction>,
}

fn fixed_copy_inputs(
    selected: &SelectedOperands,
    graph: &GraphDescription<Representation>,
) -> Vec<usize> {
    let mut inputs = selected
        .instructions
        .iter()
        .flatten()
        .chain(&selected.terminals)
        .flat_map(|instruction| {
            instruction
                .operands
                .iter()
                .enumerate()
                .filter(|(index, operand)| {
                    requires_fixed_copy(instruction, *index)
                        && matches!(
                            graph.values[operand.value].definition,
                            Some(DefinitionSite::EntryInput(_))
                        )
                })
                .map(|(_, operand)| operand.value)
        })
        .collect::<Vec<_>>();
    inputs.sort_unstable();
    inputs.dedup();
    inputs
}

fn collect_operands<P: Payload, T: Target<P>>(
    selected: &VerifiedSelectedCallable<'_, P>,
    block_count: usize,
    target: &T,
) -> Result<SelectedOperands, ViewBuildError> {
    let mut instructions = (0..block_count).map(|_| vec![]).collect::<Vec<_>>();
    let mut terminals = (0..block_count)
        .map(|_| None)
        .collect::<Vec<Option<MappedInstruction>>>();
    selected.visit(|fact| {
        match fact {
            SelectedFact::Instruction {
                block,
                ordinal,
                payload,
            } => {
                let block_instructions = instructions
                    .get_mut(block.index())
                    .ok_or(ViewBuildError::InvalidSelectedGraph)?;
                if block_instructions.len() != ordinal {
                    return Err(ViewBuildError::InvalidSelectedGraph);
                }
                block_instructions.push(target.instruction(payload)?);
            }
            SelectedFact::Terminal {
                block,
                payload: Some(payload),
                ..
            } => {
                *terminals
                    .get_mut(block.index())
                    .ok_or(ViewBuildError::InvalidSelectedGraph)? =
                    Some(target.instruction(payload)?);
            }
            SelectedFact::Terminal { payload: None, .. } => {
                return Err(ViewBuildError::InvalidSelectedGraph)
            }
            _ => {}
        }
        Ok(())
    })?;
    let terminals = terminals
        .into_iter()
        .map(|terminal| terminal.ok_or(ViewBuildError::InvalidSelectedGraph))
        .collect::<Result<_, _>>()?;
    Ok(SelectedOperands {
        instructions,
        terminals,
    })
}

fn fixed_copy_count(selected: &MappedInstruction) -> usize {
    selected
        .operands
        .iter()
        .enumerate()
        .filter(|(index, _)| requires_fixed_copy(selected, *index))
        .count()
}

fn requires_fixed_copy(selected: &MappedInstruction, index: usize) -> bool {
    let operand = &selected.operands[index];
    let OperandConstraint::FixedReg(register) = operand.constraint else {
        return false;
    };
    operand.role == OperandRole::Use
        && operand.abi_slot.is_none()
        && selected.operands.iter().any(|other| {
            other.role == OperandRole::Use
                && other.abi_slot.is_none()
                && other.value == operand.value
                && matches!(
                    other.constraint,
                    OperandConstraint::FixedReg(other_register) if other_register != register
                )
        })
}

struct SelectedInstructionSite {
    origin: InstructionOrigin,
    instruction: Option<usize>,
    branch: bool,
    ret: bool,
}

fn selected_instruction_data(
    selected: &MappedInstruction,
    values: &[VReg],
    fixed_copy_inputs: &[usize],
    next_vreg: &mut usize,
    site: SelectedInstructionSite,
) -> Result<Vec<InstructionData>, ViewBuildError> {
    let SelectedInstructionSite {
        origin,
        instruction,
        branch,
        ret,
    } = site;
    let block = match origin {
        InstructionOrigin::Selected { block, .. }
        | InstructionOrigin::SelectedTerminal { block } => block,
        _ => unreachable!("selected operand mapping requires a selected coordinate"),
    };
    let mut before = Vec::new();
    let mut operands = Vec::with_capacity(selected.operands.len() + selected.scratches.len());
    let mut origins = Vec::with_capacity(operands.capacity());
    let mut after = Vec::new();
    for (index, operand) in selected.operands.iter().enumerate() {
        let selected_value = *values
            .get(operand.value)
            .ok_or(ViewBuildError::InvalidValue {
                value: operand.value,
            })?;
        if operand.abi_slot.is_some() {
            let kind = match operand.role {
                OperandRole::Use => AbiProxyKind::Export,
                OperandRole::Definition => AbiProxyKind::Import,
            };
            let proxy = mapped_instruction_data(
                vec![Operand::new(
                    selected_value,
                    OperandConstraint::Reg,
                    match operand.role {
                        OperandRole::Use => OperandKind::Use,
                        OperandRole::Definition => OperandKind::Def,
                    },
                    match operand.role {
                        OperandRole::Use => OperandPos::Early,
                        OperandRole::Definition => OperandPos::Late,
                    },
                )],
                vec![OperandOrigin::AbiProxy {
                    block,
                    instruction,
                    slot: operand.slot,
                    value: operand.value,
                    kind,
                }],
                InstructionOrigin::AbiProxy {
                    block,
                    instruction,
                    slot: operand.slot,
                    value: operand.value,
                    kind,
                },
                PRegSet::empty(),
                Some(match kind {
                    AbiProxyKind::Export => "abi-export",
                    AbiProxyKind::Import => "abi-import",
                }),
                false,
                false,
            )?;
            match kind {
                AbiProxyKind::Export => before.push(proxy),
                AbiProxyKind::Import => after.push(proxy),
            }
            continue;
        }
        let value = if requires_fixed_copy(selected, index) {
            let OperandConstraint::FixedReg(register) = operand.constraint else {
                unreachable!("fixed-copy predicate requires a fixed register")
            };
            let proxy = limits::virtual_register(*next_vreg, selected_value.class())?;
            *next_vreg += 1;
            let proxy_origin = OperandOrigin::FixedCopy {
                block,
                instruction,
                slot: operand.slot,
                value: operand.value,
            };
            let (proxy_operands, proxy_origins) = if fixed_copy_inputs.contains(&operand.value) {
                (
                    vec![Operand::new(
                        proxy,
                        OperandConstraint::FixedReg(register),
                        OperandKind::Def,
                        OperandPos::Late,
                    )],
                    vec![proxy_origin],
                )
            } else {
                (
                    vec![
                        Operand::new(
                            selected_value,
                            OperandConstraint::Reg,
                            OperandKind::Use,
                            OperandPos::Early,
                        ),
                        Operand::new(
                            proxy,
                            OperandConstraint::FixedReg(register),
                            OperandKind::Def,
                            OperandPos::Late,
                        ),
                    ],
                    vec![proxy_origin, proxy_origin],
                )
            };
            before.push(mapped_instruction_data(
                proxy_operands,
                proxy_origins,
                InstructionOrigin::FixedCopy {
                    block,
                    instruction,
                    slot: operand.slot,
                    value: operand.value,
                },
                PRegSet::empty(),
                Some("fixed-copy"),
                false,
                false,
            )?);
            proxy
        } else {
            selected_value
        };
        operands.push(Operand::new(
            value,
            operand.constraint,
            match operand.role {
                OperandRole::Use => OperandKind::Use,
                OperandRole::Definition => OperandKind::Def,
            },
            operand.position,
        ));
        origins.push(OperandOrigin::Selected {
            block,
            instruction,
            slot: operand.slot,
        });
    }
    for scratch in &selected.scratches {
        let value = limits::virtual_register(*next_vreg, scratch.class)?;
        *next_vreg += 1;
        operands.push(Operand::new(
            value,
            OperandConstraint::FixedReg(scratch.register),
            OperandKind::Def,
            OperandPos::Early,
        ));
        origins.push(OperandOrigin::Scratch {
            block,
            instruction,
            slot: scratch.slot,
        });
    }
    before.push(mapped_instruction_data(
        operands,
        origins,
        origin,
        selected.clobbers,
        selected.family,
        branch,
        ret,
    )?);
    before.extend(after);
    Ok(before)
}

fn validate(graph: &GraphDescription<Representation>) -> Result<(), ViewBuildError> {
    let entry = graph.entry.ok_or(ViewBuildError::MissingEntry)?;
    if entry >= graph.blocks.len() {
        return Err(ViewBuildError::InvalidEntry);
    }
    let mut definitions = vec![None; graph.values.len()];
    let mut define = |value: usize, site: DefinitionSite| -> Result<(), ViewBuildError> {
        let record = graph
            .values
            .get(value)
            .ok_or(ViewBuildError::InvalidValue { value })?;
        if definitions[value].replace(site).is_some() {
            return Err(ViewBuildError::DuplicateDefinition { value });
        }
        if record.definition != Some(site) {
            return Err(ViewBuildError::DefinitionMismatch { value });
        }
        Ok(())
    };
    for (component, &(value, ty)) in graph.inputs.iter().enumerate() {
        define(value, DefinitionSite::EntryInput(component))?;
        require_type(graph, value, ty)?;
    }
    for (block, data) in graph.blocks.iter().enumerate() {
        let parameters = data
            .parameters
            .as_ref()
            .ok_or(ViewBuildError::InvalidSelectedGraph)?;
        if block == entry && !parameters.is_empty() {
            return Err(ViewBuildError::InvalidEntry);
        }
        for (ordinal, &value) in parameters.iter().enumerate() {
            define(value, DefinitionSite::Parameter { block, ordinal })?;
        }
        for (instruction, data) in data.instructions.iter().enumerate() {
            validate_uses(graph, &data.uses)?;
            for (ordinal, &(value, ty)) in data.results.iter().enumerate() {
                define(
                    value,
                    DefinitionSite::Result {
                        block,
                        instruction,
                        ordinal,
                    },
                )?;
                require_type(graph, value, ty)?;
            }
        }
        let (uses, edges) = data
            .terminal
            .as_ref()
            .ok_or(ViewBuildError::MissingTerminator { block })?;
        validate_uses(graph, uses)?;
        for (slot, edge) in edges.iter().enumerate() {
            let target = graph
                .blocks
                .get(edge.target)
                .ok_or(ViewBuildError::InvalidTarget { block, slot })?;
            let target_parameters = target
                .parameters
                .as_ref()
                .ok_or(ViewBuildError::InvalidSelectedGraph)?;
            if edge.arguments.len() != target_parameters.len() {
                return Err(ViewBuildError::EdgeArity { block, slot });
            }
            for (operand, (&parameter, argument)) in
                target_parameters.iter().zip(&edge.arguments).enumerate()
            {
                validate_use(graph, argument)?;
                let parameter_ty = graph
                    .values
                    .get(parameter)
                    .ok_or(ViewBuildError::InvalidValue { value: parameter })?
                    .ty;
                let argument_ty = graph.values[argument.value].ty;
                if parameter_ty != argument_ty {
                    return Err(ViewBuildError::EdgeType {
                        block,
                        slot,
                        operand,
                    });
                }
            }
        }
    }
    if let Some(value) = definitions.iter().position(Option::is_none) {
        return Err(ViewBuildError::MissingDefinition { value });
    }
    for (value, record) in graph.values.iter().enumerate() {
        if record.definition != definitions[value] {
            return Err(ViewBuildError::DefinitionMismatch { value });
        }
        register_class(record.ty, value)?;
    }
    Ok(())
}

fn validate_uses(
    graph: &GraphDescription<Representation>,
    uses: &[TypedUse<Representation>],
) -> Result<(), ViewBuildError> {
    for used in uses {
        validate_use(graph, used)?;
        if let Some(expected) = used.expected {
            require_type(graph, used.value, expected)?;
        }
    }
    Ok(())
}

fn validate_use(
    graph: &GraphDescription<Representation>,
    used: &TypedUse<Representation>,
) -> Result<(), ViewBuildError> {
    graph
        .values
        .get(used.value)
        .map(|_| ())
        .ok_or(ViewBuildError::InvalidValue { value: used.value })
}

fn require_type(
    graph: &GraphDescription<Representation>,
    value: usize,
    expected: Representation,
) -> Result<(), ViewBuildError> {
    match graph.values.get(value) {
        Some(record) if record.ty == expected => Ok(()),
        Some(_) => Err(ViewBuildError::DefinitionMismatch { value }),
        None => Err(ViewBuildError::InvalidValue { value }),
    }
}

fn register_class(
    representation: Representation,
    value: usize,
) -> Result<RegClass, ViewBuildError> {
    match representation.bank() {
        BankKind::Integer => Ok(RegClass::Int),
        BankKind::Float => Ok(RegClass::Float),
        #[allow(unreachable_patterns)]
        _ => Err(ViewBuildError::UnsupportedValueClass { value }),
    }
}

fn instruction_data(
    uses: impl IntoIterator<Item = VReg>,
    definitions: impl IntoIterator<Item = VReg>,
    operand_origins: Vec<OperandOrigin>,
    origin: InstructionOrigin,
    branch: bool,
    ret: bool,
) -> Result<InstructionData, ViewBuildError> {
    let mut operands = uses
        .into_iter()
        .map(|value| {
            Operand::new(
                value,
                OperandConstraint::Any,
                OperandKind::Use,
                OperandPos::Early,
            )
        })
        .collect::<Vec<_>>();
    operands.extend(definitions.into_iter().map(|value| {
        Operand::new(
            value,
            OperandConstraint::Any,
            OperandKind::Def,
            OperandPos::Late,
        )
    }));
    mapped_instruction_data(
        operands,
        operand_origins,
        origin,
        PRegSet::empty(),
        None,
        branch,
        ret,
    )
}

fn mapped_instruction_data(
    operands: Vec<Operand>,
    operand_origins: Vec<OperandOrigin>,
    origin: InstructionOrigin,
    clobbers: PRegSet,
    family: Option<&'static str>,
    branch: bool,
    ret: bool,
) -> Result<InstructionData, ViewBuildError> {
    limits::operand_count(operands.len())?;
    debug_assert_eq!(operands.len(), operand_origins.len());
    Ok(InstructionData {
        operands,
        operand_origins,
        origin,
        clobbers,
        family,
        branch,
        ret,
    })
}

fn split_critical_edges(blocks: &mut Vec<PendingBlock>) -> Result<(), ViewBuildError> {
    let mut predecessor_counts = vec![0usize; blocks.len()];
    for block in blocks.iter() {
        for edge in &block.successors {
            predecessor_counts[edge.target] += 1;
        }
    }
    let original_blocks = blocks.len();
    for source in 0..original_blocks {
        let successor_count = blocks[source].successors.len();
        for slot in 0..successor_count {
            let target = blocks[source].successors[slot].target;
            if successor_count <= 1 || predecessor_counts[target] <= 1 {
                continue;
            }
            let Some(origin) = blocks[source].successors[slot].origin else {
                continue;
            };
            let arguments = std::mem::take(&mut blocks[source].successors[slot].arguments);
            let edge_block = limits::block(blocks.len())?.index();
            blocks[source].successors[slot].target = edge_block;
            blocks.push(PendingBlock {
                origin: BlockOrigin::Edge(origin),
                parameters: vec![],
                instructions: vec![instruction_data(
                    vec![],
                    vec![],
                    vec![],
                    InstructionOrigin::Edge(origin),
                    true,
                    false,
                )?],
                successors: vec![PendingEdge {
                    target,
                    arguments,
                    origin: Some(origin),
                }],
            });
        }
    }
    Ok(())
}

fn restore_reverse_postorder(blocks: &mut Vec<PendingBlock>) -> Result<Vec<usize>, ViewBuildError> {
    let successors = blocks
        .iter()
        // Reverse DFS visitation so the final postorder reversal retains the
        // declared successor order, including parallel edge-block slots.
        .map(|block| {
            block
                .successors
                .iter()
                .rev()
                .map(|edge| edge.target)
                .collect()
        })
        .collect::<Vec<Vec<_>>>();
    let order = order::reverse_postorder(0, &successors);
    if !order.unreachable_roots.is_empty() {
        return Err(ViewBuildError::InvalidSelectedGraph);
    }
    let mut remap = vec![0; blocks.len()];
    for (new, &old) in order.blocks.iter().enumerate() {
        remap[old] = new;
    }
    let mut pending = std::mem::take(blocks)
        .into_iter()
        .map(Some)
        .collect::<Vec<_>>();
    for old in order.blocks {
        let mut block = pending[old].take().expect("block appears once in RPO");
        for edge in &mut block.successors {
            edge.target = remap[edge.target];
        }
        blocks.push(block);
    }
    Ok(remap)
}

fn finish<'p>(
    receipt: SelectedReceipt<'p>,
    pending: Vec<PendingBlock>,
    selected_values: Vec<VReg>,
    fixed_copy_inputs: Vec<usize>,
    selected_blocks: Vec<Block>,
    num_vregs: usize,
    selected_block_count: usize,
) -> Result<AllocationView<'p>, ViewBuildError> {
    limits::expanded_block_count(0, pending.len())?;
    let mut blocks = Vec::with_capacity(pending.len());
    let mut instructions = Vec::new();
    let mut selected_instructions = vec![vec![]; selected_block_count];
    let mut selected_terminals = vec![Inst::invalid(); selected_block_count];

    for (block_index, block) in pending.into_iter().enumerate() {
        let first_instruction = instructions.len();
        for data in block.instructions {
            let instruction = limits::instruction(instructions.len())?;
            match data.origin {
                InstructionOrigin::Selected { block, .. } => {
                    selected_instructions[block].push(instruction)
                }
                InstructionOrigin::SelectedTerminal { block } => {
                    selected_terminals[block] = instruction
                }
                _ => {}
            }
            instructions.push(data);
        }
        let instruction_count = instructions.len() - first_instruction;
        debug_assert!(instruction_count > 0);
        blocks.push(BlockData {
            first_instruction,
            instruction_count,
            successors: block
                .successors
                .iter()
                .map(|edge| Block::new(edge.target))
                .collect(),
            predecessors: vec![],
            parameters: block.parameters,
            branch_arguments: block
                .successors
                .into_iter()
                .map(|edge| edge.arguments)
                .collect(),
            origin: block.origin,
        });
        debug_assert_eq!(blocks.len(), block_index + 1);
    }
    limits::expanded_instruction_count(0, instructions.len())?;
    for source in 0..blocks.len() {
        for target in blocks[source].successors.clone() {
            blocks[target.index()].predecessors.push(Block::new(source));
        }
    }
    let mut vreg_classes = vec![None; num_vregs];
    for &value in &selected_values {
        record_vreg_class(&mut vreg_classes, value)?;
    }
    for block in &blocks {
        for &value in &block.parameters {
            record_vreg_class(&mut vreg_classes, value)?;
        }
        for arguments in &block.branch_arguments {
            for &value in arguments {
                record_vreg_class(&mut vreg_classes, value)?;
            }
        }
    }
    for operand in instructions
        .iter()
        .flat_map(|instruction| &instruction.operands)
    {
        record_vreg_class(&mut vreg_classes, operand.vreg())?;
    }
    let debug_value_labels = vreg_classes
        .into_iter()
        .enumerate()
        .map(|(value, class)| {
            Ok((
                limits::virtual_register(
                    value,
                    class.ok_or(ViewBuildError::InvalidValue { value })?,
                )?,
                Inst::new(0),
                Inst::new(instructions.len()),
                value as u32,
            ))
        })
        .collect::<Result<Vec<_>, ViewBuildError>>()?;
    Ok(AllocationView {
        receipt,
        blocks,
        instructions,
        selected_values,
        fixed_copy_inputs,
        selected_blocks,
        selected_instructions,
        selected_terminals,
        num_vregs,
        debug_value_labels,
    })
}

fn record_vreg_class(classes: &mut [Option<RegClass>], value: VReg) -> Result<(), ViewBuildError> {
    let index = value.vreg();
    match classes.get_mut(index) {
        Some(slot @ None) => *slot = Some(value.class()),
        Some(Some(class)) if *class == value.class() => {}
        _ => return Err(ViewBuildError::InvalidValue { value: index }),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::{
        graph::{
            BlockDescription, EdgeDescription, GraphDescription, InstructionDescription, TypedUse,
            ValueDescription,
        },
        selected::RepresentationKind,
    };

    fn integer() -> Representation {
        Representation::new(RepresentationKind::Bits, 64).unwrap()
    }

    fn float() -> Representation {
        Representation::new(RepresentationKind::Float, 64).unwrap()
    }

    fn terminal(edges: Vec<EdgeDescription<Representation>>) -> BlockDescription<Representation> {
        BlockDescription {
            parameters: Some(vec![]),
            instructions: vec![],
            terminal: Some((vec![], edges)),
        }
    }

    fn valid_graph() -> GraphDescription<Representation> {
        GraphDescription {
            entry: Some(0),
            inputs: vec![(0, integer())],
            values: vec![ValueDescription {
                ty: integer(),
                definition: Some(DefinitionSite::EntryInput(0)),
                origin: None,
            }],
            blocks: vec![terminal(vec![])],
        }
    }

    #[test]
    fn fixed_entry_imports_precede_stack_imports_stably() {
        let fixed =
            OperandConstraint::FixedReg(limits::physical_register(0, RegClass::Int).unwrap());
        assert_eq!(
            entry_import_order(&[OperandConstraint::Reg, fixed, OperandConstraint::Reg, fixed]),
            vec![1, 3, 0, 2]
        );
    }

    #[test]
    fn adapter_validation_rejects_malformed_ssa_before_dependency_use() {
        let mut graph = valid_graph();
        graph.blocks[0].terminal = None;
        assert_eq!(
            validate(&graph),
            Err(ViewBuildError::MissingTerminator { block: 0 })
        );

        let mut graph = valid_graph();
        graph.blocks[0].instructions = vec![
            InstructionDescription {
                uses: vec![],
                results: vec![(0, integer())],
            },
            InstructionDescription {
                uses: vec![],
                results: vec![(0, integer())],
            },
        ];
        assert_eq!(
            validate(&graph),
            Err(ViewBuildError::DuplicateDefinition { value: 0 })
        );

        let mut graph = valid_graph();
        graph.blocks[0].instructions.push(InstructionDescription {
            uses: vec![TypedUse {
                value: 1,
                expected: Some(integer()),
            }],
            results: vec![],
        });
        assert_eq!(
            validate(&graph),
            Err(ViewBuildError::InvalidValue { value: 1 })
        );
    }

    #[test]
    fn adapter_validation_rechecks_edge_arity_and_types() {
        let mut graph = valid_graph();
        graph.values.push(ValueDescription {
            ty: integer(),
            definition: Some(DefinitionSite::Parameter {
                block: 1,
                ordinal: 0,
            }),
            origin: None,
        });
        let mut target = terminal(vec![]);
        target.parameters = Some(vec![1]);
        graph.blocks.push(target);
        graph.blocks[0].terminal = Some((
            vec![],
            vec![EdgeDescription {
                target: 1,
                arguments: vec![],
            }],
        ));
        assert_eq!(
            validate(&graph),
            Err(ViewBuildError::EdgeArity { block: 0, slot: 0 })
        );

        graph.blocks[0].terminal = Some((
            vec![],
            vec![EdgeDescription {
                target: 1,
                arguments: vec![TypedUse {
                    value: 0,
                    expected: None,
                }],
            }],
        ));
        graph.values[1].ty = float();
        assert_eq!(
            validate(&graph),
            Err(ViewBuildError::EdgeType {
                block: 0,
                slot: 0,
                operand: 0,
            })
        );
    }
}
