//! Fixed-suite RFC 9180 Base HPKE: DHKEM(X25519, HKDF-SHA256), HKDF-SHA256,
//! ChaCha20Poly1305. Borrowed buffers, cached recipient PK and prepared KDF state.
//!
//! No RNG, clock, transport or application authorization is hidden here. Base
//! mode does not authenticate the sender. Sender/receiver contexts cannot be
//! cloned, preventing accidental duplication of their nonce sequence.
#![no_std]

use cdk_rsx_crypto_curves::x25519::{PublicKey, SecretKey};
use cdk_rsx_crypto_hash::HkdfSha256;
use chacha20poly1305::{
    ChaCha20Poly1305, Nonce, Tag,
    aead::{AeadInPlace, KeyInit},
};
use rand_core::{CryptoRng, RngCore};
use zeroize::{Zeroize, Zeroizing};

#[cfg(feature = "experimental-batch-inversion")]
pub mod experimental;

/// Fresh, independent RFC 9180 establishments using the selected SIMD X25519.
#[cfg(feature = "x25519-simd128")]
pub mod simd128;

pub const KEM_ID: u16 = 0x0020;
pub const KDF_ID: u16 = 0x0001;
pub const AEAD_ID: u16 = 0x0003;
pub const MAX_EXPORT_BYTES: usize = 255 * 32;
/// RFC 8439 permits plaintext blocks at counters 1 through u32::MAX.
pub const CHACHAPOLY1305_RFC_MAX_BODY_BYTES: u64 = u32::MAX as u64 * 64;
/// The pinned chacha20 0.9.1 stream wrapper excludes the final counter block.
/// This is 64 bytes below the RFC limit, avoiding its infallible-stream panic.
pub const CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES: u64 = (u32::MAX as u64 - 1) * 64;
const VERSION: &[u8] = b"HPKE-v1";
const KEM_SUITE: &[u8] = b"KEM\x00\x20";
const SUITE: &[u8] = b"HPKE\x00\x20\x00\x01\x00\x03";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    NonContributory,
    Authentication,
    MessageLimit,
    Bounds,
}

/// Pure preflight for this suite's detached body and byte-length AAD encoding.
/// u128 lets callers test unreachable lengths without constructing huge slices.
/// Actual seal/open methods check this before encryption or sequence changes;
/// their existing error contract then wipes the body exactly once.
pub const fn validate_aead_lengths(body_bytes: u128, aad_bytes: u128) -> Result<(), Error> {
    if body_bytes > CHACHAPOLY1305_BACKEND_MAX_BODY_BYTES as u128 || aad_bytes > u64::MAX as u128 {
        Err(Error::Bounds)
    } else {
        Ok(())
    }
}

fn extract(salt: &[u8], suite: &[u8], label: &[u8], ikm: &[u8]) -> Result<[u8; 32], Error> {
    HkdfSha256::extract_parts(Some(salt), &[VERSION, suite, label, ikm]).map_err(|_| Error::Bounds)
}

fn expand(
    ctx: &HkdfSha256,
    suite: &[u8],
    label: &[u8],
    info: &[u8],
    output: &mut [u8],
) -> Result<(), Error> {
    if output.len() > MAX_EXPORT_BYTES {
        return Err(Error::Bounds);
    }
    ctx.expand_parts(
        &[
            &(output.len() as u16).to_be_bytes(),
            VERSION,
            suite,
            label,
            info,
        ],
        output,
    )
    .map_err(|_| Error::Bounds)
}

/// RFC 9180 DeriveKeyPair, distinct from importing an X25519 private key.
fn derive_secret(ikm: &[u8]) -> Result<SecretKey, Error> {
    Ok(SecretKey::from_bytes(*derive_secret_bytes(ikm)?))
}

fn derive_secret_bytes(ikm: &[u8]) -> Result<Zeroizing<[u8; 32]>, Error> {
    let prk = Zeroizing::new(extract(&[], KEM_SUITE, b"dkp_prk", ikm)?);
    let ctx = HkdfSha256::from_prk(&prk);
    let mut bytes = Zeroizing::new([0u8; 32]);
    expand(&ctx, KEM_SUITE, b"sk", &[], bytes.as_mut())?;
    Ok(bytes)
}

