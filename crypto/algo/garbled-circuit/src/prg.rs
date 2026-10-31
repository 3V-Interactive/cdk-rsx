//! Explicit deterministic private randomness. No ambient RNG or IC API.

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::{Error, QueryId, Seed, SessionId};

/// Frozen BLAKE3 derive-key context for this fixture/kernel suite.
pub const PRG_CONTEXT: &str = "p2p-gc-bench/v1/private-rng";

/// Independent streams for circuit garbling and the two future OT kernels.
/// This enum does not imply that either OT protocol is implemented here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Purpose {
    Garbling = 0,
    BaseOt = 1,
    OtExtension = 2,
}

/// Compact private checkpoint after the first 64 derive-key material bytes.
///
/// Construct once to prepare the fixed context and `seed || session` prefix;
/// `stream` separately performs the per-query work. These costs belong to
/// distinct benchmark stages. This caches caller-provided entropy; it is not
/// an entropy source and performs no network, IC or operating-system calls.
///
/// The checkpoint is the exact non-final BLAKE3 chaining value after its first
/// material block, not a finalized digest or a different hash construction.
/// The private owner has no Clone, Debug, raw-state accessor or serialization.
#[must_use]
pub struct PrgSession {
    prefix: blake3::hazmat::PreparedDeriveKey64,
}

impl PrgSession {
    pub fn new(mut seed: Seed, session: &SessionId) -> Self {
        let mut material = zeroize::Zeroizing::new([0; 64]);
        material[..32].copy_from_slice(&seed);
        seed.zeroize();
        material[32..].copy_from_slice(session);
        Self {
            prefix: blake3::hazmat::PreparedDeriveKey64::new(PRG_CONTEXT, &material),
        }
    }

    /// Create the exact stream returned by `Prg::new` with this seed/session.
    ///
    /// Each stream owns an independent reader at byte position zero. Repeating
    /// a query and purpose repeats its bytes: callers must assign unique query
    /// IDs within a seed/session for independent logical work. Public session
    /// and query domains do not make a public seed private.
    pub fn stream(&self, query: QueryId, purpose: Purpose) -> Prg {
        let mut suffix = [0; 9];
        suffix[..8].copy_from_slice(&query.to_le_bytes());
        suffix[8] = purpose as u8;
        Prg {
            reader: self.prefix.reader(&suffix),
            position: 0,
        }
    }

    /// Fill independent 32-byte secrets for consecutive query IDs.
    ///
    /// Output `i` is exactly the first 32 bytes from
    /// `self.stream(first_query + i, purpose)`. The query range is checked before any
    /// output changes; an empty output succeeds, including at `u64::MAX`.
    /// Repeated query/purpose pairs repeat bytes. Callers own unique query IDs
    /// and must erase the borrowed secret output when it is no longer needed.
    pub fn fill_secrets(
        &self,
        first_query: QueryId,
        purpose: Purpose,
        out: &mut [[u8; 32]],
    ) -> Result<(), Error> {
        if self
            .prefix
            .fill_query_secrets(first_query, purpose as u8, out)
        {
            Ok(())
        } else {
            Err(Error::PrgExhausted)
        }
    }
}

// The complete secret state is one PreparedDeriveKey64 field, whose Drop
// explicitly wipes its chaining value. Do not wipe it twice in this wrapper.
impl ZeroizeOnDrop for PrgSession {}

/// Sequential BLAKE3 derive-key XOF with a checked `u64` byte position.
///
/// Seed material is `seed || session || LE64(query) || purpose_byte`, fed to
/// `Hasher::new_derive_key(PRG_CONTEXT)` exactly, not a context-prefix hash or a
/// keyed hash. This owner is deliberately neither `Clone` nor `Debug`.
#[must_use]
pub struct Prg {
    reader: blake3::OutputReader,
    position: u64,
}

impl Prg {
    pub fn new(mut seed: Seed, session: &SessionId, query: QueryId, purpose: Purpose) -> Self {
        let mut hasher = blake3::Hasher::new_derive_key(PRG_CONTEXT);
        hasher.update(&seed);
        seed.zeroize();
        hasher.update(session);
        hasher.update(&query.to_le_bytes());
        hasher.update(&[purpose as u8]);
        let reader = hasher.finalize_xof();
        hasher.zeroize();
        Self {
            reader,
            position: 0,
        }
    }

    /// Fill the entire output or fail before writing anything. Chunking does
    /// not change the stream. The maximum admitted end position is `u64::MAX`.
    pub fn fill(&mut self, output: &mut [u8]) -> Result<(), Error> {
        let length = u64::try_from(output.len()).map_err(|_| Error::PrgExhausted)?;
        let end = self
            .position
            .checked_add(length)
            .ok_or(Error::PrgExhausted)?;
        self.reader.fill(output);
        self.position = end;
        Ok(())
    }

    pub fn position(&self) -> u64 {
        self.position
    }
}

