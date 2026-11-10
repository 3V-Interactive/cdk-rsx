//! Explicit experimental game PRGs with one private session-key derivation.
//!
//! These named profiles intentionally produce different bytes from the frozen
//! BLAKE3 garbled-circuit suite. They do not implement that suite, OT, malicious
//! security, encryption/authentication, entropy collection, or a TEE boundary.
//! ChaCha8 and ChaCha12 deliberately choose fewer rounds than ChaCha20. Their
//! practical security margins require a separate application decision.
//!
//! Callers supply a private 32-byte seed and assign unique query/purpose pairs
//! within a session. Repeating a domain repeats bytes. A public benchmark seed
//! does not protect secrets. A compromised session key exposes all its streams;
//! this primitive makes no reseeding or backtracking-resistance claim.
//!
//! Owned keys, cipher state and cached keystream wipe on drop. This does not
//! guarantee wiping compiler-generated copies, registers, caller-held seeds,
//! or output buffers, whose lifetimes remain the caller's responsibility.
#![no_std]
#![cfg_attr(not(test), deny(unsafe_code))]
#![cfg_attr(
    all(target_arch = "wasm64", feature = "wasm-simd"),
    feature(simd_wasm64)
)]

// Unsafe operations are restricted to fixed-size loads/stores and owned
// vector wiping in this target-gated module. The public API stays safe Rust.
#[cfg(all(
    feature = "wasm-simd",
    any(target_arch = "wasm32", target_arch = "wasm64")
))]
#[allow(unsafe_code)]
mod wasm_simd;

use chacha20::variants::Ietf;
#[cfg(not(all(
    feature = "wasm-simd",
    any(target_arch = "wasm32", target_arch = "wasm64")
)))]
use chacha20::{ChaCha8, ChaCha12, ChaCha20, ChaChaCore};
use chacha20::{R8, R12, R20};
use cipher::KeyIvInit;
#[cfg(not(all(
    feature = "wasm-simd",
    any(target_arch = "wasm32", target_arch = "wasm64")
)))]
use cipher::StreamCipher;
#[cfg(all(
    feature = "wasm-simd",
    any(target_arch = "wasm32", target_arch = "wasm64")
))]
use wasm_simd::{ChaCha8, ChaCha12, ChaCha20, ChaChaCore};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

pub type Seed = [u8; 32];
pub type SessionId = [u8; 32];
pub type QueryId = u64;

/// IETF ChaCha's complete 2^32-block domain, with 64 bytes per block.
pub const MAX_BYTES: u64 = (1u64 << 32) * 64;

/// Public profile metadata. Secret Session and Stream owners do not implement
/// Clone, Debug, or serialization.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    GameChaCha8V1,
    GameChaCha12V1,
    ChaCha20ControlV1,
}