pub struct SharedSecret(Zeroizing<[u8; 32]>);
impl SharedSecret {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

fn extract_dh(dh: &[u8; 32], enc: &[u8; 32], recipient: &[u8; 32]) -> Result<SharedSecret, Error> {
    let prk = Zeroizing::new(extract(&[], KEM_SUITE, b"eae_prk", dh)?);
    let ctx = HkdfSha256::from_prk(&prk);
    let mut kem_context = [0u8; 64];
    kem_context[..32].copy_from_slice(enc);
    kem_context[32..].copy_from_slice(recipient);
    let mut shared = Zeroizing::new([0u8; 32]);
    expand(
        &ctx,
        KEM_SUITE,
        b"shared_secret",
        &kem_context,
        shared.as_mut(),
    )?;
    Ok(SharedSecret(shared))
}

/// Matched immutable keypair. Public derivation occurs exactly once; exact
/// original remote coordinates remain in each KEM transcript.
pub struct PreparedRecipient {
    secret: SecretKey,
    public: [u8; 32],
}

impl PreparedRecipient {
    pub fn from_secret_bytes(bytes: [u8; 32]) -> Self {
        let secret = SecretKey::from_bytes(bytes);
        let public = *secret.public_key().as_bytes();
        Self { secret, public }
    }
    pub fn from_ikm(ikm: &[u8]) -> Result<Self, Error> {
        let secret = derive_secret(ikm)?;
        let public = *secret.public_key().as_bytes();
        Ok(Self { secret, public })
    }
    pub fn generate(rng: &mut (impl RngCore + CryptoRng)) -> Result<Self, Error> {
        let mut ikm = Zeroizing::new([0u8; 32]);
        rng.fill_bytes(ikm.as_mut());
        Self::from_ikm(&ikm[..])
    }
    pub fn public_key(&self) -> &[u8; 32] {
        &self.public
    }
    pub fn decap(&self, encapsulated: &[u8; 32]) -> Result<SharedSecret, Error> {
        let dh = self
            .secret
            .agree(&PublicKey::from_bytes(*encapsulated))
            .map_err(|_| Error::NonContributory)?;
        extract_dh(dh.as_bytes(), encapsulated, &self.public)
    }
    pub fn setup_receiver(
        &self,
        encapsulated: &[u8; 32],
        info: &PreparedBaseInfo,
    ) -> Result<Receiver, Error> {
        Ok(Receiver(Context::from_shared(
            self.decap(encapsulated)?,
            info,
        )?))
    }
    /// Complete independent Base open. Setup failures also wipe the body.
    pub fn open_in_place(
        &self,
        encapsulated: &[u8; 32],
        info: &PreparedBaseInfo,
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), Error> {
        if let Err(error) = validate_aead_lengths(body.len() as u128, aad.len() as u128) {
            body.zeroize();
            return Err(error);
        }
        match self.setup_receiver(encapsulated, info) {
            Ok(mut receiver) => receiver.open_in_place(aad, body, tag),
            Err(error) => {
                body.zeroize();
                Err(error)
            }
        }
    }
}

/// Encap with externally supplied entropy. A fresh 32-byte IKM is consumed per
/// setup. Never reset an RNG to repeat its stream for independent messages.
pub fn encap(
    recipient: &[u8; 32],
    rng: &mut (impl RngCore + CryptoRng),
) -> Result<([u8; 32], SharedSecret), Error> {
    let mut ikm = Zeroizing::new([0u8; 32]);
    rng.fill_bytes(ikm.as_mut());
    encap_with_ikm(recipient, &ikm)
}

/// Deterministic RFC DeriveKeyPair input for test vectors and protocols which
/// already own one-use uniform secret entropy. Repeated IKM repeats the setup.
pub fn encap_with_ikm(
    recipient: &[u8; 32],
    ikm: &[u8; 32],
) -> Result<([u8; 32], SharedSecret), Error> {
    let ephemeral = derive_secret(ikm)?;
    let enc = *ephemeral.public_key().as_bytes();
    let dh = ephemeral
        .agree(&PublicKey::from_bytes(*recipient))
        .map_err(|_| Error::NonContributory)?;
    Ok((enc, extract_dh(dh.as_bytes(), &enc, recipient)?))
}

/// Public Base key-schedule context for this exact suite and immutable info.
/// Reusing it avoids two fixed-salt HMACs on every independent establishment.
pub struct PreparedBaseInfo {
    schedule: [u8; 65],
}

impl PreparedBaseInfo {
    pub fn new(info: &[u8]) -> Result<Self, Error> {
        let psk = extract(&[], SUITE, b"psk_id_hash", &[])?;
        let info = extract(&[], SUITE, b"info_hash", info)?;
        let mut schedule = [0; 65];
        schedule[1..33].copy_from_slice(&psk);
        schedule[33..].copy_from_slice(&info);
        Ok(Self { schedule })
    }
}

/// Prepared exporter PRK/HMAC states. Its owned state is erased on drop by the
/// hash crate; no pointer cache or allocation is involved.
pub struct Exporter {
    ctx: HkdfSha256,
}

impl Exporter {
    pub fn export(&self, context: &[u8], output: &mut [u8]) -> Result<(), Error> {
        expand(&self.ctx, SUITE, b"sec", context, output)
    }