impl Drop for Prg {
    fn drop(&mut self) {
        // Upstream's enabled `zeroize` feature implements Zeroize for both
        // OutputReader and Hasher, but does not promise automatic drop wiping.
        self.reader.zeroize();
        self.position.zeroize();
    }
}

impl ZeroizeOnDrop for Prg {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunking_equivalence_and_exact_derive_key_mode() {
        let seed = [0x35; 32];
        let session = [0x79; 32];
        let query: u64 = 0x0807_0605_0403_0201;
        let mut expected = [0; 1031];
        let mut hasher = blake3::Hasher::new_derive_key(PRG_CONTEXT);
        hasher.update(&seed);
        hasher.update(&session);
        hasher.update(&query.to_le_bytes());
        hasher.update(&[Purpose::Garbling as u8]);
        hasher.finalize_xof().fill(&mut expected);
        hasher.zeroize();
        let mut once = Prg::new(seed, &session, query, Purpose::Garbling);
        let mut whole = [0; 1031];
        once.fill(&mut whole).unwrap();
        assert_eq!(whole, expected);
        for chunk in [1, 3, 16, 63, 64, 65, 257, 1031] {
            let mut prg = Prg::new(seed, &session, query, Purpose::Garbling);
            let mut split = [0; 1031];
            for part in split.chunks_mut(chunk) {
                prg.fill(part).unwrap();
            }
            assert_eq!(split, whole);
            assert_eq!(prg.position(), 1031);
        }
    }

    #[test]
    fn domain_separation_covers_every_input() {
        let stream = |seed, session, query, purpose| {
            let mut output = [0; 64];
            Prg::new(seed, &session, query, purpose)
                .fill(&mut output)
                .unwrap();
            output
        };
        let base = stream([1; 32], [2; 32], 3, Purpose::Garbling);
        assert_ne!(base, stream([0; 32], [2; 32], 3, Purpose::Garbling));
        assert_ne!(base, stream([1; 32], [0; 32], 3, Purpose::Garbling));
        assert_ne!(base, stream([1; 32], [2; 32], 4, Purpose::Garbling));
        let base_ot = stream([1; 32], [2; 32], 3, Purpose::BaseOt);
        let extension = stream([1; 32], [2; 32], 3, Purpose::OtExtension);
        assert_ne!(base, base_ot);
        assert_ne!(base, extension);
        assert_ne!(base_ot, extension);
    }

    #[test]
    fn cached_session_streams_match_cold_for_all_purposes_and_query_domains() {
        let domains = [
            ([0; 32], [0; 32]),
            ([0xff; 32], [0x80; 32]),
            (
                core::array::from_fn(|i| i as u8),
                core::array::from_fn(|i| 0xff - i as u8),
            ),
        ];
        // Deliberately reordered and repeated to check that deriving or reading
        // one stream cannot advance the cached prefix or another stream.
        let queries = [
            u64::MAX,
            0,
            1,
            255,
            256,
            u64::from(u32::MAX),
            u64::from(u32::MAX) + 1,
            1 << 63,
            0x0807_0605_0403_0201,
            u64::MAX - 1,
            0,
            u64::MAX,
        ];
        for (seed, session) in domains {
            let cached = PrgSession::new(seed, &session);
            for query in queries {
                for purpose in [Purpose::Garbling, Purpose::BaseOt, Purpose::OtExtension] {
                    let mut cold = Prg::new(seed, &session, query, purpose);
                    let mut prepared = cached.stream(query, purpose);
                    let mut expected = [0; 4097];
                    let mut actual = [0; 4097];
                    cold.fill(&mut expected).unwrap();
                    prepared.fill(&mut actual).unwrap();
                    assert_eq!(actual, expected, "query={query} purpose={purpose:?}");
                    assert_eq!(cold.position(), 4097);
                    assert_eq!(prepared.position(), 4097);
                }
            }
        }
    }

    #[test]
    fn cached_session_chunking_matches_cold_at_block_and_chunk_boundaries() {
        let seed = [0x35; 32];
        let session = [0x79; 32];
        let query = u64::MAX;
        let cached = PrgSession::new(seed, &session);
        for purpose in [Purpose::Garbling, Purpose::BaseOt, Purpose::OtExtension] {
            let mut expected = [0; 4097];
            Prg::new(seed, &session, query, purpose)
                .fill(&mut expected)
                .unwrap();
            for length in [
                0, 1, 15, 16, 31, 32, 63, 64, 65, 127, 128, 129, 255, 256, 257, 1023, 1024, 1025,
                2047, 2048, 2049, 4095, 4096, 4097,
            ] {
                for chunk in [1, 16, 63, 64, 65, 1023, 1024, 1025] {
                    let mut output = [0; 4097];
                    let mut prg = cached.stream(query, purpose);
                    prg.fill(&mut []).unwrap();
                    for part in output[..length].chunks_mut(chunk) {
                        prg.fill(part).unwrap();
                    }
                    assert_eq!(output[..length], expected[..length]);
                    assert_eq!(prg.position(), length as u64);
                    // Continue past each tested length, rather than only
                    // checking a prefix whose final reader state is discarded.
                    prg.fill(&mut output[length..]).unwrap();
                    assert_eq!(output, expected, "length={length} chunk={chunk}");
                    assert_eq!(prg.position(), 4097);
                }
            }
        }
    }

