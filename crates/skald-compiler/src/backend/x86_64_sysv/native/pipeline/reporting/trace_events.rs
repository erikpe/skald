//! Count trace maintenance by checked lower origin and physical group identity.
//! Machine instruction spelling is deliberately irrelevant to this observation.
use std::collections::BTreeMap;

use crate::backend::{
    lir::{Operation, TraceAction, VerifiedCallable},
    placement::{Site, TransferPoint},
    selected::{SelectedFact, VerifiedSelectedCallable},
    BackendMetric,
};

use super::super::super::{
    physical::{PhysicalFact, VerifiedPhysicalCallable},
    selected::{Instruction, Site as LowerSite},
};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Event {
    Push,
    Pop,
    Location,
}

impl Event {
    fn index(self) -> usize {
        match self {
            Self::Push => 0,
            Self::Pop => 1,
            Self::Location => 2,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Cost {
    events: usize,
    recipe: usize,
    transfers: usize,
}

pub(super) fn metrics(
    body: &VerifiedPhysicalCallable<'_, '_, '_, '_>,
    lower: &VerifiedCallable<'_>,
    selected: &VerifiedSelectedCallable<'_, Instruction>,
) -> Vec<BackendMetric> {
    let mut lower_events = BTreeMap::new();
    let mut costs = [Cost::default(); 3];
    for (block, data) in lower.draft().blocks() {
        for (ordinal, instruction) in data.instructions.iter().enumerate() {
            let kind = match instruction.operation {
                Operation::Trace(TraceAction::PushFrame { .. }) => Some(Event::Push),
                Operation::Trace(TraceAction::PopFrame { .. }) => Some(Event::Pop),
                Operation::Trace(TraceAction::ReplaceLocation { .. }) => Some(Event::Location),
                _ => None,
            };
            if let Some(kind) = kind {
                lower_events.insert((block, ordinal), kind);
                costs[kind.index()].events += 1;
            }
        }
    }
    if lower_events.is_empty() {
        return vec![];
    }

    let mut selected_events = BTreeMap::new();
    selected
        .visit::<()>(|fact| {
            if let SelectedFact::Instruction {
                block,
                ordinal,
                payload,
            } = fact
            {
                if let LowerSite::Instruction {
                    block: source,
                    ordinal: source_ordinal,
                } = payload.origin().site
                {
                    if let Some(kind) = lower_events.get(&(source, source_ordinal)) {
                        selected_events.insert(Site::Instruction { block, ordinal }, *kind);
                    }
                }
            }
            Ok(())
        })
        .expect("infallible selected trace observation");

    body.visit(|fact| {
        if let PhysicalFact::Group {
            site,
            transfer,
            instructions,
        } = fact
        {
            if let Some(kind) = site.and_then(|site| selected_events.get(&site)) {
                costs[kind.index()].recipe += instructions;
            }
            let adjacent_site = match transfer {
                Some(TransferPoint::Before(site) | TransferPoint::After(site)) => Some(site),
                _ => None,
            };
            if let Some(kind) = adjacent_site.and_then(|site| selected_events.get(&site)) {
                costs[kind.index()].transfers += instructions;
            }
        }
    });

    let mut metrics = Vec::with_capacity(9);
    let names = [
        (
            "trace push events",
            "trace push recipe instructions",
            "trace push adjacent transfer instructions",
        ),
        (
            "trace pop events",
            "trace pop recipe instructions",
            "trace pop adjacent transfer instructions",
        ),
        (
            "trace location events",
            "trace location recipe instructions",
            "trace location adjacent transfer instructions",
        ),
    ];
    for ((events, recipe, transfers), cost) in names.into_iter().zip(costs) {
        metrics.push(BackendMetric::count(events, cost.events));
        metrics.push(BackendMetric::count(recipe, cost.recipe));
        metrics.push(BackendMetric::count(transfers, cost.transfers));
    }
    metrics
}
