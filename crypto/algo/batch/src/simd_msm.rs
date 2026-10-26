//! Public-input four-lane SIMD128 Pippenger experiment. It uses the exact
//! standard BIP340 transcript and full-field weights. Four distinct occupied
//! bucket updates share point/field operations; public collisions flush the
//! pending group. Bucket sums use four interleaved exact digit-weight streams.
//! Native execution is a checked four-lane model, not a Wasm performance result.

use crate::{AffinePoint, Coefficients, Error, Item, Scalar, msm, schnorr_hints};
use k256::PublicSimdPoint4;
pub use k256::{PublicField4, PublicSimdAffine, PublicSimdPoint};
use msm::{EncodedScalar, Term, Window};

/// Explicit experimental MSM configuration, separate from scalar defaults.
#[derive(Clone, Copy)]
pub struct Config {
    pub window: Window,
    pub glv: bool,
}
impl Config {
    pub const fn encodings(self, terms: usize) -> usize {
        if self.glv {
            terms.saturating_mul(2)
        } else {
            terms
        }
    }
    pub const fn buckets(self) -> usize {
        1 << (self.window.bits() - 1)
    }
}

/// All temporary storage is supplied by the caller. Affine conversions and GLV
/// images are refreshed inside each call; no prior-call point table is used.
pub struct Workspace<'a> {
    pub encodings: &'a mut [EncodedScalar],
    pub affine: &'a mut [PublicSimdAffine],
    pub buckets: &'a mut [PublicSimdPoint],
}
impl Workspace<'_> {
    pub fn supports(&self, terms: usize, config: Config) -> bool {
        terms <= msm::MAX_TERMS
            && self.encodings.len() >= config.encodings(terms)
            && self.affine.len() >= config.encodings(terms)
            && self.buckets.len() >= config.buckets()
    }
}

/// Complete standard signature preparation plus SIMD scratch.
pub struct BatchWorkspace<'a> {
    pub terms: &'a mut [Term],
    pub msm: Workspace<'a>,
}

/// Diagnostic scheduling counts. Every group still performs exact arithmetic;
/// these are not timing, IC gas, logical-signature or page measurements.
#[derive(Clone, Copy, Default, Debug)]
pub struct Stats {
    pub prepared_affines: usize,
    pub groups: usize,
    pub first_assignments: usize,
    pub vector_mixed_calls: usize,
    pub mixed_lanes: usize,
    pub collision_flushes: usize,
    pub bucket_blocks: usize,
}

fn prepare_terms(terms: &[Term], scratch: &mut Workspace<'_>, config: Config) {
    for first in (0..terms.len()).step_by(4) {
        let points = core::array::from_fn(|lane| {
            terms
                .get(first + lane)
                .map(|term| PublicSimdAffine::from_affine(&term.point))
                .unwrap_or(PublicSimdAffine::IDENTITY)
        });
        let images = if config.glv {
            PublicSimdAffine::endomorphism4(&points)
        } else {
            [PublicSimdAffine::IDENTITY; 4]
        };
        for lane in 0..4 {
            let i = first + lane;
            let Some(term) = terms.get(i) else {
                break;
            };
            if config.glv {
                scratch.affine[2 * i] = points[lane];
                scratch.affine[2 * i + 1] = images[lane];
                for (j, (magnitude, negative)) in k256::public_msm_split_scalar(&term.scalar)
                    .into_iter()
                    .enumerate()
                {
                    let bytes = &mut scratch.encodings[2 * i + j];
                    bytes[0] = 0;
                    bytes[1..].copy_from_slice(&magnitude.to_bytes());
                    msm::recenter(bytes, usize::from(config.window.bits()), 129);
                    bytes[0] = u8::from(negative);
                }
            } else {
                scratch.affine[i] = points[lane];
                let bytes = &mut scratch.encodings[i];
                bytes[0] = 0;
                bytes[1..].copy_from_slice(&term.scalar.to_bytes());
                msm::recenter(bytes, usize::from(config.window.bits()), 257);
            }
        }
    }
}

fn flush(
    scratch: &mut Workspace<'_>,
    indices: &[usize; 4],
    inputs: &[PublicSimdAffine; 4],
    negative: u8,
    count: usize,
    stats: &mut Stats,
) {
    if count == 0 {
        return;
    }
    let before = core::array::from_fn(|lane| {
        if lane < count {
            scratch.buckets[indices[lane]]
        } else {
            PublicSimdPoint::IDENTITY
        }
    });
    let after = PublicSimdPoint4::from_points(&before)
        .add_affine(inputs, negative)
        .to_points();
    for lane in 0..count {
        scratch.buckets[indices[lane]] = after[lane];
    }
    stats.vector_mixed_calls += 1;
    stats.mixed_lanes += count;
}

/// Compute an exact public MSM. No coefficients, hashes, decoding, sampling or
/// signature semantics are introduced here; callers supply all typed terms.
pub fn weighted_msm_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    config: Config,
) -> Result<PublicSimdPoint, msm::Error> {
    weighted_msm_with_stats_vartime(terms, scratch, config).map(|(point, _)| point)
}

