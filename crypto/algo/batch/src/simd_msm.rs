//! Public-input four-lane SIMD128 Pippenger experiment. It uses the exact
//! standard BIP340 transcript and full-field weights. Four distinct occupied
//! bucket updates share point/field operations; a bounded descriptor queue
//! defers public collisions. Bucket sums retain four exact digit-weight streams.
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
    pub sharded_top_groups: usize,
    pub affine_z1_calls: usize,
    pub affine_z1_lanes: usize,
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
                for (j, (magnitude, negative)) in crate::public_scalar::split(&term.scalar)
                    .into_iter()
                    .enumerate()
                {
                    let bytes = &mut scratch.encodings[2 * i + j];
                    bytes[0] = 0;
                    bytes[1..17].fill(0);
                    bytes[17..].copy_from_slice(&magnitude);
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
    inputs: &[usize; 4],
    negative: u8,
    count: usize,
    affine_z1: bool,
    stats: &mut Stats,
) {
    if count == 0 {
        return;
    }
    let before = PublicSimdPoint4::gather_indexed(scratch.buckets, indices, count);
    let after = if affine_z1 {
        stats.affine_z1_calls += 1;
        stats.affine_z1_lanes += count;
        before.add_affine_z1_indexed(scratch.affine, inputs, count, negative)
    } else {
        before.add_affine_indexed(scratch.affine, inputs, count, negative)
    };
    after.scatter_indexed(scratch.buckets, indices, count);
    stats.vector_mixed_calls += 1;
    stats.mixed_lanes += count;
}

/// Select at most four distinct bucket targets from sixteen public updates.
/// A descriptor packs the affine-slot index above bit7, the bucket index in
/// bits1..7 and its sign in bit0. MAX_TERMS*2 fits the remaining u32 bits.
/// Only descriptors are buffered; checked affine coordinates stay in scratch.
#[cfg(test)]
fn flush_deferred<const AFFINITY: bool>(
    scratch: &mut Workspace<'_>,
    queue: &mut [u32; 16],
    queued: &mut usize,
    affine: &mut [u64; 2],
    stats: &mut Stats,
) {
    let before = *queued;
    if before == 0 {
        return;
    }
    let eligible = |index: usize| {
        let known = affine[index / 64] & (1u64 << (index % 64)) != 0;
        #[cfg(test)]
        if known {
            let point = &scratch.buckets[index];
            assert!(point.is_identity() || point.is_affine_z1());
        }
        known
    };
    let preferred = AFFINITY && eligible((queue[0] as usize >> 1) & 127);
    let mut affine_z1 = preferred;
    let mut indices = [0; 4];
    let mut inputs = [0; 4];
    let mut negative = 0;
    let mut count = 0;
    // Prefer a uniform group of the queue-front target's eligibility hints.
    // Fill any short group in a second pass, preserving SIMD lane occupancy.
    // A hint is set only by first affine assignment and cleared by any update.
    // It never bypasses the checked unit-Z leaf, and later queued updates cannot
    // reuse a preceding update's hint. Rare later unit/identity values use the
    // generic formula instead of paying to inspect every bucket's field limbs.
    for pass in 0..if AFFINITY { 2 } else { 1 } {
        let mut cursor = 0;
        while cursor < *queued && count < 4 {
            let entry = queue[cursor];
            let index = (entry as usize >> 1) & 127;
            if indices[..count].contains(&index)
                || AFFINITY && pass == 0 && eligible(index) != preferred
            {
                cursor += 1;
                continue;
            }
            *queued -= 1;
            queue[cursor] = queue[*queued];
            indices[count] = index;
            inputs[count] = entry as usize >> 8;
            negative |= ((entry & 1) as u8) << count;
            count += 1;
            if pass != 0 {
                affine_z1 = false;
            }
        }
    }
    flush(
        scratch, &indices, &inputs, negative, count, affine_z1, stats,
    );
    if AFFINITY {
        for index in &indices[..count] {
            affine[*index / 64] &= !(1u64 << (*index % 64));
        }
    }
    stats.collision_flushes += usize::from(count < 4 && before > count);
}

