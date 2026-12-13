//! Experimental protocol-7 leanSPHINCS aggregate verification.
//!
//! The application chooses the expected set independently of the prover.
//! A successful check says nothing about original order, repetition, or
//! which additional signatures the prover might have had.
#![forbid(unsafe_code)]

use miniz_oxide::inflate::{
    TINFLStatus,
    core::{
        DecompressorOxide, decompress, inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
    },
};
use sha3::{Digest, Keccak256, Sha3_256};
use verifier::{Bytecode, E};

pub const MAX_CLAIMS: usize = 500;
pub const MAX_PROOF_BYTES: usize = 384 * 1024;
pub const LOG_INV_RATE: usize = 2;
pub const GUEST_BYTES: usize = 1_506_117;
const VARIABLES: usize = 23;
const STACKED_BYTES: usize = 8 << VARIABLES;
pub const DEFERRED_BYTES: usize = 16 * (VARIABLES + 1);
const HEADER_BYTES: usize = 16 * (2 + verifier::layout::N_TABLES);
const _: () = assert!(HEADER_BYTES == 128);

// Pinned in aggregation/src/tests.rs, protocol_version_pins_the_guest.
pub const GUEST_IV: [u8; 32] = [
    0x1d, 0x86, 0x46, 0xad, 0xdb, 0xf2, 0xba, 0xab, 0x0d, 0x24, 0xfb, 0x9d, 0x57, 0xc0, 0x0f, 0x3f,
    0xa6, 0xb7, 0x63, 0x70, 0x38, 0xb5, 0xe5, 0x2c, 0x59, 0x02, 0x87, 0x3b, 0x6a, 0x6c, 0xbc, 0x9a,
];
// SHA3-256 of the precise raw DEFLATE transport. Check before allocating
// for decompression. The proof protocol itself uses Ethereum Keccak-256.
const COMPRESSED_SHA3: [u8; 32] = [
    0x00, 0xee, 0xb2, 0x39, 0x9d, 0x34, 0x88, 0x2d, 0x28, 0xe7, 0xf4, 0xbb, 0x15, 0x88, 0x03, 0x60,
    0xd8, 0x2a, 0x13, 0xe2, 0x1a, 0x5f, 0x49, 0xc1, 0xa3, 0x29, 0xe6, 0xc0, 0x3d, 0xab, 0xf8, 0xf8,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Guest,
    Claims,
    Shape,
    Execution,
    Deferred,
}

/// Borrowed canonical AggregateClaims, restricted to leanSPHINCS.
pub struct Expected<'a>(&'a [[u8; 72]]);

impl<'a> Expected<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Error> {
        // u64 XMSS count, u64 SPHINCS count, fixed pairs, no DA root.
        let (header, rest) = bytes.split_first_chunk::<16>().ok_or(Error::Claims)?;
        let (flag, pairs) = rest.split_last().ok_or(Error::Claims)?;
        let (pairs, tail) = pairs.as_chunks::<72>();
        if !(1..=MAX_CLAIMS).contains(&pairs.len())
            || header[..8] != [0; 8]
            || header[8..] != (pairs.len() as u64).to_le_bytes()
            || *flag != 0
            || !tail.is_empty()
            || !pairs.windows(2).all(|p| p[0] < p[1])
        {
            return Err(Error::Claims);
        }
        Ok(Self(pairs))
    }

    /// The public input only. Authentication requires [Verifier::verify].
    pub fn statement(&self, deferred: &[u8; DEFERRED_BYTES]) -> [u8; 32] {
        let mut list = Keccak256::new();
        for pair in self.0 {
            // Five consecutive guest cells. Key = seed[18] || root[18].
            // root[12..14], seed, root[..12], message, root[14..], zero limb.
            list.update(&pair[30..32]);
            list.update(&pair[..30]);
            list.update(&pair[36..]);
            list.update(&pair[32..36]);
            list.update([0; 8]);
        }
        Keccak256::new()
            .chain_update(GUEST_IV)
            .chain_update(Keccak256::digest([]))
            .chain_update(list.finalize())
            .chain_update(verifier::da::digest(None))
            .chain_update(deferred)
            .finalize()
            .into()
    }
}

// Read the entire shape as full-width unsigned scalars before any VM
// allocation. No untrusted shift, length product or narrowing conversion.
fn split(proof: &[u8]) -> Result<(&[u8; DEFERRED_BYTES], &[u8]), Error> {
    if proof.len() > MAX_PROOF_BYTES || !proof.len().is_multiple_of(8) {
        return Err(Error::Shape);
    }
    let (deferred, execution) = proof.split_first_chunk().ok_or(Error::Shape)?;
    let (header, _) = execution
        .split_first_chunk::<HEADER_BYTES>()
        .ok_or(Error::Shape)?;
    let fields = header.as_chunks::<16>().0;
    if !(1..=22).contains(&u128::from_le_bytes(fields[0]))
        || fields[1..7]
            .iter()
            .any(|b| u128::from_le_bytes(*b) > 1 << 20)
        || u128::from_le_bytes(fields[7]) != LOG_INV_RATE as u128
    {
        return Err(Error::Shape);
    }
    Ok((deferred, execution))
}

/// Reusable, immutable prepared guest. Contains no proof or verdict cache.
pub struct Verifier {
    program: Bytecode,
    first: E,
}