impl Profile {
    pub const fn id(self) -> &'static str {
        match self {
            Self::GameChaCha8V1 => "game-prg-chacha8-v1",
            Self::GameChaCha12V1 => "game-prg-chacha12-v1",
            Self::ChaCha20ControlV1 => "control-prg-chacha20-v1",
        }
    }

    /// Frozen context for BLAKE3 derive-key over `seed[32] || session_id[32]`.
    pub const fn key_context(self) -> &'static str {
        match self {
            Self::GameChaCha8V1 => "p2p-gc-bench/game-prg/chacha8/v1/session-key",
            Self::GameChaCha12V1 => "p2p-gc-bench/game-prg/chacha12/v1/session-key",
            Self::ChaCha20ControlV1 => "p2p-gc-bench/game-prg/chacha20-control/v1/session-key",
        }
    }

    pub const fn rounds(self) -> u8 {
        match self {
            Self::GameChaCha8V1 => 8,
            Self::GameChaCha12V1 => 12,
            Self::ChaCha20ControlV1 => 20,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// A position exceeds the IETF domain, or a batch's query range overflows.
    Exhausted,
}

/// One private session key, prepared once independently of measured stream
/// construction/fill. No entropy source, IC API, allocation, or network call.
#[must_use]
pub struct Session {
    key: [u8; 32],
    profile: Profile,
}

impl Session {
    pub fn new(mut seed: Seed, session: &SessionId, profile: Profile) -> Self {
        let mut hasher = Zeroizing::new(blake3::Hasher::new_derive_key(profile.key_context()));
        hasher.update(&seed);
        seed.zeroize();
        hasher.update(session);
        let mut reader = Zeroizing::new(hasher.finalize_xof());
        let mut key = [0; 32];
        reader.fill(&mut key);
        Self { key, profile }
    }

    /// Start at counter zero with nonce `LE64(query) || purpose || [0; 3]`.
    /// This performs no per-query BLAKE3 operation.
    #[inline]
    pub fn stream(&self, query: QueryId, purpose: u8) -> Stream {
        Stream {
            inner: Backend::new(self.profile, &self.key, query_nonce(query, purpose), 0),
            position: 0,
        }
    }

    /// Fill consecutive independent 32-byte secrets without allocating.
    /// Output `i` exactly equals `stream(first_query + i, purpose).fill(32)`;
    /// every query starts at counter zero. This does not advance a stream or
    /// assign a fresh domain: callers must avoid reusing query/purpose pairs.
    /// A query-range overflow rejects before writing any output. Empty output
    /// succeeds for every first query, including `u64::MAX`.
    pub fn fill_secrets(
        &self,
        first_query: QueryId,
        purpose: u8,
        output: &mut [[u8; 32]],
    ) -> Result<(), Error> {
        let count = u64::try_from(output.len()).map_err(|_| Error::Exhausted)?;
        checked_query_range(first_query, count)?;
        if output.is_empty() {
            return Ok(());
        }
        #[cfg(all(
            feature = "wasm-simd",
            any(target_arch = "wasm32", target_arch = "wasm64")
        ))]
        match self.profile {
            Profile::GameChaCha8V1 => {
                wasm_simd::fill_secrets::<R8>(&self.key, first_query, purpose, output)
            }
            Profile::GameChaCha12V1 => {
                wasm_simd::fill_secrets::<R12>(&self.key, first_query, purpose, output)
            }
            Profile::ChaCha20ControlV1 => {
                wasm_simd::fill_secrets::<R20>(&self.key, first_query, purpose, output)
            }
        }
        #[cfg(not(all(
            feature = "wasm-simd",
            any(target_arch = "wasm32", target_arch = "wasm64")
        )))]
        for (index, secret) in output.iter_mut().enumerate() {
            // Preflight proves every live query is representable. Each new
            // counter-zero stream has at least the requested 32 bytes.
            self.stream(first_query + index as u64, purpose)
                .fill(secret)?;
        }
        Ok(())
    }

    /// Random access into the same logical stream, useful for reproducible
    /// fixtures and bounded counter-edge qualification. It does not create new
    /// randomness: matching query/purpose/positions reproduce matching bytes.
    /// At most 63 skipped bytes are generated into wiped local scratch.
    pub fn stream_at(&self, query: QueryId, purpose: u8, position: u64) -> Result<Stream, Error> {
        checked_end(position, 0)?;
        if position == MAX_BYTES {
            // No subsequent nonempty fill is allowed. The inner counter is
            // irrelevant to this exhausted owner; an empty fill is a no-op.
            let mut stream = self.stream(query, purpose);
            stream.position = position;
            return Ok(stream);
        }
        let offset = (position % 64) as usize;
        // The domain check above proves that this block index fits in u32.
        let block = (position / 64) as u32;
        let mut stream = Stream {
            inner: Backend::new(self.profile, &self.key, query_nonce(query, purpose), block),
            position: position - offset as u64,
        };
        if offset != 0 {
            let mut skipped = Zeroizing::new([0; 64]);
            stream.fill(&mut skipped[..offset])?;
        }
        Ok(stream)
    }

    pub fn profile(&self) -> Profile {
        self.profile
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.key.zeroize();
    }
}

impl ZeroizeOnDrop for Session {}