/// Preserve the four digit-residue streams through the window recurrence.
/// Lane r contains 4*S_r-(4-r)*R_r, r=1..4. Their sum is the exact window
/// contribution, and a common Horner doubling commutes with the final sum.
/// Keeping the streams independent avoids a horizontal point reduction in
/// every window; no scalar, point, digit or transcript term is omitted.
fn weighted_bucket_streams(
    sums: &PublicSimdPoint4,
    running: &PublicSimdPoint4,
) -> PublicSimdPoint4 {
    let doubled = running.double();
    let tripled = doubled.add(running);
    let mut correction = PublicSimdPoint4::select(running, &doubled, 2);
    correction = PublicSimdPoint4::select(&correction, &tripled, 1);
    correction = PublicSimdPoint4::select(&correction, &PublicSimdPoint4::identity(), 8);
    sums.double().double().add(&correction.negate())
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
    // Compare public encoded-term density, including the GLV expansion and
    // generator term. Above eight inputs per bucket, first affine updates are
    // a small fraction of work. Select once so the dense kernel has no
    // coordinate classification or policy branch inside its loops.
    if config.encodings(terms.len()) <= 8 * config.buckets() {
        weighted_msm_bucket_chains::<true>(terms, scratch, config)
    } else {
        weighted_msm_bucket_chains::<false>(terms, scratch, config)
    }
}

// Each descriptor is (affine index << 1) | sign. 2002 GLV slots fit in
// u16 without using the sentinel; links always point to an earlier input.
const NO_LINK: u16 = u16::MAX;
const _: () = assert!(4 * msm::MAX_TERMS < u16::MAX as usize);

fn accumulate_chains<const AFFINITY: bool>(
    scratch: &mut Workspace<'_>,
    heads: &mut [u16; 128],
    links: &[u16; 2 * msm::MAX_TERMS],
    highest: usize,
    stats: &mut Stats,
) {
    if AFFINITY {
        // Before any update every occupied bucket is an affine first assignment.
        // Pop one update per distinct bucket, using the checked unit-Z leaf.
        let mut indices = [0; 4];
        let mut inputs = [0; 4];
        let mut negative = 0;
        let mut count = 0;
        for bucket in 0..highest {
            let entry = heads[bucket];
            if entry == NO_LINK {
                continue;
            }
            let input = usize::from(entry >> 1);
            heads[bucket] = links[input];
            indices[count] = bucket;
            inputs[count] = input;
            negative |= ((entry & 1) as u8) << count;
            count += 1;
            if count == 4 {
                flush(scratch, &indices, &inputs, negative, count, true, stats);
                count = 0;
                negative = 0;
            }
        }
        flush(scratch, &indices, &inputs, negative, count, true, stats);
    }

    let mut point = PublicSimdPoint4::identity();
    let mut buckets = [0; 4];
    let mut inputs = [0; 4];
    let mut active = 0u8;
    let mut next = 0;
    loop {
        let mut refill = 0u8;
        for lane in 0..4 {
            if active & (1 << lane) != 0 {
                continue;
            }
            while next < highest && heads[next] == NO_LINK {
                next += 1;
            }
            if next == highest {
                continue;
            }
            buckets[lane] = next;
            next += 1;
            active |= 1 << lane;
            refill |= 1 << lane;
        }
        if active == 0 {
            break;
        }
        if refill != 0 {
            let new = PublicSimdPoint4::gather_masked(scratch.buckets, &buckets, refill);
            point = if refill == 15 {
                new
            } else {
                PublicSimdPoint4::select(&point, &new, refill)
            };
        }
        let mut negative = 0u8;
        let mut finish = 0u8;
        for lane in 0..4 {
            if active & (1 << lane) == 0 {
                continue;
            }
            let bucket = buckets[lane];
            let entry = heads[bucket];
            let input = usize::from(entry >> 1);
            heads[bucket] = links[input];
            inputs[lane] = input;
            negative |= ((entry & 1) as u8) << lane;
            if heads[bucket] == NO_LINK {
                finish |= 1 << lane;
            }
        }
        point = point.add_affine_masked_indexed(scratch.affine, &inputs, active, negative);
        stats.vector_mixed_calls += 1;
        stats.mixed_lanes += active.count_ones() as usize;
        if finish != 0 {
            point.scatter_masked(scratch.buckets, &buckets, finish);
            active &= !finish;
            // Finished lanes are true identity padding before any reactivation.
            point = if finish == 15 {
                PublicSimdPoint4::identity()
            } else {
                PublicSimdPoint4::select(&point, &PublicSimdPoint4::identity(), finish)
            };
        }
    }
}

