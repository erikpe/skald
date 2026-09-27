//! Exact lower-LIR opportunities for target-owned right-hand integer immediates.
//!
//! The structural-gate counters and production formation share this exact
//! classifier; lower-to-selected derivation is checked separately.
use super::{
    uses::{add_use, operation_uses, terminator_uses},
    EncodableInteger,
};
use crate::backend::{
    graph::{LoweredBlockId, LoweredValueId},
    lir::{BinaryOperation, Constant, Operation, VerifiedCallable},
    plan::ScalarType,
    selected::{Representation, RepresentationKind},
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::backend::x86_64_sysv::native) struct Metrics {
    pub add: usize,
    pub subtract: usize,
    pub compare: usize,
    pub retained_nonconstant: usize,
    pub retained_type: usize,
    pub retained_cross_block: usize,
    pub retained_multiple_use: usize,
    pub retained_unencodable: usize,
}

impl Metrics {
    pub fn eligible(self) -> usize {
        self.add + self.subtract + self.compare
    }

    pub fn candidates(self) -> usize {
        self.eligible()
            + self.retained_nonconstant
            + self.retained_type
            + self.retained_cross_block
            + self.retained_multiple_use
            + self.retained_unencodable
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    Add,
    Subtract,
    Compare,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Opportunity {
    pub producer: LoweredValueId,
    pub immediate: EncodableInteger,
    pub kind: Kind,
}

pub(super) struct Analysis {
    pub opportunities: BTreeMap<(LoweredBlockId, usize), Opportunity>,
    pub metrics: Metrics,
}

#[derive(Clone, Copy)]
struct Producer {
    block: LoweredBlockId,
    ordinal: usize,
    constant: Constant,
}

pub(in crate::backend::x86_64_sysv::native) fn measure(body: &VerifiedCallable<'_>) -> Metrics {
    analyze(body).metrics
}

pub(super) fn analyze(body: &VerifiedCallable<'_>) -> Analysis {
    let lower = body.draft();
    let types: BTreeMap<_, _> = lower.values().map(|(id, fact)| (id, fact.ty)).collect();
    let mut producers = BTreeMap::<LoweredValueId, Producer>::new();
    let mut uses = types.keys().map(|id| (*id, 0usize)).collect();
    for input in lower.inputs() {
        add_use(&mut uses, *input);
    }
    for (block_id, block) in lower.blocks() {
        for (ordinal, instruction) in block.instructions.iter().enumerate() {
            if let (Operation::Constant(constant), [result]) =
                (&instruction.operation, instruction.results.as_slice())
            {
                producers.insert(
                    *result,
                    Producer {
                        block: block_id,
                        ordinal,
                        constant: *constant,
                    },
                );
            }
            operation_uses(&instruction.operation, false, |value| {
                add_use(&mut uses, value)
            });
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

    let mut metrics = Metrics::default();
    let mut opportunities = BTreeMap::new();
    for (block_id, block) in lower.blocks() {
        for (ordinal, instruction) in block.instructions.iter().enumerate() {
            let (kind, left, right) = match instruction.operation {
                Operation::Binary {
                    operation: BinaryOperation::Add,
                    left,
                    right,
                } => (Kind::Add, left, right),
                Operation::Binary {
                    operation: BinaryOperation::Subtract,
                    left,
                    right,
                } => (Kind::Subtract, left, right),
                Operation::Compare { left, right, .. } => (Kind::Compare, left, right),
                _ => continue,
            };
            let Some(producer) = producers.get(&right) else {
                metrics.retained_nonconstant += 1;
                continue;
            };
            let ty = types[&right];
            if types[&left] != ty || !matches_integer(producer.constant, ty) {
                metrics.retained_type += 1;
            } else if producer.block != block_id || producer.ordinal >= ordinal {
                metrics.retained_cross_block += 1;
            } else if uses[&right] != 1 {
                metrics.retained_multiple_use += 1;
            } else if !encodable(producer.constant) {
                metrics.retained_unencodable += 1;
            } else {
                let representation = Representation::from_scalar(ty, 64)
                    .expect("matched integer scalar has a selected representation");
                let immediate = EncodableInteger::new(producer.constant, representation)
                    .expect("encoding was checked above");
                opportunities.insert(
                    (block_id, ordinal),
                    Opportunity {
                        producer: right,
                        immediate,
                        kind,
                    },
                );
                match kind {
                    Kind::Add => metrics.add += 1,
                    Kind::Subtract => metrics.subtract += 1,
                    Kind::Compare => metrics.compare += 1,
                }
            }
        }
    }
    Analysis {
        opportunities,
        metrics,
    }
}

fn matches_integer(constant: Constant, ty: ScalarType) -> bool {
    matches!(
        (constant, ty),
        (Constant::I64(_), ScalarType::I64)
            | (Constant::U64(_), ScalarType::U64)
            | (Constant::U8(_), ScalarType::U8)
    )
}

fn encodable(constant: Constant) -> bool {
    let width = match constant {
        Constant::U8(_) => 8,
        Constant::I64(_) | Constant::U64(_) => 64,
        _ => return false,
    };
    let representation =
        Representation::new(RepresentationKind::Bits, width).expect("known integer width");
    EncodableInteger::new(constant, representation).is_some()
}

#[cfg(test)]
mod tests;
