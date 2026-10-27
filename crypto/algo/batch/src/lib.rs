//! Prototype public-input weighted aggregate verification for BIP340 and the
//! separate experimental explicit-R ECDSA format. No signing API, secret scalar
//! multiplication, allocator, ambient randomness or IC cost claim.
#![no_std]
#![forbid(unsafe_code)]

pub mod ecdsa_explicit;
pub mod msm;
#[cfg(any(feature = "wasm-msm-simd", test))]
pub(crate) mod public_scalar;
#[cfg(feature = "wasm-msm-simd")]
pub mod radix_certificate;
pub mod schnorr_hints;
#[cfg(feature = "wasm-msm-simd")]
pub mod simd_msm;

use chacha20::{
    ChaCha20,
    cipher::{KeyIvInit, StreamCipher},
};
use k256::elliptic_curve::{PrimeField, bigint::U256, ops::Reduce};
use k256::sha2::{Digest, Sha256};
use k256::{AffinePoint, PublicKey, Scalar};
use msm::{Algorithm, Term};
pub use rand_core::{CryptoRng, RngCore};

pub const MAX_BATCH: usize = 500;
pub const MAX_MESSAGE_BYTES: usize = 1024 * 1024;
pub const MAX_TOTAL_MESSAGE_BYTES: usize = 16 * 1024 * 1024;
const MAX_SAMPLING_ATTEMPTS: usize = 16;
const FIELD_P: U256 =
    U256::from_be_hex("fffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f");
// SHA256("BIP0340/challenge"), matching the secp256k1 family's fixed domain.
const CHALLENGE_TAG: [u8; 32] = [
    0x7b, 0xb5, 0x2d, 0x7a, 0x9f, 0xef, 0x58, 0x32, 0x3e, 0xb1, 0xbf, 0x7a, 0x40, 0x7d, 0xb3, 0x82,
    0xd2, 0xf3, 0xf2, 0xd8, 0x1b, 0xb1, 0x22, 0x4f, 0x49, 0xfe, 0x51, 0x8f, 0x6d, 0x48, 0xd3, 0x7c,
];
// SHA256 state after the exact 64-byte CHALLENGE_TAG || CHALLENGE_TAG block.
// The test derives this public hash state from the standard IV and tag.
const CHALLENGE_MIDSTATE: [u32; 8] = [
    0x9cecba11, 0x23925381, 0x11679112, 0xd1627e0f, 0x97c87550, 0x003cc765, 0x90f61164, 0x33e9b66a,
];

#[derive(Clone, Copy)]
pub struct Item<'a> {
    pub public_key: &'a [u8],
    pub message: &'a [u8],
    pub signature: &'a [u8],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    BatchSize,
    MessageBounds,
    Workspace,
    PublicKey(usize),
    Signature(usize),
    Randomness,
    Sampling,
}

pub struct Workspace<'a> {
    pub terms: &'a mut [Term],
    pub msm: msm::Workspace<'a>,
}

/// Work performed when aggregate verification is followed by complete individual
/// verification on failure. An accepted aggregate has its normal probabilistic
/// soundness; the fallback's per-record verdicts are exact single verification.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchReport {
    pub aggregate_accepted: bool,
    pub aggregate_attempts: usize,
    pub individual_checks: usize,
    pub invalid: usize,
}

fn tagged(tag: &[u8]) -> Sha256 {
    let hash = Sha256::digest(tag);
    Sha256::new().chain_update(hash).chain_update(hash)
}

fn validate_shape(items: &[Item<'_>]) -> Result<(), Error> {
    validate_items(items.len(), items.iter().copied())
}

fn validate_items<'a>(
    count: usize,
    items: impl IntoIterator<Item = Item<'a>>,
) -> Result<(), Error> {
    if count == 0 || count > MAX_BATCH {
        return Err(Error::BatchSize);
    }
    let mut total = 0usize;
    for (i, item) in items.into_iter().enumerate() {
        if item.public_key.len() != 32 {
            return Err(Error::PublicKey(i));
        }
        if item.signature.len() != 64 {
            return Err(Error::Signature(i));
        }
        total = total
            .checked_add(item.message.len())
            .ok_or(Error::MessageBounds)?;
        if item.message.len() > MAX_MESSAGE_BYTES || total > MAX_TOTAL_MESSAGE_BYTES {
            return Err(Error::MessageBounds);
        }
    }
    Ok(())
}

