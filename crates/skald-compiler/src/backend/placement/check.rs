//! Sole acceptance constructor: legality, finite convergence, then strict replay.
use super::{
    measurement::PlacementCheckMetrics, model::*, requirements::*, state::State,
    target::PlacementTarget,
};
use crate::backend::{
    graph::SelectedBlockId,
    selected::{Bundle, Event, Flow, Payload, Phase, SelectedFact, VerifiedSelectedCallable},
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(in crate::backend) struct CheckedPlacement<'s, 'p, P> {
    draft: PlacementDraft<'s, 'p, P>,
}

impl<'s, 'p, P> CheckedPlacement<'s, 'p, P> {
    pub(in crate::backend) fn assignments(
        &self,
    ) -> impl Iterator<Item = (Assignment, Location)> + '_ {
        self.draft.assignments.iter().map(|(&a, &l)| (a, l))
    }
    pub(in crate::backend) fn transfer_points(&self) -> impl Iterator<Item = TransferPoint> + '_ {
        self.draft.transfers.keys().copied()
    }
    pub(in crate::backend) fn selected(&self) -> &'s VerifiedSelectedCallable<'p, P> {
        self.draft.selected
    }
    pub(in crate::backend) fn assignment(&self, assignment: Assignment) -> Option<Location> {
        self.draft.assignments.get(&assignment).copied()
    }
    pub(in crate::backend) fn storages(&self) -> impl Iterator<Item = (StorageId, &Storage)> {
        self.draft
            .storage
            .iter()
            .enumerate()
            .map(|(i, s)| (StorageId(i), s))
    }
    pub(in crate::backend) fn storage(&self) -> &[Storage] {
        &self.draft.storage
    }
    pub(in crate::backend) fn spill_slots(
        &self,
    ) -> impl Iterator<Item = (SpillSlotId, &PhysicalSpillSlot)> {
        self.draft
            .spill_slots
            .iter()
            .enumerate()
            .map(|(index, slot)| (SpillSlotId(index), slot))
    }
    pub(in crate::backend) fn spill_slot(&self, id: SpillSlotId) -> Option<&PhysicalSpillSlot> {
        self.draft.spill_slots.get(id.0)
    }
    pub(in crate::backend) fn spill_view_representation(
        &self,
        id: SpillSlotViewId,
    ) -> Option<crate::backend::selected::Representation> {
        self.spill_slot(id.slot)
            .and_then(|slot| slot.admitted_views.get(id.view))
            .copied()
    }
    pub(in crate::backend) fn home_values(
        &self,
    ) -> impl Iterator<Item = crate::backend::graph::SelectedValueId> + '_ {
        self.draft
            .storage
            .iter()
            .filter_map(|storage| match storage.purpose {
                StoragePurpose::Home(value) => Some(value),
                _ => None,
            })
    }
    pub(in crate::backend) fn transfers(&self, point: TransferPoint) -> &[Transfer] {
        self.draft.transfers.get(&point).map_or(&[], Vec::as_slice)
    }
    pub(in crate::backend) fn require_selected(
        &self,
        selected: &VerifiedSelectedCallable<'p, P>,
    ) -> Result<(), PlacementError> {
        self.draft.require_selected(selected)
    }
}
pub(in crate::backend) fn check_placement<'s, 'p, P: Payload>(
    draft: PlacementDraft<'s, 'p, P>,
    target: &impl PlacementTarget,
) -> Result<CheckedPlacement<'s, 'p, P>, CheckFailure> {
    check_placement_with_metrics(draft, target, None)
}

pub(in crate::backend) fn check_placement_profiled<'s, 'p, P: Payload>(
    draft: PlacementDraft<'s, 'p, P>,
    target: &impl PlacementTarget,
) -> Result<(CheckedPlacement<'s, 'p, P>, PlacementCheckMetrics), CheckFailure> {
    let mut metrics = PlacementCheckMetrics::default();
    let placement = check_placement_with_metrics(draft, target, Some(&mut metrics))?;
    Ok((placement, metrics))
}

