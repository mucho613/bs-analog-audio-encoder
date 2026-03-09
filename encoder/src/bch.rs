use crate::constants::{INFO_BITS, PARITY_BITS};

const BCH_63_56_GENERATOR: u16 = 0x00C5;
const BCH_7_3_GENERATOR: u16 = 0x001D;

pub fn bch_63_56(msg: &[bool; INFO_BITS]) -> [bool; PARITY_BITS] {
    let parity = systematic_parity(msg, BCH_63_56_GENERATOR, PARITY_BITS);
    let mut output = [false; PARITY_BITS];
    output.copy_from_slice(&parity);
    output
}

pub fn bch_7_3(msg: &[bool; 3]) -> [bool; 4] {
    let parity = systematic_parity(msg, BCH_7_3_GENERATOR, 4);
    let mut output = [false; 4];
    output.copy_from_slice(&parity);
    output
}

fn systematic_parity(message: &[bool], generator: u16, parity_bits: usize) -> Vec<bool> {
    let mut work = vec![false; message.len() + parity_bits];
    work[..message.len()].copy_from_slice(message);

    for index in 0..message.len() {
        if !work[index] {
            continue;
        }

        for offset in 0..=parity_bits {
            let generator_bit = ((generator >> (parity_bits - offset)) & 1) != 0;
            work[index + offset] ^= generator_bit;
        }
    }

    work[message.len()..].to_vec()
}

#[cfg(test)]
mod tests {
    use super::{bch_7_3, bch_63_56};

    #[test]
    fn bch_63_56_zero_message_has_zero_parity() {
        let message = [false; 56];
        assert_eq!(bch_63_56(&message), [false; 7]);
    }

    #[test]
    fn bch_7_3_zero_message_has_zero_parity() {
        let message = [false; 3];
        assert_eq!(bch_7_3(&message), [false; 4]);
    }

    #[test]
    fn bch_7_3_non_zero_message_is_stable() {
        let message = [true, false, true];
        assert_eq!(bch_7_3(&message), [false, false, true, true]);
    }
}