/// Complete ordered, length-framed input commitment for coefficient generation.
/// This is a local seed_hash definition, not a signature or persisted wire format.
pub fn transcript_hash(items: &[Item<'_>]) -> Result<[u8; 32], Error> {
    validate_shape(items)?;
    Ok(hash_validated_transcript(items))
}

fn hash_validated_transcript(items: &[Item<'_>]) -> [u8; 32] {
    hash_transcript_items(items.len(), items.iter().copied())
}

fn hash_transcript_items<'a>(count: usize, items: impl IntoIterator<Item = Item<'a>>) -> [u8; 32] {
    let mut hash = tagged(b"newstack/BIP340/batch-transcript/v1");
    hash.update((count as u32).to_le_bytes());
    for item in items {
        hash.update(item.public_key);
        hash.update((item.message.len() as u64).to_le_bytes());
        hash.update(item.message);
        hash.update(item.signature);
    }
    hash.finalize().into()
}

fn lift_x(bytes: &[u8; 32]) -> Option<AffinePoint> {
    if U256::from_be_slice(bytes) >= FIELD_P {
        return None;
    }
    let mut compressed = [0; 33];
    compressed[0] = 2;
    compressed[1..].copy_from_slice(bytes);
    PublicKey::from_sec1_bytes(&compressed)
        .ok()
        .map(|p| *p.as_affine())
}

fn challenge_prefix() -> Sha256 {
    Sha256::new()
        .chain_update(CHALLENGE_TAG)
        .chain_update(CHALLENGE_TAG)
}

fn challenge_with_prefix(
    prefix: &Sha256,
    public: &[u8; 32],
    r: &[u8; 32],
    message: &[u8],
) -> Scalar {
    if let Ok(message) = message.try_into() {
        return <Scalar as Reduce<U256>>::reduce_bytes(
            &challenge_hash32(public, r, message).into(),
        );
    }
    let digest = prefix
        .clone()
        .chain_update(r)
        .chain_update(public)
        .chain_update(message)
        .finalize();
    <Scalar as Reduce<U256>>::reduce_bytes(&digest)
}

fn challenge_fresh(public: &[u8; 32], r: &[u8; 32], message: &[u8]) -> Scalar {
    if let Ok(message) = message.try_into() {
        <Scalar as Reduce<U256>>::reduce_bytes(&challenge_hash32(public, r, message).into())
    } else {
        challenge_with_prefix(&challenge_prefix(), public, r, message)
    }
}

fn challenge_hash32(public: &[u8; 32], r: &[u8; 32], message: &[u8; 32]) -> [u8; 32] {
    // Prefix already accounts for 64 bytes. The two remaining blocks contain
    // r||P, then message||padding with the full 160-byte (1280-bit) length.
    let mut blocks = [sha2::digest::core_api::Block::<Sha256>::default(); 2];
    blocks[0][..32].copy_from_slice(r);
    blocks[0][32..].copy_from_slice(public);
    blocks[1][..32].copy_from_slice(message);
    blocks[1][32] = 0x80;
    blocks[1][56..].copy_from_slice(&1280u64.to_be_bytes());
    let mut state = CHALLENGE_MIDSTATE;
    sha2::compress256(&mut state, &blocks);
    let mut digest = [0; 32];
    for (out, word) in digest.chunks_exact_mut(4).zip(state) {
        out.copy_from_slice(&word.to_be_bytes());
    }
    digest
}

// Callers first validate every input shape. Each lane is one ordinary BIP340
// challenge; sequential blocks retain their own lane's chaining state.
fn challenge_hash32_four(items: [Item<'_>; 4]) -> [[u8; 32]; 4] {
    let mut blocks = [[0u8; 128]; 4];
    for (block, item) in blocks.iter_mut().zip(items) {
        block[..32].copy_from_slice(&item.signature[..32]);
        block[32..64].copy_from_slice(item.public_key);
        block[64..96].copy_from_slice(item.message);
        block[96] = 0x80;
        block[120..].copy_from_slice(&1280u64.to_be_bytes());
    }
    let mut states = [CHALLENGE_MIDSTATE; 4];
    cdk_rsx_crypto_hash::sha256_simd4::compress256_4_blocks(
        &mut states,
        blocks.each_ref().map(|block| block.as_slice()),
    )
    .expect("four complete two-block challenge streams");
    states.map(|state| {
        let mut digest = [0u8; 32];
        for (out, word) in digest.chunks_exact_mut(4).zip(state) {
            out.copy_from_slice(&word.to_be_bytes());
        }
        digest
    })
}

// The complete batch has already passed validate_items. Only four message32
// rows use SIMD; ragged groups preserve the scalar helper and exact padding.
fn challenge_scalars4(items: [Item<'_>; 4], prefix: &Sha256) -> [Scalar; 4] {
    if items.iter().all(|item| item.message.len() == 32) {
        challenge_hash32_four(items)
            .map(|digest| <Scalar as Reduce<U256>>::reduce_bytes(&digest.into()))
    } else {
        items.map(|item| {
            challenge_with_prefix(
                prefix,
                item.public_key.try_into().unwrap(),
                item.signature[..32].try_into().unwrap(),
                item.message,
            )
        })
    }
}

fn store_prepared_item(
    item: Item<'_>,
    i: usize,
    p: AffinePoint,
    r_point: AffinePoint,
    terms: &mut [Term],
    challenge: &Sha256,
) -> Result<(), Error> {
    store_prepared_item_inner(item, i, p, r_point, terms, || {
        challenge_with_prefix(
            challenge,
            item.public_key.try_into().unwrap(),
            item.signature[..32].try_into().unwrap(),
            item.message,
        )
    })
}

fn store_prepared_item_with_challenge(
    item: Item<'_>,
    i: usize,
    p: AffinePoint,
    r_point: AffinePoint,
    terms: &mut [Term],
    e: Scalar,
) -> Result<(), Error> {
    store_prepared_item_inner(item, i, p, r_point, terms, || e)
}

#[inline(always)]
fn store_prepared_item_inner(
    item: Item<'_>,
    i: usize,
    p: AffinePoint,
    r_point: AffinePoint,
    terms: &mut [Term],
    challenge: impl FnOnce() -> Scalar,
) -> Result<(), Error> {
    let s_bytes: [u8; 32] = item.signature[32..]
        .try_into()
        .map_err(|_| Error::Signature(i))?;
    let s = Option::<Scalar>::from(Scalar::from_repr(s_bytes.into())).ok_or(Error::Signature(i))?;
    let e = challenge();
    // Temporary scalar slots hold s/e until all parsing succeeds.
    terms[2 * i] = Term {
        point: r_point,
        scalar: s,
    };
    terms[2 * i + 1] = Term {
        point: p,
        scalar: e,
    };
    Ok(())
}

fn prepare(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
) -> Result<[u8; 32], Error> {
    validate_shape(items)?;
    let count = 2 * items.len() + 1;
    if workspace.terms.len() < count || !workspace.msm.supports(count, algorithm) {
        return Err(Error::Workspace);
    }
    let transcript = hash_validated_transcript(items);
    // Reuse only the fixed BIP340 tagged prefix. All per-record bytes and the
    // complete coefficient transcript are still hashed during this call.
    let challenge = challenge_prefix();
    for (group, chunk) in items.chunks(4).enumerate() {
        let challenges = if chunk.len() == 4 {
            Some(challenge_scalars4(
                core::array::from_fn(|lane| chunk[lane]),
                &challenge,
            ))
        } else {
            None
        };
        for (lane, item) in chunk.iter().enumerate() {
            let i = 4 * group + lane;
            let public: &[u8; 32] = item
                .public_key
                .try_into()
                .map_err(|_| Error::PublicKey(i))?;
            let p = lift_x(public).ok_or(Error::PublicKey(i))?;
            let r: &[u8; 32] = item.signature[..32]
                .try_into()
                .map_err(|_| Error::Signature(i))?;
            let r_point = lift_x(r).ok_or(Error::Signature(i))?;
            if let Some(values) = &challenges {
                store_prepared_item_with_challenge(
                    *item,
                    i,
                    p,
                    r_point,
                    workspace.terms,
                    values[lane],
                )?;
            } else {
                store_prepared_item(*item, i, p, r_point, workspace.terms, &challenge)?;
            }
        }
    }
    Ok(transcript)
}

struct Coefficients(ChaCha20);
fn sample_nonzero(
    mut fill: impl FnMut(&mut [u8; 32]) -> Result<(), Error>,
) -> Result<Scalar, Error> {
    for _ in 0..MAX_SAMPLING_ATTEMPTS {
        let mut bytes = [0; 32];
        fill(&mut bytes)?;
        if let Some(value) = Option::<Scalar>::from(Scalar::from_repr(bytes.into())) {
            if !bool::from(value.is_zero()) {
                return Ok(value);
            }
        }
    }
    Err(Error::Sampling)
}
impl Coefficients {
    fn new(seed: &[u8; 32]) -> Self {
        Self(ChaCha20::new(seed.into(), (&[0u8; 12]).into()))
    }
    fn next(&mut self) -> Result<Scalar, Error> {
        sample_nonzero(|bytes| {
            self.0
                .try_apply_keystream(bytes)
                .map_err(|_| Error::Sampling)
        })
    }
}

fn aggregate(
    workspace: &mut Workspace<'_>,
    count: usize,
    seed: &[u8; 32],
    algorithm: Algorithm,
) -> Result<bool, Error> {
    let mut coefficients = Coefficients::new(seed);
    let mut generator_scalar = Scalar::ZERO;
    for i in 0..count {
        let a = if i == 0 {
            Scalar::ONE
        } else {
            coefficients.next()?
        };
        generator_scalar += a * workspace.terms[2 * i].scalar;
        workspace.terms[2 * i].scalar = -a;
        workspace.terms[2 * i + 1].scalar *= -a;
    }
    workspace.terms[2 * count] = Term {
        point: AffinePoint::GENERATOR,
        scalar: generator_scalar,
    };
    let point = msm::weighted_msm_is_identity_vartime(
        &workspace.terms[..2 * count + 1],
        &mut workspace.msm,
        algorithm,
    )
    .map_err(|_| Error::Workspace)?;
    Ok(point)
}

/// BIP340's aggregate equation and prescribed transcript-seeded CSPRNG pattern.
/// seed_hash uses the complete framed transcript; ChaCha20's nonce/counter start
/// at zero. Coefficients use rejection sampling, a1=1 and ai in1..n-1.
pub fn verify_bip340_batch(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
) -> Result<bool, Error> {
    let transcript = prepare(items, workspace, algorithm)?;
    aggregate(workspace, items.len(), &transcript, algorithm)
}

/// Explicit randomized coefficient variant of the same BIP340 equation.
/// Parse and commit every input before drawing32 fresh caller-CSPRNG bytes.
/// The entropy is mixed with the full transcript, never used as signing material.
/// This augmentation differs from BIP340's deterministic seed_hash procedure.
pub fn verify_bip340_batch_randomized<R: CryptoRng + RngCore>(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    rng: &mut R,
) -> Result<bool, Error> {
    let transcript = prepare(items, workspace, algorithm)?;
    let mut entropy = [0; 32];
    rng.try_fill_bytes(&mut entropy)
        .map_err(|_| Error::Randomness)?;
    let seed = tagged(b"newstack/BIP340/batch-coefficients/randomized/v1")
        .chain_update(transcript)
        .chain_update(entropy)
        .finalize();
    aggregate(workspace, items.len(), &seed.into(), algorithm)
}

fn identify_after_aggregate(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    verdicts: &mut [bool],
    aggregate: Result<bool, Error>,
) -> Result<BatchReport, Error> {
    match aggregate {
        Ok(true) => {
            verdicts[..items.len()].fill(true);
            Ok(BatchReport {
                aggregate_accepted: true,
                aggregate_attempts: 1,
                individual_checks: 0,
                invalid: 0,
            })
        }
        Ok(false) | Err(Error::PublicKey(_) | Error::Signature(_)) => {
            let mut invalid = 0;
            for (i, item) in items.iter().enumerate() {
                let valid =
                    match verify_bip340_batch(core::slice::from_ref(item), workspace, algorithm) {
                        Ok(valid) => valid,
                        Err(Error::PublicKey(_) | Error::Signature(_)) => false,
                        Err(error) => return Err(error),
                    };
                verdicts[i] = valid;
                invalid += usize::from(!valid);
            }
            Ok(BatchReport {
                aggregate_accepted: false,
                aggregate_attempts: 1,
                individual_checks: items.len(),
                invalid,
            })
        }
        Err(error) => Err(error),
    }
}

/// Verify the whole batch, then check every record individually if it fails or
/// contains a malformed key/signature. There is no sampling or early exit after
/// finding a bad record. Worst case is one aggregate plus N single checks.
/// On Err, callers must disregard the output buffer.
pub fn verify_bip340_batch_with_fallback(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    verdicts: &mut [bool],
) -> Result<BatchReport, Error> {
    if verdicts.len() < items.len() {
        return Err(Error::Workspace);
    }
    let aggregate = verify_bip340_batch(items, workspace, algorithm);
    identify_after_aggregate(items, workspace, algorithm, verdicts, aggregate)
}

/// Fresh caller-CSPRNG aggregate policy with the same bounded complete fallback.
pub fn verify_bip340_batch_randomized_with_fallback<R: CryptoRng + RngCore>(
    items: &[Item<'_>],
    workspace: &mut Workspace<'_>,
    algorithm: Algorithm,
    rng: &mut R,
    verdicts: &mut [bool],
) -> Result<BatchReport, Error> {
    if verdicts.len() < items.len() {
        return Err(Error::Workspace);
    }
    let aggregate = verify_bip340_batch_randomized(items, workspace, algorithm, rng);
    identify_after_aggregate(items, workspace, algorithm, verdicts, aggregate)
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod challenge_tests;
#[cfg(test)]
mod ecdsa_tests;
#[cfg(test)]
mod tests;
