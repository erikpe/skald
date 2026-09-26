use super::{
    facts::Facts,
    identity::{self, IdentityMap, ResolvedEdit},
    report::{AllocationReport, AllocationTimings},
    AllocationPilotError,
};
use crate::backend::allocation::view::{
    AbiProxyKind, BlockOrigin, InstructionOrigin, OperandOrigin, TargetView,
};
use crate::backend::{
    graph::SelectedValueId,
    placement::{
        finalize_preservation, Assignment, Location, PlacementDraft, PlacementTarget, Site,
        Transfer, TransferKind, TransferPoint, TransferValue,
    },
    selected::{AbiLocation, Payload, Representation, VerifiedSelectedCallable, ViewId},
    x86_64_sysv::SelectedInstruction,
};
use regalloc2::{Allocation, Output, PReg, ProgPoint};
use std::collections::BTreeMap;

struct OrderedTransfer {
    point: TransferPoint,
    adapter_point: ProgPoint,
    priority: u8,
    order: usize,
    transfer: Transfer,
}

pub(super) fn draft<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target: &impl PlacementTarget,
    target_view: &TargetView<'p>,
    output: &Output,
    evidence: bool,
    timings: AllocationTimings,
) -> Result<
    (
        PlacementDraft<'s, 'p, SelectedInstruction>,
        Option<AllocationReport>,
    ),
    AllocationPilotError,
> {
    let facts = Facts::collect(selected);
    let identities = IdentityMap::new(&facts, target_view)?;
    let edits = identity::resolve(&facts, target_view, output, &identities)?;
    let mut draft = PlacementDraft::new(selected);
    let spills = SpillCatalog::build(&mut draft, output, &identities, &edits, &facts, target_view)?;

    let mut transfers =
        assign_operands(&mut draft, selected, target_view, output, &facts, &spills)?;
    transfers.extend(assign_inputs(
        &mut draft,
        selected,
        target_view,
        output,
        &facts,
        &spills,
    )?);
    assign_parameters_and_edges(
        &mut draft,
        selected,
        target_view,
        output,
        &edits,
        &facts,
        &spills,
    )?;
    for &edit in &edits {
        if edit.omit {
            continue;
        }
        let order = transfers.len();
        transfers.push(OrderedTransfer {
            point: edit.point,
            adapter_point: edit.adapter_point,
            priority: 1,
            order,
            transfer: Transfer {
                value: TransferValue::Selected(edit.value),
                source: location(
                    selected,
                    target_view,
                    &spills,
                    edit.from,
                    edit.representation,
                    edit.value,
                )?,
                destination: location(
                    selected,
                    target_view,
                    &spills,
                    edit.to,
                    edit.representation,
                    edit.value,
                )?,
                source_representation: edit.representation,
                destination_representation: edit.representation,
                kind: TransferKind::Copy,
                scratch: vec![],
            },
        });
    }
    transfers.sort_by_key(|transfer| {
        (
            transfer.point,
            transfer.adapter_point,
            transfer.priority,
            transfer.order,
        )
    });
    for ordered in transfers {
        draft.transfer(ordered.point, ordered.transfer);
    }
    let draft = finalize_preservation(draft, target).map_err(AllocationPilotError::Check)?;
    let report = evidence
        .then(|| {
            AllocationReport::collect(selected, target_view, output, &identities, &draft, timings)
        })
        .transpose()?;
    Ok((draft, report))
}

struct SpillCatalog {
    views: BTreeMap<(usize, Representation), Location>,
    fixed_copy_homes: BTreeMap<SelectedValueId, Location>,
}

