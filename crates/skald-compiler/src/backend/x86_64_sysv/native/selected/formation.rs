//! Target-owned address and arithmetic-immediate decisions with one omission set.
use super::{
    immediate_eligibility::{self, Kind},
    uses::{add_use, operation_uses, terminator_uses},
    EncodableInteger, Site,
};
use crate::backend::{
    graph::{LoweredBlockId, LoweredObjectId, LoweredValueId},
    lir::{AddressProvenance, Constant, Conversion, Operation, VerifiedCallable},
    plan::LayoutDisposition,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RetainedReason {
    Static,
    Unknown,
    TraceObject,
    UnsupportedGraph,
    UnrepresentableAccess,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AddressDecision {
    Object {
        object: LoweredObjectId,
        displacement: usize,
    },
    Value(RetainedReason),
}

pub(super) struct FormationPlan {
    addresses: BTreeMap<(LoweredBlockId, usize), AddressDecision>,
    immediates: BTreeMap<(LoweredBlockId, usize), EncodableInteger>,
    omitted_values: BTreeSet<LoweredValueId>,
    eligible_accesses: usize,
    retained_immediate_conflicts: usize,
    formed_add_immediates: usize,
    formed_subtract_immediates: usize,
    formed_compare_immediates: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::backend::x86_64_sysv::native) struct FormationMetrics {
    pub eligible_accesses: usize,
    pub formed_accesses: usize,
    pub retained_accesses: usize,
    pub retained_static: usize,
    pub retained_unknown: usize,
    pub retained_trace_object: usize,
    pub retained_unsupported_graph: usize,
    pub retained_unrepresentable: usize,
    pub formed_add_immediates: usize,
    pub formed_subtract_immediates: usize,
    pub formed_compare_immediates: usize,
    pub retained_immediate_conflicts: usize,
}

impl FormationPlan {
    pub(super) fn analyze(body: &VerifiedCallable<'_>) -> Self {
        Analysis::new(body).finish()
    }

    pub(super) fn address(&self, site: Site) -> AddressDecision {
        let Site::Instruction { block, ordinal } = site else {
            panic!("memory address decision requested outside an instruction")
        };
        self.addresses[&(block, ordinal)]
    }

    pub(super) fn immediate(&self, site: Site) -> Option<EncodableInteger> {
        let Site::Instruction { block, ordinal } = site else {
            return None;
        };
        self.immediates.get(&(block, ordinal)).copied()
    }

    pub(super) fn omits(&self, value: LoweredValueId) -> bool {
        self.omitted_values.contains(&value)
    }

    pub(super) fn metrics(&self) -> FormationMetrics {
        let mut metrics = FormationMetrics {
            eligible_accesses: self.eligible_accesses,
            ..FormationMetrics::default()
        };
        metrics.formed_add_immediates = self.formed_add_immediates;
        metrics.formed_subtract_immediates = self.formed_subtract_immediates;
        metrics.formed_compare_immediates = self.formed_compare_immediates;
        metrics.retained_immediate_conflicts = self.retained_immediate_conflicts;
        for decision in self.addresses.values() {
            match decision {
                AddressDecision::Object { .. } => metrics.formed_accesses += 1,
                AddressDecision::Value(reason) => {
                    metrics.retained_accesses += 1;
                    match reason {
                        RetainedReason::Static => metrics.retained_static += 1,
                        RetainedReason::Unknown => metrics.retained_unknown += 1,
                        RetainedReason::TraceObject => metrics.retained_trace_object += 1,
                        RetainedReason::UnsupportedGraph => metrics.retained_unsupported_graph += 1,
                        RetainedReason::UnrepresentableAccess => {
                            metrics.retained_unrepresentable += 1
                        }
                    }
                }
            }
        }
        metrics
    }

    #[cfg(test)]
    pub(super) fn omitted_values(&self) -> &BTreeSet<LoweredValueId> {
        &self.omitted_values
    }
}

pub(in crate::backend::x86_64_sysv::native) fn measure(
    body: &VerifiedCallable<'_>,
) -> FormationMetrics {
    FormationPlan::analyze(body).metrics()
}

#[derive(Clone, Copy)]
struct Producer<'a> {
    operation: &'a Operation,
}

struct Analysis<'a, 'p> {
    body: &'a VerifiedCallable<'p>,
    producers: BTreeMap<LoweredValueId, Producer<'a>>,
    provenance: BTreeMap<LoweredValueId, AddressProvenance>,
    objects: BTreeMap<LoweredObjectId, &'a crate::backend::lir::Object>,
    addresses: BTreeMap<(crate::backend::graph::LoweredBlockId, usize), AddressDecision>,
    candidates: BTreeSet<LoweredValueId>,
    eligible_accesses: usize,
}

impl<'a, 'p> Analysis<'a, 'p> {
    fn new(body: &'a VerifiedCallable<'p>) -> Self {
        let lower = body.draft();
        let mut producers = BTreeMap::new();
        for (_, block) in lower.blocks() {
            for instruction in &block.instructions {
                for result in &instruction.results {
                    producers.insert(
                        *result,
                        Producer {
                            operation: &instruction.operation,
                        },
                    );
                }
            }
        }
        Self {
            body,
            producers,
            provenance: lower
                .values()
                .map(|(id, value)| (id, value.provenance))
                .collect(),
            objects: lower.objects().collect(),
            addresses: BTreeMap::new(),
            candidates: BTreeSet::new(),
            eligible_accesses: 0,
        }
    }

    fn finish(mut self) -> FormationPlan {
        let lower = self.body.draft();
        for (block_id, block) in lower.blocks() {
            for (ordinal, instruction) in block.instructions.iter().enumerate() {
                let (address, representation) = match &instruction.operation {
                    Operation::Load {
                        address,
                        representation,
                    }
                    | Operation::Store {
                        address,
                        representation,
                        ..
                    } => (*address, *representation),
                    _ => continue,
                };
                let decision = self.classify(address, representation);
                self.addresses.insert((block_id, ordinal), decision);
            }
        }

        let mut uses = BTreeMap::<LoweredValueId, usize>::new();
        for (value, _) in lower.values() {
            uses.insert(value, 0);
        }
        for input in lower.inputs() {
            add_use(&mut uses, *input);
        }
        for (block_id, block) in lower.blocks() {
            for (ordinal, instruction) in block.instructions.iter().enumerate() {
                operation_uses(
                    &instruction.operation,
                    matches!(
                        self.addresses.get(&(block_id, ordinal)),
                        Some(AddressDecision::Object { .. })
                    ),
                    |value| add_use(&mut uses, value),
                );
            }
            terminator_uses(
                block_id,
                block
                    .terminator
                    .as_ref()
                    .expect("verified lower terminator"),
                |value| add_use(&mut uses, value),
            );
        }

        let mut omitted = BTreeSet::new();
        while let Some(value) = self
            .candidates
            .iter()
            .copied()
            .find(|value| !omitted.contains(value) && uses[value] == 0)
        {
            omitted.insert(value);
            let producer = self.producers[&value];
            operation_uses(producer.operation, false, |used| {
                let count = uses
                    .get_mut(&used)
                    .expect("verified operation use has a value");
                *count = count
                    .checked_sub(1)
                    .expect("omitted producer use was counted");
            });
        }

        let opportunities = immediate_eligibility::analyze(self.body);
        let mut immediates = BTreeMap::new();
        let mut formed_add_immediates = 0;
        let mut formed_subtract_immediates = 0;
        let mut formed_compare_immediates = 0;
        let mut retained_immediate_conflicts = 0;
        for (site, opportunity) in opportunities.opportunities {
            if omitted.contains(&opportunity.producer) {
                retained_immediate_conflicts += 1;
                continue;
            }
            omitted.insert(opportunity.producer);
            immediates.insert(site, opportunity.immediate);
            match opportunity.kind {
                Kind::Add => formed_add_immediates += 1,
                Kind::Subtract => formed_subtract_immediates += 1,
                Kind::Compare => formed_compare_immediates += 1,
            }
        }

        FormationPlan {
            addresses: self.addresses,
            immediates,
            omitted_values: omitted,
            eligible_accesses: self.eligible_accesses,
            retained_immediate_conflicts,
            formed_add_immediates,
            formed_subtract_immediates,
            formed_compare_immediates,
        }
    }

    fn classify(
        &mut self,
        address: LoweredValueId,
        representation: crate::backend::lir::MemoryRepresentation,
    ) -> AddressDecision {
        let (object, displacement) = match self.provenance[&address] {
            AddressProvenance::Object { object, offset } => (object, offset),
            AddressProvenance::Static { .. } => {
                return AddressDecision::Value(RetainedReason::Static)
            }
            AddressProvenance::Unknown => return AddressDecision::Value(RetainedReason::Unknown),
        };
        let object_fact = self.objects[&object];
        if object_fact.role == crate::backend::lir::ObjectRole::TraceRecord {
            return AddressDecision::Value(RetainedReason::TraceObject);
        }
        if object_fact.layout.disposition != LayoutDisposition::Addressable
            || representation.bytes == 0
            || representation.alignment == 0
            || object_fact.layout.alignment < representation.alignment
            || displacement % representation.alignment != 0
            || displacement > i32::MAX as usize
            || match displacement.checked_add(representation.bytes) {
                Some(end) => end > object_fact.layout.size,
                None => true,
            }
        {
            return AddressDecision::Value(RetainedReason::UnrepresentableAccess);
        }
        self.eligible_accesses += 1;

        let mut slice = BTreeSet::new();
        let Some((chain_object, chain_displacement)) =
            self.address_chain(address, &mut BTreeSet::new(), &mut slice)
        else {
            return AddressDecision::Value(RetainedReason::UnsupportedGraph);
        };
        if chain_object != object || chain_displacement != displacement {
            return AddressDecision::Value(RetainedReason::UnsupportedGraph);
        }
        self.candidates.extend(slice);
        AddressDecision::Object {
            object,
            displacement,
        }
    }

    fn address_chain(
        &self,
        value: LoweredValueId,
        visiting: &mut BTreeSet<LoweredValueId>,
        slice: &mut BTreeSet<LoweredValueId>,
    ) -> Option<(LoweredObjectId, usize)> {
        if !visiting.insert(value) {
            return None;
        }
        let producer = self.producers.get(&value)?;
        let result = match producer.operation {
            Operation::ObjectAddress(object) => {
                slice.insert(value);
                Some((*object, 0))
            }
            Operation::Convert {
                conversion: Conversion::Identity,
                value: input,
                evidence: None,
                ..
            } => {
                let result = self.address_chain(*input, visiting, slice)?;
                slice.insert(value);
                Some(result)
            }
            Operation::ByteOffset { base, offset } => {
                let (object, base_displacement) = self.address_chain(*base, visiting, slice)?;
                let offset_value = self.integer_constant(*offset)?;
                let displacement = (base_displacement as i128)
                    .checked_add(offset_value)
                    .and_then(|value| usize::try_from(value).ok())?;
                slice.insert(value);
                slice.insert(*offset);
                Some((object, displacement))
            }
            _ => None,
        };
        visiting.remove(&value);
        result
    }

    fn integer_constant(&self, value: LoweredValueId) -> Option<i128> {
        match self.producers.get(&value)?.operation {
            Operation::Constant(Constant::I64(value)) => Some(*value as i128),
            Operation::Constant(Constant::U64(value)) => Some(*value as i128),
            Operation::Constant(Constant::U8(value)) => Some(i128::from(*value)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