fn weighted_msm_bucket_chains<const AFFINITY: bool>(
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
    let groups = bits.div_ceil(width);
    // 4004 public stack bytes, initialized once. Each window's fresh heads can
    // reach only links written for that window; no prior-call data is reused.
    let mut links = [NO_LINK; 2 * msm::MAX_TERMS];
    let mut result = PublicSimdPoint4::identity();
    let mut stats = Stats {
        prepared_affines: used,
        ..Stats::default()
    };
    for group in (0..groups).rev() {
        stats.groups += 1;
        for _ in 0..width {
            result = result.double();
        }
        let remaining = bits - group * width;
        let shard_top = group + 1 == groups && 4 * (1usize << remaining) <= config.buckets();
        stats.sharded_top_groups += usize::from(shard_top);
        let mut next_shard = 0;
        let mut occupied = [0u64; 2];
        let mut heads = [NO_LINK; 128];
        let mut highest = 0;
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
            let index = if shard_top {
                let index = 4 * (magnitude - 1) + next_shard;
                next_shard = (next_shard + 1) & 3;
                index
            } else {
                magnitude - 1
            };
            let negative = digit_negative ^ (config.glv && bytes[0] != 0);
            let bit = 1u64 << (index % 64);
            if occupied[index / 64] & bit == 0 {
                scratch.buckets[index] = PublicSimdPoint::from_affine(&scratch.affine[i], negative);
                occupied[index / 64] |= bit;
                highest = highest.max(index + 1);
                stats.first_assignments += 1;
            } else {
                links[i] = heads[index];
                heads[index] = ((i as u16) << 1) | u16::from(negative);
            }
        }
        accumulate_chains::<AFFINITY>(scratch, &mut heads, &links, highest, &mut stats);
        let mut running = PublicSimdPoint4::identity();
        let mut sums = PublicSimdPoint4::identity();
        for block in (0..highest.div_ceil(4)).rev() {
            let first = block * 4;
            let indices = [first, first + 1, first + 2, first + 3];
            let mask = ((occupied[block / 16] >> (4 * (block % 16))) & 15) as u8;
            let points = PublicSimdPoint4::gather_masked(scratch.buckets, &indices, mask);
            running = running.add(&points);
            sums = sums.add(&running);
            stats.bucket_blocks += 1;
        }
        result = result.add(&if shard_top {
            sums
        } else {
            weighted_bucket_streams(&sums, &running)
        });
    }
    Ok((result.sum_lanes(), stats))
}

#[cfg(test)]
fn weighted_msm_scheduled_vartime<
    const DEFER: bool,
    const SHARD_TOP: bool,
    const AFFINITY: bool,
