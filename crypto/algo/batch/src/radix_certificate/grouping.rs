//! Per-call repeated-public-key controls. Every original input is parsed before
//! grouping. Original scalars, digit columns, transcript and proof bytes remain
//! fixed; only identical validated public bases are combined for execution.

use super::{
    Error, MAX_COLUMNS, Params, RadixWorkspace, bounded_coefficient, challenges, decode_columns,
    digit, encode_columns, prepare, proof_seed, prove_column, reconstruction_is_identity,
    relation_is_identity,
};
use crate::{Scalar, msm, schnorr_hints, simd_msm};
use k256::elliptic_curve::{PrimeField, group::prime::PrimeCurveAffine};
use msm::{EncodedScalar, Term, Window};
use simd_msm::PublicSimdPoint;

struct Groups {
    representative: [u16; crate::MAX_BATCH],
    items: usize,
    unique: usize,
    largest: usize,
}

fn ceiling_log2(value: usize) -> usize {
    (usize::BITS - (value - 1).leading_zeros()) as usize
}

// A public hash only chooses a probe location. Full canonical x bytes determine
// equality. Adversarial collisions increase bounded work, never merge keys.
fn key_hash(key: &[u8]) -> usize {
    let word = |start| u64::from_le_bytes(key[start..start + 8].try_into().unwrap());
    let mut hash =
        word(0) ^ word(8).rotate_left(13) ^ word(16).rotate_left(29) ^ word(24).rotate_left(47);
    hash ^= hash >> 30;
    hash = hash.wrapping_mul(0xbf58476d1ce4e5b9);
    hash ^= hash >> 27;
    hash = hash.wrapping_mul(0x94d049bb133111eb);
    (hash ^ (hash >> 31)) as usize
}

fn table_word(scratch: &[EncodedScalar], index: usize) -> u32 {
    let mut bytes = [0; 4];
    for (offset, byte) in bytes.iter_mut().enumerate() {
        let position = 4 * index + offset;
        *byte = scratch[position / msm::ENCODING_BYTES][position % msm::ENCODING_BYTES];
    }
    u32::from_le_bytes(bytes)
}

fn store_word(scratch: &mut [EncodedScalar], index: usize, value: u32) {
    for (offset, byte) in value.to_le_bytes().into_iter().enumerate() {
        let position = 4 * index + offset;
        scratch[position / msm::ENCODING_BYTES][position % msm::ENCODING_BYTES] = byte;
    }
}

impl Groups {
    fn new(items: usize) -> Self {
        Self {
            representative: [0; crate::MAX_BATCH],
            items,
            unique: 0,
            largest: 1,
        }
    }

