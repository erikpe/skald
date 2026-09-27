//! Exact x86 integer immediate carried by a selected opcode, never a value use.
use crate::backend::{lir::Constant, plan::ScalarType, selected::Representation};

/// Source scalar identity is retained even though signed and unsigned 64-bit
/// values share a selected register representation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::backend) struct EncodableInteger {
    pub(super) scalar: ScalarType,
    pub(super) bits: u64,
}

impl EncodableInteger {
    pub(in crate::backend) fn new(constant: Constant, expected: Representation) -> Option<Self> {
        let (scalar, bits) = match constant {
            Constant::I64(value) => (ScalarType::I64, value as u64),
            Constant::U64(value) => (ScalarType::U64, value),
            Constant::U8(value) => (ScalarType::U8, u64::from(value)),
            _ => return None,
        };
        let immediate = Self { scalar, bits };
        (immediate.representation() == Some(expected) && immediate.encoding_is_exact())
            .then_some(immediate)
    }

    pub(in crate::backend) fn scalar(self) -> ScalarType {
        self.scalar
    }

    pub(in crate::backend) fn bits(self) -> u64 {
        self.bits
    }

    pub(super) fn width(self) -> u16 {
        match self.scalar {
            ScalarType::U8 => 8,
            ScalarType::I64 | ScalarType::U64 => 64,
            _ => 0, // Malformed synthetic payloads remain printable before rejection.
        }
    }

    pub(super) fn representation(self) -> Option<Representation> {
        Representation::from_scalar(self.scalar, 64)
    }

    pub(super) fn encoding_is_exact(self) -> bool {
        match self.scalar {
            ScalarType::U8 => self.bits <= u8::MAX as u64,
            ScalarType::I64 | ScalarType::U64 => self.bits == (self.bits as i32 as i64 as u64),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests;
