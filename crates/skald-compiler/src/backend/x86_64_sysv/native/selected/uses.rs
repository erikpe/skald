//! Complete lower-value use traversal shared by target-local formation analyses.
use crate::backend::{
    graph::LoweredValueId,
    lir::{Call, CallTarget, Operation, ScalarDomainEvidence, Terminator, VerifiedCallable},
};
use std::collections::BTreeMap;

pub(super) fn add_use(uses: &mut BTreeMap<LoweredValueId, usize>, value: LoweredValueId) {
    *uses
        .get_mut(&value)
        .expect("verified use has a declared value") += 1;
}

/// Count every use in the verified lower body before target formation omits
/// producers or rewrites memory addresses.
pub(super) fn count_all(body: &VerifiedCallable<'_>) -> BTreeMap<LoweredValueId, usize> {
    let lower = body.draft();
    let mut uses = lower.values().map(|(id, _)| (id, 0)).collect();
    for input in lower.inputs() {
        add_use(&mut uses, *input);
    }
    for (block_id, block) in lower.blocks() {
        for instruction in &block.instructions {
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
    uses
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

pub(super) fn operation_uses(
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

pub(super) fn terminator_uses(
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
