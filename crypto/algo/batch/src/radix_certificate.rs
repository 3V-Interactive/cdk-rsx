//! Experimental, query-produced radix-column certificates for the unchanged
//! BIP340 batch equation. Acceptance requires independent reconstruction and
//! randomized-relation checks. This Fiat--Shamir adaptation is not an audited
//! signature protocol or an unconditional claim of `challenge_bits` security.
//!
//! Every call validates its original inputs and coordinate hints. The final
//! ordered batch determines the ordinary BIP340 challenges and full-field batch
//! weights. No query verdict, decoded-point cache or external randomness is used.
//! All arithmetic is variable-time and restricted to public data.

use crate::{AffinePoint, Coefficients, Scalar, msm, schnorr_hints, simd_msm};
use k256::PublicKey;
use k256::elliptic_curve::{PrimeField, group::prime::PrimeCurveAffine, sec1::ToEncodedPoint};
use k256::sha2::{Digest, Sha256};
use msm::{Term, Window};
use simd_msm::PublicSimdPoint;

const MAX_COLUMNS: usize = 32;
// This domain fixes curve, protocol version, base/scalar order, scalar digit
// order and canonical point encoding. Changing any contract needs a new domain.
const SEED_DOMAIN: &[u8] = b"newstack/BIP340/radix-certificate/secp256k1/v1/R-P-pairs-then-G/unsigned-LE-digits/XY-BE-identity-LSB";
const COLUMN_DOMAIN: &[u8] = b"newstack/BIP340/radix-certificate/secp256k1/v1/column-challenge";

/// Mathematical protocol parameters. MSM windows and prover scheduling are
/// execution choices and do not affect the transcript or certificate bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Params {
    digit_bits: u8,
    challenge_bits: u16,
}

impl Params {
    pub fn new(digit_bits: u8, challenge_bits: u16) -> Result<Self, Error> {
        if !matches!(digit_bits, 8 | 16 | 32) || !matches!(challenge_bits, 128 | 160) {
            return Err(Error::Parameters);
        }
        Ok(Self {
            digit_bits,
            challenge_bits,
        })
    }

    pub const fn digit_bits(self) -> u8 {
        self.digit_bits
    }
    pub const fn challenge_bits(self) -> u16 {
        self.challenge_bits
    }
    pub const fn columns(self) -> usize {
        256 / self.digit_bits as usize
    }
    pub const fn proof_bytes(self) -> usize {
        64 * self.columns() + self.columns().div_ceil(8)
    }

    /// Exact strict upper bound on c=sum(r_j*d_ij), before signed recoding's
    /// additional carry bit. All supported column counts are powers of two.
    pub const fn coefficient_bits(self) -> usize {
        self.challenge_bits as usize
            + self.digit_bits as usize
            + self.columns().trailing_zeros() as usize
    }

    /// The unchanged backend allows at most 1001 terms. Extra proof bases mean
    /// 484, 492 or 496 records for b=8,16,32, respectively; all support N100.
    pub const fn max_batch(self) -> usize {
        (msm::MAX_TERMS - 1 - self.columns()) / 2
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Parameters,
    BatchSize,
    Workspace,
    ProofLength,
    ProofPoint(usize),
    Input(schnorr_hints::Error),
    Arithmetic,
    Msm(msm::Error),
}

/// Caller-owned public scratch, with no allocations or saved validated points.
/// `terms` needs 2*N+1 entries; `checks` needs 2*N+1+params.columns(). MSM scratch
/// needs that many encodings/affines and 2^(window.bits()-1) buckets. The prover
/// also uses bounded stack storage for at most 32 projective column results.
pub struct RadixWorkspace<'a> {
    pub terms: &'a mut [Term],
    pub checks: &'a mut [Term],
    pub msm: simd_msm::Workspace<'a>,
}

