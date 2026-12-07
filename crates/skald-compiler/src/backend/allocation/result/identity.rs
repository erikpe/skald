use super::{facts::Facts, AllocationError, AllocationPoint};
use crate::backend::{
    allocation::view::{AbiProxyKind, BlockOrigin, InstructionOrigin, SelectedEdge, TargetView},
    graph::SelectedValueId,
    placement::{Site, TransferPoint},
    selected::Representation,
};
use regalloc2::{Allocation, Edit, Function, InstPosition, Output, ProgPoint};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ResolvedEdit {
    pub(super) adapter_point: ProgPoint,
    pub(super) point: TransferPoint,
    pub(super) value: SelectedValueId,
    pub(super) representation: Representation,
    pub(super) from: Allocation,
    pub(super) to: Allocation,
    pub(super) omit: bool,
}

pub(super) struct IdentityMap {
    labels: Vec<Option<(SelectedValueId, Representation)>>,
}

impl IdentityMap {
    pub(super) fn label(&self, label: u32) -> Option<(SelectedValueId, Representation)> {
        self.labels.get(label as usize).copied().flatten()
    }

    pub(super) fn selected_value_count(&self) -> usize {
        self.labels
            .iter()
            .flatten()
            .map(|(value, _)| *value)
            .collect::<BTreeSet<_>>()
            .len()
    }

    pub(super) fn new(facts: &Facts, view: &TargetView<'_>) -> Result<Self, AllocationError> {
        let mut labels = vec![None; view.view.num_vregs()];
        for &(value, representation) in &facts.values {
            labels[value.index()] = Some((value, representation));
        }
        for instruction in &view.view.instructions {
            for (operand, origin) in instruction
                .operands
                .iter()
                .zip(&instruction.operand_origins)
            {
                let label = operand.vreg().vreg();
                let identity = match *origin {
                    super::super::view::OperandOrigin::EntryInput { value, .. } => {
                        Some(facts.values[value])
                    }
                    super::super::view::OperandOrigin::Selected {
                        block,
                        instruction,
                        slot,
                    } => operand_identity(facts, block, instruction, slot),
                    super::super::view::OperandOrigin::EntryRouteParameter {
                        target,
                        parameter,
                    } => facts
                        .parameters
                        .get(target)
                        .and_then(|parameters| parameters.get(parameter))
                        .map(|value| (*value, facts.values[value.index()].1)),
                    super::super::view::OperandOrigin::AbiProxy { value, .. }
                    | super::super::view::OperandOrigin::FixedCopy { value, .. } => {
                        facts.values.get(value).copied()
                    }
                    super::super::view::OperandOrigin::Scratch { .. } => None,
                };
                if let Some(identity) = identity {
                    match labels[label] {
                        Some(existing) if existing != identity => {
                            return Err(AllocationError::InvalidOrigin)
                        }
                        _ => labels[label] = Some(identity),
                    }
                }
            }
        }
        Ok(Self { labels })
    }
}

fn operand_identity(
    facts: &Facts,
    block: usize,
    instruction: Option<usize>,
    slot: usize,
) -> Option<(SelectedValueId, Representation)> {
    let site = match instruction {
        Some(ordinal) => Site::Instruction {
            block: *facts.blocks.get(block)?,
            ordinal,
        },
        None => Site::Terminal(*facts.blocks.get(block)?),
    };
    let value = facts.nodes.get(&site)?.operands.get(slot)?.value;
    facts.values.get(value.index()).copied()
}

pub(super) fn resolve(
    facts: &Facts,
    view: &TargetView<'_>,
    output: &Output,
    identities: &IdentityMap,
) -> Result<Vec<ResolvedEdit>, AllocationError> {
    let mut resolved = Vec::with_capacity(output.edits.len());
    let mut cursor = 0;
    while cursor < output.edits.len() {
        let point = output.edits[cursor].0;
        let end = output.edits[cursor..]
            .iter()
            .position(|(candidate, _)| *candidate != point)
            .map_or(output.edits.len(), |offset| cursor + offset);
        let mut state = state_before(output, identities, point);
        for (_, edit) in &output.edits[cursor..end] {
            let Edit::Move { from, to } = *edit;
            let mut candidates = state.get(&from).cloned().unwrap_or_default();
            if candidates.is_empty() {
                candidates = identities_starting_at(output, identities, point, to);
            }
            if candidates.is_empty() {
                // A source can remain live in the same register after a
                // copy. Use that post-edit hint only after the destination's
                // newly starting range, which identifies an overwritten
                // source register correctly in a move chain.
                candidates = identities_starting_at(output, identities, point, from);
            }
            if candidates.is_empty() {
                // regalloc2 debug locations describe the value's post-edit
                // allocation at an instruction boundary. A value evicted from
                // a fixed register can therefore be identifiable only by the
                // destination covering this point.
                candidates = state.get(&to).cloned().unwrap_or_default();
            }
            if candidates.len() != 1 {
                let expected = expected_tokens(facts, view, point);
                if !expected.is_empty() {
                    candidates.retain(|candidate| expected.contains(&candidate.0));
                }
            }
            let identity = match candidates.len() {
                0 => {
                    return Err(AllocationError::MissingEditIdentity(stable_point(
                        view, point,
                    )))
                }
                1 => *candidates.iter().next().expect("one edit identity"),
                count => {
                    return Err(AllocationError::AmbiguousEditIdentity {
                        point: stable_point(view, point),
                        count,
                    })
                }
            };
            let transfer_point = transfer_point(facts, view, point, identity.0)?;
            resolved.push(ResolvedEdit {
                adapter_point: point,
                point: transfer_point,
                value: identity.0,
                representation: identity.1,
                from,
                to,
                omit: from == to,
            });
            state.insert(to, BTreeSet::from([identity]));
        }
        cursor = end;
    }
    Ok(resolved)
}

