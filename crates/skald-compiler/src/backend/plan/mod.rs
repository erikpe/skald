//! Immutable execution declarations and target-neutral semantic facts.
//! Checked planning projects sealed final MIR; target emission consumes the
//! resulting verified plan.

mod check;
mod facts;
mod identities;
mod resource_check;
mod resources;
mod semantic;
mod semantic_check;
mod services;
mod view;

pub(in crate::backend) use check::{CheckedPlan, PlanError};
pub(in crate::backend) use facts::{
    Abi, Architecture, ArtifactDeclaration, ArtifactPolicy, BodyDisposition, CallableDeclaration,
    Capabilities, Component, ComponentRole, Convention, DataLayout, DispatchSlot, Endianness,
    LayoutDisposition, LayoutFact, PlanFacts, ReturnShape, ScalarType, SignatureFact,
    TargetProfile,
};
pub(in crate::backend) use identities::{
    ArtifactCategory, ArtifactId, Coordinator, DataKey, HelperFamily, HelperKey, LayoutId,
    LirCallableId, RuntimeService, SignatureId,
};
pub(in crate::backend) use resources::{
    ArtifactRootFact, ArtifactRootReason, DataFact, DataInitializerFact, DataPurpose,
    GeneratedAttribution, GeneratedCallableFact, LiteralBackingFact, ResourceFacts,
    StaticActivationFact, StaticActivationKind, StaticCleanupFact, StaticShutdownFact,
    StaticStorageDisposition, StaticStorageFact, TlsFact,
};
pub(in crate::backend) use semantic::{
    ArrayAssignElementFact, ArrayCopyElementFact, ArrayDefaultElementFact, ArrayDestroyElementFact,
    ArrayLayoutFact, BaseLayoutFact, ClassDispatchFact, ClassLayoutFact, ConformanceFact,
    DestructionStepFact, FieldLayoutFact, InterfaceFact, InterfaceRequirementFact, MethodSlot,
    MethodSlotFact, ObjectComponent, ObjectViewFact, ObjectViewTarget, OptionalBoxLayoutFact,
    OptionalLayoutFact, OptionalStorageFact, RequirementImplementationFact, SelectedCopy,
    SemanticFacts, SemanticType, SharedAllocationLayout, SharedHeaderLayout, SharedTarget,
    StringLayoutFact, TypeLayoutBinding, VirtualFamilyFact,
};
pub(in crate::backend) use view::{CallableBinding, PlanView};

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(in crate::backend) mod test_fixtures;

pub(in crate::backend) use services::{service_effects, service_signature};

#[cfg(test)]
pub(in crate::backend) use identities::TargetThunkKey;
#[cfg(test)]
pub(in crate::backend) use view::DeclarationId;
