//! Closed pure math adapters use the ordinary checked runtime-call pipeline.
use super::{context::Lowerer, scalar::ScalarOperation, LowerError};
use crate::{
    backend::{
        lir::{Call, CallArgument, CallAttribution, CallTarget, Operation},
        plan::{ArtifactId, ComponentRole, PlanError, RuntimeService},
    },
    mir::ValueId,
};

impl<'plan> Lowerer<'plan, '_> {
    pub(super) fn math_call(
        &self,
        service: RuntimeService,
        operands: &[ValueId],
    ) -> Result<ScalarOperation<'plan>, LowerError> {
        let target = ArtifactId::Runtime(service);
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
        Ok(Operation::Call(Call {
            target: CallTarget::Direct(target),
            signature,
            arguments,
            attribution: CallAttribution::NonReporting,
        }))
    }
}