impl Verifier {
    pub fn prepare(compressed: &[u8]) -> Result<Self, Error> {
        if compressed.len() != GUEST_BYTES || Sha3_256::digest(compressed)[..] != COMPRESSED_SHA3 {
            return Err(Error::Guest);
        }
        let mut raw = vec![0; STACKED_BYTES];
        let result = decompress(
            &mut DecompressorOxide::new(),
            compressed,
            &mut raw,
            0,
            TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
        );
        if result != (TINFLStatus::Done, GUEST_BYTES, STACKED_BYTES) {
            return Err(Error::Guest);
        }
        let words: Vec<_> = raw
            .as_chunks()
            .0
            .iter()
            .copied()
            .map(u64::from_le_bytes)
            .collect();
        drop(raw);
        let program = Bytecode::new(&words).map_err(|_| Error::Guest)?;
        if program.fiat_shamir_iv() != GUEST_IV {
            return Err(Error::Guest);
        }
        Ok(Self {
            program,
            first: E::new(words[0], 0),
        })
    }

    pub fn verify(&self, expected: &[u8], proof: &[u8]) -> Result<(), Error> {
        let expected = Expected::parse(expected)?;
        let (deferred, execution) = split(proof)?;
        let input = expected.statement(deferred);
        verifier::verify_execution(&self.program, &input, execution)
            .map_err(|_| Error::Execution)?;

        // This is a second evaluation, distinct from the execution proof's
        // internal bytecode opening. Even an honest VM proof can carry a
        // false deferred leaf value. Always discharge it, including at zero.
        let word = |i: usize| {
            let limbs = deferred.as_chunks::<8>().0;
            E::new(
                u64::from_le_bytes(limbs[2 * i]),
                u64::from_le_bytes(limbs[2 * i + 1]),
            )
        };
        let point: [E; VARIABLES] = std::array::from_fn(word);
        // At the all-zero hypercube point, the exact value is the first
        // stacked word. A recursive aggregate generally needs a full pass.
        let computed = if point.iter().all(|x| *x == E::ZERO) {
            self.first
        } else {
            self.program.evaluate(&point).map_err(|_| Error::Deferred)?
        };
        if computed != word(VARIABLES) {
            return Err(Error::Deferred);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repeated_key(n: usize) -> Vec<u8> {
        let mut bytes = vec![0; 17 + 72 * n];
        bytes[8..16].copy_from_slice(&(n as u64).to_le_bytes());
        for i in 0..n {
            let at = 16 + 72 * i + 36;
            bytes[at..at + 2].copy_from_slice(&(i as u16).to_be_bytes());
        }
        bytes
    }

    #[test]
    fn only_a_nonempty_strictly_ordered_set_of_exact_pairs() {
        let ok = |bytes: &[u8]| Expected::parse(bytes).is_ok();
        assert!(!ok(&repeated_key(0)));
        assert!(ok(&repeated_key(MAX_CLAIMS)));
        assert!(!ok(&repeated_key(MAX_CLAIMS + 1)));
        let good = repeated_key(2);
        for n in 0..good.len() {
            assert!(!ok(&good[..n]));
        }
        let mut bytes = good.clone();
        bytes.copy_within(16..88, 88);
        assert!(!ok(&bytes));
        let mut bytes = good.clone();
        bytes[52] = 2;
        assert!(!ok(&bytes));
        // Sort by public key first. Distinct keys can sign the same message.
        bytes[88] = 1;
        assert!(ok(&bytes));
        bytes[52] = 0;
        bytes[53] = 1;
        assert!(ok(&bytes));
    }

    #[test]
    fn reject_other_schemes_blobs_noncanonical_lengths_and_counts() {
        let reject = |bytes: &[u8]| assert!(matches!(Expected::parse(bytes), Err(Error::Claims)));
        let mut xmss = repeated_key(1);
        xmss[..16].rotate_left(8);
        reject(&xmss);
        let mut mixed = repeated_key(2);
        mixed[0] = 1;
        mixed[8] = 1;
        reject(&mixed);
        let mut bad = repeated_key(1);
        *bad.last_mut().unwrap() = 1;
        reject(&bad);
        bad.extend([0; 32]);
        reject(&bad);
        let mut trailing = repeated_key(1);
        trailing.push(0);
        reject(&trailing);
        let mut huge = repeated_key(1);
        huge[8..16].fill(0xff);
        reject(&huge);
    }

    #[test]
    fn proof_bounds_precede_transcript_allocation() {
        let mut bytes = vec![0; MAX_PROOF_BYTES + 8];
        bytes[DEFERRED_BYTES] = 22;
        bytes[DEFERRED_BYTES + 112] = LOG_INV_RATE as u8;
        assert_eq!(split(&bytes), Err(Error::Shape));
        bytes.truncate(MAX_PROOF_BYTES);
        assert!(split(&bytes).is_ok());
        assert_eq!(split(&bytes[..MAX_PROOF_BYTES - 1]), Err(Error::Shape));
        for n in 0..DEFERRED_BYTES + HEADER_BYTES {
            assert_eq!(split(&bytes[..n]), Err(Error::Shape));
        }
        for i in 0..8 {
            let at = DEFERRED_BYTES + 16 * i;
            bytes[at + 15] = 1;
            assert_eq!(split(&bytes), Err(Error::Shape));
            bytes[at + 15] = 0;
            let value: u128 = match i {
                0 => 23,
                7 => 3,
                _ => (1 << 20) + 1,
            };
            let old: [u8; 16] = bytes[at..at + 16].try_into().unwrap();
            bytes[at..at + 16].copy_from_slice(&value.to_le_bytes());
            assert_eq!(split(&bytes), Err(Error::Shape));
            bytes[at..at + 16].copy_from_slice(&old);
        }
    }

    #[test]
    fn rejects_another_program_before_inflation() {
        for n in [0, GUEST_BYTES - 1, GUEST_BYTES, GUEST_BYTES + 1] {
            assert!(matches!(Verifier::prepare(&vec![0; n]), Err(Error::Guest)));
        }
    }
}
