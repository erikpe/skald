//! Target-owned eligibility for direct integer compare branches.
//! The independent derivation checker does not trust these candidate claims.
mod derivation;
pub(in crate::backend) use derivation::Failure;

use super::uses::count_all;
use crate::backend::{
    graph::{LoweredBlockId, LoweredValueId},
    lir::{Operation, Terminator, VerifiedCallable},
    plan::ScalarType,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::backend::x86_64_sysv::native) struct Metrics {
    pub eligible_i64: usize,
    pub eligible_u64: usize,
    pub eligible_u8: usize,
    pub retained_other_type: usize,
    pub retained_nonterminal: usize,
    pub retained_cross_block: usize,
    pub retained_extra_use: usize,
    pub retained_branch_kind: usize,
    pub retained_formation_conflict: usize,
}

impl Metrics {
    pub fn eligible(self) -> usize {
        self.eligible_i64 + self.eligible_u64 + self.eligible_u8
    }

    pub fn candidates(self) -> usize {
        self.eligible()
            + self.retained_other_type
            + self.retained_nonterminal
            + self.retained_cross_block
            + self.retained_extra_use
            + self.retained_branch_kind
            + self.retained_formation_conflict
    }
}

/// An explicit lower claim for the later selected-to-lower derivation check.
/// The inspector re-reads the verified body instead of consulting this plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Witness {
    pub block: LoweredBlockId,
    pub ordinal: usize,
    pub result: LoweredValueId,
    pub left: LoweredValueId,
    pub right: LoweredValueId,
    pub predicate: crate::primitive_comparison::PrimitiveComparisonPredicate,
    pub operand_type: ScalarType,
    pub true_edge: crate::backend::lir::Edge,
    pub false_edge: crate::backend::lir::Edge,
}

#[derive(Clone, Copy)]
struct BranchUse {
    block: LoweredBlockId,
}

#[cfg(test)]
fn measure(body: &VerifiedCallable<'_>) -> Metrics {
    let formation = super::formation::FormationPlan::analyze(body);
    measure_with_omissions(body, |value| formation.omits(value))
}

pub(super) fn measure_with_omissions(
    body: &VerifiedCallable<'_>,
    is_omitted: impl Fn(LoweredValueId) -> bool,
) -> Metrics {
    analyze(body, is_omitted).1
}

pub(super) fn analyze(
    body: &VerifiedCallable<'_>,
    is_omitted: impl Fn(LoweredValueId) -> bool,
) -> (BTreeMap<LoweredBlockId, Witness>, Metrics) {
    let lower = body.draft();
    let types: BTreeMap<_, _> = lower.values().map(|(id, value)| (id, value.ty)).collect();
    let uses = count_all(body);
    let mut branches = BTreeMap::<LoweredValueId, BranchUse>::new();
    for (block_id, block) in lower.blocks() {
        if let Some(Terminator::Branch { condition, .. }) = &block.terminator {
            branches.insert(*condition, BranchUse { block: block_id });
        }
    }
    let inspector = derivation::Inspector::new(body);
    let mut metrics = Metrics::default();
    let mut candidates = BTreeMap::new();
    for (block_id, block) in lower.blocks() {
        for (ordinal, instruction) in block.instructions.iter().enumerate() {
            let Operation::Compare {
                predicate,
                left,
                right,
            } = instruction.operation
            else {
                continue;
            };
            let [result] = instruction.results.as_slice() else {
                unreachable!("verified comparison has one result")
            };
            let ty = types[&left];
            if ty != types[&right]
                || !matches!(ty, ScalarType::I64 | ScalarType::U64 | ScalarType::U8)
            {
                metrics.retained_other_type += 1;
            } else if ordinal + 1 != block.instructions.len() {
                metrics.retained_nonterminal += 1;
            } else if let Some(branch) = branches.get(result) {
                if branch.block != block_id {
                    metrics.retained_cross_block += 1;
                } else if uses[result] != 1 {
                    metrics.retained_extra_use += 1;
                } else if is_omitted(*result) || is_omitted(left) || is_omitted(right) {
                    metrics.retained_formation_conflict += 1;
                } else {
                    let Terminator::Branch {
                        true_edge,
                        false_edge,
                        ..
                    } = block.terminator.as_ref().expect("verified terminator")
                    else {
                        unreachable!("same-block branch map")
                    };
                    let witness = Witness {
                        block: block_id,
                        ordinal,
                        result: *result,
                        left,
                        right,
                        predicate,
                        operand_type: ty,
                        true_edge: true_edge.clone(),
                        false_edge: false_edge.clone(),
                    };
                    inspector
                        .check(&witness, true)
                        .expect("eligible candidate must satisfy independent lower inspection");
                    candidates.insert(block_id, witness);
                    match ty {
                        ScalarType::I64 => metrics.eligible_i64 += 1,
                        ScalarType::U64 => metrics.eligible_u64 += 1,
                        ScalarType::U8 => metrics.eligible_u8 += 1,
                        _ => unreachable!(),
                    }
                }
            } else {
                metrics.retained_branch_kind += 1;
            }
        }
    }
    (candidates, metrics)
}

pub(super) use derivation::check_selected;

#[cfg(test)]
mod tests;
