//! Closed pure math adapters use the ordinary checked runtime-call pipeline.
use super::{context::Lowerer, LowerError};
use crate::{
    backend::{
        lir::{Call, CallArgument, CallAttribution, CallTarget, Operation},
        plan::{ArtifactId, ComponentRole, PlanError, RuntimeService},
    },
    mir::{BlockId, ValueId},
};

impl Lowerer<'_, '_> {
    pub(super) fn fma(
        &mut self,
        block: BlockId,
        result: ValueId,
        operands: &[ValueId; 3],
    ) -> Result<(), LowerError> {
        let target = ArtifactId::Runtime(RuntimeService::MathFma);
        let signature = self
            .plan()
            .artifact(self.plan().artifact_id(target)?, target.category())?
            .signature
            .ok_or(PlanError::InvalidSignature)?;
        let arguments = operands
            .iter()
            .enumerate()
            .map(|(index, value)| CallArgument {
                role: ComponentRole::RuntimeParameter(index),
                value: self.values[value.index()],
            })
            .collect();
        self.builder.append_into(
            self.active_blocks[block.index()],
            Operation::Call(Call {
                target: CallTarget::Direct(target),
                signature,
                arguments,
                attribution: CallAttribution::NonReporting,
            }),
            &[self.values[result.index()]],
        )?;
        Ok(())
    }
}
