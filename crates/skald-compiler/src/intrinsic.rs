//! Compiler-known function identities that have source declarations but no
//! Skald body or foreign linkage.

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Intrinsic {
    Panic,
    IoStandardHandle,
    IoOpen,
    IoRead,
    IoWrite,
    IoClose,
    MathAbs,
    MathSqrt,
    MathFma,
    MathScalePow2,
    MathRemTrunc,
    MathRemainderNearest,
    MathSelection(MathSelection),
    MathRounding(MathRounding),
    F64Representation(F64Representation),
    F64ToBits,
    F64FromBits,
}

/// Closed exact binary64 representation operations, normalized into integer MIR.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum F64Representation {
    IsNan,
    IsInfinite,
    IsFinite,
    IsNormal,
    IsSubnormal,
    IsZero,
    IsSignNegative,
    IsSignPositive,
    NextUp,
    NextDown,
    TotalCmp,
}

impl F64Representation {
    pub const ALL: [Self; 11] = [
        Self::IsNan,
        Self::IsInfinite,
        Self::IsFinite,
        Self::IsNormal,
        Self::IsSubnormal,
        Self::IsZero,
        Self::IsSignNegative,
        Self::IsSignPositive,
        Self::NextUp,
        Self::NextDown,
        Self::TotalCmp,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::IsNan => "is_nan",
            Self::IsInfinite => "is_infinite",
            Self::IsFinite => "is_finite",
            Self::IsNormal => "is_normal",
            Self::IsSubnormal => "is_subnormal",
            Self::IsZero => "is_zero",
            Self::IsSignNegative => "is_sign_negative",
            Self::IsSignPositive => "is_sign_positive",
            Self::NextUp => "next_up",
            Self::NextDown => "next_down",
            Self::TotalCmp => "total_cmp",
        }
    }

    pub const fn arity(self) -> usize {
        if matches!(self, Self::TotalCmp) {
            2
        } else {
            1
        }
    }
}

/// Closed pure sign/selection operations with binary64 operands and results.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum MathSelection {
    Copysign,
    Signum,
    Min,
    Max,
    MinNumber,
    MaxNumber,
}

impl MathSelection {
    pub const ALL: [Self; 6] = [
        Self::Copysign,
        Self::Signum,
        Self::Min,
        Self::Max,
        Self::MinNumber,
        Self::MaxNumber,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Copysign => "copysign",
            Self::Signum => "signum",
            Self::Min => "min",
            Self::Max => "max",
            Self::MinNumber => "min_number",
            Self::MaxNumber => "max_number",
        }
    }

    pub const fn arity(self) -> usize {
        if matches!(self, Self::Signum) {
            1
        } else {
            2
        }
    }
}

/// Exact integral rounding and fractional-part operations on binary64 values.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum MathRounding {
    Floor,
    Ceil,
    Trunc,
    RoundTiesEven,
    RoundTiesAway,
    Fract,
}

impl MathRounding {
    pub const ALL: [Self; 6] = [
        Self::Floor,
        Self::Ceil,
        Self::Trunc,
        Self::RoundTiesEven,
        Self::RoundTiesAway,
        Self::Fract,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Floor => "floor",
            Self::Ceil => "ceil",
            Self::Trunc => "trunc",
            Self::RoundTiesEven => "round_ties_even",
            Self::RoundTiesAway => "round_ties_away",
            Self::Fract => "fract",
        }
    }
}