fn prepare(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    workspace: &mut RadixWorkspace<'_>,
    window: Window,
) -> Result<[u8; 32], Error> {
    if items.is_empty() || items.len() > params.max_batch() {
        return Err(Error::BatchSize);
    }
    crate::validate_items(items.len(), items.iter().map(|item| item.item))
        .map_err(|error| Error::Input(schnorr_hints::Error::Input(error)))?;
    let count = 2 * items.len() + 1;
    if workspace.terms.len() < count
        || workspace.checks.len() < count + params.columns()
        || !workspace.msm.supports(
            count + params.columns(),
            simd_msm::Config { window, glv: false },
        )
    {
        return Err(Error::Workspace);
    }
    let transcript = crate::hash_transcript_items(items.len(), items.iter().map(|item| item.item));
    let challenge = crate::challenge_prefix();
    for (i, item) in items.iter().enumerate() {
        let (p, r) =
            schnorr_hints::points(*item, i, schnorr_hints::HintValidation::DirectField, true)
                .map_err(Error::Input)?;
        crate::store_prepared_item(item.item, i, p, r.unwrap(), workspace.terms, &challenge)
            .map_err(|error| Error::Input(schnorr_hints::Error::Input(error)))?;
    }
    // Exactly the qualified aggregate's weights, signs, order and generator
    // scalar. The scalar slots initially contain the standard s_i and e_i.
    let mut coefficients = Coefficients::new(&transcript);
    let mut generator = Scalar::ZERO;
    for i in 0..items.len() {
        let a = if i == 0 {
            Scalar::ONE
        } else {
            coefficients
                .next()
                .map_err(|error| Error::Input(schnorr_hints::Error::Input(error)))?
        };
        generator += a * workspace.terms[2 * i].scalar;
        workspace.terms[2 * i].scalar = -a;
        workspace.terms[2 * i + 1].scalar *= -a;
    }
    workspace.terms[count - 1] = Term {
        point: AffinePoint::GENERATOR,
        scalar: generator,
    };
    Ok(transcript)
}

fn digit(bytes: &[u8; 32], column: usize, params: Params) -> u32 {
    let width = params.digit_bits() as usize / 8;
    let end = 32 - column * width;
    let mut value = 0u32;
    for byte in &bytes[end - width..end] {
        value = (value << 8) | u32::from(*byte);
    }
    value
}

fn encode_affine(column: usize, point: &AffinePoint, params: Params, proof: &mut [u8]) {
    let start = column * 64;
    if bool::from(point.is_identity()) {
        // The output was zeroed before encoding. Identity slots have no second
        // representation: nonzero bytes are rejected by the verifier.
        proof[64 * params.columns() + column / 8] |= 1 << (column % 8);
    } else {
        let encoded = point.to_encoded_point(false);
        proof[start..start + 32].copy_from_slice(encoded.x().unwrap());
        proof[start + 32..start + 64].copy_from_slice(encoded.y().unwrap());
    }
}

fn normalize_and_encode<const N: usize>(
    columns: &[PublicSimdPoint; MAX_COLUMNS],
    params: Params,
    proof: &mut [u8],
) {
    let points: &[PublicSimdPoint; N] = columns[..N].try_into().unwrap();
    let affine = PublicSimdPoint::batch_to_affine(points);
    for (column, point) in affine.iter().enumerate() {
        encode_affine(column, point, params, proof);
    }
}

fn encode_columns(columns: &[PublicSimdPoint; MAX_COLUMNS], params: Params, proof: &mut [u8]) {
    proof.fill(0);
    match params.columns() {
        8 => normalize_and_encode::<8>(columns, params, proof),
        16 => normalize_and_encode::<16>(columns, params, proof),
        32 => normalize_and_encode::<32>(columns, params, proof),
        _ => unreachable!(),
    }
}