impl SpillCatalog {
    fn build<P>(
        draft: &mut PlacementDraft<'_, '_, P>,
        output: &Output,
        identities: &IdentityMap,
        edits: &[ResolvedEdit],
        facts: &Facts,
        target_view: &TargetView<'_>,
    ) -> Result<Self, AllocationPilotError> {
        let mut contributors =
            vec![BTreeMap::<SelectedValueId, Representation>::new(); output.num_spillslots];
        for &(label, _, _, allocation) in &output.debug_locations {
            if let (Some(slot), Some((value, representation))) =
                (allocation.as_stack(), identities.label(label))
            {
                let entries = contributors
                    .get_mut(slot.index())
                    .ok_or(AllocationPilotError::UnknownSpillSlot(slot.index()))?;
                entries.insert(value, representation);
            }
        }
        for edit in edits {
            for allocation in [edit.from, edit.to] {
                if let Some(slot) = allocation.as_stack() {
                    let entries = contributors
                        .get_mut(slot.index())
                        .ok_or(AllocationPilotError::UnknownSpillSlot(slot.index()))?;
                    entries.insert(edit.value, edit.representation);
                }
            }
        }

        let mut views = BTreeMap::new();
        for (dependency_slot, entries) in contributors.into_iter().enumerate() {
            if entries.is_empty() {
                return Err(AllocationPilotError::UnidentifiedSpillSlot(dependency_slot));
            }
            let representations = entries.values().copied().collect::<Vec<_>>();
            let values = entries.keys().copied().collect::<Vec<_>>();
            let slot = draft.spill_slot(representations.clone(), values);
            for representation in representations {
                views.insert(
                    (dependency_slot, representation),
                    draft
                        .spill_view(slot, representation)
                        .map_err(|_| AllocationPilotError::Draft)?,
                );
            }
        }
        let mut fixed_copy_homes = BTreeMap::new();
        for &value_index in &target_view.view.fixed_copy_inputs {
            let &(value, representation) = facts
                .values
                .get(value_index)
                .ok_or(AllocationPilotError::InvalidOrigin)?;
            let slot = draft.spill_slot(vec![representation], vec![value]);
            let home = draft
                .spill_view(slot, representation)
                .map_err(|_| AllocationPilotError::Draft)?;
            fixed_copy_homes.insert(value, home);
        }
        Ok(Self {
            views,
            fixed_copy_homes,
        })
    }

    fn fixed_copy_home(&self, value: SelectedValueId) -> Option<Location> {
        self.fixed_copy_homes.get(&value).copied()
    }

    fn location(
        &self,
        allocation: Allocation,
        representation: Representation,
    ) -> Result<Location, AllocationPilotError> {
        let slot = allocation
            .as_stack()
            .ok_or(AllocationPilotError::InvalidAllocation)?;
        self.views
            .get(&(slot.index(), representation))
            .copied()
            .ok_or(AllocationPilotError::UnknownSpillView {
                slot: slot.index(),
                representation,
            })
    }
}

