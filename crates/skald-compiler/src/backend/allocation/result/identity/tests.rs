use super::*;
use crate::backend::{
    graph::OwnedArena,
    plan::{
        test_fixtures::{facts, source},
        CheckedPlan,
    },
};
use regalloc2::{Inst, PReg, RegClass};

#[test]
fn pre_edit_state_excludes_new_post_edit_register_residences() {
    let plan = CheckedPlan::check(facts()).unwrap();
    let owner = plan.view().callable(source(0)).unwrap();
    let mut values = OwnedArena::<SelectedValueId, _>::new(owner);
    let first = values.push(()).unwrap().id();
    let second = values.push(()).unwrap().id();
    let representation = Representation::new(
        crate::backend::selected::RepresentationKind::DataAddress,
        64,
    )
    .unwrap();
    let identities = IdentityMap {
        labels: vec![
            Some((first, representation)),
            Some((second, representation)),
        ],
    };
    let point = ProgPoint::before(Inst::new(4));
    let end = ProgPoint::before(Inst::new(8));
    let left = Allocation::reg(PReg::new(10, RegClass::Int));
    let right = Allocation::reg(PReg::new(3, RegClass::Int));
    // At a block boundary, debug ranges can describe only the state after
    // both moves: r10 -> r3 (second), then r8 -> r10 (first).
    let output = Output {
        debug_locations: vec![(0, point, end, left), (1, point, end, right)],
        ..Output::default()
    };
    assert!(state_before(&output, &identities, point).is_empty());
    assert_eq!(
        identities_starting_at(&output, &identities, point, right),
        BTreeSet::from([(second, representation)])
    );
    assert_eq!(
        identities_starting_at(&output, &identities, point, left),
        BTreeSet::from([(first, representation)])
    );
}

#[test]
fn pre_edit_state_prefers_ending_ranges_to_continuing_ranges() {
    let plan = CheckedPlan::check(facts()).unwrap();
    let owner = plan.view().callable(source(0)).unwrap();
    let mut values = OwnedArena::<SelectedValueId, _>::new(owner);
    let first = values.push(()).unwrap().id();
    let second = values.push(()).unwrap().id();
    let representation =
        Representation::new(crate::backend::selected::RepresentationKind::Bits, 64).unwrap();
    let identities = IdentityMap {
        labels: vec![
            Some((first, representation)),
            Some((second, representation)),
        ],
    };
    let start = ProgPoint::before(Inst::new(1));
    let point = ProgPoint::before(Inst::new(4));
    let end = ProgPoint::before(Inst::new(8));
    let register = Allocation::reg(PReg::new(3, RegClass::Int));
    let output = Output {
        debug_locations: vec![(0, start, point, register), (1, start, end, register)],
        ..Output::default()
    };
    assert_eq!(
        state_before(&output, &identities, point)[&register],
        BTreeSet::from([(first, representation)])
    );
    assert_eq!(
        state_before(&output, &identities, ProgPoint::after(Inst::new(4)))[&register],
        BTreeSet::from([(second, representation)])
    );
}
