use super::{
    facts::Facts,
    identity::{self, IdentityMap, ResolvedEdit},
    AllocationPilotError,
};
use crate::backend::allocation::view::{BlockOrigin, OperandOrigin, TargetView};
use crate::backend::{
    graph::SelectedValueId,
    placement::{
        finalize_preservation, Assignment, Location, PlacementDraft, PlacementTarget, Site,
        Transfer, TransferKind, TransferPoint, TransferValue,
    },
    selected::{
        AbiLocation, Bundle, Payload, Representation, SelectedFact, VerifiedSelectedCallable,
        ViewId,
    },
    x86_64_sysv::SelectedInstruction,
};
use regalloc2::{Allocation, Output, PReg, ProgPoint};
use std::collections::BTreeMap;

pub(super) fn draft<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target: &impl PlacementTarget,
    target_view: &TargetView<'p>,
    output: &Output,
) -> Result<PlacementDraft<'s, 'p, SelectedInstruction>, AllocationPilotError> {
    let facts = Facts::collect(selected);
    let identities = IdentityMap::new(&facts, target_view)?;
    let edits = identity::resolve(&facts, target_view, output, &identities)?;
    let mut draft = PlacementDraft::new(selected);
    let spills = SpillCatalog::build(&mut draft, output, &identities, &edits)?;

    assign_operands(&mut draft, selected, target_view, output, &facts, &spills)?;
    let mut entry_transfers =
        assign_inputs(&mut draft, selected, target_view, output, &facts, &spills)?;
    assign_parameters_and_edges(&mut draft, selected, target_view, output, &facts, &spills)?;
    for edit in edits {
        if edit.omit {
            continue;
        }
        let transfer = Transfer {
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
        };
        if edit.point == TransferPoint::Entry {
            entry_transfers.push((edit.adapter_point, transfer));
        } else {
            draft.transfer(edit.point, transfer);
        }
    }
    entry_transfers.sort_by_key(|(point, _)| *point);
    for (_, transfer) in entry_transfers {
        draft.transfer(TransferPoint::Entry, transfer);
    }
    finalize_preservation(draft, target).map_err(AllocationPilotError::Check)
}

struct SpillCatalog {
    views: BTreeMap<(usize, Representation), Location>,
}

impl SpillCatalog {
    fn build<P>(
        draft: &mut PlacementDraft<'_, '_, P>,
        output: &Output,
        identities: &IdentityMap,
        edits: &[ResolvedEdit],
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
        Ok(Self { views })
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
) -> Result<(), AllocationPilotError> {
    for (index, instruction) in target_view.view.instructions.iter().enumerate() {
        let allocations = output.inst_allocs(regalloc2::Inst::new(index));
        if allocations.len() != instruction.operands.len()
            || allocations.len() != instruction.operand_origins.len()
        {
            return Err(AllocationPilotError::InvalidOrigin);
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
                    let representation = operand_representation(selected, site, slot)?;
                    let value = facts.values[operand.vreg().vreg()].0;
                    draft
                        .assign(
                            Assignment::Operand { site, slot },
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
                OperandOrigin::Scratch {
                    block,
                    instruction,
                    slot,
                } => {
                    let site = site(facts, block, instruction);
                    let (group, group_slot, representation) =
                        scratch_coordinate(selected, site, slot)?;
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
                                group,
                                slot: group_slot,
                            },
                            Location::Resource(exact_view(
                                selected,
                                &target_view.views,
                                register,
                                representation,
                                operand.vreg().vreg(),
                            )?),
                        )
                        .map_err(|_| AllocationPilotError::Draft)?;
                }
                OperandOrigin::EntryInput { .. } | OperandOrigin::EntryRouteParameter { .. } => {}
            }
        }
    }
    Ok(())
}

fn assign_inputs<'s, 'p>(
    draft: &mut PlacementDraft<'s, 'p, SelectedInstruction>,
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target_view: &TargetView<'p>,
    output: &Output,
    facts: &Facts,
    spills: &SpillCatalog,
) -> Result<Vec<(ProgPoint, Transfer)>, AllocationPilotError> {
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
            transfers.push((
                ProgPoint::after(regalloc2::Inst::new(instruction)),
                Transfer {
                    value: TransferValue::Selected(value),
                    source: abi_location,
                    destination: residence,
                    source_representation: binding.representation,
                    destination_representation: binding.representation,
                    kind: TransferKind::Copy,
                    scratch: vec![],
                },
            ));
        }
    }
    Ok(transfers)
}

fn assign_parameters_and_edges<'s, 'p>(
    draft: &mut PlacementDraft<'s, 'p, SelectedInstruction>,
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target_view: &TargetView<'p>,
    output: &Output,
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
                    identity::allocation_before(output, value.index() as u32, point)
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

fn operand_representation(
    selected: &VerifiedSelectedCallable<'_, SelectedInstruction>,
    site: Site,
    slot: usize,
) -> Result<Representation, AllocationPilotError> {
    let mut result = None;
    selected
        .visit::<()>(|fact| {
            match fact {
                SelectedFact::Instruction {
                    block,
                    ordinal,
                    payload,
                } if site == (Site::Instruction { block, ordinal }) => {
                    result = payload
                        .describe()
                        .operands
                        .get(slot)
                        .map(|operand| operand.representation);
                }
                SelectedFact::Terminal { block, payload, .. } if site == Site::Terminal(block) => {
                    result = payload.and_then(|payload| {
                        payload
                            .describe()
                            .operands
                            .get(slot)
                            .map(|operand| operand.representation)
                    });
                }
                _ => {}
            }
            Ok(())
        })
        .expect("infallible selected visitor");
    result.ok_or(AllocationPilotError::InvalidOrigin)
}

fn scratch_coordinate(
    selected: &VerifiedSelectedCallable<'_, SelectedInstruction>,
    site: Site,
    flattened: usize,
) -> Result<(usize, usize, Representation), AllocationPilotError> {
    let mut result = None;
    selected
        .visit::<()>(|fact| {
            let payload = match fact {
                SelectedFact::Instruction {
                    block,
                    ordinal,
                    payload,
                } if site == (Site::Instruction { block, ordinal }) => Some(payload),
                SelectedFact::Terminal { block, payload, .. } if site == Site::Terminal(block) => {
                    payload
                }
                _ => None,
            };
            if let Some(payload) = payload {
                if let Some(Bundle::Bounded { scratch, .. }) = payload.describe().bundle {
                    let mut cursor = 0;
                    for (group, request) in scratch.iter().enumerate() {
                        for slot in 0..usize::from(request.count.get()) {
                            if cursor == flattened {
                                result = Some((group, slot, request.representation));
                            }
                            cursor += 1;
                        }
                    }
                }
            }
            Ok(())
        })
        .expect("infallible selected visitor");
    result.ok_or(AllocationPilotError::InvalidOrigin)
}
