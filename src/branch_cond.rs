//! Branch conditions for BSC (Branch and Skip on Condition).
//!
//! BSC's displacement (short form) or low-7 of the long-form tag/indirect
//! word selects which conditions are tested. Bit semantics per *IBM 1130
//! Functional Characteristics* are richer than the simplified subset
//! below; this module gives names to the common single-condition tests
//! the codegen will emit. Multi-condition tests are constructed by ORing
//! the corresponding bit values into the displacement at the codegen
//! site.
//!
//! Hand-added (not spec-generated). Names ported from
//! `sw-comp-history/ibm-1130-rs/src/cpu/instruction.rs` (MIT).

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum BranchCondition {
    /// ACC == 0
    Zero,
    /// ACC != 0
    NonZero,
    /// ACC > 0
    Positive,
    /// ACC < 0
    Negative,
    /// Overflow flag set
    Overflow,
    /// Carry flag set
    Carry,
}

impl BranchCondition {
    pub fn name(self) -> &'static str {
        match self {
            BranchCondition::Zero => "Z",
            BranchCondition::NonZero => "NZ",
            BranchCondition::Positive => "P",
            BranchCondition::Negative => "N",
            BranchCondition::Overflow => "V",
            BranchCondition::Carry => "C",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_uppercase().as_str() {
            "Z" => Some(Self::Zero),
            "NZ" => Some(Self::NonZero),
            "P" => Some(Self::Positive),
            "N" => Some(Self::Negative),
            "V" => Some(Self::Overflow),
            "C" => Some(Self::Carry),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_round_trip() {
        for &c in &[
            BranchCondition::Zero,
            BranchCondition::NonZero,
            BranchCondition::Positive,
            BranchCondition::Negative,
            BranchCondition::Overflow,
            BranchCondition::Carry,
        ] {
            assert_eq!(BranchCondition::parse(c.name()), Some(c));
        }
    }

    #[test]
    fn parse_case_insensitive() {
        assert_eq!(BranchCondition::parse("nz"), Some(BranchCondition::NonZero));
    }

    #[test]
    fn parse_invalid_returns_none() {
        assert!(BranchCondition::parse("xyz").is_none());
    }
}