>(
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
    let groups = bits.div_ceil(width);
    for group in (0..groups).rev() {
        stats.groups += 1;
        for _ in 0..width {
            result = result.double();
        }
        // The short top digit often occupies only one or two buckets. Give
        // each original bucket four shards when all possible shards fit in
        // the existing backing. Shard r of digit d occupies index4*(d-1)+r;
        // consecutive nonzero inputs cycle through r=0..3. Using the original
        // input index instead would correlate shards with GLV component slots.
        // The interleaved scan then computes sum_d d*B_(d,r) in each lane,
        // requiring no 4*S-(4-r)*R correction for this window. The final sum
        // remains exact, with no extra allocation or input-point operation.
        let remaining = bits - group * width;
        let shard_top =
            SHARD_TOP && group + 1 == groups && 4 * (1usize << remaining) <= config.buckets();
        stats.sharded_top_groups += usize::from(shard_top);
        let mut next_shard = 0;
        let mut occupied = [0u64; 2];
        let mut affine = [0u64; 2];
        let mut highest = 0;
        let mut indices = [0; 4];
        let mut inputs = [0; 4];
        let mut negatives = 0u8;
        let mut pending = 0;
        let mut queue = [0u32; 16];
        let mut queued = 0;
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
            let index = if shard_top {
                let index = 4 * (magnitude - 1) + next_shard;
                next_shard = (next_shard + 1) & 3;
                index
            } else {
                magnitude - 1
            };
            let negative = digit_negative ^ (config.glv && bytes[0] != 0);
            let bit = 1u64 << (index % 64);
            if occupied[index / 64] & bit == 0 {
                scratch.buckets[index] = PublicSimdPoint::from_affine(&scratch.affine[i], negative);
                occupied[index / 64] |= bit;
                if AFFINITY {
                    affine[index / 64] |= bit;
                }
                highest = highest.max(index + 1);
                stats.first_assignments += 1;
                continue;
            }
            if DEFER {
                queue[queued] = ((i as u32) << 8) | ((index as u32) << 1) | u32::from(negative);
                queued += 1;
                if queued == queue.len() {
                    flush_deferred::<AFFINITY>(
                        scratch,
                        &mut queue,
                        &mut queued,
                        &mut affine,
                        &mut stats,
                    );
                }
                continue;
            }
            if indices[..pending].contains(&index) {
                flush(
                    scratch, &indices, &inputs, negatives, pending, false, &mut stats,
                );
                pending = 0;
                inputs = [0; 4];
                negatives = 0;
                stats.collision_flushes += 1;
            }
            indices[pending] = index;
            inputs[pending] = i;
            negatives |= u8::from(negative) << pending;
            pending += 1;
            if pending == 4 {
                flush(
                    scratch, &indices, &inputs, negatives, pending, false, &mut stats,
                );
                pending = 0;
                inputs = [0; 4];
                negatives = 0;
            }
        }
        if DEFER {
            while queued != 0 {
                flush_deferred::<AFFINITY>(
                    scratch,
                    &mut queue,
                    &mut queued,
                    &mut affine,
                    &mut stats,
                );
            }
        } else {
            flush(
                scratch, &indices, &inputs, negatives, pending, false, &mut stats,
            );
        }
        let mut running = PublicSimdPoint4::identity();
        let mut sums = PublicSimdPoint4::identity();
        for block in (0..highest.div_ceil(4)).rev() {
            let first = block * 4;
            let indices = [first, first + 1, first + 2, first + 3];
            // Four consecutive buckets fit one occupancy word. Keep holes in
            // their original residue lanes; inactive indices are not read.
            let mask = ((occupied[block / 16] >> (4 * (block % 16))) & 15) as u8;
            let points = PublicSimdPoint4::gather_masked(scratch.buckets, &indices, mask);
            running = running.add(&points);
            sums = sums.add(&running);
            stats.bucket_blocks += 1;
        }
        result = result.add(&if shard_top {
            sums
        } else {
            weighted_bucket_streams(&sums, &running)
        });
    }
    Ok((result.sum_lanes(), stats))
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
    let challenge = crate::challenge_prefix();
    for (i, item) in items.iter().enumerate() {
        let p = crate::lift_x(item.public_key.try_into().unwrap()).ok_or(Error::PublicKey(i))?;
        let r =
            crate::lift_x(item.signature[..32].try_into().unwrap()).ok_or(Error::Signature(i))?;
        crate::store_prepared_item(*item, i, p, r, workspace.terms, &challenge)?;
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
    let challenge = crate::challenge_prefix();
    for (i, item) in items.iter().enumerate() {
        let (p, r) =
            schnorr_hints::points(*item, i, schnorr_hints::HintValidation::DirectField, true)?;
        crate::store_prepared_item(item.item, i, p, r.unwrap(), workspace.terms, &challenge)
            .map_err(schnorr_hints::Error::Input)?;
    }
    aggregate(workspace, items.len(), &transcript, config).map_err(schnorr_hints::Error::Input)
}

#[cfg(test)]
mod tests;
