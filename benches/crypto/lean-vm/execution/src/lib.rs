//! Experimental adaptation of the pinned execution verifier. See build.rs.
#![forbid(unsafe_code)]

include!(concat!(env!("OUT_DIR"), "/src/lib.rs"));

pub use bytecode::Opening;

pub fn verify_execution_in(
    bytecode: &Bytecode,
    public_input: &[u8; 32],
    proof: &[u8],
    scratch: &mut Opening<'_>,
) -> Result<Summary, VerifierError> {
    walk(
        bytecode,
        public_input,
        proof,
        true,
        Some(scratch.reborrow()),
        true,
    )
}

/// Verify execution without constructing a recursion witness.
///
/// Specialized for the aggregate wrapper, the only supported protocol here.
/// It validates inverse-rate log 2 before calling this function. At that
/// rate the Merkle frontier needs at most 112 queries per level. Other
/// rates can exceed this bound. Use [`verify_execution_in`] for other
/// rates or whenever the caller needs the recursion witness.
pub fn verify_execution_only(
    bytecode: &Bytecode,
    public_input: &[u8; 32],
    proof: &[u8],
    scratch: &mut Opening<'_>,
) -> Result<(), VerifierError> {
    walk(
        bytecode,
        public_input,
        proof,
        true,
        Some(scratch.reborrow()),
        false,
    )
    .map(drop)
}

#[cfg(test)]
mod differential {
    use super::{
        Bytecode, E, Opening, VerifierError,
        layout::{BUS_BITS, OP_XOR},
    };

    #[test]
    fn opening_requires_the_exact_aligned_range() {
        let mut storage = vec![u64::MAX; Opening::BYTES / 8 + 2];
        let bytes = bytemuck::cast_slice_mut(&mut storage);
        assert!(Opening::from_bytes(&mut bytes[1..=Opening::BYTES]).is_none());
        assert!(Opening::from_bytes(&mut bytes[..Opening::BYTES - 1]).is_none());
        assert!(Opening::from_bytes(&mut bytes[..Opening::BYTES + 1]).is_none());
        assert!(Opening::from_bytes(&mut bytes[..Opening::BYTES]).is_some());
        assert!(storage.iter().all(|&x| x == u64::MAX));
    }

    #[test]
    fn runs_with_gaps_and_omitted_weights_match_the_original() {
        // Build the operands with the original field implementation. The
        // first run wraps across x^64 and uses every gap from 1 to 16. The
        // gap of 17 starts a new run. Shuffle to break encounter order.
        let n = 1 << 15;
        let mut words = vec![0u64; n << BUS_BITS];
        words[3 * n..4 * n].fill(1 << OP_XOR);
        let mut word = verifier::K(u64::MAX);
        for i in 0..n {
            let gap = 1 + i % 17;
            word = word * verifier::K(1 << gap);
            let pos = (i * 919) % n;
            words[4 * n + pos] = word.0;
            // Sparse block, then a dense one whose most frequent word
            // sits in the middle of a run of consecutive powers of x.
            words[5 * n + pos] = if i % 5 == 0 { 0 } else { word.0 };
            words[6 * n + pos] = if i % 3 == 0 { 1 << (i % 64) } else { 1 << 28 };
        }
        let original = verifier::Bytecode::new(&words).unwrap();
        let grouped = Bytecode::new(&words).unwrap();
        let mut dirty = vec![u64::MAX; Opening::BYTES / 8];
        let mut table = Opening::from_bytes(bytemuck::cast_slice_mut(&mut dirty)).unwrap();
        let mut point: Vec<_> = (0..words.len().ilog2())
            .map(|i| E::new(u64::MAX << i, u64::MAX >> i))
            .collect();
        for index in [None, Some(6 * n + 919), Some(4 * n), Some(5 * n)] {
            if let Some(index) = index {
                for (i, r) in point.iter_mut().enumerate() {
                    *r = E::new(((index >> i) & 1) as u64, 0);
                }
            }
            let reference: Vec<_> = point.iter().map(|x| verifier::E::new(x.c0, x.c1)).collect();
            let expected = original.evaluate(&reference).unwrap().to_bytes();
            assert_eq!(grouped.evaluate(&point).unwrap().to_bytes(), expected);
            assert_eq!(
                grouped
                    .evaluate_with(&point, Some(&mut table))
                    .unwrap()
                    .to_bytes(),
                expected
            );
        }
    }

    #[test]
    fn grouped_evaluation_matches_original_on_full_and_sparse_blocks() {
        let n = 1 << 15;
        let mut words = vec![0u64; n << BUS_BITS];
        // An entire block of the same word, another fully distinct, and
        // repeated groups separated by holes. The remaining blocks are zero.
        words[3 * n..4 * n].fill(1 << OP_XOR);
        for i in 0..n {
            words[4 * n + i] = (1 + i as u64).wrapping_mul(0x49b6_628b_2865_1d5b);
            words[5 * n + i] = ((i % 71) as u64).rotate_left(58);
            words[6 * n + i] = u64::MAX;
        }
        let original = verifier::Bytecode::new(&words).unwrap();
        let grouped = Bytecode::new(&words).unwrap();
        assert_eq!(original.fiat_shamir_iv(), grouped.fiat_shamir_iv());
        let vars = words.len().ilog2() as usize;
        let mut point = vec![E::ZERO; vars];
        assert_eq!(
            grouped.evaluate(&point[1..]),
            Err(VerifierError::MultilinearSize)
        );
        let mut seed = 0x7d1b_32e6_6134_bac3u64;
        let mut storage = vec![u64::MAX; Opening::BYTES / 8 + 2];
        let mut table = Opening::from_bytes(bytemuck::cast_slice_mut(
            &mut storage[1..][..Opening::BYTES / 8],
        ))
        .unwrap();
        assert_eq!(
            grouped.evaluate_with(&point[1..], Some(&mut table)),
            Err(VerifierError::MultilinearSize)
        );
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..6 {
            let reference: Vec<_> = point.iter().map(|x| verifier::E::new(x.c0, x.c1)).collect();
            let expected = original.evaluate(&reference).unwrap().to_bytes();
            assert_eq!(expected, grouped.evaluate(&point).unwrap().to_bytes());
            assert_eq!(
                expected,
                grouped
                    .evaluate_with(&point, Some(&mut table))
                    .unwrap()
                    .to_bytes()
            );
            point.fill_with(|| E::new(next(), next()));
        }
        assert_eq!(storage[0], u64::MAX);
        assert_eq!(storage.last(), Some(&u64::MAX));
        // Include an impossible instruction, and a malformed table length.
        words[0] = 1;
        for bad in [&words[..], &words[1..]] {
            assert!(verifier::Bytecode::new(bad).is_err());
            assert!(matches!(
                Bytecode::new(bad),
                Err(VerifierError::BytecodeShape)
            ));
        }
    }
}