fn assign_operands<'s, 'p>(
    draft: &mut PlacementDraft<'s, 'p, SelectedInstruction>,
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target_view: &TargetView<'p>,
    output: &Output,
    facts: &Facts,
    spills: &SpillCatalog,
) -> Result<Vec<OrderedTransfer>, AllocationPilotError> {
    let mut transfers = Vec::new();
    for (index, instruction) in target_view.view.instructions.iter().enumerate() {
        let adapter_instruction = regalloc2::Inst::new(index);
        let allocations = output.inst_allocs(adapter_instruction);
        if allocations.len() != instruction.operands.len()
            || allocations.len() != instruction.operand_origins.len()
        {
            return Err(AllocationPilotError::InvalidOrigin);
        }
        if let InstructionOrigin::FixedCopy {
            block,
            instruction: selected_instruction,
            slot,
            value,
        } = instruction.origin
        {
            let site = site(facts, block, selected_instruction);
            let fact = operand_fact(facts, site, slot)?;
            let selected_value = facts
                .values
                .get(value)
                .map(|fact| fact.0)
                .ok_or(AllocationPilotError::InvalidOrigin)?;
            if fact.value != selected_value
                || fact.role != crate::backend::selected::OperandRole::Use
            {
                return Err(AllocationPilotError::InvalidOrigin);
            }
            let (source, destination_allocation) = match allocations {
                [destination] => (
                    spills
                        .fixed_copy_home(selected_value)
                        .ok_or(AllocationPilotError::InvalidOrigin)?,
                    *destination,
                ),
                [source, destination] => (
                    location(
                        selected,
                        target_view,
                        spills,
                        *source,
                        fact.representation,
                        selected_value,
                    )?,
                    *destination,
                ),
                _ => return Err(AllocationPilotError::InvalidOrigin),
            };
            let destination = location(
                selected,
                target_view,
                spills,
                destination_allocation,
                fact.representation,
                selected_value,
            )?;
            if source != destination {
                let order = transfers.len();
                transfers.push(OrderedTransfer {
                    point: TransferPoint::Before(site),
                    adapter_point: ProgPoint::after(adapter_instruction),
                    priority: 2,
                    order,
                    transfer: Transfer {
                        value: TransferValue::Selected(selected_value),
                        source,
                        destination,
                        source_representation: fact.representation,
                        destination_representation: fact.representation,
                        kind: TransferKind::Copy,
                        scratch: vec![],
                    },
                });
            }
            continue;
        }
        for (((operand, origin), &allocation), operand_index) in instruction
            .operands
            .iter()
            .zip(&instruction.operand_origins)
            .zip(allocations)
            .zip(0..)
        {
            match *origin {
                OperandOrigin::Selected {
                    block,
                    instruction,
                    slot,
                } => {
                    let site = site(facts, block, instruction);
                    let fact = operand_fact(facts, site, slot)?;
                    let value = fact.value;
                    if fact.abi_slot.is_some() {
                        return Err(AllocationPilotError::InvalidOrigin);
                    }
                    draft
                        .assign(
                            Assignment::Operand { site, slot },
                            location(
                                selected,
                                target_view,
                                spills,
                                allocation,
                                fact.representation,
                                value,
                            )?,
                        )
                        .map_err(|_| AllocationPilotError::Draft)?;
                }
                OperandOrigin::AbiProxy {
                    block,
                    instruction,
                    slot,
                    value,
                    kind,
                } => {
                    let site = site(facts, block, instruction);
                    let fact = operand_fact(facts, site, slot)?;
                    let selected_value = facts.values[value].0;
                    let Some((area, abi_index)) = fact.abi_slot else {
                        return Err(AllocationPilotError::InvalidOrigin);
                    };
                    if fact.value != selected_value
                        || kind
                            != match fact.role {
                                crate::backend::selected::OperandRole::Use => AbiProxyKind::Export,
                                crate::backend::selected::OperandRole::Definition => {
                                    AbiProxyKind::Import
                                }
                            }
                    {
                        return Err(AllocationPilotError::InvalidOrigin);
                    }
                    let abi = Location::Abi {
                        signature: facts
                            .nodes
                            .get(&site)
                            .ok_or(AllocationPilotError::InvalidOrigin)?
                            .signature,
                        area,
                        index: abi_index,
                    };
                    draft
                        .assign(Assignment::Operand { site, slot }, abi)
                        .map_err(|_| AllocationPilotError::Draft)?;
                    let residence = location(
                        selected,
                        target_view,
                        spills,
                        allocation,
                        fact.representation,
                        selected_value,
                    )?;
                    let (point, adapter_point, priority, source, destination) = match kind {
                        AbiProxyKind::Export => (
                            TransferPoint::Before(site),
                            ProgPoint::after(adapter_instruction),
                            2,
                            residence,
                            abi,
                        ),
                        AbiProxyKind::Import => (
                            TransferPoint::After(site),
                            ProgPoint::before(adapter_instruction),
                            0,
                            abi,
                            residence,
                        ),
                    };
                    let order = transfers.len();
                    transfers.push(OrderedTransfer {
                        point,
                        adapter_point,
                        priority,
                        order,
                        transfer: Transfer {
                            value: TransferValue::Selected(selected_value),
                            source,
                            destination,
                            source_representation: fact.representation,
                            destination_representation: fact.representation,
                            kind: TransferKind::Copy,
                            scratch: vec![],
                        },
                    });
                }
                OperandOrigin::Scratch {
                    block,
                    instruction,
                    slot,
                } => {
                    let site = site(facts, block, instruction);
                    let scratch = facts
                        .nodes
                        .get(&site)
                        .and_then(|node| node.scratches.get(slot))
                        .ok_or(AllocationPilotError::InvalidOrigin)?;
                    let register =
                        allocation
                            .as_reg()
                            .ok_or(AllocationPilotError::ScratchSpill {
                                instruction: index,
                                operand: operand_index,
                            })?;
                    draft
                        .assign(
                            Assignment::Scratch {
                                site,
                                group: scratch.group,
                                slot: scratch.slot,
                            },
                            Location::Resource(exact_view(
                                selected,
                                &target_view.views,
                                register,
                                scratch.representation,
                                operand.vreg().vreg(),
                            )?),
                        )
                        .map_err(|_| AllocationPilotError::Draft)?;
                }
                OperandOrigin::FixedCopy { .. } => return Err(AllocationPilotError::InvalidOrigin),
                OperandOrigin::EntryInput { .. } | OperandOrigin::EntryRouteParameter { .. } => {}
            }
        }
    }
    Ok(transfers)
}

