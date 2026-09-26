use super::{identity::IdentityMap, AllocationPilotError};
use crate::backend::{
    allocation::view::{InstructionOrigin, TargetView},
    graph::SelectedValueId,
    placement::{PlacementDraft, StoragePurpose, TransferValue},
    selected::{Representation, VerifiedSelectedCallable, ViewId},
    x86_64_sysv::SelectedInstruction,
};
use regalloc2::{Allocation, Edit, InstPosition, Output, ProgPoint};
#[cfg(test)]
thread_local! {
    static COLLECTIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Write},
    time::Duration,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::backend) struct AllocationTimings {
    pub adapter: Duration,
    pub allocation: Duration,
    pub translation: Duration,
    pub checking: Duration,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(in crate::backend) struct AllocationMetrics {
    pub selected_values: usize,
    pub register_resident_values: usize,
    pub split_values: usize,
    pub spill_slots: usize,
    pub spill_bytes: usize,
    pub reused_spill_slots: usize,
    pub spills: usize,
    pub reloads: usize,
    pub allocator_moves: usize,
    pub coalesced_moves: usize,
    pub preserved_resources: usize,
    pub preservation_transfers: usize,
    pub ranges: usize,
    pub peak_live_ranges: usize,
    pub timings: AllocationTimings,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum AllocationLocation {
    Resource(ViewId),
    Spill(usize),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Range {
    value: SelectedValueId,
    representation: Representation,
    start: String,
    end: String,
    location: AllocationLocation,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Movement {
    point: String,
    value: SelectedValueId,
    from: AllocationLocation,
    to: AllocationLocation,
    omitted: bool,
}

/// Stable dependency-neutral evidence for one allocator result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::backend) struct AllocationReport {
    owner: String,
    ranges: Vec<Range>,
    movements: Vec<Movement>,
    pub metrics: AllocationMetrics,
}

impl AllocationReport {
    pub(super) fn collect(
        selected: &VerifiedSelectedCallable<'_, SelectedInstruction>,
        view: &TargetView<'_>,
        output: &Output,
        identities: &IdentityMap,
        draft: &PlacementDraft<'_, '_, SelectedInstruction>,
        timings: AllocationTimings,
    ) -> Result<Self, AllocationPilotError> {
        #[cfg(test)]
        COLLECTIONS.with(|count| count.set(count.get() + 1));
        let mut ranges = Vec::new();
        let mut locations = BTreeMap::<SelectedValueId, BTreeSet<AllocationLocation>>::new();
        for &(label, start, end, allocation) in &output.debug_locations {
            let Some((value, representation)) = identities.label(label) else {
                continue;
            };
            let location = stable_location(selected, view, allocation, representation, value)?;
            locations.entry(value).or_default().insert(location);
            ranges.push(Range {
                value,
                representation,
                start: coordinate(view, start),
                end: coordinate(view, end),
                location,
            });
        }
        ranges.sort_by(|left, right| {
            (left.value, &left.start, &left.end, left.location).cmp(&(
                right.value,
                &right.start,
                &right.end,
                right.location,
            ))
        });

        let mut movements = Vec::new();
        let mut spills = 0;
        let mut reloads = 0;
        let mut coalesced = 0;
        for &(point, ref edit) in &output.edits {
            let Edit::Move { from, to } = *edit;
            let Some((value, representation)) =
                identity_for_edit(output, identities, point, from, to)
            else {
                continue;
            };
            let from = stable_location(selected, view, from, representation, value)?;
            let to = stable_location(selected, view, to, representation, value)?;
            spills += usize::from(matches!(
                (from, to),
                (
                    AllocationLocation::Resource(_),
                    AllocationLocation::Spill(_)
                )
            ));
            reloads += usize::from(matches!(
                (from, to),
                (
                    AllocationLocation::Spill(_),
                    AllocationLocation::Resource(_)
                )
            ));
            let omitted = from == to;
            coalesced += usize::from(omitted);
            movements.push(Movement {
                point: coordinate(view, point),
                value,
                from,
                to,
                omitted,
            });
        }

        let spill_slots = draft.spill_slots_for_evidence().collect::<Vec<_>>();
        let metrics = AllocationMetrics {
            selected_values: identities.selected_value_count(),
            register_resident_values: locations
                .values()
                .filter(|set| {
                    set.iter()
                        .any(|location| matches!(location, AllocationLocation::Resource(_)))
                })
                .count(),
            split_values: locations.values().filter(|set| set.len() > 1).count(),
            spill_slots: spill_slots.len(),
            spill_bytes: spill_slots.iter().map(|slot| slot.bytes).sum(),
            reused_spill_slots: spill_slots
                .iter()
                .filter(|slot| slot.contributors.len() > 1)
                .count(),
            spills,
            reloads,
            allocator_moves: output.edits.len(),
            coalesced_moves: coalesced,
            preserved_resources: draft
                .storage_for_evidence()
                .filter(|storage| matches!(storage.purpose, StoragePurpose::CalleeSave(_)))
                .count(),
            preservation_transfers: draft
                .transfers_for_evidence()
                .filter(|transfer| matches!(transfer.value, TransferValue::Preserved(_)))
                .count(),
            ranges: ranges.len(),
            peak_live_ranges: output.stats.final_liverange_count,
            timings,
        };
        let owner = format!("{:?}", selected.receipt().key());
        Ok(Self {
            owner,
            ranges,
            movements,
            metrics,
        })
    }

    pub(in crate::backend) fn write_to(&self, out: &mut dyn Write) -> fmt::Result {
        writeln!(out, "skald-allocation schema=1 callable={}", self.owner)?;
        for range in &self.ranges {
            writeln!(
                out,
                "range value={} representation={:?} start={} end={} location={}",
                range.value.index(),
                range.representation,
                range.start,
                range.end,
                location_text(range.location)
            )?;
        }
        for movement in &self.movements {
            writeln!(
                out,
                "edit point={} value={} from={} to={} omitted={}",
                movement.point,
                movement.value.index(),
                location_text(movement.from),
                location_text(movement.to),
                movement.omitted
            )?;
        }
        let m = &self.metrics;
        writeln!(out, "metrics values={} register-values={} split-values={} spill-slots={} spill-bytes={} reused-spill-slots={} spills={} reloads={} allocator-moves={} coalesced-moves={} preserved-resources={} preservation-transfers={} ranges={} peak-live-ranges={}", m.selected_values, m.register_resident_values, m.split_values, m.spill_slots, m.spill_bytes, m.reused_spill_slots, m.spills, m.reloads, m.allocator_moves, m.coalesced_moves, m.preserved_resources, m.preservation_transfers, m.ranges, m.peak_live_ranges)
    }
}

fn stable_location(
    selected: &VerifiedSelectedCallable<'_, SelectedInstruction>,
    view: &TargetView<'_>,
    allocation: Allocation,
    representation: Representation,
    value: SelectedValueId,
) -> Result<AllocationLocation, AllocationPilotError> {
    if let Some(register) = allocation.as_reg() {
        let catalog = &selected.draft().context().resources;
        return view
            .views
            .iter()
            .filter(|(_, candidate)| *candidate == register)
            .find_map(|&(candidate, _)| {
                catalog
                    .require_view(
                        candidate,
                        representation.bits(),
                        representation.bank(),
                        true,
                    )
                    .is_ok()
                    .then_some(AllocationLocation::Resource(candidate))
            })
            .ok_or(AllocationPilotError::UnknownRegisterView {
                value: value.index(),
            });
    }
    allocation
        .as_stack()
        .map(|slot| AllocationLocation::Spill(slot.index()))
        .ok_or(AllocationPilotError::InvalidAllocation)
}

fn identity_for_edit(
    output: &Output,
    identities: &IdentityMap,
    point: ProgPoint,
    from: Allocation,
    to: Allocation,
) -> Option<(SelectedValueId, Representation)> {
    output
        .debug_locations
        .iter()
        .find_map(|&(label, start, end, allocation)| {
            ((allocation == from && (end == point || start <= point && point < end))
                || (allocation == to && start == point))
                .then(|| identities.label(label))
                .flatten()
        })
}

fn coordinate(view: &TargetView<'_>, point: ProgPoint) -> String {
    let side = match point.pos() {
        InstPosition::Before => "before",
        InstPosition::After => "after",
    };
    let origin = view
        .view
        .instructions
        .get(point.inst().index())
        .map(|instruction| instruction.origin);
    match origin {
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
    }
}

fn location_text(location: AllocationLocation) -> String {
    match location {
        AllocationLocation::Resource(view) => format!("resource:{view:?}"),
        AllocationLocation::Spill(slot) => format!("spill:{slot}"),
    }
}

#[cfg(test)]
pub(in crate::backend) fn collection_count() -> usize {
    COLLECTIONS.with(std::cell::Cell::get)
}

#[cfg(test)]
pub(in crate::backend) fn reset_collection_count() {
    COLLECTIONS.with(|count| count.set(0));
}
