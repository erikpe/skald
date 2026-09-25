//! Reconstruct selected requirements and immutable target footprints once per check.
use super::{
    model::*,
    state::{State, TokenLayout},
    target::*,
};
use crate::{
    backend::{
        graph::{SelectedBlockId, SelectedValueId},
        selected::{AbiArea, AbiBinding, Payload, Representation, SelectedFact, UnitId, ViewId},
    },
    source::Span,
};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum CheckReason {
    WrongTarget,
    Capacity,
    Convergence,
    Constraint,
    Reserved,
    Abi,
    Tie,
    Overlap,
    Scratch,
    Lifetime,
    Preservation,
    Transfer,
    MissingValue,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) enum CheckLocation {
    Entry,
    Assignment(Assignment),
    Storage(usize),
    SpillSlot(usize),
    Site(Site),
    Transfer { point: TransferPoint, index: usize },
    Edge { block: SelectedBlockId, slot: usize },
}
impl CheckLocation {
    pub(super) fn site(self) -> Option<Site> {
        match self {
            CheckLocation::Site(site)
            | CheckLocation::Assignment(
                Assignment::Operand { site, .. } | Assignment::Scratch { site, .. },
            ) => Some(site),
            CheckLocation::Transfer {
                point: TransferPoint::Before(site) | TransferPoint::After(site),
                ..
            } => Some(site),
            CheckLocation::Edge { block, .. }
            | CheckLocation::Transfer {
                point: TransferPoint::Edge { block, .. },
                ..
            } => Some(Site::Terminal(block)),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::backend) struct CheckFailure {
    pub location: CheckLocation,
    pub reason: CheckReason,
    pub origin: Option<Span>,
    pub structure: Option<Box<PlacementError>>,
}
impl CheckFailure {
    pub(super) fn new(location: CheckLocation, reason: CheckReason) -> Self {
        Self {
            location,
            reason,
            origin: None,
            structure: None,
        }
    }
}
pub(super) struct Block<'s, P> {
    pub parameters: Vec<SelectedValueId>,
    pub instructions: Vec<&'s P>,
    pub terminal: Option<&'s P>,
    pub edges: Vec<(SelectedBlockId, Vec<SelectedValueId>)>,
    pub origin: Option<Span>,
}
pub(super) struct Requirements<'s, P> {
    pub entry: SelectedBlockId,
    pub inputs: Vec<SelectedValueId>,
    pub abi: Vec<AbiBinding>,
    pub values: BTreeMap<SelectedValueId, Representation>,
    pub blocks: BTreeMap<SelectedBlockId, Block<'s, P>>,
    pub origins: BTreeMap<Site, Option<Span>>,
    pub locations: Vec<Location>,
    pub alias_indices: Vec<Vec<usize>>,
    pub unit_locations: BTreeMap<UnitId, Vec<usize>>,
    pub expiring_locations: BTreeMap<TransferPoint, Vec<usize>>,
    pub call_slot_locations: Vec<usize>,
    pub token_layout: Arc<TokenLayout>,
    pub footprints: BTreeMap<Location, SlotFootprint>,
    pub preserved: Vec<ViewId>,
    pub move_kills: BTreeMap<TransferPoint, Vec<Vec<UnitId>>>,
    pub seed: State,
}
impl<'s, P: Payload> Requirements<'s, P> {
    pub(super) fn collect<'p>(
        draft: &PlacementDraft<'s, 'p, P>,
        target: &impl PlacementTarget,
    ) -> Result<Self, CheckFailure> {
        let mut entry = None;
        let mut inputs = vec![];
        let mut abi = vec![];
        let mut values = BTreeMap::new();
        let mut blocks = BTreeMap::new();
        let mut origins = BTreeMap::new();
        draft
            .selected
            .visit::<()>(|fact| {
                match fact {
                    SelectedFact::Entry {
                        entry: id,
                        inputs: ids,
                        abi: bindings,
                    } => {
                        entry = id;
                        inputs.extend_from_slice(ids);
                        if let Some(bindings) = bindings {
                            abi.extend_from_slice(bindings.inputs());
                        }
                    }
                    SelectedFact::Value {
                        id, representation, ..
                    } => {
                        values.insert(id, representation);
                    }
                    SelectedFact::Block {
                        id,
                        parameters,
                        origin,
                    } => {
                        blocks.insert(
                            id,
                            Block {
                                parameters: parameters.to_vec(),
                                instructions: vec![],
                                terminal: None,
                                edges: vec![],
                                origin,
                            },
                        );
                    }
                    SelectedFact::Instruction {
                        block,
                        ordinal,
                        payload,
                    } => {
                        let facts = blocks.get_mut(&block).expect("verified block");
                        facts.instructions.push(payload);
                        origins.insert(
                            Site::Instruction { block, ordinal },
                            payload.span().or(facts.origin),
                        );
                    }
                    SelectedFact::Terminal {
                        block,
                        payload,
                        edges,
                    } => {
                        let facts = blocks.get_mut(&block).expect("verified block");
                        facts.terminal = payload;
                        facts.edges = edges.to_vec();
                        origins.insert(
                            Site::Terminal(block),
                            payload.and_then(Payload::span).or(facts.origin),
                        );
                    }
                    _ => {}
                }
                Ok(())
            })
            .expect("infallible visitor");
        let context = draft.selected.draft().context();
        if context.catalog().plan().profile() != target.profile() {
            return Err(CheckFailure::new(
                CheckLocation::Entry,
                CheckReason::WrongTarget,
            ));
        }
        let mut locations: Vec<_> = context
            .resources
            .views()
            .map(|(view, _)| Location::Resource(view))
            .collect();
        locations.extend((0..draft.storage.len()).map(|i| Location::Storage(StorageId(i))));
        locations.extend(
            draft
                .spill_slots
                .iter()
                .enumerate()
                .flat_map(|(slot, spill)| {
                    (0..spill.admitted_views.len()).map(move |view| {
                        Location::Spill(SpillSlotViewId {
                            slot: SpillSlotId(slot),
                            view,
                        })
                    })
                }),
        );
        let mut footprints = BTreeMap::new();
        draft.selected.visit(|fact| {
            if let SelectedFact::Resources { abi_areas, .. } = fact {
                for (&signature, areas) in abi_areas {
                    for area in [
                        crate::backend::selected::AbiArea::Incoming,
                        crate::backend::selected::AbiArea::Outgoing,
                        crate::backend::selected::AbiArea::Results,
                    ] {
                        for (index, &representation) in areas.slots(area).iter().enumerate() {
                            let footprint = target
                                .slot_footprint(signature, area, index, representation)
                                .map_err(|reason| {
                                    CheckFailure::new(CheckLocation::Entry, reason)
                                })?;
                            if footprint.bytes < usize::from(representation.bits()).div_ceil(8)
                                || footprint.offset.checked_add(footprint.bytes).is_none()
                            {
                                return Err(CheckFailure::new(
                                    CheckLocation::Entry,
                                    CheckReason::Capacity,
                                ));
                            }
                            let location = Location::Abi {
                                signature,
                                area,
                                index,
                            };
                            locations.push(location);
                            footprints.insert(location, footprint);
                        }
                    }
                }
            }
            Ok(())
        })?;
        locations.sort();

        // These relations are immutable properties of the checked draft. Building
        // them once keeps every transfer proportional to the locations it can
        // actually affect instead of to all storage in the callable.
        let mut alias_indices = vec![Vec::new(); locations.len()];
        let resource_indices: Vec<_> = locations
            .iter()
            .enumerate()
            .filter_map(|(index, location)| match location {
                Location::Resource(view) => Some((index, *view)),
                _ => None,
            })
            .collect();
        for (position, &(left_index, left_view)) in resource_indices.iter().enumerate() {
            for &(right_index, right_view) in &resource_indices[position + 1..] {
                if context
                    .resources
                    .overlaps(left_view, right_view)
                    .expect("checked views")
                {
                    alias_indices[left_index].push(right_index);
                    alias_indices[right_index].push(left_index);
                }
            }
        }
        let spill_indices: Vec<_> = locations
            .iter()
            .enumerate()
            .filter_map(|(index, location)| match location {
                Location::Spill(view) => Some((index, view.slot)),
                _ => None,
            })
            .collect();
        for (position, &(left_index, left_slot)) in spill_indices.iter().enumerate() {
            for &(right_index, right_slot) in &spill_indices[position + 1..] {
                if left_slot == right_slot {
                    alias_indices[left_index].push(right_index);
                    alias_indices[right_index].push(left_index);
                }
            }
        }
        for area in [AbiArea::Incoming, AbiArea::Outgoing, AbiArea::Results] {
            let area_indices: Vec<_> = locations
                .iter()
                .enumerate()
                .filter_map(|(index, location)| match location {
                    Location::Abi {
                        area: location_area,
                        ..
                    } if *location_area == area => Some((index, *location)),
                    _ => None,
                })
                .collect();
            for (position, &(left_index, left)) in area_indices.iter().enumerate() {
                for &(right_index, right) in &area_indices[position + 1..] {
                    let left = footprints[&left];
                    let right = footprints[&right];
                    if left.offset < right.offset + right.bytes
                        && right.offset < left.offset + left.bytes
                    {
                        alias_indices[left_index].push(right_index);
                        alias_indices[right_index].push(left_index);
                    }
                }
            }
        }
        for aliases in &mut alias_indices {
            aliases.sort_unstable();
        }

        let mut unit_locations: BTreeMap<UnitId, Vec<usize>> = BTreeMap::new();
        for &(index, view) in &resource_indices {
            for &unit in context.resources.view_units(view).expect("checked view") {
                unit_locations.entry(unit).or_default().push(index);
            }
        }
        let mut expiring_locations: BTreeMap<TransferPoint, Vec<usize>> = BTreeMap::new();
        for (storage, requirements) in draft.storage.iter().enumerate() {
            if let StorageLifetime::Transfer(point) = requirements.lifetime {
                let index = locations
                    .binary_search(&Location::Storage(StorageId(storage)))
                    .expect("collected storage location");
                expiring_locations.entry(point).or_default().push(index);
            }
        }
        let call_slot_locations = locations
            .iter()
            .enumerate()
            .filter_map(|(index, location)| {
                matches!(
                    location,
                    Location::Abi {
                        area: AbiArea::Outgoing | AbiArea::Results,
                        ..
                    }
                )
                .then_some(index)
            })
            .collect();
        let preserved = target.preserved_views();
        let mut tokens: Vec<_> = values
            .keys()
            .copied()
            .map(TransferValue::Selected)
            .collect();
        tokens.extend(preserved.iter().copied().map(TransferValue::Preserved));
        let token_layout = TokenLayout::new(tokens);
        let seed = State::empty(locations.len(), &token_layout)
            .ok_or_else(|| CheckFailure::new(CheckLocation::Entry, CheckReason::Capacity))?;
        Ok(Self {
            entry: entry.expect("verified entry"),
            inputs,
            abi,
            values,
            blocks,
            origins,
            locations,
            alias_indices,
            unit_locations,
            expiring_locations,
            call_slot_locations,
            token_layout,
            footprints,
            preserved,
            move_kills: BTreeMap::new(),
            seed,
        })
    }
    pub(super) fn failure(&self, location: CheckLocation, reason: CheckReason) -> CheckFailure {
        let mut failure = CheckFailure::new(location, reason);
        failure.origin = location
            .site()
            .and_then(|site| self.origins.get(&site).copied().flatten());
        failure
    }

    pub(super) fn tokens(&self) -> &[TransferValue] {
        self.token_layout.tokens()
    }
}
