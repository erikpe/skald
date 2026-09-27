use super::*;
use crate::backend::selected::RepresentationKind;

fn representation(scalar: ScalarType) -> Representation {
    Representation::from_scalar(scalar, 64).unwrap()
}

#[test]
fn constructs_only_exact_integer_patterns_at_the_expected_width() {
    for value in [i32::MIN as i64, -1, 0, i32::MAX as i64] {
        let immediate =
            EncodableInteger::new(Constant::I64(value), representation(ScalarType::I64)).unwrap();
        assert_eq!(immediate.scalar(), ScalarType::I64);
        assert_eq!(immediate.bits(), value as u64);
        assert!(EncodableInteger::new(
            Constant::U64(value as u64),
            representation(ScalarType::U64)
        )
        .is_some());
    }
    for value in [i32::MIN as i64 - 1, i32::MAX as i64 + 1] {
        assert!(
            EncodableInteger::new(Constant::I64(value), representation(ScalarType::I64)).is_none()
        );
        assert!(EncodableInteger::new(
            Constant::U64(value as u64),
            representation(ScalarType::U64)
        )
        .is_none());
    }
    assert!(
        EncodableInteger::new(Constant::U64(0x8000_0000), representation(ScalarType::U64))
            .is_none()
    );
    assert_eq!(
        EncodableInteger::new(Constant::U8(255), representation(ScalarType::U8))
            .unwrap()
            .bits(),
        255
    );
    assert!(EncodableInteger::new(Constant::U8(1), representation(ScalarType::U64)).is_none());
    assert!(EncodableInteger::new(Constant::I64(1), representation(ScalarType::U8)).is_none());
    assert!(EncodableInteger::new(
        Constant::U8(1),
        Representation::new(RepresentationKind::Bits, 16).unwrap()
    )
    .is_none());
    for constant in [
        Constant::Bool(true),
        Constant::F64(1.0f64.to_bits()),
        Constant::Null(ScalarType::DataAddress),
    ] {
        assert!(EncodableInteger::new(constant, representation(ScalarType::U64)).is_none());
    }
}
