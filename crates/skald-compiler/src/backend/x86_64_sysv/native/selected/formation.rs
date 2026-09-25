//! Bounded object-address formation and producer pruning before selection.
use super::Site;
use crate::backend::{
    graph::{LoweredObjectId, LoweredValueId},
    lir::{
        AddressProvenance, Call, CallTarget, Constant, Conversion, Operation, ScalarDomainEvidence,
        Terminator, VerifiedCallable,
    },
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
    addresses: BTreeMap<(crate::backend::graph::LoweredBlockId, usize), AddressDecision>,
    omitted_values: BTreeSet<LoweredValueId>,
    eligible_accesses: usize,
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

    pub(super) fn omits(&self, value: LoweredValueId) -> bool {
        self.omitted_values.contains(&value)
    }

    pub(super) fn metrics(&self) -> FormationMetrics {
        let mut metrics = FormationMetrics {
            eligible_accesses: self.eligible_accesses,
            ..FormationMetrics::default()
        };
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

        FormationPlan {
            addresses: self.addresses,
            omitted_values: omitted,
            eligible_accesses: self.eligible_accesses,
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

fn add_use(uses: &mut BTreeMap<LoweredValueId, usize>, value: LoweredValueId) {
    *uses
        .get_mut(&value)
        .expect("verified use has a declared value") += 1;
}

fn call_uses(call: &Call, mut use_value: impl FnMut(LoweredValueId)) {
    if let CallTarget::Indirect(target) = call.target {
        use_value(target);
    }
    for argument in &call.arguments {
        use_value(argument.value);
    }
}

fn evidence_uses(evidence: &ScalarDomainEvidence, mut use_value: impl FnMut(LoweredValueId)) {
    if let ScalarDomainEvidence::ExactConstant(value) = evidence {
        use_value(*value);
    }
}

fn operation_uses(
    operation: &Operation,
    formed_address: bool,
    mut use_value: impl FnMut(LoweredValueId),
) {
    match operation {
        Operation::Call(call) => call_uses(call, use_value),
        Operation::Trace(_)
        | Operation::Constant(_)
        | Operation::SymbolAddress { .. }
        | Operation::ObjectAddress(_)
        | Operation::Lifetime { .. } => {}
        Operation::Unary { value, .. } => use_value(*value),
        Operation::Binary { left, right, .. } | Operation::Compare { left, right, .. } => {
            use_value(*left);
            use_value(*right);
        }
        Operation::Divide {
            dividend,
            divisor,
            evidence,
            ..
        } => {
            use_value(*dividend);
            use_value(*divisor);
            evidence_uses(evidence, use_value);
        }
        Operation::Shift {
            value,
            count,
            evidence,
            ..
        } => {
            use_value(*value);
            use_value(*count);
            evidence_uses(evidence, use_value);
        }
        Operation::Convert {
            value, evidence, ..
        } => {
            use_value(*value);
            if let Some(evidence) = evidence {
                evidence_uses(evidence, use_value);
            }
        }
        Operation::ByteOffset { base, offset } => {
            use_value(*base);
            use_value(*offset);
        }
        Operation::ScaledIndex { base, index, .. } => {
            use_value(*base);
            use_value(*index);
        }
        Operation::Load { address, .. } => {
            if !formed_address {
                use_value(*address);
            }
        }
        Operation::Store { address, value, .. } => {
            if !formed_address {
                use_value(*address);
            }
            use_value(*value);
        }
    }
}

fn terminator_uses(
    block: crate::backend::graph::LoweredBlockId,
    terminator: &Terminator,
    mut use_value: impl FnMut(LoweredValueId),
) {
    match terminator {
        Terminator::Jump(_) | Terminator::HardTrap => {}
        Terminator::Branch { condition, .. } => use_value(*condition),
        Terminator::ScalarCheck { relation, .. } => match relation {
            crate::backend::lir::ScalarCheck::NonZeroDivisor { divisor, .. } => use_value(*divisor),
            crate::backend::lir::ScalarCheck::ShiftCountBelowWidth { count, .. } => {
                use_value(*count)
            }
            crate::backend::lir::ScalarCheck::FiniteTruncatedF64InIntegerRange {
                source, ..
            } => use_value(*source),
        },
        Terminator::Return(values) => values.iter().copied().for_each(&mut use_value),
        Terminator::ReportFailure { call, .. } | Terminator::NonReturningCall(call) => {
            call_uses(call, &mut use_value)
        }
    }
    for (_, edge) in terminator.edges(block) {
        for argument in &edge.arguments {
            use_value(*argument);
        }
    }
}

#[cfg(test)]
mod tests;