fn operand_fact(
    facts: &Facts,
    site: Site,
    slot: usize,
) -> Result<super::facts::OperandFact, AllocationPilotError> {
    facts
        .nodes
        .get(&site)
        .and_then(|node| node.operands.get(slot))
        .copied()
        .ok_or(AllocationPilotError::InvalidOrigin)
}

fn assign_inputs<'s, 'p>(
    draft: &mut PlacementDraft<'s, 'p, SelectedInstruction>,
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target_view: &TargetView<'p>,
    output: &Output,
    facts: &Facts,
    spills: &SpillCatalog,
) -> Result<Vec<OrderedTransfer>, AllocationPilotError> {
    let mut transfers = Vec::new();
    let signature = selected
        .draft()
        .context()
        .binding(selected.receipt().key())
        .expect("verified selected owner")
        .signature_id();
    let abi = selected.draft().abi().expect("verified selected ABI");
    for (slot, (&value, binding)) in facts.inputs.iter().zip(abi.inputs()).enumerate() {
        let abi_location = match binding.location {
            AbiLocation::Fixed(view) => Location::Resource(view),
            AbiLocation::Slot { area, index } => Location::Abi {
                signature,
                area,
                index,
            },
        };
        draft
            .assign(Assignment::Input(slot), abi_location)
            .map_err(|_| AllocationPilotError::Draft)?;
        let (instruction, operand) = target_view
            .view
            .instructions
            .iter()
            .enumerate()
            .find_map(|(instruction, data)| {
                data.operand_origins
                    .iter()
                    .position(|origin| matches!(origin, OperandOrigin::EntryInput { input, .. } if *input == slot))
                    .map(|operand| (instruction, operand))
            })
            .ok_or(AllocationPilotError::InvalidOrigin)?;
        let allocation = output
            .inst_allocs(regalloc2::Inst::new(instruction))
            .get(operand)
            .copied()
            .ok_or(AllocationPilotError::InvalidOrigin)?;
        let residence = location(
            selected,
            target_view,
            spills,
            allocation,
            binding.representation,
            value,
        )?;
        if abi_location != residence {
            let order = transfers.len();
            transfers.push(OrderedTransfer {
                point: TransferPoint::Entry,
                adapter_point: ProgPoint::after(regalloc2::Inst::new(instruction)),
                priority: 0,
                order,
                transfer: Transfer {
                    value: TransferValue::Selected(value),
                    source: abi_location,
                    destination: residence,
                    source_representation: binding.representation,
                    destination_representation: binding.representation,
                    kind: TransferKind::Copy,
                    scratch: vec![],
                },
            });
        }
        if let Some(home) = spills.fixed_copy_home(value) {
            let order = transfers.len();
            transfers.push(OrderedTransfer {
                point: TransferPoint::Entry,
                adapter_point: ProgPoint::after(regalloc2::Inst::new(instruction)),
                priority: 0,
                order,
                transfer: Transfer {
                    value: TransferValue::Selected(value),
                    source: abi_location,
                    destination: home,
                    source_representation: binding.representation,
                    destination_representation: binding.representation,
                    kind: TransferKind::Copy,
                    scratch: vec![],
                },
            });
        }
    }
    Ok(transfers)
}

