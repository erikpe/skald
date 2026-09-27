//! Independent lower inspection for a proposed omitted compare result.
//! The caller must derive `selected_result_absent` from the selected graph, not
//! from the eligibility plan, when this interface is used for production.
use super::Witness;
use crate::backend::{
    graph::LoweredValueId,
    lir::{Operation, Terminator, VerifiedCallable},
    plan::ScalarType,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Failure {
    RetainedResult,
    WrongSite,
    WrongComparison,
    WrongType,
    WrongUseCount,
    WrongBranch,
}

pub(super) struct Inspector<'a, 'p> {
    body: &'a VerifiedCallable<'p>,
    uses: BTreeMap<LoweredValueId, usize>,
}

impl<'a, 'p> Inspector<'a, 'p> {
    pub(super) fn new(body: &'a VerifiedCallable<'p>) -> Self {
        Self {
            body,
            uses: super::count_all(body),
        }
    }

    pub(super) fn check(
        &self,
        witness: &Witness,
        selected_result_absent: bool,
    ) -> Result<(), Failure> {
        if !selected_result_absent {
            return Err(Failure::RetainedResult);
        }
        let lower = self.body.draft();
        let block = lower
            .block_by_id(witness.block)
            .map_err(|_| Failure::WrongSite)?;
        if block.instructions.len().checked_sub(1) != Some(witness.ordinal) {
            return Err(Failure::WrongSite);
        }
        let instruction = block
            .instructions
            .get(witness.ordinal)
            .ok_or(Failure::WrongSite)?;
        if instruction.results.as_slice() != [witness.result]
            || !matches!(
                instruction.operation,
                Operation::Compare { predicate, left, right }
                    if predicate == witness.predicate
                        && left == witness.left
                        && right == witness.right
            )
        {
            return Err(Failure::WrongComparison);
        }
        let left = lower
            .value_by_id(witness.left)
            .map_err(|_| Failure::WrongType)?;
        let right = lower
            .value_by_id(witness.right)
            .map_err(|_| Failure::WrongType)?;
        let result = lower
            .value_by_id(witness.result)
            .map_err(|_| Failure::WrongType)?;
        if left.ty != witness.operand_type
            || right.ty != witness.operand_type
            || !matches!(
                witness.operand_type,
                ScalarType::I64 | ScalarType::U64 | ScalarType::U8
            )
            || result.ty != ScalarType::Bool
        {
            return Err(Failure::WrongType);
        }
        if self.uses.get(&witness.result) != Some(&1) {
            return Err(Failure::WrongUseCount);
        }
        match block.terminator.as_ref().ok_or(Failure::WrongBranch)? {
            Terminator::Branch {
                condition,
                true_edge,
                false_edge,
            } if *condition == witness.result
                && true_edge == &witness.true_edge
                && false_edge == &witness.false_edge =>
            {
                Ok(())
            }
            _ => Err(Failure::WrongBranch),
        }
    }
}
