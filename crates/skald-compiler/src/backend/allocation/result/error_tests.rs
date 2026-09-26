#[cfg(test)]
use super::*;

#[test]
fn failure_categories_are_stable_and_dependency_neutral() {
    let cases = [
        (
            AllocationError::Adapter(view::ViewBuildError::InvalidSelectedGraph),
            AllocationErrorKind::AdapterPrecondition,
        ),
        (
            AllocationError::Adapter(view::ViewBuildError::InvalidTargetMapping(
                "future constraint",
            )),
            AllocationErrorKind::UnsupportedConstraint,
        ),
        (
            AllocationError::ScratchSpill {
                instruction: 2,
                operand: 1,
            },
            AllocationErrorKind::ScratchSelection,
        ),
        (
            AllocationError::MissingEditIdentity(AllocationPoint::new(
                "before:block0:terminal".to_owned(),
            )),
            AllocationErrorKind::EditAttribution,
        ),
        (
            AllocationError::InvalidOrigin,
            AllocationErrorKind::Translation,
        ),
        (
            AllocationError::Check(CheckFailure {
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
