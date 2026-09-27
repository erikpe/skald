//! Prove formed integer literals against the live verified lower body.
//!
//! This check reads the lower graph's independent use description. It does not
//! consult the formation plan or its use counter.
use super::{EncodableInteger, Instruction, IntegerCondition, Opcode, Site, ValueRef};
use crate::backend::{
    graph::{GraphView, LoweredBlockId, SelectedBlockId},
    lir::{BinaryOperation, Constant, Operation, VerifiedCallable},
    plan::ScalarType,
    selected::{Representation, SelectedDraft, SelectedFact},
};
use crate::{primitive_comparison::PrimitiveComparisonPredicate, source::Span};
use std::collections::{BTreeMap, BTreeSet};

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
    kind: FormKind,
    left: ValueRef,
    immediate: EncodableInteger,
    out: ValueRef,
}

#[derive(Clone, Copy)]
enum FormKind {
    Arithmetic(BinaryOperation),
    Compare {
        predicate: PrimitiveComparisonPredicate,
        signed: bool,
        condition: IntegerCondition,
    },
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
    let mut semantic_sites = BTreeMap::<(LoweredBlockId, usize), usize>::new();
    let mut continuations = BTreeMap::<SelectedBlockId, (Site, Vec<SelectedBlockId>)>::new();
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
                    if matches!(
                        payload.opcode(),
                        Opcode::Alu { .. }
                            | Opcode::AluImmediate { .. }
                            | Opcode::IntegerCompare { .. }
                            | Opcode::IntegerCompareImmediate { .. }
                    ) {
                        *semantic_sites.entry((block, ordinal)).or_default() += 1;
                    }
                }
                let (kind, left, immediate, out) = match payload.opcode() {
                    Opcode::AluImmediate {
                        operation,
                        left,
                        immediate,
                        out,
                    } => (FormKind::Arithmetic(*operation), *left, *immediate, *out),
                    Opcode::IntegerCompareImmediate {
                        predicate,
                        signed,
                        condition,
                        left,
                        immediate,
                        out,
                    } => (
                        FormKind::Compare {
                            predicate: *predicate,
                            signed: *signed,
                            condition: *condition,
                        },
                        *left,
                        *immediate,
                        *out,
                    ),
                    _ => return Ok(()),
                };
                forms.push(Form {
                    block,
                    site: origin.site,
                    span: origin.span,
                    kind,
                    left,
                    immediate,
                    out,
                });
            }
            SelectedFact::Terminal {
                block,
                payload: Some(payload),
                edges,
            } => {
                continuations.insert(
                    block,
                    (
                        payload.origin().site,
                        edges.iter().map(|(target, _)| *target).collect(),
                    ),
                );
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
        let (left, right, comparison) = match (form.kind, &consumer.operation) {
            (
                FormKind::Arithmetic(expected),
                Operation::Binary {
                    operation,
                    left,
                    right,
                },
            ) if matches!(expected, BinaryOperation::Add | BinaryOperation::Subtract)
                && expected == *operation =>
            {
                (*left, *right, false)
            }
            (
                FormKind::Compare {
                    predicate,
                    signed,
                    condition,
                },
                Operation::Compare {
                    predicate: actual,
                    left,
                    right,
                },
            ) if predicate == *actual => {
                let scalar = lower
                    .draft()
                    .value_by_id(*left)
                    .map_err(|_| fail("missing comparison left value"))?
                    .ty;
                if !matches!(scalar, ScalarType::I64 | ScalarType::U64 | ScalarType::U8)
                    || signed != (scalar == ScalarType::I64)
                    || condition != expected_condition(predicate, signed)
                {
                    return Err(fail(
                        "comparison condition or signedness differs from lower",
                    ));
                }
                (*left, *right, true)
            }
            _ => return Err(fail("immediate operation or predicate differs from lower")),
        };
        let Some(&first_selected_block) = blocks.get(&block) else {
            return Err(fail("missing selected lower block mapping"));
        };
        if !same_lower_continuation(
            first_selected_block,
            form.block,
            block,
            ordinal,
            &continuations,
        ) {
            return Err(fail("immediate selected block differs from lower"));
        }
        if semantic_sites.get(&(block, ordinal)) != Some(&1) {
            return Err(fail("immediate semantic site is duplicated"));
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
        let expected_input = Representation::from_scalar(right_fact.ty, 64)
            .ok_or_else(|| fail("unsupported immediate scalar"))?;
        let expected_result_ty = if comparison {
            ScalarType::Bool
        } else {
            right_fact.ty
        };
        let expected_result = Representation::from_scalar(expected_result_ty, 64)
            .ok_or_else(|| fail("unsupported immediate result"))?;
        if left_fact.ty != right_fact.ty
            || result_fact.ty != expected_result_ty
            || form.left.representation != expected_input
            || form.out.representation != expected_result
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

/// An expanded selected recipe may split one lower block before its next operation.
/// Follow only recipe continuations attributed to an earlier instruction of that
/// same lower block; ordinary lower CFG edges cannot justify relocating a form.
fn same_lower_continuation(
    start: SelectedBlockId,
    target: SelectedBlockId,
    lower_block: LoweredBlockId,
    consumer_ordinal: usize,
    continuations: &BTreeMap<SelectedBlockId, (Site, Vec<SelectedBlockId>)>,
) -> bool {
    let mut pending = vec![start];
    let mut seen = BTreeSet::new();
    while let Some(block) = pending.pop() {
        if !seen.insert(block) {
            continue;
        }
        if block == target {
            return true;
        }
        if let Some((
            Site::Instruction {
                block: source,
                ordinal,
            },
            edges,
        )) = continuations.get(&block)
        {
            if *source == lower_block && *ordinal < consumer_ordinal {
                pending.extend(edges.iter().copied());
            }
        }
    }
    false
}

/// Independently reconstruct x86 integer comparison conditions from the lower predicate.
fn expected_condition(predicate: PrimitiveComparisonPredicate, signed: bool) -> IntegerCondition {
    use PrimitiveComparisonPredicate as P;
    match (predicate, signed) {
        (P::Equal, _) => IntegerCondition::Equal,
        (P::NotEqual, _) => IntegerCondition::NotEqual,
        (P::LessThan, true) => IntegerCondition::Less,
        (P::LessEqual, true) => IntegerCondition::LessEqual,
        (P::GreaterThan, true) => IntegerCondition::Greater,
        (P::GreaterEqual, true) => IntegerCondition::GreaterEqual,
        (P::LessThan, false) => IntegerCondition::Below,
        (P::LessEqual, false) => IntegerCondition::BelowEqual,
        (P::GreaterThan, false) => IntegerCondition::Above,
        (P::GreaterEqual, false) => IntegerCondition::AboveEqual,
    }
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