/// Compute the m extra post-filter small-scalar MSMs and encode their points.
/// This constructs a witness, not a validity verdict: an invalid batch can have
/// perfectly correct columns, which the independent reconstruction must reject.
/// Exact proof-buffer length is required; disregard its contents on `Err`.
pub fn prove(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    proof: &mut [u8],
    workspace: &mut RadixWorkspace<'_>,
    window: Window,
) -> Result<(), Error> {
    if proof.len() != params.proof_bytes() {
        return Err(Error::ProofLength);
    }
    prepare(items, params, workspace, window)?;
    let count = 2 * items.len() + 1;
    let mut columns = [PublicSimdPoint::IDENTITY; MAX_COLUMNS];
    for (column, result) in columns[..params.columns()].iter_mut().enumerate() {
        for (original, short) in workspace.terms[..count]
            .iter()
            .zip(workspace.checks.iter_mut())
        {
            *short = Term {
                point: original.point,
                scalar: Scalar::from(u64::from(digit(
                    &original.scalar.to_bytes().into(),
                    column,
                    params,
                ))),
            };
        }
        *result = simd_msm::weighted_msm_bounded_vartime(
            &workspace.checks[..count],
            &mut workspace.msm,
            window,
            usize::from(params.digit_bits()),
        )
        .map_err(Error::Msm)?;
    }
    encode_columns(&columns, params, proof);
    Ok(())
}

/// Alternative prover with one independent column per SIMD lane. It produces
/// exactly the same certificate as `prove`. In addition to normal workspace,
/// supply at least 4*(2*N+1) MSM encodings/affines and four times the buckets.
/// This larger scratch and scheduling are excluded from protocol parameters.
pub fn prove_four_columns(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    proof: &mut [u8],
    workspace: &mut RadixWorkspace<'_>,
    window: Window,
) -> Result<(), Error> {
    if proof.len() != params.proof_bytes() {
        return Err(Error::ProofLength);
    }
    prepare(items, params, workspace, window)?;
    let count = 2 * items.len() + 1;
    if workspace.msm.encodings.len() < 4 * count
        || workspace.msm.affine.len() < 4 * count
        || workspace.msm.buckets.len() < 4 * (1 << (window.bits() - 1))
    {
        return Err(Error::Workspace);
    }
    let mut columns = [PublicSimdPoint::IDENTITY; MAX_COLUMNS];
    for first in (0..params.columns()).step_by(4) {
        let points = simd_msm::weighted_msm_radix4_vartime(
            &workspace.terms[..count],
            &mut workspace.msm,
            window,
            usize::from(params.digit_bits()),
            first,
            4,
        )
        .map_err(Error::Msm)?;
        columns[first..first + 4].copy_from_slice(&points);
    }
    encode_columns(&columns, params, proof);
    Ok(())
}

/// Stream four independent column lanes with one broadcast base per update.
/// The certificate is identical to both other provers. In addition to normal
/// workspace, supply four times the buckets and enough encoding slots for
/// `ceil(4*(2*N+1)*ceil((digit_bits+2)/window_bits)/ENCODING_BYTES)`. Normal
/// workspace already covers that packed encoding bound for W5, W6 and W7;
/// affine scratch retains the normal 2*N+1+columns capacity requirement.
pub fn prove_four_columns_streamed(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    proof: &mut [u8],
    workspace: &mut RadixWorkspace<'_>,
    window: Window,
) -> Result<(), Error> {
    if proof.len() != params.proof_bytes() {
        return Err(Error::ProofLength);
    }
    prepare(items, params, workspace, window)?;
    let count = 2 * items.len() + 1;
    let groups = (usize::from(params.digit_bits()) + 2).div_ceil(usize::from(window.bits()));
    let encoded_slots = (4 * count * groups).div_ceil(msm::ENCODING_BYTES);
    if workspace.msm.encodings.len() < encoded_slots
        || workspace.msm.buckets.len() < 4 * (1 << (window.bits() - 1))
    {
        return Err(Error::Workspace);
    }
    let mut columns = [PublicSimdPoint::IDENTITY; MAX_COLUMNS];
    for first in (0..params.columns()).step_by(4) {
        let points = simd_msm::weighted_msm_radix4_streamed_vartime(
            &workspace.terms[..count],
            &mut workspace.msm,
            window,
            usize::from(params.digit_bits()),
            first,
            4,
        )
        .map_err(Error::Msm)?;
        columns[first..first + 4].copy_from_slice(&points);
    }
    encode_columns(&columns, params, proof);
    Ok(())
}