    /// Derives a separate AEAD key through HPKE export. `context` is framed
    /// beneath a fixed application-contract domain; callers use distinct
    /// contexts for directions/purposes and own unique 96-bit nonces per key.
    pub fn exported_aead(&self, context: &[u8]) -> Result<ExportedAead, Error> {
        let size = u16::try_from(context.len()).map_err(|_| Error::Bounds)?;
        let mut key = Zeroizing::new([0u8; 32]);
        self.ctx
            .expand_parts(
                &[
                    &32u16.to_be_bytes(),
                    VERSION,
                    SUITE,
                    b"sec",
                    b"cdk-rsx.exported-aead.v1\0",
                    &size.to_be_bytes(),
                    context,
                ],
                key.as_mut(),
            )
            .map_err(|_| Error::Bounds)?;
        Ok(ExportedAead {
            cipher: ChaCha20Poly1305::new_from_slice(&key[..]).unwrap(),
        })
    }
}

struct Context {
    cipher: ChaCha20Poly1305,
    base_nonce: [u8; 12],
    exporter: Exporter,
    sequence: u64,
    exhausted: bool,
}

impl Context {
    fn from_shared(shared: SharedSecret, info: &PreparedBaseInfo) -> Result<Self, Error> {
        let secret = Zeroizing::new(extract(shared.as_bytes(), SUITE, b"secret", &[])?);
        let ctx = HkdfSha256::from_prk(&secret);
        let mut key = Zeroizing::new([0u8; 32]);
        let mut base_nonce = [0u8; 12];
        let mut exporter = Zeroizing::new([0u8; 32]);
        expand(&ctx, SUITE, b"key", &info.schedule, key.as_mut())?;
        expand(&ctx, SUITE, b"base_nonce", &info.schedule, &mut base_nonce)?;
        expand(&ctx, SUITE, b"exp", &info.schedule, exporter.as_mut())?;
        Ok(Self {
            cipher: ChaCha20Poly1305::new_from_slice(&key[..]).unwrap(),
            base_nonce,
            exporter: Exporter {
                ctx: HkdfSha256::from_prk(&exporter),
            },
            sequence: 0,
            exhausted: false,
        })
    }
    fn nonce(&self) -> Result<[u8; 12], Error> {
        if self.exhausted {
            return Err(Error::MessageLimit);
        }
        let mut nonce = self.base_nonce;
        for (a, b) in nonce[4..].iter_mut().zip(self.sequence.to_be_bytes()) {
            *a ^= b;
        }
        Ok(nonce)
    }
    fn advance(&mut self) {
        match self.sequence.checked_add(1) {
            Some(next) => self.sequence = next,
            None => self.exhausted = true,
        }
    }
}

pub struct Sender(Context);
pub struct Receiver(Context);

pub fn setup_sender(
    recipient: &[u8; 32],
    info: &PreparedBaseInfo,
    rng: &mut (impl RngCore + CryptoRng),
) -> Result<([u8; 32], Sender), Error> {
    let (enc, shared) = encap(recipient, rng)?;
    Ok((enc, Sender(Context::from_shared(shared, info)?)))
}

pub fn setup_sender_with_ikm(
    recipient: &[u8; 32],
    info: &PreparedBaseInfo,
    ikm: &[u8; 32],
) -> Result<([u8; 32], Sender), Error> {
    let (enc, shared) = encap_with_ikm(recipient, ikm)?;
    Ok((enc, Sender(Context::from_shared(shared, info)?)))
}

/// Complete independent Base seal with caller-provided randomness. On every
/// error, including a non-contributory recipient, the body is wiped.
pub fn seal_in_place(
    recipient: &[u8; 32],
    info: &PreparedBaseInfo,
    rng: &mut (impl RngCore + CryptoRng),
    aad: &[u8],
    body: &mut [u8],
) -> Result<([u8; 32], [u8; 16]), Error> {
    if let Err(error) = validate_aead_lengths(body.len() as u128, aad.len() as u128) {
        body.zeroize();
        return Err(error);
    }
    match setup_sender(recipient, info, rng) {
        Ok((enc, mut sender)) => sender.seal_in_place(aad, body).map(|tag| (enc, tag)),
        Err(error) => {
            body.zeroize();
            Err(error)
        }
    }
}

/// Unprepared control: public-key derivation and info hashing occur per call.
pub fn setup_receiver(
    secret: &[u8; 32],
    encapsulated: &[u8; 32],
    info: &[u8],
) -> Result<Receiver, Error> {
    PreparedRecipient::from_secret_bytes(*secret)
        .setup_receiver(encapsulated, &PreparedBaseInfo::new(info)?)
}

impl Sender {
    pub fn exporter(&self) -> &Exporter {
        &self.0.exporter
    }
    pub fn sequence(&self) -> u64 {
        self.0.sequence
    }
    pub fn seal_in_place(&mut self, aad: &[u8], body: &mut [u8]) -> Result<[u8; 16], Error> {
        let result = (|| {
            validate_aead_lengths(body.len() as u128, aad.len() as u128)?;
            let nonce = self.0.nonce()?;
            let tag = self
                .0
                .cipher
                .encrypt_in_place_detached(Nonce::from_slice(&nonce), aad, body)
                .map_err(|_| Error::Bounds)?;
            self.0.advance();
            Ok(tag.into())
        })();
        if result.is_err() {
            body.zeroize();
        }
        result
    }
}

impl Receiver {
    pub fn exporter(&self) -> &Exporter {
        &self.0.exporter
    }
    pub fn sequence(&self) -> u64 {
        self.0.sequence
    }
    /// On any error the body is wiped and the sequence remains unchanged.
    pub fn open_in_place(
        &mut self,
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), Error> {
        let result = (|| {
            validate_aead_lengths(body.len() as u128, aad.len() as u128)?;
            let nonce = self.0.nonce()?;
            self.0
                .cipher
                .decrypt_in_place_detached(
                    Nonce::from_slice(&nonce),
                    aad,
                    body,
                    Tag::from_slice(tag),
                )
                .map_err(|_| Error::Authentication)?;
            self.0.advance();
            Ok(())
        })();
        if result.is_err() {
            body.zeroize();
        }
        result
    }
}

/// Independent AEAD after HPKE establishment/export, with caller-owned nonce
/// ordering/replay policy. This is a named application contract, not HPKE Seal.
pub struct ExportedAead {
    cipher: ChaCha20Poly1305,
}

impl ExportedAead {
    pub fn seal_in_place(
        &self,
        nonce: &[u8; 12],
        aad: &[u8],
        body: &mut [u8],
    ) -> Result<[u8; 16], Error> {
        let result = validate_aead_lengths(body.len() as u128, aad.len() as u128).and_then(|()| {
            self.cipher
                .encrypt_in_place_detached(Nonce::from_slice(nonce), aad, body)
                .map(Into::into)
                .map_err(|_| Error::Bounds)
        });
        if result.is_err() {
            body.zeroize();
        }
        result
    }
    pub fn open_in_place(
        &self,
        nonce: &[u8; 12],
        aad: &[u8],
        body: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), Error> {
        let result = validate_aead_lengths(body.len() as u128, aad.len() as u128).and_then(|()| {
            self.cipher
                .decrypt_in_place_detached(
                    Nonce::from_slice(nonce),
                    aad,
                    body,
                    Tag::from_slice(tag),
                )
                .map_err(|_| Error::Authentication)
        });
        if result.is_err() {
            body.zeroize();
        }
        result
    }
}

#[cfg(test)]
mod tests;
