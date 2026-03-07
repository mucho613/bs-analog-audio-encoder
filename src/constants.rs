pub const FRAME_BITS: usize = 2048;
pub const FRAME_BYTES: usize = 256;
pub const MATRIX_ROWS: usize = 32;
pub const MATRIX_COLS: usize = 64;
pub const SYNC_BITS: usize = 16;
pub const CONTROL_BITS: usize = 16;
pub const INFO_BITS: usize = 56;
pub const PARITY_BITS: usize = 7;

pub const FRAME_SYNC_WORD: u16 = 0x135E; // 0b0001_0011_0101_1110
