use crate::constants::CONTROL_BITS;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlBits {
    bits: [bool; CONTROL_BITS],
}

impl ControlBits {
    pub fn prototype_b_mode_stereo() -> Self {
        let mut bits = [false; CONTROL_BITS];
        bits[0] = true;
        Self { bits }
    }

    pub fn as_array(&self) -> &[bool; CONTROL_BITS] {
        &self.bits
    }
}

#[cfg(test)]
mod tests {
    use super::ControlBits;

    #[test]
    fn prototype_control_bits_match_document() {
        let bits = ControlBits::prototype_b_mode_stereo();

        assert!(bits.as_array()[0]);
        assert!(bits.as_array()[1..].iter().all(|bit| !bit));
    }
}
