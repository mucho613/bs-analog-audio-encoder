use crate::constants::{FRAME_BITS, FRAME_BYTES, MATRIX_COLS, MATRIX_ROWS};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameBits {
    bits: [bool; FRAME_BITS],
}

impl FrameBits {
    pub fn zeroed() -> Self {
        Self {
            bits: [false; FRAME_BITS],
        }
    }

    pub fn len(&self) -> usize {
        FRAME_BITS
    }

    pub fn get(&self, index: usize) -> bool {
        self.bits[index]
    }

    pub fn set(&mut self, index: usize, value: bool) {
        self.bits[index] = value;
    }

    pub fn get_matrix(&self, row: usize, col: usize) -> bool {
        self.bits[matrix_index(row, col)]
    }

    pub fn set_matrix(&mut self, row: usize, col: usize, value: bool) {
        let index = matrix_index(row, col);
        self.bits[index] = value;
    }

    pub fn as_slice(&self) -> &[bool] {
        &self.bits
    }

    pub fn as_mut_slice(&mut self) -> &mut [bool] {
        &mut self.bits
    }

    pub fn to_bytes_msb_first(&self) -> [u8; FRAME_BYTES] {
        let mut bytes = [0u8; FRAME_BYTES];

        for (index, bit) in self.bits.iter().copied().enumerate() {
            if bit {
                let byte_index = index / 8;
                let bit_index = 7 - (index % 8);
                bytes[byte_index] |= 1 << bit_index;
            }
        }

        bytes
    }
}

pub fn matrix_index(row: usize, col: usize) -> usize {
    debug_assert!(row < MATRIX_ROWS);
    debug_assert!(col < MATRIX_COLS);
    col * MATRIX_ROWS + row
}

#[cfg(test)]
mod tests {
    use super::FrameBits;

    #[test]
    fn bytes_are_packed_msb_first() {
        let mut bits = FrameBits::zeroed();
        bits.set(0, true);
        bits.set(3, true);
        bits.set(8, true);

        let bytes = bits.to_bytes_msb_first();

        assert_eq!(bytes[0], 0b1001_0000);
        assert_eq!(bytes[1], 0b1000_0000);
    }

    #[test]
    fn matrix_access_is_column_major() {
        let mut bits = FrameBits::zeroed();
        bits.set_matrix(5, 2, true);

        assert!(bits.get(69));
        assert!(bits.get_matrix(5, 2));
    }
}