fn state_before(
    output: &Output,
    identities: &IdentityMap,
    point: ProgPoint,
) -> BTreeMap<Allocation, BTreeSet<(SelectedValueId, Representation)>> {
    let mut ending = BTreeMap::<Allocation, BTreeSet<_>>::new();
    let mut covering = BTreeMap::<Allocation, BTreeSet<_>>::new();
    for &(label, from, to, allocation) in &output.debug_locations {
        let Some(identity) = identities.label(label) else {
            continue;
        };
        if to == point {
            ending.entry(allocation).or_default().insert(identity);
        }
        // A range starting here describes the post-edit residence. It must
        // not masquerade as the old contents of a source register that is
        // being overwritten by another move at this same boundary.
        if from < point && point < to {
            covering.entry(allocation).or_default().insert(identity);
        }
    }
    for (allocation, values) in covering {
        ending.entry(allocation).or_insert(values);
    }
    ending
}

fn identities_starting_at(
    output: &Output,
    identities: &IdentityMap,
    point: ProgPoint,
    allocation: Allocation,
) -> BTreeSet<(SelectedValueId, Representation)> {
    output
        .debug_locations
        .iter()
        .filter_map(|&(label, from, _, candidate)| {
            (from == point && candidate == allocation)
                .then(|| identities.label(label))
                .flatten()
        })
        .collect()
}

fn expected_tokens(
    facts: &Facts,
    view: &TargetView<'_>,
    point: ProgPoint,
) -> BTreeSet<SelectedValueId> {
    let instruction = &view.view.instructions[point.inst().index()];
    match instruction.origin {
        InstructionOrigin::EntryImport { value, .. } => BTreeSet::from([facts.values[value].0]),
        InstructionOrigin::EntryRouteValue { target, parameter } => facts
            .parameters
            .get(target)
            .and_then(|parameters| parameters.get(parameter))
            .copied()
            .into_iter()
            .collect(),
        InstructionOrigin::SelectedTerminal { block } => {
            facts.edges[block].iter().flatten().copied().collect()
        }
        InstructionOrigin::AbiProxy { value, .. } => BTreeSet::from([facts.values[value].0]),
        InstructionOrigin::Edge(edge) => edge_values(facts, edge).into_iter().collect(),
        InstructionOrigin::FixedCopy { value, .. } => BTreeSet::from([facts.values[value].0]),
        _ => BTreeSet::new(),
    }
}

fn edge_values(facts: &Facts, edge: SelectedEdge) -> Vec<SelectedValueId> {
    facts.edges[edge.source][edge.slot].clone()
}

