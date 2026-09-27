//! Prove formed arithmetic literals against the live verified lower body.
//!
//! This check reads the lower graph's independent use description. It does not
//! consult the formation plan or its use counter.
use super::{EncodableInteger, Instruction, Opcode, Site, ValueRef};
use crate::backend::{
    graph::{GraphView, LoweredBlockId, SelectedBlockId},
    lir::{BinaryOperation, Constant, Operation, VerifiedCallable},
    plan::ScalarType,
    selected::{Representation, SelectedDraft, SelectedFact},
};
use crate::source::Span;
use std::collections::BTreeMap;

#[derive(Debug)]
pub(in crate::backend) struct DerivationError {
    pub site: Option<Site>,
    pub reason: &'static str,
}

impl DerivationError {
    fn at(site: Site, reason: &'static str) -> Self {
        Self {
            site: Some(site),
            reason,
        }
    }
}

#[derive(Clone, Copy)]
struct Form {
    block: SelectedBlockId,
    site: Site,
    span: Option<Span>,
    operation: BinaryOperation,
    left: ValueRef,
    immediate: EncodableInteger,
    out: ValueRef,
}

pub(super) fn check(
    lower: &VerifiedCallable<'_>,
    selected: &SelectedDraft<'_, Instruction>,
) -> Result<(), DerivationError> {
    let graph = lower.draft().describe().map_err(|_| DerivationError {
        site: None,
        reason: "verified lower use description unavailable",
    })?;
    let mut uses = vec![0usize; graph.values.len()];
    for (value, _) in graph.inputs {
        uses[value] += 1;
    }
    for block in graph.blocks {
        for instruction in block.instructions {
            for operand in instruction.uses {
                uses[operand.value] += 1;
            }
        }
        if let Some((terminal, edges)) = block.terminal {
            for operand in terminal {
                uses[operand.value] += 1;
            }
            for edge in edges {
                for argument in edge.arguments {
                    uses[argument.value] += 1;
                }
            }
        }
    }

    let mut values = BTreeMap::new();
    let mut blocks = BTreeMap::new();
    let mut sites = BTreeMap::<(LoweredBlockId, usize), usize>::new();
    let mut forms = Vec::new();
    selected.visit::<DerivationError>(|fact| {
        match fact {
            SelectedFact::Origins {
                values: mapped_values,
                blocks: mapped_blocks,
                ..
            } => {
                values = mapped_values.clone();
                blocks = mapped_blocks.clone();
            }
            SelectedFact::Instruction { block, payload, .. } => {
                let origin = payload.origin();
                if let Site::Instruction { block, ordinal } = origin.site {
                    *sites.entry((block, ordinal)).or_default() += 1;
                }
                if let Opcode::AluImmediate {
                    operation,
                    left,
                    immediate,
                    out,
                } = payload.opcode()
                {
                    forms.push(Form {
                        block,
                        site: origin.site,
                        span: origin.span,
                        operation: *operation,
                        left: *left,
                        immediate: *immediate,
                        out: *out,
                    });
                }
            }
            _ => {}
        }
        Ok(())
    })?;

    for form in forms {
        let Site::Instruction { block, ordinal } = form.site else {
            return Err(DerivationError::at(
                form.site,
                "immediate has no lower instruction site",
            ));
        };
        let fail = |reason| DerivationError::at(form.site, reason);
        let lower_block = lower
            .draft()
            .block_by_id(block)
            .map_err(|_| fail("missing lower block"))?;
        let consumer = lower_block
            .instructions
            .get(ordinal)
            .ok_or_else(|| fail("missing lower consumer"))?;
        let Operation::Binary {
            operation,
            left,
            right,
        } = consumer.operation
        else {
            return Err(fail("immediate does not derive from lower arithmetic"));
        };
        if !matches!(operation, BinaryOperation::Add | BinaryOperation::Subtract)
            || form.operation != operation
            || blocks.get(&block) != Some(&form.block)
            || sites.get(&(block, ordinal)) != Some(&1)
        {
            return Err(fail("immediate operation or site differs from lower"));
        }
        let &[result] = consumer.results.as_slice() else {
            return Err(fail("arithmetic result shape differs from lower"));
        };
        let left_fact = lower
            .draft()
            .value_by_id(left)
            .map_err(|_| fail("missing left value"))?;
        let right_fact = lower
            .draft()
            .value_by_id(right)
            .map_err(|_| fail("missing right value"))?;
        let result_fact = lower
            .draft()
            .value_by_id(result)
            .map_err(|_| fail("missing result"))?;
        let expected = Representation::from_scalar(right_fact.ty, 64)
            .ok_or_else(|| fail("unsupported immediate scalar"))?;
        if left_fact.ty != right_fact.ty
            || result_fact.ty != right_fact.ty
            || form.left.representation != expected
            || form.out.representation != expected
            || values.get(&left) != Some(&form.left.value)
            || values.get(&result) != Some(&form.out.value)
            || values.contains_key(&right)
            || form.span != result_fact.origin
        {
            return Err(fail("immediate values or origin differ from lower"));
        }
        if uses.get(right.index()) != Some(&1) {
            return Err(fail("immediate producer has other lower uses"));
        }
        let Some((producer_ordinal, producer)) = lower_block.instructions[..ordinal]
            .iter()
            .enumerate()
            .find(|(_, instruction)| instruction.results.as_slice() == [right])
        else {
            return Err(fail("immediate producer is not earlier in the same block"));
        };
        let Operation::Constant(constant) = producer.operation else {
            return Err(fail("immediate producer is not a constant"));
        };
        if producer.effects.iter().next().is_some()
            || sites.contains_key(&(block, producer_ordinal))
            || !exact_immediate(constant, right_fact.ty, form.immediate)
        {
            return Err(fail("immediate producer or encoding differs from lower"));
        }
    }
    Ok(())
}

/// Independently reconstruct the scalar identity, bits, and x86 encoding.
fn exact_immediate(constant: Constant, scalar: ScalarType, immediate: EncodableInteger) -> bool {
    let bits = match (constant, scalar) {
        (Constant::I64(value), ScalarType::I64) => value as u64,
        (Constant::U64(value), ScalarType::U64) => value,
        (Constant::U8(value), ScalarType::U8) => u64::from(value),
        _ => return false,
    };
    if immediate.scalar() != scalar || immediate.bits() != bits {
        return false;
    }
    match scalar {
        ScalarType::U8 => bits <= u8::MAX as u64,
        ScalarType::I64 | ScalarType::U64 => bits == (bits as i32 as i64 as u64),
        _ => false,
    }
}

impl std::fmt::Display for DerivationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {:?}", self.reason, self.site)
    }
}