    #[test]
    fn overflow_rejects_before_mutating_output_or_position() {
        let session = PrgSession::new([1; 32], &[2; 32]);
        for purpose in [Purpose::Garbling, Purpose::BaseOt, Purpose::OtExtension] {
            for mut prg in [
                Prg::new([1; 32], &[2; 32], 3, purpose),
                session.stream(3, purpose),
            ] {
                prg.position = u64::MAX - 1;
                prg.reader.set_position(prg.position);
                let mut output = [0x5a; 2];
                assert_eq!(prg.fill(&mut output), Err(Error::PrgExhausted));
                assert_eq!(output, [0x5a; 2]);
                assert_eq!(prg.position(), u64::MAX - 1);
                assert_eq!(prg.reader.position(), u64::MAX - 1);
                prg.fill(&mut output[..1]).unwrap();
                assert_eq!(prg.position(), u64::MAX);
                assert_eq!(prg.reader.position(), u64::MAX);
                let unchanged = output;
                assert_eq!(prg.fill(&mut output[..1]), Err(Error::PrgExhausted));
                assert_eq!(output, unchanged);
                prg.fill(&mut []).unwrap();
                assert_eq!(prg.position(), u64::MAX);
            }
        }
    }

    #[test]
    fn cached_session_owner_has_compact_footprint() {
        assert!(core::mem::size_of::<PrgSession>() <= 40);
    }

    #[test]
    fn independent_secret_batches_match_fresh_streams_and_preserve_session() {
        let domains = [
            ([0; 32], [0; 32]),
            ([0xff; 32], [0x80; 32]),
            (
                core::array::from_fn(|i| i as u8),
                core::array::from_fn(|i| 0xff - i as u8),
            ),
        ];
        for (seed, session_id) in domains {
            let session = PrgSession::new(seed, &session_id);
            for purpose in [Purpose::Garbling, Purpose::BaseOt, Purpose::OtExtension] {
                for length in [
                    0usize, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 63, 64, 65, 999, 1000,
                ] {
                    for first_query in [
                        0,
                        255,
                        u64::from(u32::MAX) - 3,
                        1 << 63,
                        u64::MAX - length.saturating_sub(1) as u64,
                    ] {
                        let mut actual = std::vec![[0xa5; 32]; length];
                        session
                            .fill_secrets(first_query, purpose, &mut actual)
                            .unwrap();
                        for (offset, output) in actual.iter().enumerate() {
                            let mut expected = [0; 32];
                            Prg::new(seed, &session_id, first_query + offset as u64, purpose)
                                .fill(&mut expected)
                                .unwrap();
                            assert_eq!(*output, expected);
                        }
                        // Returning a batch must not mutate the prepared CV or
                        // change the independent reader's initial position.
                        let mut expected = [0; 65];
                        let mut actual = [0; 65];
                        Prg::new(seed, &session_id, first_query, purpose)
                            .fill(&mut expected)
                            .unwrap();
                        session
                            .stream(first_query, purpose)
                            .fill(&mut actual)
                            .unwrap();
                        assert_eq!(actual, expected);
                    }
                }
            }
        }
    }

    #[test]
    fn secret_batch_query_overflow_is_atomic_and_empty_always_succeeds() {
        let session = PrgSession::new([1; 32], &[2; 32]);
        for purpose in [Purpose::Garbling, Purpose::BaseOt, Purpose::OtExtension] {
            session.fill_secrets(u64::MAX, purpose, &mut []).unwrap();
            for length in 2..=9 {
                let mut output = std::vec![[0xa5; 32]; length];
                let unchanged = output.clone();
                assert_eq!(
                    session.fill_secrets(u64::MAX - (length - 2) as u64, purpose, &mut output),
                    Err(Error::PrgExhausted),
                );
                assert_eq!(output, unchanged);
                session
                    .fill_secrets(u64::MAX - (length - 1) as u64, purpose, &mut output)
                    .unwrap();
                let mut expected = [0; 32];
                session
                    .stream(u64::MAX, purpose)
                    .fill(&mut expected)
                    .unwrap();
                assert_eq!(output[length - 1], expected);
            }
        }
    }

    #[test]
    fn private_rng_has_explicit_drop_wiping() {
        fn requires_zeroize_drop<T: ZeroizeOnDrop>() {}
        requires_zeroize_drop::<Prg>();
        requires_zeroize_drop::<PrgSession>();
    }
}