/// One bounded selected ChaCha stream. Its counter/reader state cannot be
/// cloned, serialized, exposed, or rewound through this owner.
#[must_use]
pub struct Stream {
    inner: Backend,
    position: u64,
}

impl Stream {
    /// Overwrite every output byte with keystream, independent of old contents.
    /// Failure leaves both the output and stream position unchanged. Chunking
    /// does not change the byte stream, including through the final block.
    #[inline]
    pub fn fill(&mut self, output: &mut [u8]) -> Result<(), Error> {
        let length = u64::try_from(output.len()).map_err(|_| Error::Exhausted)?;
        let end = checked_end(self.position, length)?;
        if output.is_empty() {
            return Ok(());
        }
        // RustCrypto's checked slice wrapper conservatively excludes the last
        // counter block. We enforce the full IETF byte domain ourselves before
        // this private raw overwrite operation. The underlying u32 counter
        // may wrap after generating its last block, but our private monotonically
        // increasing position forbids generating any subsequent block. Buffered
        // bytes of that last block remain available until position == MAX_BYTES.
        self.inner.write_keystream(output);
        self.position = end;
        Ok(())
    }

    pub fn position(&self) -> u64 {
        self.position
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.position.zeroize();
        // Each Backend variant owns a core and a buffering owner. The native
        // upstream and local Wasm SIMD owners both explicitly wipe on drop.
    }
}

impl ZeroizeOnDrop for Stream {}

enum Backend {
    C8(ChaCha8),
    C12(ChaCha12),
    C20(ChaCha20),
}

impl Backend {
    #[inline]
    fn new(profile: Profile, key: &[u8; 32], nonce: [u8; 12], block: u32) -> Self {
        // Borrow the private session key; the core owns its initialized copy.
        let key: &chacha20::Key = key.into();
        let nonce = nonce.into();
        match profile {
            Profile::GameChaCha8V1 => {
                let mut core = ChaChaCore::<R8, Ietf>::new(key, &nonce);
                core.set_block_pos(block);
                Self::C8(ChaCha8::from_core(core))
            }
            Profile::GameChaCha12V1 => {
                let mut core = ChaChaCore::<R12, Ietf>::new(key, &nonce);
                core.set_block_pos(block);
                Self::C12(ChaCha12::from_core(core))
            }
            Profile::ChaCha20ControlV1 => {
                let mut core = ChaChaCore::<R20, Ietf>::new(key, &nonce);
                core.set_block_pos(block);
                Self::C20(ChaCha20::from_core(core))
            }
        }
    }

    #[inline]
    fn write_keystream(&mut self, output: &mut [u8]) {
        match self {
            Self::C8(cipher) => cipher.unchecked_write_keystream(output),
            Self::C12(cipher) => cipher.unchecked_write_keystream(output),
            Self::C20(cipher) => cipher.unchecked_write_keystream(output),
        }
    }
}

#[inline]
fn query_nonce(query: QueryId, purpose: u8) -> [u8; 12] {
    let mut nonce = [0; 12];
    nonce[..8].copy_from_slice(&query.to_le_bytes());
    nonce[8] = purpose;
    nonce
}

#[inline]
fn checked_end(position: u64, length: u64) -> Result<u64, Error> {
    let end = position.checked_add(length).ok_or(Error::Exhausted)?;
    if end > MAX_BYTES {
        return Err(Error::Exhausted);
    }
    Ok(end)
}

#[inline]
fn checked_query_range(first_query: QueryId, count: u64) -> Result<(), Error> {
    if count != 0 {
        first_query.checked_add(count - 1).ok_or(Error::Exhausted)?;
    }
    Ok(())
}

// Compile-time feature guard: removing either the core or wrapper zeroize
// feature must fail compilation, rather than silently weakening cleanup.
const _: fn() = || {
    fn requires_drop_wipe<T: ZeroizeOnDrop>() {}
    requires_drop_wipe::<ChaCha8>();
    requires_drop_wipe::<ChaCha12>();
    requires_drop_wipe::<ChaCha20>();
};

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