fn check_placement_with_metrics<'s, 'p, P: Payload>(
    draft: PlacementDraft<'s, 'p, P>,
    target: &impl PlacementTarget,
    mut metrics: Option<&mut PlacementCheckMetrics>,
) -> Result<CheckedPlacement<'s, 'p, P>, CheckFailure> {
    draft.validate_structure().map_err(|error| {
        let location = match error {
            PlacementError::DuplicateAssignment(a)
            | PlacementError::MissingAssignment(a)
            | PlacementError::UnknownAssignment(a)
            | PlacementError::InvalidLocation(a) => CheckLocation::Assignment(a),
            PlacementError::InvalidStorage(i) => CheckLocation::Storage(i),
            PlacementError::InvalidSpillSlot(i) => CheckLocation::SpillSlot(i),
            PlacementError::InvalidSpillView(id, _) => CheckLocation::SpillSlot(id.0),
            PlacementError::InvalidTransfer(point, index) => {
                CheckLocation::Transfer { point, index }
            }
            PlacementError::UnknownTransferPoint(point) => {
                CheckLocation::Transfer { point, index: 0 }
            }
            _ => CheckLocation::Entry,
        };
        let mut failure = CheckFailure::new(location, CheckReason::Constraint);
        failure.structure = Some(Box::new(error));
        if let Some(site) = location.site() {
            let block = match site {
                Site::Instruction { block, .. } | Site::Terminal(block) => block,
            };
            let mut block_origin = None;
            draft
                .selected
                .visit::<()>(|fact| {
                    match fact {
                        SelectedFact::Block { id, origin, .. } if id == block => {
                            block_origin = origin
                        }
                        SelectedFact::Instruction {
                            block,
                            ordinal,
                            payload,
                        } if site == (Site::Instruction { block, ordinal }) => {
                            failure.origin = payload.span().or(block_origin)
                        }
                        SelectedFact::Terminal { block, payload, .. }
                            if site == Site::Terminal(block) =>
                        {
                            failure.origin = payload.and_then(Payload::span).or(block_origin)
                        }
                        _ => {}
                    }
                    Ok(())
                })
                .expect("infallible provenance visitor");
        }
        failure
    })?;
    let mut requirements = Requirements::collect(&draft, target)?;
    requirements.validate(&draft, target)?;
    requirements.seed(&draft)?;
    if let Some(metrics) = metrics.as_deref_mut() {
        metrics.observe_requirements(&draft, &requirements)?;
    }
    requirements.solve(&draft, metrics)?;
    // No sibling has access to this field or another checked constructor.
    Ok(CheckedPlacement { draft })
}
impl<P: Payload> Requirements<'_, P> {
    fn node(
        &self,
        draft: &PlacementDraft<'_, '_, P>,
        state: &mut State,
        site: Site,
        payload: &P,
        strict: bool,
    ) -> Result<(), CheckFailure> {
        self.transfers(draft, state, TransferPoint::Before(site), strict)?;
        let description = payload.describe();
        if let Some(Bundle::Bounded { scratch, .. }) = &description.bundle {
            for (group, scratch) in scratch.iter().enumerate() {
                for slot in 0..usize::from(scratch.count.get()) {
                    let location = draft.assignments[&Assignment::Scratch { site, group, slot }];
                    self.write(state, location, BTreeSet::new());
                }
            }
        }
        // All uses in a phase precede its kills/definitions; descriptor order is frozen.
        let mut killed_slots = false;
        for event in description.events() {
            match event {
                Event::Operand { phase, slot } => {
                    let operand = description.operands[slot];
                    let assignment = Assignment::Operand { site, slot };
                    let location = draft.assignments[&assignment];
                    let token = TransferValue::Selected(operand.value);
                    if matches!(phase, Phase::EarlyUses | Phase::LateUses) {
                        if strict && !self.has(state, location, token) {
                            return Err(self.failure(
                                CheckLocation::Assignment(assignment),
                                CheckReason::MissingValue,
                            ));
                        }
                    } else {
                        // A call with no explicit register kills still invalidates ABI temporaries.
                        if phase == Phase::LateDefinitions
                            && description.call_signature.is_some()
                            && !killed_slots
                        {
                            self.kill_call_slots(state);
                            killed_slots = true;
                        }
                        state.forget(token);
                        self.write(state, location, BTreeSet::from([token]));
                    }
                }
                Event::Clobber { phase, unit } => {
                    if phase == Phase::LateClobbers
                        && description.call_signature.is_some()
                        && !killed_slots
                    {
                        self.kill_call_slots(state);
                        killed_slots = true;
                    }
                    self.kill_unit(state, unit);
                }
            }
        }
        if description.call_signature.is_some() && !killed_slots {
            self.kill_call_slots(state);
        }
        if matches!(site, Site::Instruction { .. }) {
            self.transfers(draft, state, TransferPoint::After(site), strict)?;
        }
        if strict && description.flow == Flow::Return {
            for &view in &self.preserved {
                if !self.has(
                    state,
                    Location::Resource(view),
                    TransferValue::Preserved(view),
                ) {
                    return Err(self.failure(CheckLocation::Site(site), CheckReason::Preservation));
                }
            }
        }
        Ok(())
    }
    pub(super) fn block(
        &self,
        draft: &PlacementDraft<'_, '_, P>,
        state: &mut State,
        block: SelectedBlockId,
        strict: bool,
    ) -> Result<(), CheckFailure> {
        let facts = &self.blocks[&block];
        for (ordinal, &payload) in facts.instructions.iter().enumerate() {
            self.node(
                draft,
                state,
                Site::Instruction { block, ordinal },
                payload,
                strict,
            )?;
        }
        self.node(
            draft,
            state,
            Site::Terminal(block),
            facts.terminal.expect("verified terminal"),
            strict,
        )
    }
    pub(super) fn edge(
        &self,
        draft: &PlacementDraft<'_, '_, P>,
        state: &mut State,
        block: SelectedBlockId,
        slot: usize,
        strict: bool,
    ) -> Result<(), CheckFailure> {
        let (target, arguments) = &self.blocks[&block].edges[slot];
        let parameters = &self.blocks[target].parameters;
        let location = CheckLocation::Edge { block, slot };
        let mut captures = vec![];
        for (index, &argument) in arguments.iter().enumerate() {
            let source = draft.assignments[&Assignment::EdgeArgument {
                block,
                edge: slot,
                slot: index,
            }];
            let available = self.has(state, source, TransferValue::Selected(argument));
            if strict && !available {
                return Err(self.failure(location, CheckReason::MissingValue));
            }
            captures.push(if available {
                self.capture(state, source, |_| true)
            } else {
                BTreeSet::new()
            });
        }
        self.transfers(draft, state, TransferPoint::Edge { block, slot }, strict)?;
        let mut destinations: BTreeMap<
            Location,
            (BTreeSet<TransferValue>, BTreeSet<TransferValue>),
        > = BTreeMap::new();
        for (index, (&parameter, &argument)) in parameters.iter().zip(arguments).enumerate() {
            let destination = draft.assignments[&Assignment::Parameter {
                block: *target,
                slot: index,
            }];
            let available = self.has(state, destination, TransferValue::Selected(argument));
            if strict && !available {
                return Err(self.failure(location, CheckReason::MissingValue));
            }
            let captured = if available {
                captures[index].clone()
            } else {
                BTreeSet::new()
            };
            let (rebound, common) = destinations
                .entry(destination)
                .or_insert_with(|| (BTreeSet::new(), captured.clone()));
            common.retain(|token| captured.contains(token));
            rebound.insert(TransferValue::Selected(parameter));
        }
        if strict && destinations.values().any(|(_, common)| common.is_empty()) {
            return Err(self.failure(location, CheckReason::Overlap));
        }
        for &parameter in parameters {
            state.forget(TransferValue::Selected(parameter));
        }
        for (destination, (rebound, common)) in destinations {
            self.write(
                state,
                destination,
                if common.is_empty() {
                    BTreeSet::new()
                } else {
                    rebound
                },
            );
        }
        Ok(())
    }
    fn solve(
        &self,
        draft: &PlacementDraft<'_, '_, P>,
        metrics: Option<&mut PlacementCheckMetrics>,
    ) -> Result<(), CheckFailure> {
        let states = self.converge(draft, metrics)?;
        self.replay(draft, &states)
    }

    fn converge(
        &self,
        draft: &PlacementDraft<'_, '_, P>,
        mut metrics: Option<&mut PlacementCheckMetrics>,
    ) -> Result<BTreeMap<SelectedBlockId, State>, CheckFailure> {
        let mut reachable = BTreeSet::from([self.entry]);
        let mut pending = vec![self.entry];
        while let Some(block) = pending.pop() {
            for (target, _) in &self.blocks[&block].edges {
                if reachable.insert(*target) {
                    pending.push(*target);
                }
            }
        }
        if let Some(metrics) = metrics.as_deref_mut() {
            metrics.reachable_blocks = reachable.len();
            metrics.edge_occurrences = reachable
                .iter()
                .map(|block| self.blocks[block].edges.len())
                .sum();
        }
        let bound = visit_bound(reachable.len(), self.locations.len(), self.tokens().len())
            .ok_or_else(|| self.failure(CheckLocation::Entry, CheckReason::Capacity))?;
        State::empty(self.locations.len(), &self.token_layout)
            .ok_or_else(|| self.failure(CheckLocation::Entry, CheckReason::Capacity))?;
        let mut states: BTreeMap<_, _> = reachable.iter().map(|&block| (block, None)).collect();
        states.insert(self.entry, Some(self.seed.clone()));
        let mut pending = VecDeque::from([self.entry]);
        let mut queued = BTreeSet::from([self.entry]);
        if let Some(metrics) = metrics.as_deref_mut() {
            metrics.peak_pending_blocks = 1;
        }
        let mut visits = 0;
        while let Some(block) = pending.pop_front() {
            queued.remove(&block);
            visits += 1;
            if visits > bound {
                return Err(self.failure(CheckLocation::Entry, CheckReason::Convergence));
            }
            if let Some(metrics) = metrics.as_deref_mut() {
                metrics.block_visits += 1;
            }
            let mut output = states[&block]
                .as_ref()
                .expect("queued block has an established input state")
                .clone();
            self.block(draft, &mut output, block, false)?;
            for (slot, (target, _)) in self.blocks[&block].edges.iter().enumerate() {
                if let Some(metrics) = metrics.as_deref_mut() {
                    metrics.edge_visits += 1;
                }
                let mut outgoing = output.clone();
                self.edge(draft, &mut outgoing, block, slot, false)?;
                let target_state = states.get_mut(target).expect("reachable successor");
                let (changed, removed) = match target_state {
                    Some(state) => {
                        let removed = state.intersect(&outgoing);
                        (removed != 0, removed)
                    }
                    empty @ None => {
                        *empty = Some(outgoing);
                        (true, 0)
                    }
                };
                if let Some(metrics) = metrics.as_deref_mut() {
                    metrics.fact_removals += removed;
                    metrics.state_updates += usize::from(changed);
                }
                if changed && queued.insert(*target) {
                    pending.push_back(*target);
                    if let Some(metrics) = metrics.as_deref_mut() {
                        metrics.peak_pending_blocks =
                            metrics.peak_pending_blocks.max(pending.len());
                    }
                }
            }
        }
        states
            .into_iter()
            .map(|(block, state)| {
                state
                    .map(|state| (block, state))
                    .ok_or_else(|| self.failure(CheckLocation::Entry, CheckReason::Convergence))
            })
            .collect()
    }

    fn replay(
        &self,
        draft: &PlacementDraft<'_, '_, P>,
        states: &BTreeMap<SelectedBlockId, State>,
    ) -> Result<(), CheckFailure> {
        for (&block, state) in states {
            let mut output = state.clone();
            self.block(draft, &mut output, block, true)?;
            for slot in 0..self.blocks[&block].edges.len() {
                let mut outgoing = output.clone();
                self.edge(draft, &mut outgoing, block, slot, true)?;
            }
        }
        Ok(())
    }
}

pub(super) fn visit_bound(blocks: usize, locations: usize, tokens: usize) -> Option<usize> {
    blocks
        .checked_mul(locations)?
        .checked_mul(tokens)?
        .checked_add(blocks)
}

#[cfg(test)]
mod tests {
    use super::visit_bound;
    #[test]
    fn finite_worklist_bound_checks_initial_visits_and_strict_removals() {
        assert_eq!(visit_bound(3, 4, 5), Some(63));
        assert_eq!(visit_bound(1, 0, 0), Some(1));
        assert_eq!(visit_bound(usize::MAX, 1, 1), None);
        assert_eq!(visit_bound(usize::MAX, 2, 1), None);
        assert_eq!(visit_bound(1, usize::MAX, 2), None);
        assert_eq!(visit_bound(1, 1, usize::MAX), None);
    }
}