pub fn weighted_msm_with_stats_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    config: Config,
) -> Result<(PublicSimdPoint, Stats), msm::Error> {
    if !scratch.supports(terms.len(), config) {
        return Err(msm::Error::Capacity);
    }
    prepare_terms(terms, scratch, config);
    let used = config.encodings(terms.len());
    let width = usize::from(config.window.bits());
    let bits = if config.glv { 129usize } else { 257usize };
    let mut result = PublicSimdPoint4::identity();
    let mut stats = Stats {
        prepared_affines: used,
        ..Stats::default()
    };
    for group in (0..bits.div_ceil(width)).rev() {
        stats.groups += 1;
        for _ in 0..width {
            result = result.double();
        }
        let mut occupied = [0u64; 2];
        let mut highest = 0;
        let mut indices = [0; 4];
        let mut inputs = [PublicSimdAffine::IDENTITY; 4];
        let mut negatives = 0u8;
        let mut pending = 0;
        for i in 0..used {
            let bytes = &scratch.encodings[i];
            let encoded = msm::digit(bytes, group * width, width);
            let digit_negative = encoded & (1 << (width - 1)) != 0;
            let magnitude = if digit_negative {
                (1 << width) - encoded
            } else {
                encoded
            };
            if magnitude == 0 {
                continue;
            }
            let index = magnitude - 1;
            let negative = digit_negative ^ (config.glv && bytes[0] != 0);
            let bit = 1u64 << (index % 64);
            if occupied[index / 64] & bit == 0 {
                scratch.buckets[index] = PublicSimdPoint::from_affine(&scratch.affine[i], negative);
                occupied[index / 64] |= bit;
                highest = highest.max(magnitude);
                stats.first_assignments += 1;
                continue;
            }
            if indices[..pending].contains(&index) {
                flush(scratch, &indices, &inputs, negatives, pending, &mut stats);
                pending = 0;
                inputs = [PublicSimdAffine::IDENTITY; 4];
                negatives = 0;
                stats.collision_flushes += 1;
            }
            indices[pending] = index;
            inputs[pending] = scratch.affine[i];
            negatives |= u8::from(negative) << pending;
            pending += 1;
            if pending == 4 {
                flush(scratch, &indices, &inputs, negatives, pending, &mut stats);
                pending = 0;
                inputs = [PublicSimdAffine::IDENTITY; 4];
                negatives = 0;
            }
        }
        flush(scratch, &indices, &inputs, negatives, pending, &mut stats);
        let mut running = PublicSimdPoint4::identity();
        let mut sums = PublicSimdPoint4::identity();
        for block in (0..highest.div_ceil(4)).rev() {
            let points = core::array::from_fn(|lane| {
                let index = block * 4 + lane;
                if index < config.buckets() && occupied[index / 64] & (1 << (index % 64)) != 0 {
                    scratch.buckets[index]
                } else {
                    PublicSimdPoint::IDENTITY
                }
            });
            running = running.add(&PublicSimdPoint4::from_points(&points));
            sums = sums.add(&running);
            stats.bucket_blocks += 1;
        }
        let point = PublicSimdPoint4::weighted_bucket_sum(&sums, &running);
        result = result.add(&PublicSimdPoint4::from_points(&[
            point,
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
            PublicSimdPoint::IDENTITY,
        ]));
    }
    Ok((result.to_points()[0], stats))
}

fn aggregate(
    workspace: &mut BatchWorkspace<'_>,
    count: usize,
    seed: &[u8; 32],
    config: Config,
) -> Result<bool, Error> {
    // Same complete-transcript, a1=1, full-field rejection sampling as the
    // qualified scalar batch. Only its typed MSM backend changes.
    let mut coefficients = Coefficients::new(seed);
    let mut generator = Scalar::ZERO;
    for i in 0..count {
        let a = if i == 0 {
            Scalar::ONE
        } else {
            coefficients.next()?
        };
        generator += a * workspace.terms[2 * i].scalar;
        workspace.terms[2 * i].scalar = -a;
        workspace.terms[2 * i + 1].scalar *= -a;
    }
    workspace.terms[2 * count] = Term {
        point: AffinePoint::GENERATOR,
        scalar: generator,
    };
    weighted_msm_vartime(
        &workspace.terms[..2 * count + 1],
        &mut workspace.msm,
        config,
    )
    .map(|point| point.is_identity())
    .map_err(|_| Error::Workspace)
}

pub fn verify_bip340_batch(
    items: &[Item<'_>],
    workspace: &mut BatchWorkspace<'_>,
    config: Config,
) -> Result<bool, Error> {
    crate::validate_items(items.len(), items.iter().copied())?;
    let count = 2 * items.len() + 1;
    if workspace.terms.len() < count || !workspace.msm.supports(count, config) {
        return Err(Error::Workspace);
    }
    let transcript = crate::hash_transcript_items(items.len(), items.iter().copied());
    for (i, item) in items.iter().enumerate() {
        let p = crate::lift_x(item.public_key.try_into().unwrap()).ok_or(Error::PublicKey(i))?;
        let r =
            crate::lift_x(item.signature[..32].try_into().unwrap()).ok_or(Error::Signature(i))?;
        crate::store_prepared_item(*item, i, p, r, workspace.terms)?;
    }
    aggregate(workspace, items.len(), &transcript, config)
}

pub fn verify_hinted_batch(
    items: &[schnorr_hints::HintedItem<'_>],
    workspace: &mut BatchWorkspace<'_>,
    config: Config,
) -> Result<bool, schnorr_hints::Error> {
    crate::validate_items(items.len(), items.iter().map(|i| i.item))
        .map_err(schnorr_hints::Error::Input)?;
    let count = 2 * items.len() + 1;
    if workspace.terms.len() < count || !workspace.msm.supports(count, config) {
        return Err(schnorr_hints::Error::Input(Error::Workspace));
    }
    let transcript = crate::hash_transcript_items(items.len(), items.iter().map(|i| i.item));
    for (i, item) in items.iter().enumerate() {
        let (p, r) =
            schnorr_hints::points(*item, i, schnorr_hints::HintValidation::DirectField, true)?;
        crate::store_prepared_item(item.item, i, p, r.unwrap(), workspace.terms)
            .map_err(schnorr_hints::Error::Input)?;
    }
    aggregate(workspace, items.len(), &transcript, config).map_err(schnorr_hints::Error::Input)
}

#[cfg(test)]
mod tests;
