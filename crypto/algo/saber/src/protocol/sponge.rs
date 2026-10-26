//! SABER's fixed 32-byte-seed SHAKE128, using the pinned Keccak permutation.
//!
//! Squeeze lazily: a final partial block never computes an unused next state.
//! This is deliberately private to the protocol's fixed input contract.
use zeroize::Zeroizing;

const RATE: usize = 168;

pub(super) struct Shake128 {
    state: Zeroizing<[u64; 25]>,
    position: usize,
}

impl Shake128 {
    pub(super) fn from_seed(seed: &[u8; 32]) -> Self {
        let mut state = Zeroizing::new([0; 25]);
        for (word, lane) in seed.chunks_exact(8).zip(state.iter_mut()) {
            *lane = u64::from_le_bytes(word.try_into().expect("seed word"));
        }
        // FIPS202 SHAKE128: rate1344, capacity256, suffix1111 and pad10*1.
        state[4] = 0x1f;
        state[20] = 0x8000_0000_0000_0000;
        Self {
            state,
            position: RATE,
        }
    }

    pub(super) fn read(&mut self, mut out: &mut [u8]) {
        while !out.is_empty() {
            if self.position == RATE {
                keccak::f1600(&mut self.state);
                self.position = 0;
            }
            let n = out.len().min(RATE - self.position);
            #[cfg(target_endian = "little")]
            {
                // SAFETY: the25 contiguous u64 lanes contain200 initialized
                // bytes; u8 has alignment1 and every representation is valid.
                // Only the168-byte rate is borrowed, and no state mutation
                // occurs until this shared byte view is released. On the IC,
                // little-endian lane memory is exactly the FIPS202 byte order.
                let bytes =
                    unsafe { core::slice::from_raw_parts(self.state.as_ptr().cast::<u8>(), RATE) };
                out[..n].copy_from_slice(&bytes[self.position..self.position + n]);
            }
            #[cfg(target_endian = "big")]
            for (offset, byte) in out[..n].iter_mut().enumerate() {
                let index = self.position + offset;
                *byte = (self.state[index / 8] >> (8 * (index % 8))) as u8;
            }
            self.position += n;
            out = &mut out[n..];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha3::{
        Shake128 as Reference,
        digest::{ExtendableOutput, Update, XofReader},
    };
    use std::vec;

    fn reference(seed: &[u8; 32], out: &mut [u8]) {
        let mut hash = Reference::default();
        hash.update(seed);
        hash.finalize_xof().read(out);
    }

    #[test]
    fn exact_shake128_matches_at_rate_and_protocol_boundaries() {
        for seed in [
            [0u8; 32],
            [255; 32],
            core::array::from_fn(|i| i as u8),
            core::array::from_fn(|i| (i * 83 + 9) as u8),
        ] {
            for length in [
                0, 1, 31, 32, 167, 168, 169, 255, 256, 319, 320, 321, 335, 336, 337, 415, 416, 417,
                639, 640, 671, 672, 673, 767, 768, 1664, 3744, 4096,
            ] {
                let mut expected = vec![0; length];
                reference(&seed, &mut expected);
                let mut actual = vec![0; length];
                Shake128::from_seed(&seed).read(&mut actual);
                assert_eq!(actual, expected, "output length {length}");
            }
            let mut expected = [0; 4096];
            reference(&seed, &mut expected);
            for chunk in [1, 7, 31, 32, 167, 168, 169, 256, 320, 416] {
                let mut actual = [0; 4096];
                let mut stream = Shake128::from_seed(&seed);
                for block in actual.chunks_mut(chunk) {
                    stream.read(&mut []);
                    stream.read(block);
                }
                assert_eq!(actual, expected, "read chunk {chunk}");
            }
        }
    }
}