    fn build(
        &mut self,
        items: &[schnorr_hints::HintedItem<'_>],
        scratch: &mut [EncodedScalar],
    ) -> Result<(), Error> {
        let slots = (2 * items.len()).next_power_of_two();
        if 4 * slots > scratch.len() * msm::ENCODING_BYTES {
            return Err(Error::Workspace);
        }
        for slot in 0..slots {
            store_word(scratch, slot, 0);
        }
        for (i, item) in items.iter().enumerate() {
            let mut slot = key_hash(item.item.public_key) & (slots - 1);
            loop {
                let entry = table_word(scratch, slot);
                if entry == 0 {
                    self.representative[i] = i as u16;
                    store_word(scratch, slot, (1 << 16) | (i as u32 + 1));
                    self.unique += 1;
                    break;
                }
                let original = (entry as u16 - 1) as usize;
                if items[original].item.public_key == item.item.public_key {
                    self.representative[i] = original as u16;
                    let count = (entry >> 16) as usize + 1;
                    self.largest = self.largest.max(count);
                    store_word(scratch, slot, (count as u32) << 16 | (entry & 65535));
                    break;
                }
                slot = (slot + 1) & (slots - 1);
            }
        }
        Ok(())
    }

    fn distinct(&self) -> bool {
        self.unique == self.items
    }

    fn worthwhile_for_prover(&self, params: Params, window: Window) -> bool {
        let original = 2 * self.items + 1;
        let grouped = self.items + self.unique + 1;
        let bits = usize::from(params.digit_bits());
        let window = usize::from(window.bits());
        let width = bits + ceiling_log2(self.largest);
        grouped * (width + 2).div_ceil(window) < original * (bits + 2).div_ceil(window)
    }

    // P positions alone are grouped. R, G and proof terms retain their exact
    // bases even if an unrelated base happens to equal a repeated public key.
    fn fold(
        &self,
        terms: &mut [Term],
        bound: usize,
        mut bits: usize,
    ) -> Result<(usize, usize), Error> {
        for i in 0..self.items {
            let representative = usize::from(self.representative[i]);
            if representative != i {
                let original = 2 * i + 1;
                let target = 2 * representative + 1;
                let (sum, width) =
                    add_integer(&terms[target].scalar, &terms[original].scalar, bound)?;
                terms[target].scalar = sum;
                terms[original] = Term::ZERO;
                bits = bits.max(width);
            }
        }
        let mut used = 0;
        for i in 0..terms.len() {
            if !bool::from(terms[i].scalar.is_zero()) && !bool::from(terms[i].point.is_identity()) {
                terms[used] = terms[i];
                used += 1;
            }
        }
        Ok((used, bits))
    }
}

fn integer_bits(bytes: &[u8; 32]) -> usize {
    bytes
        .iter()
        .position(|byte| *byte != 0)
        .map(|i| (32 - i) * 8 - bytes[i].leading_zeros() as usize)
        .unwrap_or(0)
}

// Exact positive integer addition, never a field-residue sum. A checked field
// conversion occurs only after carry and caller-proven width checks succeed.
fn add_integer(left: &Scalar, right: &Scalar, bound: usize) -> Result<(Scalar, usize), Error> {
    let left = left.to_bytes();
    let right = right.to_bytes();
    let mut bytes = [0; 32];
    let mut carry = 0u64;
    for i in (0..8).rev() {
        let offset = 4 * i;
        let a = u32::from_be_bytes(left[offset..offset + 4].try_into().unwrap());
        let b = u32::from_be_bytes(right[offset..offset + 4].try_into().unwrap());
        let sum = u64::from(a) + u64::from(b) + carry;
        bytes[offset..offset + 4].copy_from_slice(&(sum as u32).to_be_bytes());
        carry = sum >> 32;
    }
    let bits = integer_bits(&bytes);
    if carry != 0 || bits > bound {
        return Err(Error::Arithmetic);
    }
    let scalar =
        Option::<Scalar>::from(Scalar::from_repr(bytes.into())).ok_or(Error::Arithmetic)?;
    Ok((scalar, bits))
}

fn packed_digits(scalar: &Scalar, params: Params, first: usize, width: usize) -> Scalar {
    let bytes = scalar.to_bytes().into();
    let mut limbs = [0u64; 4];
    for lane in 0..(params.columns() - first).min(4) {
        let value = u64::from(digit(&bytes, first + lane, params));
        let offset = lane * width;
        let word = offset / 64;
        let shift = offset % 64;
        limbs[word] |= value << shift;
        if shift > 32 {
            limbs[word + 1] |= value >> (64 - shift);
        }
    }
    let mut encoded = [0; 32];
    for (bytes, limb) in encoded.rchunks_exact_mut(8).zip(limbs) {
        bytes.copy_from_slice(&limb.to_be_bytes());
    }
    // width<=32+ceil(log2(496))=41 and four lanes need at most 164 bits.
    Option::<Scalar>::from(Scalar::from_repr(encoded.into())).unwrap()
}

/// Experimental repeated-public-key producer control. It preserves the exact
/// ordinary proof bytes, derives every original digit before combining equal
/// P bases, and uses the same scratch capacities as `prove`. No state survives
/// the call; all hints are freshly checked even for repeated public keys.
pub fn prove_grouped(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    proof: &mut [u8],
    workspace: &mut RadixWorkspace<'_>,
    window: Window,
) -> Result<(), Error> {
    if proof.len() != params.proof_bytes() {
        return Err(Error::ProofLength);
    }
    let columns = produce_columns_grouped(items, params, workspace, window)?;
    encode_columns(&columns, params, proof);
    Ok(())
}

// Keep fresh input checks and column construction shared by both ordinary and
// checkpoint-producing entry points. The returned points are computed in this
// call, never an externally supplied or retained point cache.
pub(super) fn produce_columns_grouped(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    workspace: &mut RadixWorkspace<'_>,
    window: Window,
) -> Result<[PublicSimdPoint; MAX_COLUMNS], Error> {
    prepare(items, params, workspace, window)?;
    let count = 2 * items.len() + 1;
    if workspace.msm.encodings.len() < 4 * count
        || workspace.msm.affine.len() < 4 * count
        || workspace.msm.buckets.len() < 4 * (1 << (window.bits() - 1))
    {
        return Err(Error::Workspace);
    }
    let mut groups = Groups::new(items.len());
    groups.build(items, workspace.msm.encodings)?;
    let mut columns = [PublicSimdPoint::IDENTITY; MAX_COLUMNS];
    let width = usize::from(params.digit_bits()) + ceiling_log2(groups.largest);
    let fold_columns = groups.worthwhile_for_prover(params, window);
    for first in (0..params.columns()).step_by(4) {
        let lanes = (params.columns() - first).min(4);
        let points = if !fold_columns {
            if lanes == 1 {
                columns[first] = prove_column(
                    &workspace.terms[..count],
                    params,
                    first,
                    workspace.checks,
                    &mut workspace.msm,
                    window,
                )?;
                continue;
            }
            simd_msm::weighted_msm_radix4_vartime(
                &workspace.terms[..count],
                &mut workspace.msm,
                window,
                usize::from(params.digit_bits()),
                first,
                lanes,
            )
        } else {
            // Pack already-derived original digits into four wider integer
            // fields. Group sums cannot carry between fields: q*(2^b-1)<2^B.
            for (original, packed) in workspace.terms[..count]
                .iter()
                .zip(workspace.checks.iter_mut())
            {
                *packed = Term {
                    point: original.point,
                    scalar: packed_digits(&original.scalar, params, first, width),
                };
            }
            let (used, _) = groups.fold(&mut workspace.checks[..count], lanes * width, 0)?;
            if lanes == 1 {
                let live = usize::from(params.digit_bits())
                    .min(256 - first * usize::from(params.digit_bits()));
                columns[first] = simd_msm::weighted_msm_bounded_vartime(
                    &workspace.checks[..used],
                    &mut workspace.msm,
                    window,
                    live + ceiling_log2(groups.largest),
                )
                .map_err(Error::Msm)?;
                continue;
            }
            simd_msm::weighted_msm_radix4_vartime(
                &workspace.checks[..used],
                &mut workspace.msm,
                window,
                width,
                0,
                lanes,
            )
        }
        .map_err(Error::Msm)?;
        columns[first..first + lanes].copy_from_slice(&points[..lanes]);
    }
    Ok(columns)
}

fn folded_relation(
    params: Params,
    terms: &[Term],
    transcript: &[u8; 32],
    proof: &[u8],
    groups: &Groups,
    checks: &mut [Term],
    scratch: &mut simd_msm::Workspace<'_>,
    window: Window,
) -> Result<bool, Error> {
    // The seed always commits the ORIGINAL term count/order, never a grouping.
    let coefficients = challenges(params, &proof_seed(params, terms.len(), transcript, proof));
    for (original, short) in terms.iter().zip(checks.iter_mut()) {
        *short = Term {
            point: original.point,
            scalar: bounded_coefficient(&original.scalar, params, &coefficients)?,
        };
    }
    for (column, coefficient) in checks[terms.len()..terms.len() + params.columns()]
        .iter_mut()
        .zip(coefficients)
    {
        column.point = -column.point;
        column.scalar = coefficient.scalar;
    }
    // Each original c<2^S. A group of q sums to <q*2^S<=2^(S+ceil(log2 q)).
    // S<=195, q<=496, so the expanded exact sum has at most 204 bits and is<n.
    let bound = params.coefficient_bits() + ceiling_log2(groups.largest);
    let (used, bits) = groups.fold(
        &mut checks[..terms.len() + params.columns()],
        bound,
        params.coefficient_bits(),
    )?;
    simd_msm::weighted_msm_bounded_vartime(&checks[..used], scratch, window, bits)
        .map(|point| point.is_identity())
        .map_err(Error::Msm)
}

// The caller has already freshly prepared every original term, decoded all
// proof columns into checks[terms.len()..] and checked reconstruction. This
// narrow parent-visible hook lets another reconstruction control share folding
// without exposing a persistent grouping object or a public unchecked API.
pub(super) fn relation_grouped(
    items: &[schnorr_hints::HintedItem<'_>],
    params: Params,
    terms: &[Term],
    transcript: &[u8; 32],
    proof: &[u8],
    checks: &mut [Term],
    scratch: &mut simd_msm::Workspace<'_>,
    window: Window,
) -> Result<bool, Error> {
    let mut groups = Groups::new(items.len());
    groups.build(items, scratch.encodings)?;
    if groups.distinct() {
        relation_is_identity(params, terms, transcript, proof, checks, scratch, window)
    } else {
        folded_relation(
            params, terms, transcript, proof, &groups, checks, scratch, window,
        )
    }
}

/// Experimental repeated-public-key verifier control. Every original record,
/// standard challenge and full-field batch weight is freshly prepared. Both
/// ordinary proof checks remain mandatory. Equal P bases are folded only after
/// their individual bounded relation coefficients have been derived.
pub fn verify_grouped(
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
    relation_grouped(
        items,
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
