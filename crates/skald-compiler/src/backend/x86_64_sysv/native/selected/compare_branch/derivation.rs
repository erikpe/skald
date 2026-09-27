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
pub(in crate::backend) enum Failure {
    RetainedResult,
    WrongSite,
    WrongComparison,
    WrongType,
    WrongUseCount,
    WrongBranch,
    WrongSelected,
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

/// Check the actual selected terminal against the resident verified lower body.
/// No candidate list or formation annotation is accepted as evidence here.
pub(in crate::backend::x86_64_sysv::native::selected) fn check_selected(
    body: &VerifiedCallable<'_>,
    draft: &crate::backend::selected::SelectedDraft<'_, super::super::Instruction>,
) -> Result<(), Failure> {
    use super::super::{Opcode, Site};
    use crate::backend::{graph::LoweredBlockId, selected::SelectedFact};
    use std::collections::BTreeSet;

    let mut values = None;
    let mut blocks = None;
    let mut instruction_sites = BTreeSet::new();
    let mut terminals = BTreeMap::new();
    draft.visit(|fact| {
        match fact {
            SelectedFact::Origins {
                values: v,
                blocks: b,
                ..
            } => {
                values = Some(v);
                blocks = Some(b);
            }
            SelectedFact::Instruction { payload, .. } => {
                if let Site::Instruction { block, ordinal } = payload.origin.site {
                    instruction_sites.insert((block, ordinal));
                }
            }
            SelectedFact::Terminal {
                block,
                payload: Some(payload),
                edges,
            } => {
                terminals.insert(block, (payload, edges));
            }
            _ => {}
        }
        Ok::<(), Failure>(())
    })?;
    let values = values.ok_or(Failure::WrongSelected)?;
    let blocks = blocks.ok_or(Failure::WrongSelected)?;
    let mapped_blocks = blocks
        .iter()
        .map(|(lower, selected)| (*selected, *lower))
        .collect::<BTreeMap<_, _>>();
    let inspector = Inspector::new(body);
    let lower = body.draft();
    let mut seen = BTreeSet::<LoweredBlockId>::new();
    for (selected_block, (terminal, selected_edges)) in &terminals {
        let Opcode::IntegerCompareBranch {
            condition,
            predicate,
            signed,
            operand_type,
            left,
            right,
            compare_site,
            compare_span,
        } = &terminal.opcode
        else {
            continue;
        };
        let Site::Terminator(lower_block) = terminal.origin.site else {
            return Err(Failure::WrongSite);
        };
        // Numeric correction may split a lower block before its terminal.
        // The terminal may live in that continuation, but never in another
        // lower block's mapped selected segment.
        if !blocks.contains_key(&lower_block)
            || mapped_blocks
                .get(selected_block)
                .is_some_and(|source| *source != lower_block)
            || !seen.insert(lower_block)
        {
            return Err(Failure::WrongSite);
        }
        let Site::Instruction {
            block: compare_block,
            ordinal,
        } = *compare_site
        else {
            return Err(Failure::WrongSite);
        };
        if compare_block != lower_block {
            return Err(Failure::WrongSite);
        }
        let block = lower
            .block_by_id(lower_block)
            .map_err(|_| Failure::WrongSite)?;
        let comparison = block.instructions.get(ordinal).ok_or(Failure::WrongSite)?;
        let (
            Operation::Compare {
                predicate: lower_predicate,
                left: lower_left,
                right: lower_right,
            },
            [result],
        ) = (&comparison.operation, comparison.results.as_slice())
        else {
            return Err(Failure::WrongComparison);
        };
        let Terminator::Branch {
            true_edge,
            false_edge,
            ..
        } = block.terminator.as_ref().ok_or(Failure::WrongBranch)?
        else {
            return Err(Failure::WrongBranch);
        };
        let lower_type = lower
            .value_by_id(*lower_left)
            .map_err(|_| Failure::WrongType)?
            .ty;
        let witness = Witness {
            block: lower_block,
            ordinal,
            result: *result,
            left: *lower_left,
            right: *lower_right,
            predicate: *lower_predicate,
            operand_type: lower_type,
            true_edge: true_edge.clone(),
            false_edge: false_edge.clone(),
        };
        inspector.check(&witness, !values.contains_key(result))?;
        if *predicate != witness.predicate
            || *operand_type != witness.operand_type
            || *signed != (*operand_type == ScalarType::I64)
            || *condition != super::super::verify::integer_condition(*predicate, *signed)
            || values.get(lower_left) != Some(&left.value)
            || values.get(lower_right) != Some(&right.value)
            || *compare_span
                != lower
                    .value_by_id(*result)
                    .map_err(|_| Failure::WrongType)?
                    .origin
            || instruction_sites.contains(&(compare_block, ordinal))
        {
            return Err(Failure::WrongSelected);
        }
        if selected_edges.len() != 2 {
            return Err(Failure::WrongBranch);
        }
        for (slot, lower_edge) in [true_edge, false_edge].into_iter().enumerate() {
            let (actual_target, actual_args) = &selected_edges[slot];
            let expected_target = *blocks.get(&lower_edge.target).ok_or(Failure::WrongBranch)?;
            let expected_args = lower_edge
                .arguments
                .iter()
                .map(|id| values.get(id).copied().ok_or(Failure::WrongBranch))
                .collect::<Result<Vec<_>, _>>()?;
            if expected_args.is_empty() {
                if *actual_target != expected_target || !actual_args.is_empty() {
                    return Err(Failure::WrongBranch);
                }
            } else {
                let Some((forward, forward_edges)) = terminals.get(actual_target) else {
                    return Err(Failure::WrongBranch);
                };
                if !actual_args.is_empty()
                    || forward.origin.site
                        != (Site::Edge {
                            block: lower_block,
                            slot,
                        })
                    || !matches!(forward.opcode, Opcode::Jump)
                    || *forward_edges != [(expected_target, expected_args)]
                {
                    return Err(Failure::WrongBranch);
                }
            }
        }
    }
    Ok(())
}
