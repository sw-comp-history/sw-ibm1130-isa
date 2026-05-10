//! Addressing-mode interpretation over the raw `tag` field.
//!
//! In the raw instruction encoding, the `tag` field is 2 bits selecting
//! XR0 / XR1 / XR2 / XR3 (where XR0 means "no XR"). At a higher level, we
//! interpret `tag == 0` as [`AddressingMode::Direct`] and any non-zero
//! tag as [`AddressingMode::Indexed`] through that XR.
//!
//! Hand-added (not spec-generated). Concept ported from
//! `sw-comp-history/ibm-1130-rs/src/cpu/instruction.rs` (MIT).

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AddressingMode {
    /// `tag == 0` -- no index register; address used as-is.
    Direct,
    /// `tag != 0` -- the address is offset by the contents of XR(tag).
    Indexed,
}

impl AddressingMode {
    pub fn from_tag(tag: u8) -> Self {
        if tag & 0x3 == 0 {
            AddressingMode::Direct
        } else {
            AddressingMode::Indexed
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_tag_zero_is_direct() {
        assert_eq!(AddressingMode::from_tag(0), AddressingMode::Direct);
    }

    #[test]
    fn from_tag_nonzero_is_indexed() {
        for t in 1u8..=3 {
            assert_eq!(AddressingMode::from_tag(t), AddressingMode::Indexed);
        }
    }
}
