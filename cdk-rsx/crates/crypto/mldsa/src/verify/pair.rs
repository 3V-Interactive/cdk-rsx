//! Two independent fresh keys, one row of each matrix at a time.
use super::simd128::{encode_high_bits, forward, inverse_product, row_product};
use super::{
    ENTRY_PREFIX, EncodedPublicKey, K, L, OMEGA, Poly, SHAKE256_RATE, decode_response,
    draw_from_block, public_poly, representative, sample_challenge, sample_entry,
};
use cdk_rsx_crypto_hash::keccak::{Shake256x2, shake128x2_fixed, shake256x2_fixed};

#[repr(C)]
struct Lane {
    z: [Poly; L],
    c: Poly,
    row: [Poly; L],
}

#[repr(C)]
pub(super) struct Pair {
    lanes: [Lane; 2],
    t1: Poly,
    poly: Poly,
    streams: [[u8; ENTRY_PREFIX]; 2],
    inputs: [[u8; 34]; 2],
    tr: [[u8; 64]; 2],
    transcripts: [[u8; 64 + 192 * K]; 2],
    computed: [[u8; 32]; 2],
}

// The workspace cast requires *every* byte to stay initialized. Verify
// the two repr(C) layouts have exactly the size of their integer arrays.
const _: () = {
    assert!(size_of::<Lane>() == (2 * L + 1) * size_of::<Poly>());
    assert!(
        size_of::<Pair>()
            == 2 * (size_of::<Lane>()
                + size_of::<Poly>()
                + ENTRY_PREFIX
                + 34
                + 64
                + (64 + 192 * K)
                + 32)
    );
};

fn sample_challenge_prefix(commitment: &[u8; 32], block: &mut [u8; SHAKE256_RATE], out: &mut Poly) {
    if !draw_from_block(block, out, |_| false) {
        sample_challenge(commitment, out);
    }
}

impl Pair {
    // Each XOF has its own rho. Both lanes request the same (column, row).
    // If a lane runs short, replay only that key and entry from byte zero.
    fn expand_row(&mut self, keys: [&EncodedPublicKey; 2], i: usize) {
        for j in 0..L {
            for input in &mut self.inputs {
                input[32] = j as u8;
                input[33] = i as u8;
            }
            shake128x2_fixed(self.inputs.each_ref(), &mut self.streams);
            for (lane, key) in keys.into_iter().enumerate() {
                let poly = &mut self.lanes[lane].row[j];
                sample_entry(key, i, j, &self.streams[lane], poly);
            }
        }
    }

    // Bound the caller's stack by keeping each paired sponge local.
    #[inline(never)]
    fn hash_keys(&mut self, keys: [&EncodedPublicKey; 2]) {
        shake256x2_fixed(keys, &mut self.tr);
    }

    #[inline(never)]
    fn representatives(&mut self, messages: [&[u8]; 2], contexts: [&[u8]; 2]) {
        if contexts[0].len() == contexts[1].len() && messages[0].len() == messages[1].len() {
            let mut hash = Shake256x2::new();
            hash.update(self.tr.each_ref().map(|tr| tr.as_slice()))
                .unwrap();
            hash.update([&[0, contexts[0].len() as u8]; 2]).unwrap();
            hash.update(contexts).unwrap();
            hash.update(messages).unwrap();
            hash.finalize()
                .squeeze(self.transcripts.each_mut().map(|t| &mut t[..64]))
                .unwrap();
        } else {
            for lane in 0..2 {
                let mu = representative(&self.tr[lane], contexts[lane], messages[lane]);
                self.transcripts[lane][..64].copy_from_slice(&mu);
            }
        }
    }

    #[inline(never)]
    fn challenges(&mut self, commitments: [&[u8; 32]; 2]) {
        // Borrow space for two complete SHAKE256 blocks before expanding A.
        let blocks = self
            .streams
            .as_flattened_mut()
            .as_chunks_mut::<SHAKE256_RATE>()
            .0
            .first_chunk_mut::<2>()
            .unwrap();
        shake256x2_fixed(commitments, blocks);
        for lane in 0..2 {
            let c = &mut self.lanes[lane].c;
            sample_challenge_prefix(commitments[lane], &mut blocks[lane], c);
            forward::<true>(c);
        }
    }

    #[inline(never)]
    fn finish(&mut self) {
        shake256x2_fixed(self.transcripts.each_ref(), &mut self.computed);
    }

    // On a format error, identify the rejected lane. The caller still
    // verifies its sibling even when this returned before the second decode.
    #[inline(never)]
    pub(super) fn verify(
        &mut self,
        keys: [&EncodedPublicKey; 2],
        messages: [&[u8]; 2],
        contexts: [&[u8]; 2],
        signatures: [&[u8]; 2],
    ) -> Result<[bool; 2], usize> {
        let [a, b] = &mut self.lanes;
        let decoded = [
            decode_response(signatures[0], contexts[0], &mut a.z, forward::<true>).ok_or(0usize)?,
            decode_response(signatures[1], contexts[1], &mut b.z, forward::<true>).ok_or(1usize)?,
        ];
        self.hash_keys(keys);
        self.representatives(messages, contexts);
        self.challenges(decoded.map(|(commitment, _)| commitment));
        for (input, key) in self.inputs.iter_mut().zip(keys) {
            input[..32].copy_from_slice(&key[..32]);
        }
        self.rows(keys, decoded.map(|(_, hints)| hints));
        self.finish();
        Ok(core::array::from_fn(|lane| {
            &self.computed[lane] == decoded[lane].0
        }))
    }

    #[inline(never)]
    fn rows(&mut self, keys: [&EncodedPublicKey; 2], hints: [&[u8]; 2]) {
        let mut first = [0; 2];
        for i in 0..K {
            self.expand_row(keys, i);
            for lane in 0..2 {
                let Lane { row, z, c } = &self.lanes[lane];
                public_poly(keys[lane], i, &mut self.t1, forward::<true>);
                row_product(row, &self.t1, z, c, &mut self.poly);
                inverse_product(&mut self.poly);
                let hints = hints[lane];
                let end = usize::from(hints[OMEGA + i]);
                let encoded = encode_high_bits(&mut self.poly, &hints[first[lane]..end]);
                first[lane] = end;
                self.transcripts[lane][64 + 192 * i..64 + 192 * (i + 1)].copy_from_slice(&encoded);
            }
        }
    }
}

#[test]
fn short_challenge_prefix_replays_from_the_original_commitment() {
    let commitment = [0x53; 32];
    let mut expected = [0; super::N];
    sample_challenge(&commitment, &mut expected);
    let mut actual = [0; super::N];
    let mut rejected = [0xff; SHAKE256_RATE];
    // Allow several positions, then force a refill and check that all
    // partial coefficients and the original sign bits are replaced.
    rejected[8..16].fill(42);
    sample_challenge_prefix(&commitment, &mut rejected, &mut actual);
    assert_eq!(actual, expected);
}
