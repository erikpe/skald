//! Owner-handle aliases use indirect loads, never direct owner storage reads.
use super::*;

fn borrowed_array_program() -> MirProgram {
    lower_text(
        "\
fn read(ref values: i64[]) -> i64 { return values[0]; }\n\
fn forward(ref owner: shared i64[]) -> i64 { return read(*owner); }\n\
fn main() -> i64 { var owner: shared i64[] = new i64[]{7}; return forward(owner); }",
    )
}

#[test]
fn borrowed_shared_array_forwarding_retains_the_indirect_handle() {
    let program = borrowed_array_program();
    verify_mir(&program).unwrap();
    let forward = program.definitions.get(FunctionId::new(1)).unwrap();
    let copies: Vec<_> = forward
        .body
        .blocks
        .iter()
        .flat_map(|b| &b.instructions)
        .filter_map(|i| {
            if let MirInstruction::SharedFieldCopy(copy) = i {
                Some(copy)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(copies.len(), 1);
    let copy = copies[0];
    assert!(matches!(copy.source.base, MirPlaceBase::AliasParameter(_)));
    assert!(copy.source.projections.is_empty());
    assert_eq!(
        forward.storage[copy.destination.index()].kind,
        MirStorageKind::SharedAnchor
    );
    assert!(!forward
        .body
        .blocks
        .iter()
        .flat_map(|b| &b.instructions)
        .any(|i| matches!(i, MirInstruction::SharedCopy(_))));
    assert!(forward.body.blocks.iter().flat_map(|b| &b.instructions).any(|i| matches!(i, MirInstruction::SharedRelease(release) if release.owner == copy.destination)));
}

#[test]
fn borrowed_shared_handle_copies_and_casts_work_for_both_alias_modes() {
    for mode in ["ref", "mut ref"] {
        let source = format!(
            "\
class Base {{ init() {{}} }}\n\
class Child extends Base {{ init() {{ super(); }} }}\n\
fn copy({mode} owner: shared Child) -> shared Child {{ return owner; }}\n\
fn cast({mode} owner: shared Child) -> shared Base {{ return (shared Base) owner; }}\n\
fn main() -> i64 {{ return 0; }}"
        );
        let program = lower_text(&source);
        verify_mir(&program).unwrap();
        let copy = program.definitions.get(FunctionId::new(0)).unwrap();
        assert!(copy.body.blocks.iter().flat_map(|b| &b.instructions).any(|i| matches!(i, MirInstruction::SharedFieldCopy(copy) if matches!(copy.source.base, MirPlaceBase::AliasParameter(_)))));
        let cast = program.definitions.get(FunctionId::new(1)).unwrap();
        assert!(cast.body.blocks.iter().flat_map(|b| &b.instructions).any(|i| matches!(i, MirInstruction::SharedCast(cast) if matches!(&cast.source, MirSharedCastSource::Field { place, .. } if matches!(place.base, MirPlaceBase::AliasParameter(_))))));
    }
}

#[test]
fn verifier_rejects_treating_an_alias_carrier_as_owned_handle_storage() {
    let mut program = borrowed_array_program();
    let forward = program
        .definitions
        .get_mut_for_test(FunctionId::new(1))
        .unwrap();
    let instruction = forward
        .body
        .blocks
        .iter_mut()
        .flat_map(|b| &mut b.instructions)
        .find(|i| matches!(i, MirInstruction::SharedFieldCopy(_)))
        .unwrap();
    let MirInstruction::SharedFieldCopy(copy) = instruction else {
        unreachable!()
    };
    let MirPlaceBase::AliasParameter(source) = copy.source.base else {
        unreachable!()
    };
    *instruction = MirInstruction::SharedCopy(MirSharedCopy {
        destination: copy.destination,
        source,
        span: copy.span,
    });
    assert!(has_error(
        &program,
        "shared copy requires compatible source and destination owner storage"
    ));
}

#[test]
fn verifier_rejects_a_forged_direct_place_for_an_owner_alias() {
    let mut program = borrowed_array_program();
    let forward = program
        .definitions
        .get_mut_for_test(FunctionId::new(1))
        .unwrap();
    let copy = forward
        .body
        .blocks
        .iter_mut()
        .flat_map(|b| &mut b.instructions)
        .find_map(|i| {
            if let MirInstruction::SharedFieldCopy(copy) = i {
                Some(copy)
            } else {
                None
            }
        })
        .unwrap();
    let MirPlaceBase::AliasParameter(source) = copy.source.base else {
        unreachable!()
    };
    copy.source = MirPlace::base(source);
    assert!(verify_mir(&program).is_err());
}

#[test]
fn borrowed_optional_box_view_keeps_owner_and_consumer_access_separate() {
    let program = lower_text(
        "\
class Item { init() {} fn read() -> i64 { return 7; } }\n\
fn read(ref owner: shared Item?) -> i64 { return (*owner)!.read(); }\n\
fn main() -> i64 { return 0; }",
    );
    verify_mir(&program).unwrap();
    let read = program.definitions.get(FunctionId::new(0)).unwrap();
    let receiver = read
        .body
        .blocks
        .iter()
        .flat_map(|b| &b.instructions)
        .find_map(|i| {
            if let MirInstruction::Call(call) = i {
                if let Some(MirCallReceiver::Method(receiver)) = &call.receiver {
                    return Some(receiver);
                }
            }
            None
        })
        .unwrap();
    assert_eq!(receiver.access, MirAliasAccess::ReadOnly);
    let MirObjectOrigin::Shared { owner, access, .. } = receiver.origin.as_ref() else {
        panic!("expected secured shared origin");
    };
    assert_eq!(*access, MirAliasAccess::Mutable);
    assert_eq!(
        read.storage[owner.index()].kind,
        MirStorageKind::SharedAnchor
    );
}
