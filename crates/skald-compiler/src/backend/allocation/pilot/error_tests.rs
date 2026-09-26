#[cfg(test)]
use super::*;

#[test]
fn failure_categories_are_stable_and_dependency_neutral() {
    let cases = [
        (
            AllocationPilotError::Adapter(view::ViewBuildError::InvalidSelectedGraph),
            AllocationErrorKind::AdapterPrecondition,
        ),
        (
            AllocationPilotError::Adapter(view::ViewBuildError::InvalidTargetMapping(
                "future constraint",
            )),
            AllocationErrorKind::UnsupportedConstraint,
        ),
        (
            AllocationPilotError::ScratchSpill {
                instruction: 2,
                operand: 1,
            },
            AllocationErrorKind::ScratchSelection,
        ),
        (
            AllocationPilotError::MissingEditIdentity(AllocationPoint::new(
                "before:block0:terminal".to_owned(),
            )),
            AllocationErrorKind::EditAttribution,
        ),
        (
            AllocationPilotError::InvalidOrigin,
            AllocationErrorKind::Translation,
        ),
        (
            AllocationPilotError::Check(CheckFailure {
                location: crate::backend::placement::CheckLocation::Entry,
                reason: crate::backend::placement::CheckReason::Constraint,
                origin: None,
                structure: None,
            }),
            AllocationErrorKind::IndependentPlacement,
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.kind(), expected);
        let text = error.to_string();
        assert!(!text.contains("ProgPoint"), "{text}");
        assert!(!text.contains("regalloc"), "{text}");
    }
}