fn decode_columns(params: Params, proof: &[u8], columns: &mut [Term]) -> Result<(), Error> {
    if proof.len() != params.proof_bytes() {
        return Err(Error::ProofLength);
    }
    let bitmap = &proof[64 * params.columns()..];
    if params.columns() % 8 != 0 && bitmap[bitmap.len() - 1] >> (params.columns() % 8) != 0 {
        return Err(Error::ProofPoint(params.columns()));
    }
    for (column, term) in columns[..params.columns()].iter_mut().enumerate() {
        let bytes = &proof[column * 64..(column + 1) * 64];
        let identity = bitmap[column / 8] & (1 << (column % 8)) != 0;
        let point = if identity {
            if bytes.iter().any(|byte| *byte != 0) {
                return Err(Error::ProofPoint(column));
            }
            AffinePoint::IDENTITY
        } else {
            // The established checked uncompressed decoder enforces canonical
            // coordinates and the curve equation, allowing either Y parity.
            let mut encoded = [0; 65];
            encoded[0] = 4;
            encoded[1..].copy_from_slice(bytes);
            *PublicKey::from_sec1_bytes(&encoded)
                .map_err(|_| Error::ProofPoint(column))?
                .as_affine()
        };
        *term = Term {
            point,
            scalar: Scalar::ZERO,
        };
    }
    Ok(())
}

fn reconstruction_is_identity(params: Params, columns: &[Term]) -> bool {
    let mut result =
        k256::PublicMsmPoint::IDENTITY.add_affine(&columns[params.columns() - 1].point, false);
    for column in (0..params.columns() - 1).rev() {
        for _ in 0..params.digit_bits() {
            result = result.double();
        }
        result = result.add_affine(&columns[column].point, false);
    }
    result.is_identity()
}

fn proof_seed(params: Params, term_count: usize, transcript: &[u8; 32], proof: &[u8]) -> [u8; 32] {
    crate::tagged(SEED_DOMAIN)
        .chain_update([params.digit_bits()])
        .chain_update(params.challenge_bits().to_le_bytes())
        .chain_update((params.columns() as u32).to_le_bytes())
        .chain_update((term_count as u32).to_le_bytes())
        .chain_update(transcript)
        .chain_update(proof)
        .finalize()
        .into()
}

#[derive(Clone, Copy)]
struct Challenge {
    scalar: Scalar,
    limbs: [u32; 5],
}
impl Challenge {
    const ZERO: Self = Self {
        scalar: Scalar::ZERO,
        limbs: [0; 5],
    };
}

fn challenges(params: Params, seed: &[u8; 32]) -> [Challenge; MAX_COLUMNS] {
    let mut result = [Challenge::ZERO; MAX_COLUMNS];
    // Domain-separated indexed hashes give distinct challenges; using one
    // repeated coefficient or powers of one coefficient changes soundness.
    let prefix: Sha256 = crate::tagged(COLUMN_DOMAIN).chain_update(seed);
    let width = usize::from(params.challenge_bits()) / 8;
    for (column, challenge) in result[..params.columns()].iter_mut().enumerate() {
        let digest = prefix
            .clone()
            .chain_update((column as u32).to_le_bytes())
            .finalize();
        let mut bytes = [0; 32];
        bytes[32 - width..].copy_from_slice(&digest[..width]);
        // t<=160<n, so no rejection, reduction or biased field sampling occurs.
        challenge.scalar = Option::<Scalar>::from(Scalar::from_repr(bytes.into())).unwrap();
        for (limb, word) in challenge.limbs.iter_mut().zip(bytes.rchunks_exact(4)) {
            *limb = u32::from_be_bytes(word.try_into().unwrap());
        }
    }
    result
}

