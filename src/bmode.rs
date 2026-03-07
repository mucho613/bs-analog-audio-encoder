use crate::constants::{INFO_BITS, MATRIX_ROWS};

pub fn zero_info56_rows() -> [[bool; INFO_BITS]; MATRIX_ROWS] {
    [[false; INFO_BITS]; MATRIX_ROWS]
}

#[cfg(test)]
mod tests {
    use super::zero_info56_rows;

    #[test]
    fn zero_rows_are_all_zero() {
        for row in zero_info56_rows() {
            assert!(row.iter().all(|bit| !bit));
        }
    }
}
