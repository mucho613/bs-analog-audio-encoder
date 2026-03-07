pub fn scramble_in_place(bits: &mut [bool]) {
    let mut lfsr: u16 = 0x03FF;

    for bit in bits.iter_mut().skip(16) {
        let stage10 = ((lfsr >> 9) & 1) != 0;
        let stage3 = ((lfsr >> 2) & 1) != 0;
        let pn = stage10;

        *bit ^= pn;

        let feedback = stage10 ^ stage3;
        lfsr = ((lfsr << 1) & 0x03FF) | u16::from(feedback);
    }
}

pub fn scramble(bits: &[bool]) -> Vec<bool> {
    let mut output = bits.to_vec();
    scramble_in_place(&mut output);
    output
}

#[cfg(test)]
mod tests {
    use super::{scramble, scramble_in_place};

    #[test]
    fn scramble_leaves_sync_untouched() {
        let mut bits = vec![false; 32];
        bits[0] = true;
        bits[15] = true;
        let original = bits.clone();

        scramble_in_place(&mut bits);

        assert_eq!(&bits[..16], &original[..16]);
    }

    #[test]
    fn scramble_roundtrip_is_identity() {
        let mut bits = vec![false; 64];
        bits[0] = true;
        bits[16] = true;
        bits[31] = true;
        bits[63] = true;

        let scrambled = scramble(&bits);
        let restored = scramble(&scrambled);

        assert_eq!(restored, bits);
    }
}