fn transfer_point(
    facts: &Facts,
    view: &TargetView<'_>,
    point: ProgPoint,
    value: SelectedValueId,
) -> Result<TransferPoint, AllocationError> {
    let instruction = &view.view.instructions[point.inst().index()];
    let position = point.pos();
    match instruction.origin {
        InstructionOrigin::EntryImport { .. }
        | InstructionOrigin::EntryRouteValue { .. }
        | InstructionOrigin::EntryRoute { .. } => Ok(TransferPoint::Entry),
        InstructionOrigin::AbiProxy {
            block,
            instruction,
            kind,
            ..
        } => {
            let site = match instruction {
                Some(ordinal) => Site::Instruction {
                    block: facts.blocks[block],
                    ordinal,
                },
                None => Site::Terminal(facts.blocks[block]),
            };
            Ok(match kind {
                AbiProxyKind::Export => TransferPoint::Before(site),
                AbiProxyKind::Import => TransferPoint::After(site),
            })
        }
        InstructionOrigin::Selected { block, ordinal } => {
            let site = Site::Instruction {
                block: facts.blocks[block],
                ordinal,
            };
            Ok(match position {
                InstPosition::Before => TransferPoint::Before(site),
                InstPosition::After => TransferPoint::After(site),
            })
        }
        InstructionOrigin::FixedCopy {
            block, instruction, ..
        } => {
            let site = match instruction {
                Some(ordinal) => Site::Instruction {
                    block: facts.blocks[block],
                    ordinal,
                },
                None => Site::Terminal(facts.blocks[block]),
            };
            Ok(TransferPoint::Before(site))
        }
        InstructionOrigin::SelectedTerminal { block } => {
            let matching = facts.edges[block]
                .iter()
                .enumerate()
                .filter(|(_, arguments)| arguments.contains(&value))
                .map(|(slot, _)| slot)
                .collect::<Vec<_>>();
            if facts.edges[block].len() == 1 && matching == [0] {
                Ok(TransferPoint::Edge {
                    block: facts.blocks[block],
                    slot: 0,
                })
            } else if position == InstPosition::Before {
                Ok(TransferPoint::Before(Site::Terminal(facts.blocks[block])))
            } else {
                Err(AllocationError::InvalidEditPoint(stable_point(view, point)))
            }
        }
        InstructionOrigin::Edge(edge) => Ok(TransferPoint::Edge {
            block: facts.blocks[edge.source],
            slot: edge.slot,
        }),
    }
}

fn stable_point(view: &TargetView<'_>, point: ProgPoint) -> AllocationPoint {
    let side = match point.pos() {
        InstPosition::Before => "before",
        InstPosition::After => "after",
    };
    let origin = view
        .view
        .instructions
        .get(point.inst().index())
        .map(|instruction| instruction.origin);
    let coordinate = match origin {
        Some(InstructionOrigin::Selected { block, ordinal }) => {
            format!("{side}:block{block}:instruction{ordinal}")
        }
        Some(InstructionOrigin::SelectedTerminal { block }) => {
            format!("{side}:block{block}:terminal")
        }
        Some(InstructionOrigin::FixedCopy {
            block,
            instruction,
            slot,
            ..
        }) => format!("{side}:synthetic-fixed-copy:block{block}:{instruction:?}:slot{slot}"),
        Some(InstructionOrigin::EntryImport { input, .. }) => {
            format!("{side}:synthetic-entry-input{input}")
        }
        Some(InstructionOrigin::AbiProxy {
            block,
            instruction,
            slot,
            kind,
            ..
        }) => format!("{side}:synthetic-abi:{kind:?}:block{block}:{instruction:?}:slot{slot}"),
        Some(InstructionOrigin::EntryRouteValue { target, parameter }) => {
            format!("{side}:synthetic-entry-route:block{target}:parameter{parameter}")
        }
        Some(InstructionOrigin::EntryRoute { target }) => {
            format!("{side}:synthetic-entry-route:block{target}")
        }
        Some(InstructionOrigin::Edge(edge)) => format!(
            "{side}:synthetic-edge:block{}:slot{}:block{}",
            edge.source, edge.slot, edge.target
        ),
        None => format!("{side}:invalid"),
    };
    AllocationPoint::new(coordinate)
}

pub(super) fn edge_program_point(view: &TargetView<'_>, source: usize, slot: usize) -> ProgPoint {
    if let Some(block) = view.view.blocks.iter().find(|block| {
        matches!(block.origin, BlockOrigin::Edge(edge) if edge.source == source && edge.slot == slot)
    }) {
        return ProgPoint::before(regalloc2::Inst::new(block.first_instruction));
    }
    let terminal = view
        .view
        .instructions
        .iter()
        .position(|instruction| {
            instruction.origin == (InstructionOrigin::SelectedTerminal { block: source })
        })
        .expect("selected terminal has adapter instruction");
    ProgPoint::before(regalloc2::Inst::new(terminal))
}

pub(super) fn allocation_before(
    output: &Output,
    label: u32,
    point: ProgPoint,
) -> Option<Allocation> {
    output
        .debug_locations
        .iter()
        .find(|&&(candidate, _, to, _)| candidate == label && to == point)
        .or_else(|| {
            output
                .debug_locations
                .iter()
                .find(|&&(candidate, from, to, _)| {
                    candidate == label && from <= point && point < to
                })
        })
        .map(|entry| entry.3)
}

pub(super) fn allocation_after(
    output: &Output,
    label: u32,
    point: ProgPoint,
) -> Option<Allocation> {
    output
        .debug_locations
        .iter()
        .find(|&&(candidate, from, _, _)| candidate == label && from == point)
        .or_else(|| {
            output
                .debug_locations
                .iter()
                .find(|&&(candidate, from, to, _)| {
                    candidate == label && from <= point && point < to
                })
        })
        .map(|entry| entry.3)
}

#[cfg(test)]
mod tests;