fn assign_parameters_and_edges<'s, 'p>(
    draft: &mut PlacementDraft<'s, 'p, SelectedInstruction>,
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target_view: &TargetView<'p>,
    output: &Output,
    edits: &[ResolvedEdit],
    facts: &Facts,
    spills: &SpillCatalog,
) -> Result<(), AllocationPilotError> {
    for (block_index, (&block, parameters)) in
        facts.blocks.iter().zip(&facts.parameters).enumerate()
    {
        let adapter = target_view
            .view
            .blocks
            .iter()
            .find(|adapter| adapter.origin == BlockOrigin::Selected(block_index))
            .ok_or(AllocationPilotError::InvalidOrigin)?;
        let point = ProgPoint::before(regalloc2::Inst::new(adapter.first_instruction));
        for (slot, &value) in parameters.iter().enumerate() {
            let representation = facts.values[value.index()].1;
            let allocation = identity::allocation_after(output, value.index() as u32, point)
                .ok_or(AllocationPilotError::MissingAssignmentAllocation)?;
            draft
                .assign(
                    Assignment::Parameter { block, slot },
                    location(
                        selected,
                        target_view,
                        spills,
                        allocation,
                        representation,
                        value,
                    )?,
                )
                .map_err(|_| AllocationPilotError::Draft)?;
        }
    }
    for (source, edges) in facts.edges.iter().enumerate() {
        for (edge, arguments) in edges.iter().enumerate() {
            let point = identity::edge_program_point(target_view, source, edge);
            for (slot, &value) in arguments.iter().enumerate() {
                let representation = facts.values[value.index()].1;
                let allocation = if edges.len() == 1 {
                    edits
                        .iter()
                        .find(|edit| edit.adapter_point == point && edit.value == value)
                        .map(|edit| edit.from)
                        .or_else(|| {
                            identity::allocation_before(output, value.index() as u32, point)
                        })
                } else {
                    identity::allocation_after(output, value.index() as u32, point)
                }
                .ok_or(AllocationPilotError::MissingAssignmentAllocation)?;
                draft
                    .assign(
                        Assignment::EdgeArgument {
                            block: facts.blocks[source],
                            edge,
                            slot,
                        },
                        location(
                            selected,
                            target_view,
                            spills,
                            allocation,
                            representation,
                            value,
                        )?,
                    )
                    .map_err(|_| AllocationPilotError::Draft)?;
            }
        }
    }
    Ok(())
}

fn location<P: Payload>(
    selected: &VerifiedSelectedCallable<'_, P>,
    target_view: &TargetView<'_>,
    spills: &SpillCatalog,
    allocation: Allocation,
    representation: Representation,
    value: SelectedValueId,
) -> Result<Location, AllocationPilotError> {
    if let Some(register) = allocation.as_reg() {
        return exact_view(
            selected,
            &target_view.views,
            register,
            representation,
            value.index(),
        )
        .map(Location::Resource);
    }
    spills.location(allocation, representation)
}

fn site(facts: &Facts, block: usize, instruction: Option<usize>) -> Site {
    match instruction {
        Some(ordinal) => Site::Instruction {
            block: facts.blocks[block],
            ordinal,
        },
        None => Site::Terminal(facts.blocks[block]),
    }
}

fn exact_view<P: Payload>(
    selected: &VerifiedSelectedCallable<'_, P>,
    views: &[(ViewId, PReg)],
    register: PReg,
    representation: Representation,
    value: usize,
) -> Result<ViewId, AllocationPilotError> {
    let catalog = &selected.draft().context().resources;
    views
        .iter()
        .filter(|(_, candidate)| *candidate == register)
        .find_map(|&(view, _)| {
            catalog
                .require_view(view, representation.bits(), representation.bank(), true)
                .is_ok()
                .then_some(view)
        })
        .ok_or(AllocationPilotError::UnknownRegisterView { value })
}