fn bounded_coefficient(
    scalar: &Scalar,
    params: Params,
    challenges: &[Challenge; MAX_COLUMNS],
) -> Result<Scalar, Error> {
    let bytes: [u8; 32] = scalar.to_bytes().into();
    let mut sum = [0u32; 8];
    for (column, challenge) in challenges[..params.columns()].iter().enumerate() {
        let d = u64::from(digit(&bytes, column, params));
        let mut carry = 0u64;
        for (i, r) in challenge.limbs.iter().enumerate() {
            // (2^32-1)^2 + (2^32-1) + carry <= 2^64-1.
            let product = u64::from(*r) * d + u64::from(sum[i]) + carry;
            sum[i] = product as u32;
            carry = product >> 32;
        }
        for limb in &mut sum[5..] {
            let value = u64::from(*limb) + carry;
            *limb = value as u32;
            carry = value >> 32;
        }
        if carry != 0 {
            return Err(Error::Arithmetic);
        }
    }
    let bits = params.coefficient_bits();
    if sum[bits / 32] >> (bits % 32) != 0 || sum[bits / 32 + 1..].iter().any(|v| *v != 0) {
        return Err(Error::Arithmetic);
    }
    let mut encoded = [0u8; 32];
    for (word, limb) in encoded.rchunks_exact_mut(4).zip(sum) {
        word.copy_from_slice(&limb.to_be_bytes());
    }
    // The proven <=195-bit integer fits below n. Checked conversion prevents
    // any accidental field reduction or truncation from hiding an overflow.
    Option::<Scalar>::from(Scalar::from_repr(encoded.into())).ok_or(Error::Arithmetic)
}

fn relation_is_identity(
    params: Params,
    terms: &[Term],
    transcript: &[u8; 32],
    proof: &[u8],
    checks: &mut [Term],
    scratch: &mut simd_msm::Workspace<'_>,
    window: Window,
) -> Result<bool, Error> {
    let challenges = challenges(params, &proof_seed(params, terms.len(), transcript, proof));
    for (original, short) in terms.iter().zip(checks.iter_mut()) {
        *short = Term {
            point: original.point,
            scalar: bounded_coefficient(&original.scalar, params, &challenges)?,
        };
    }
    for (column, challenge) in checks[terms.len()..terms.len() + params.columns()]
        .iter_mut()
        .zip(challenges)
    {
        // Keep r_j short. Encoding a negative scalar as n-r_j would restore
        // full-field work and violate the checked bounded-scalar schedule.
        column.point = -column.point;
        column.scalar = challenge.scalar;
    }
    simd_msm::weighted_msm_bounded_vartime(
        &checks[..terms.len() + params.columns()],
        scratch,
        window,
        params.coefficient_bits(),
    )
    .map(|point| point.is_identity())
    .map_err(Error::Msm)
}

/// Independently verify the complete final BIP340 statement and untrusted
/// certificate. A successful randomized relation never substitutes for Horner
/// reconstruction. No failed or malformed certificate authorizes acceptance.
pub fn verify(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    proof: &[u8],
    workspace: &mut RadixWorkspace<'_>,
    window: Window,
) -> Result<bool, Error> {
    if proof.len() != params.proof_bytes() {
        return Err(Error::ProofLength);
    }
    let transcript = prepare(items, params, workspace, window)?;
    let count = 2 * items.len() + 1;
    decode_columns(params, proof, &mut workspace.checks[count..])?;
    if !reconstruction_is_identity(params, &workspace.checks[count..]) {
        return Ok(false);
    }
    relation_is_identity(
        params,
        &workspace.terms[..count],
        &transcript,
        proof,
        workspace.checks,
        &mut workspace.msm,
        window,
    )
}

#[cfg(test)]
mod tests;
