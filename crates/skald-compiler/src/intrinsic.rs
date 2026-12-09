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
    MathCbrt,
    MathErf,
    MathErfc,
    MathSin,
    MathCos,
    MathTan,
    MathAsin,
    MathAcos,
    MathAtan,
    MathAtan2,

    MathHypot,
    MathPow,
    MathScalePow2,
    MathRemTrunc,
    MathRemainderNearest,
    MathSelection(MathSelection),
    MathRounding(MathRounding),
    MathExpLog(MathExpLog),
    MathHyperbolic(MathHyperbolic),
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

/// Qualified exponential/logarithmic functions with scalar binary64 signatures.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum MathExpLog {
    Exp,
    Exp2,
    ExpM1,
    Ln,
    Log2,
    Log10,
    Ln1p,
}
impl MathExpLog {
    pub const ALL: [Self; 7] = [
        Self::Exp,
        Self::Exp2,
        Self::ExpM1,
        Self::Ln,
        Self::Log2,
        Self::Log10,
        Self::Ln1p,
    ];
    pub const fn name(self) -> &'static str {
        match self {
            Self::Exp => "exp",
            Self::Exp2 => "exp2",
            Self::ExpM1 => "exp_m1",
            Self::Ln => "ln",
            Self::Log2 => "log2",
            Self::Log10 => "log10",
            Self::Ln1p => "ln_1p",
        }
    }
}

/// Qualified hyperbolic functions with scalar binary64 signatures.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum MathHyperbolic {
    Sinh,
    Cosh,
    Tanh,
    Asinh,
    Acosh,
    Atanh,
}
impl MathHyperbolic {
    pub const ALL: [Self; 6] = [
        Self::Sinh,
        Self::Cosh,
        Self::Tanh,
        Self::Asinh,
        Self::Acosh,
        Self::Atanh,
    ];
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sinh => "sinh",
            Self::Cosh => "cosh",
            Self::Tanh => "tanh",
            Self::Asinh => "asinh",
            Self::Acosh => "acosh",
            Self::Atanh => "atanh",
        }
    }
}
