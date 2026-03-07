use crate::bch::bch_63_56;
use crate::bits::FrameBits;
use crate::bmode::zero_info56_rows;
use crate::constants::{
    FRAME_BITS, FRAME_BYTES, FRAME_SYNC_WORD, INFO_BITS, MATRIX_COLS, MATRIX_ROWS, PARITY_BITS,
    SYNC_BITS,
};
use crate::control::ControlBits;
use crate::scrambler::scramble_in_place;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameArtifacts {
    pre_scramble_bits: FrameBits,
    post_scramble_bits: FrameBits,
}

impl FrameArtifacts {
    pub fn pre_scramble_bits(&self) -> &FrameBits {
        &self.pre_scramble_bits
    }

    pub fn frame_bytes(&self) -> [u8; FRAME_BYTES] {
        self.post_scramble_bits.to_bytes_msb_first()
    }
}

#[derive(Default)]
pub struct FrameGen;

impl FrameGen {
    pub fn new() -> Self {
        Self
    }

    pub fn next_frame(&mut self) -> [u8; FRAME_BYTES] {
        self.next_frame_artifacts().frame_bytes()
    }

    pub fn next_frame_artifacts(&mut self) -> FrameArtifacts {
        let mut bits = FrameBits::zeroed();

        populate_sync(&mut bits);
        populate_control(&mut bits, &ControlBits::prototype_b_mode_stereo());
        populate_b_mode_payload(&mut bits);

        let pre_scramble_bits = bits.clone();
        scramble_in_place(bits.as_mut_slice());

        FrameArtifacts {
            pre_scramble_bits,
            post_scramble_bits: bits,
        }
    }
}

fn populate_sync(bits: &mut FrameBits) {
    for row in 0..SYNC_BITS {
        let shift = (SYNC_BITS - 1) - row;
        let bit = ((FRAME_SYNC_WORD >> shift) & 1) != 0;
        bits.set_matrix(row, 0, bit);
    }
}

fn populate_control(bits: &mut FrameBits, control: &ControlBits) {
    for (offset, bit) in control.as_array().iter().copied().enumerate() {
        bits.set_matrix(16 + offset, 0, bit);
    }
}

fn populate_b_mode_payload(bits: &mut FrameBits) {
    let rows = zero_info56_rows();

    for (row_index, info56) in rows.iter().enumerate() {
        let parity = bch_63_56(info56);

        for col in 0..INFO_BITS {
            bits.set_matrix(row_index, col + 1, info56[col]);
        }

        for col in 0..PARITY_BITS {
            bits.set_matrix(row_index, 57 + col, parity[col]);
        }
    }
}

#[allow(dead_code)]
fn _assert_frame_dimensions() {
    let _ = FRAME_BITS;
    let _ = MATRIX_ROWS;
    let _ = MATRIX_COLS;
}

#[cfg(test)]
mod tests {
    use super::FrameGen;
    use crate::constants::{FRAME_BYTES, FRAME_SYNC_WORD};

    #[test]
    fn frame_len_is_256() {
        let mut frame_gen = FrameGen::new();
        let frame = frame_gen.next_frame();

        assert_eq!(frame.len(), FRAME_BYTES);
    }

    #[test]
    fn sync_is_preserved() {
        let mut frame_gen = FrameGen::new();
        let frame = frame_gen.next_frame();

        assert_eq!(frame[0], (FRAME_SYNC_WORD >> 8) as u8);
        assert_eq!(frame[1], FRAME_SYNC_WORD as u8);
    }

    #[test]
    fn control_bits_pre_scramble() {
        let mut frame_gen = FrameGen::new();
        let artifacts = frame_gen.next_frame_artifacts();
        let bits = artifacts.pre_scramble_bits();

        assert!(bits.get(16));
        assert!((17..32).all(|index| !bits.get(index)));
    }

    #[test]
    fn all_payload_zero_pre_scramble() {
        let mut frame_gen = FrameGen::new();
        let artifacts = frame_gen.next_frame_artifacts();
        let bits = artifacts.pre_scramble_bits();

        for col in 1..64 {
            for row in 0..32 {
                assert!(!bits.get_matrix(row, col));
            }
        }
    }
}
