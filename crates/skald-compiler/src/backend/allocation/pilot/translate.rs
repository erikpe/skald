use super::{facts::Facts, AllocationPilotError};
use crate::backend::allocation::view::{OperandOrigin, TargetView};
use crate::backend::{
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
use regalloc2::{Allocation, Output, PReg};
use std::collections::BTreeSet;

pub(super) fn draft<'s, 'p>(
    selected: &'s VerifiedSelectedCallable<'p, SelectedInstruction>,
    target: &impl PlacementTarget,
    target_view: &TargetView<'p>,
    output: &Output,
) -> Result<PlacementDraft<'s, 'p, SelectedInstruction>, AllocationPilotError> {
    let facts = Facts::collect(selected);
    let mut residences = vec![BTreeSet::<PReg>::new(); facts.values.len()];
    let mut draft = PlacementDraft::new(selected);
    for (index, instruction) in target_view.view.instructions.iter().enumerate() {
        let allocations = output.inst_allocs(regalloc2::Inst::new(index));
        if allocations.len() != instruction.operands.len()
            || allocations.len() != instruction.operand_origins.len()
        {
            return Err(AllocationPilotError::InvalidOrigin);
        }
        for ((operand, origin), &allocation) in instruction
            .operands
            .iter()
            .zip(&instruction.operand_origins)
            .zip(allocations)
        {
            let register = require_register(allocation)?;
            let value = operand.vreg().vreg();
            if value < residences.len() {
                residences[value].insert(register);
            }
            match *origin {
                OperandOrigin::Selected {
                    block,
                    instruction,
                    slot,
                } => {
                    let site = match instruction {
                        Some(ordinal) => Site::Instruction {
                            block: facts.blocks[block],
                            ordinal,
                        },
                        None => Site::Terminal(facts.blocks[block]),
                    };
                    let representation = operand_representation(selected, site, slot)?;
                    draft
                        .assign(
                            Assignment::Operand { site, slot },
                            Location::Resource(exact_view(
                                selected,
                                &target_view.views,
                                register,
                                representation,
                                value,
                            )?),
                        )
                        .map_err(|_| AllocationPilotError::Draft)?;
                }
                OperandOrigin::Scratch {
                    block,
                    instruction,
                    slot,
                } => {
                    let site = match instruction {
                        Some(ordinal) => Site::Instruction {
                            block: facts.blocks[block],
                            ordinal,
                        },
                        None => Site::Terminal(facts.blocks[block]),
                    };
                    let (group, group_slot, representation) =
                        scratch_coordinate(selected, site, slot)?;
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
                                value,
                            )?),
                        )
                        .map_err(|_| AllocationPilotError::Draft)?;
                }
                OperandOrigin::EntryInput { .. } | OperandOrigin::EntryRouteParameter { .. } => {}
            }
        }
    }

    let residences = residences
        .into_iter()
        .enumerate()
        .map(|(value, registers)| match registers.len() {
            0 => Err(AllocationPilotError::MissingResidence(value)),
            1 => Ok(*registers.first().expect("one register")),
            _ => Err(AllocationPilotError::SplitResidence(value)),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let locations = residences
        .iter()
        .enumerate()
        .map(|(value, &register)| {
            exact_view(
                selected,
                &target_view.views,
                register,
                facts.values[value].1,
                value,
            )
            .map(Location::Resource)
        })
        .collect::<Result<Vec<_>, _>>()?;

    let signature = selected
        .draft()
        .context()
        .binding(selected.receipt().key())
        .expect("verified selected owner")
        .signature_id();
    let abi = selected.draft().abi().expect("verified selected ABI");
    for (slot, (&value, binding)) in facts.inputs.iter().zip(abi.inputs()).enumerate() {
        let location = match binding.location {
            AbiLocation::Fixed(view) => Location::Resource(view),
            AbiLocation::Slot { area, index } => Location::Abi {
                signature,
                area,
                index,
            },
        };
        draft
            .assign(Assignment::Input(slot), location)
            .map_err(|_| AllocationPilotError::Draft)?;
        if location != locations[value.index()] {
            draft.transfer(
                TransferPoint::Entry,
                Transfer {
                    value: TransferValue::Selected(value),
                    source: location,
                    destination: locations[value.index()],
                    source_representation: binding.representation,
                    destination_representation: binding.representation,
                    kind: TransferKind::Copy,
                    scratch: vec![],
                },
            );
        }
    }
    for (&block, parameters) in facts.blocks.iter().zip(&facts.parameters) {
        for (slot, value) in parameters.iter().enumerate() {
            draft
                .assign(
                    Assignment::Parameter { block, slot },
                    locations[value.index()],
                )
                .map_err(|_| AllocationPilotError::Draft)?;
        }
    }
    for (block_index, edges) in facts.edges.iter().enumerate() {
        for (edge, arguments) in edges.iter().enumerate() {
            for (slot, value) in arguments.iter().enumerate() {
                draft
                    .assign(
                        Assignment::EdgeArgument {
                            block: facts.blocks[block_index],
                            edge,
                            slot,
                        },
                        locations[value.index()],
                    )
                    .map_err(|_| AllocationPilotError::Draft)?;
            }
        }
    }
    finalize_preservation(draft, target).map_err(AllocationPilotError::Check)
}

fn require_register(allocation: Allocation) -> Result<PReg, AllocationPilotError> {
    allocation
        .as_reg()
        .ok_or(AllocationPilotError::NonRegisterAllocation)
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
