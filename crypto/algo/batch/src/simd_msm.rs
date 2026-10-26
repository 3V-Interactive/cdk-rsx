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

fn prepare_terms(terms: &[Term], scratch: &mut Workspace<'_>, config: Config, bits: usize) {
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
                msm::recenter(bytes, usize::from(config.window.bits()), bits);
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
    let bits = if config.glv { 129 } else { 257 };
    if config.encodings(terms.len()) <= 8 * config.buckets() {
        weighted_msm_bucket_chains::<true>(terms, scratch, config, bits)
    } else {
        weighted_msm_bucket_chains::<false>(terms, scratch, config, bits)
    }
}

/// Compute an exact public MSM with nonnegative integer scalars below
/// `2^scalar_bits`. The width is checked against every canonical scalar before
/// any recoding; high bits are never truncated. Width zero admits only zero.
/// Negative contributions must use a negated point with a positive scalar,
/// rather than the full-width residue `n-r`. This path performs no GLV split.
pub fn weighted_msm_bounded_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    window: Window,
    scalar_bits: usize,
) -> Result<PublicSimdPoint, msm::Error> {
    weighted_msm_bounded_with_stats_vartime(terms, scratch, window, scalar_bits)
        .map(|(point, _)| point)
}

pub fn weighted_msm_bounded_with_stats_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    window: Window,
    scalar_bits: usize,
) -> Result<(PublicSimdPoint, Stats), msm::Error> {
    if scalar_bits > 256 {
        return Err(msm::Error::ScalarBits);
    }
    let config = Config { window, glv: false };
    if !scratch.supports(terms.len(), config) {
        return Err(msm::Error::Capacity);
    }
    // Scalar is a canonical field element, but a narrower schedule still needs
    // an explicit integer bound. Include partial bytes as well as whole bytes.
    let unused = 256 - scalar_bits;
    let whole = unused / 8;
    let partial = unused % 8;
    for term in terms {
        let bytes = term.scalar.to_bytes();
        if bytes[..whole].iter().any(|byte| *byte != 0)
            || partial != 0 && bytes[whole] >> (8 - partial) != 0
        {
            return Err(msm::Error::ScalarRange);
        }
    }
    // At least two leading zero bits keep the final signed digit nonnegative
    // even when the preceding digit carries. One leading zero is insufficient
    // if a window ends there: e.g. 127 at W4 otherwise becomes [-1,-8] with an
    // unconsumed carry. Rounding this width to windows adds a group only when
    // (scalar_bits+1) is exactly divisible by the window width.
    let bits = scalar_bits + 2;
    if terms.len() <= 8 * config.buckets() {
        weighted_msm_bucket_chains::<true>(terms, scratch, config, bits)
    } else {
        weighted_msm_bucket_chains::<false>(terms, scratch, config, bits)
    }
}

// Each descriptor is (affine index << 1) | sign. 2002 GLV slots fit in
// u16 without using the sentinel; links always point to an earlier input.
const NO_LINK: u16 = u16::MAX;
const _: () = assert!(8 * msm::MAX_TERMS < u16::MAX as usize);

fn accumulate_chains<const AFFINITY: bool, const HEADS: usize, const LINKS: usize>(
    scratch: &mut Workspace<'_>,
    heads: &mut [u16; HEADS],
    links: &[u16; LINKS],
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
    bits: usize,
) -> Result<(PublicSimdPoint, Stats), msm::Error> {
    if !scratch.supports(terms.len(), config) {
        return Err(msm::Error::Capacity);
    }
    prepare_terms(terms, scratch, config, bits);
    let used = config.encodings(terms.len());
    let width = usize::from(config.window.bits());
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
        accumulate_chains::<AFFINITY, 128, { 2 * msm::MAX_TERMS }>(
            scratch, &mut heads, &links, highest, &mut stats,
        );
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

/// Four radix-column MSMs over the same public bases, with an independent
/// bucket bank and result in each lane. Output lane `l < column_count` is
/// `sum_i digit(scalar_i, first_column+l, digit_bits) * point_i`; unused lanes
/// are identities. Unlike the ordinary MSM, these lanes are never summed.
///
/// Requires four encodings and four affine slots per input term, plus four
/// times the ordinary signed-window bucket capacity. Scalar digit extraction
/// is exact integer decomposition, without field reduction. Digit widths are
/// 1..=256 and the selected columns must lie inside the scalar's radix layout.
pub fn weighted_msm_radix4_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    window: Window,
    digit_bits: usize,
    first_column: usize,
    column_count: usize,
) -> Result<[PublicSimdPoint; 4], msm::Error> {
    weighted_msm_radix4_with_stats_vartime(
        terms,
        scratch,
        window,
        digit_bits,
        first_column,
        column_count,
    )
    .map(|(points, _)| points)
}

pub fn weighted_msm_radix4_with_stats_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    window: Window,
    digit_bits: usize,
    first_column: usize,
    column_count: usize,
) -> Result<([PublicSimdPoint; 4], Stats), msm::Error> {
    if digit_bits == 0 || digit_bits > 256 {
        return Err(msm::Error::ScalarBits);
    }
    let columns = 256usize.div_ceil(digit_bits);
    if column_count > 4 || first_column > columns || column_count > columns - first_column {
        return Err(msm::Error::ScalarBits);
    }
    let width = usize::from(window.bits());
    let buckets = 1usize << (width - 1);
    if terms.len() > msm::MAX_TERMS
        || scratch.encodings.len() < 4 * terms.len()
        || scratch.affine.len() < 4 * terms.len()
        || scratch.buckets.len() < 4 * buckets
    {
        return Err(msm::Error::Capacity);
    }
    if column_count == 0 {
        return Ok(([PublicSimdPoint::IDENTITY; 4], Stats::default()));
    }
    for (i, term) in terms.iter().enumerate() {
        let affine = PublicSimdAffine::from_affine(&term.point);
        let bytes: [u8; 32] = term.scalar.to_bytes().into();
        for lane in 0..column_count {
            let input = 4 * i + lane;
            scratch.affine[input] = affine;
            scratch.encodings[input] =
                radix_digit(&bytes, (first_column + lane) * digit_bits, digit_bits);
            msm::recenter(&mut scratch.encodings[input], width, digit_bits + 2);
        }
    }
    // The same two leading zero bits as the checked bounded MSM ensure that
    // no carry survives the last centered digit, at every window alignment.
    let bits = digit_bits + 2;
    let groups = bits.div_ceil(width);
    let mut links = [NO_LINK; 4 * msm::MAX_TERMS];
    let mut result = PublicSimdPoint4::identity();
    let mut stats = Stats {
        prepared_affines: terms.len() * column_count,
        ..Stats::default()
    };
    for group in (0..groups).rev() {
        stats.groups += 1;
        for _ in 0..width {
            result = result.double();
        }
        let mut occupied = [0u64; 8];
        let mut heads = [NO_LINK; 512];
        let mut highest = 0;
        for i in 0..terms.len() {
            for lane in 0..column_count {
                let input = 4 * i + lane;
                let digit = msm::digit(&scratch.encodings[input], group * width, width);
                let negative = digit & (1 << (width - 1)) != 0;
                let magnitude = if negative {
                    (1 << width) - digit
                } else {
                    digit
                };
                if magnitude == 0 {
                    continue;
                }
                // Bank l is bucket slots l,4+l,8+l,..., so descending SIMD
                // bucket reduction preserves one exact column in every lane.
                let index = 4 * (magnitude - 1) + lane;
                let bit = 1u64 << (index % 64);
                if occupied[index / 64] & bit == 0 {
                    scratch.buckets[index] =
                        PublicSimdPoint::from_affine(&scratch.affine[input], negative);
                    occupied[index / 64] |= bit;
                    highest = highest.max(index + 1);
                    stats.first_assignments += 1;
                } else {
                    links[input] = heads[index];
                    heads[index] = ((input as u16) << 1) | u16::from(negative);
                }
            }
        }
        if terms.len() <= 8 * buckets {
            accumulate_chains::<true, 512, { 4 * msm::MAX_TERMS }>(
                scratch, &mut heads, &links, highest, &mut stats,
            );
        } else {
            accumulate_chains::<false, 512, { 4 * msm::MAX_TERMS }>(
                scratch, &mut heads, &links, highest, &mut stats,
            );
        }
        let mut running = PublicSimdPoint4::identity();
        let mut sums = PublicSimdPoint4::identity();
        for block in (0..highest.div_ceil(4)).rev() {
            let first = 4 * block;
            let indices = [first, first + 1, first + 2, first + 3];
            let mask = ((occupied[block / 16] >> (4 * (block % 16))) & 15) as u8;
            let points = PublicSimdPoint4::gather_masked(scratch.buckets, &indices, mask);
            running = running.add(&points);
            sums = sums.add(&running);
            stats.bucket_blocks += 1;
        }
        result = result.add(&sums);
    }
    Ok((result.to_points(), stats))
}

/// Stream four independent radix columns, assigning one column per SIMD lane
/// and broadcasting each original base into its occupied bucket updates.
/// Unlike the bucket-chain alternative, this schedule gathers and scatters
/// once per original base with non-first updates. Both schedules preserve the
/// same four exact column outputs. This experiment supports b=8,16,32 only.
///
/// Affine scratch needs one slot per term. Compact recoded digits use one byte
/// per lane and window in the existing caller-owned encoding backing: at least
/// `ceil(4*terms.len()*ceil((digit_bits+2)/window.bits())/ENCODING_BYTES)`
/// encoding slots. Buckets need four times the ordinary signed-window capacity.
/// No scalar, affine or bucket backing from a prior call is reused.
pub fn weighted_msm_radix4_streamed_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    window: Window,
    digit_bits: usize,
    first_column: usize,
    column_count: usize,
) -> Result<[PublicSimdPoint; 4], msm::Error> {
    weighted_msm_radix4_streamed_with_stats_vartime(
        terms,
        scratch,
        window,
        digit_bits,
        first_column,
        column_count,
    )
    .map(|(points, _)| points)
}

pub fn weighted_msm_radix4_streamed_with_stats_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    window: Window,
    digit_bits: usize,
    first_column: usize,
    column_count: usize,
) -> Result<([PublicSimdPoint; 4], Stats), msm::Error> {
    if !matches!(digit_bits, 8 | 16 | 32) {
        return Err(msm::Error::ScalarBits);
    }
    let columns = 256 / digit_bits;
    if column_count > 4 || first_column > columns || column_count > columns - first_column {
        return Err(msm::Error::ScalarBits);
    }
    let width = usize::from(window.bits());
    let groups = (digit_bits + 2).div_ceil(width);
    let buckets = 1usize << (width - 1);
    if terms.len() > msm::MAX_TERMS {
        return Err(msm::Error::Capacity);
    }
    let stride = 4 * terms.len();
    if scratch.encodings.len() < (stride * groups).div_ceil(msm::ENCODING_BYTES)
        || scratch.affine.len() < terms.len()
        || scratch.buckets.len() < 4 * buckets
    {
        return Err(msm::Error::Capacity);
    }
    if column_count == 0 {
        return Ok(([PublicSimdPoint::IDENTITY; 4], Stats::default()));
    }
    let mask = (1u64 << width) - 1;
    for (i, term) in terms.iter().enumerate() {
        scratch.affine[i] = PublicSimdAffine::from_affine(&term.point);
        let bytes = term.scalar.to_bytes();
        for lane in 0..column_count {
            // Supported radix digits are byte-aligned and at most 32 bits.
            // Exact canonical scalar decomposition, with no field reduction.
            let first_byte = (first_column + lane) * (digit_bits / 8);
            let mut raw = 0u64;
            for byte in 0..digit_bits / 8 {
                raw |= u64::from(bytes[31 - first_byte - byte]) << (8 * byte);
            }
            let mut carry = 0;
            for group in 0..groups {
                let digit = (raw & mask) + carry;
                carry = u64::from(digit >= 1 << (width - 1));
                let offset = group * stride + 4 * i + lane;
                scratch.encodings[offset / msm::ENCODING_BYTES][offset % msm::ENCODING_BYTES] =
                    (digit & mask) as u8;
                raw >>= width;
            }
            // Two leading zero bits cover the final centered-digit carry at
            // every supported window alignment, including W2 and W8.
            debug_assert_eq!(raw | carry, 0);
        }
    }
    let mut result = PublicSimdPoint4::identity();
    let mut stats = Stats {
        prepared_affines: terms.len(),
        ..Stats::default()
    };
    let affinity = terms.len() <= 8 * buckets;
    for group in (0..groups).rev() {
        stats.groups += 1;
        for _ in 0..width {
            result = result.double();
        }
        let mut occupied = [0u64; 8];
        let mut affine_z1 = [0u64; 8];
        let mut highest = 0;
        for i in 0..terms.len() {
            let mut indices = [0; 4];
            let mut active = 0u8;
            let mut negative = 0u8;
            let mut unit_z1 = affinity;
            for lane in 0..column_count {
                let offset = group * stride + 4 * i + lane;
                let digit = usize::from(
                    scratch.encodings[offset / msm::ENCODING_BYTES][offset % msm::ENCODING_BYTES],
                );
                let sign = digit & (1 << (width - 1)) != 0;
                let magnitude = if sign { (1 << width) - digit } else { digit };
                if magnitude == 0 {
                    continue;
                }
                let index = 4 * (magnitude - 1) + lane;
                let bit = 1u64 << (index % 64);
                if occupied[index / 64] & bit == 0 {
                    scratch.buckets[index] = PublicSimdPoint::from_affine(&scratch.affine[i], sign);
                    occupied[index / 64] |= bit;
                    if affinity {
                        affine_z1[index / 64] |= bit;
                    }
                    highest = highest.max(index + 1);
                    stats.first_assignments += 1;
                } else {
                    // Distinct banks make all active destinations disjoint,
                    // even when every column has the same signed digit.
                    indices[lane] = index;
                    active |= 1 << lane;
                    negative |= u8::from(sign) << lane;
                    if affinity {
                        unit_z1 &= affine_z1[index / 64] & bit != 0;
                        // A later update never reuses an earlier update's
                        // hint, even if its output happens to be affine again.
                        affine_z1[index / 64] &= !bit;
                    }
                }
            }
            if active != 0 {
                let before = PublicSimdPoint4::gather_masked(scratch.buckets, &indices, active);
                let after = if unit_z1 {
                    stats.affine_z1_calls += 1;
                    stats.affine_z1_lanes += active.count_ones() as usize;
                    before.add_affine_z1_broadcast(&scratch.affine[i], active, negative)
                } else {
                    before.add_affine_broadcast(&scratch.affine[i], active, negative)
                };
                after.scatter_masked(scratch.buckets, &indices, active);
                stats.vector_mixed_calls += 1;
                stats.mixed_lanes += active.count_ones() as usize;
            }
        }
        let mut running = PublicSimdPoint4::identity();
        let mut sums = PublicSimdPoint4::identity();
        for block in (0..highest.div_ceil(4)).rev() {
            let first = 4 * block;
            let indices = [first, first + 1, first + 2, first + 3];
            let mask = ((occupied[block / 16] >> (4 * (block % 16))) & 15) as u8;
            let points = PublicSimdPoint4::gather_masked(scratch.buckets, &indices, mask);
            running = running.add(&points);
            sums = sums.add(&running);
            stats.bucket_blocks += 1;
        }
        result = result.add(&sums);
    }
    Ok((result.to_points(), stats))
}

fn radix_digit(bytes: &[u8; 32], offset: usize, bits: usize) -> EncodedScalar {
    let mut digit = [0; msm::ENCODING_BYTES];
    let available = bits.min(256 - offset);
    for output in 0..available.div_ceil(8) {
        let source = offset / 8 + output;
        let shift = offset % 8;
        let mut value = bytes[31 - source] >> shift;
        if shift != 0 && source < 31 {
            value |= bytes[30 - source] << (8 - shift);
        }
        let live = (available - 8 * output).min(8);
        digit[32 - output] = value & (0xff >> (8 - live));
    }
    digit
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
    prepare_terms(terms, scratch, config, if config.glv { 129 } else { 257 });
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

#[cfg(test)]
mod bounded_tests {
    use super::*;
    use k256::elliptic_curve::{
        PrimeField,
        group::{Group, prime::PrimeCurveAffine},
    };
    use k256::{ProjectivePoint, Scalar};
    use std::{vec, vec::Vec};

    fn with_scratch<T>(
        count: usize,
        window: Window,
        columns: bool,
        run: impl FnOnce(&mut Workspace<'_>) -> T,
    ) -> T {
        let factor = if columns { 4 } else { 1 };
        let mut encodings = vec![[0xff; msm::ENCODING_BYTES]; factor * count];
        let mut affine = vec![PublicSimdAffine::IDENTITY; factor * count];
        let mut buckets = vec![PublicSimdPoint::IDENTITY; factor * (1usize << (window.bits() - 1))];
        run(&mut Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        })
    }

    fn maximal(bits: usize) -> Scalar {
        if bits == 256 {
            return -Scalar::ONE;
        }
        let mut bytes = [0u8; 32];
        for bit in 0..bits {
            bytes[31 - bit / 8] |= 1 << (bit % 8);
        }
        Scalar::from_repr(bytes.into()).unwrap()
    }

    fn with_streamed_scratch<T>(
        count: usize,
        window: Window,
        digit_bits: usize,
        run: impl FnOnce(&mut Workspace<'_>) -> T,
    ) -> T {
        let groups = (digit_bits + 2).div_ceil(usize::from(window.bits()));
        let slots = (4 * count * groups).div_ceil(msm::ENCODING_BYTES);
        let mut encodings = vec![[0xff; msm::ENCODING_BYTES]; slots];
        let mut affine = vec![PublicSimdAffine::IDENTITY; count];
        let mut buckets = vec![PublicSimdPoint::IDENTITY; 4 * (1usize << (window.bits() - 1))];
        run(&mut Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        })
    }

    fn original_terms(count: usize) -> Vec<Term> {
        (0..count)
            .map(|i| {
                let mut bytes = [0u8; 32];
                for (j, byte) in bytes.iter_mut().enumerate() {
                    *byte = (i.wrapping_mul(73) + j * 109 + 17) as u8;
                }
                bytes[0] &= 0x7f;
                let scalar = match i % 7 {
                    0 => Scalar::ZERO,
                    1 => -Scalar::ONE,
                    _ => Scalar::from_repr(bytes.into()).unwrap(),
                };
                let point = match i % 5 {
                    0 => ProjectivePoint::IDENTITY,
                    1 => ProjectivePoint::GENERATOR,
                    2 => -ProjectivePoint::GENERATOR,
                    _ => ProjectivePoint::GENERATOR * Scalar::from((i % 13 + 1) as u64),
                };
                Term {
                    point: point.to_affine(),
                    scalar,
                }
            })
            .collect()
    }

    #[test]
    fn bounded_widths_keep_signed_carry_and_match_exact_group_arithmetic() {
        for bits in [
            0, 1, 4, 5, 6, 7, 8, 9, 13, 16, 31, 32, 127, 128, 129, 141, 148, 163, 173, 180, 195,
            255, 256,
        ] {
            let terms: Vec<_> = original_terms(17)
                .into_iter()
                .enumerate()
                .map(|(i, term)| Term {
                    scalar: if i % 3 == 0 {
                        Scalar::ZERO
                    } else {
                        maximal(bits)
                    },
                    ..term
                })
                .collect();
            let expected = terms.iter().fold(ProjectivePoint::IDENTITY, |sum, term| {
                sum + term.point * term.scalar
            });
            for w in [5, 6, 7] {
                let window = Window::new(w).unwrap();
                with_scratch(terms.len(), window, false, |scratch| {
                    for population in [&terms[..0], &terms[..1], &terms[..3], &terms[..]] {
                        let (actual, stats) = weighted_msm_bounded_with_stats_vartime(
                            population, scratch, window, bits,
                        )
                        .unwrap();
                        let oracle = if population.len() == terms.len() {
                            expected
                        } else {
                            population
                                .iter()
                                .fold(ProjectivePoint::IDENTITY, |sum, term| {
                                    sum + term.point * term.scalar
                                })
                        };
                        assert_eq!(actual.to_projective(), oracle, "bits{bits}/w{w}");
                        assert_eq!(stats.groups, (bits + 2).div_ceil(usize::from(w)));
                        assert_eq!(stats.prepared_affines, population.len());
                    }
                });
            }
        }
    }

    #[test]
    fn all_bounded_width_window_alignments_preserve_maximal_integer_carry() {
        // Exercise every possible top-window alignment, including the real
        // certificate bounds 173/W6 and 195/W7. A single nonidentity base makes
        // a dropped final carry observable rather than allowing cancellation.
        for scalar_bits in 0..=256 {
            let scalar = maximal(scalar_bits);
            let term = Term {
                point: AffinePoint::GENERATOR,
                scalar,
            };
            let expected = ProjectivePoint::GENERATOR * scalar;
            for width in 2..=8 {
                let window = Window::new(width).unwrap();
                with_scratch(1, window, true, |scratch| {
                    let (actual, stats) = weighted_msm_bounded_with_stats_vartime(
                        &[term],
                        scratch,
                        window,
                        scalar_bits,
                    )
                    .unwrap();
                    assert_eq!(
                        actual.to_projective(),
                        expected,
                        "bounded bits{scalar_bits}/w{width}"
                    );
                    assert_eq!(stats.groups, (scalar_bits + 2).div_ceil(usize::from(width)));
                    if scalar_bits != 0 {
                        let count = 256usize.div_ceil(scalar_bits).min(4);
                        let (columns, stats) = weighted_msm_radix4_with_stats_vartime(
                            &[term],
                            scratch,
                            window,
                            scalar_bits,
                            0,
                            count,
                        )
                        .unwrap();
                        assert_eq!(
                            columns[0].to_projective(),
                            expected,
                            "radix4 bits{scalar_bits}/w{width}"
                        );
                        assert!(columns[1..].iter().all(PublicSimdPoint::is_identity));
                        assert_eq!(stats.groups, (scalar_bits + 2).div_ceil(usize::from(width)));
                    }
                });
            }
        }
    }

    #[test]
    fn bounded_rejects_high_bits_and_full_width_negative_residues() {
        let window = Window::new(6).unwrap();
        with_scratch(2, window, false, |scratch| {
            for bits in [0, 1, 7, 8, 31, 32, 127, 128, 141, 148, 163, 255] {
                let mut bytes = [0u8; 32];
                bytes[31 - bits / 8] = 1 << (bits % 8);
                let term = Term {
                    point: AffinePoint::GENERATOR,
                    scalar: Scalar::from_repr(bytes.into()).unwrap(),
                };
                assert!(matches!(
                    weighted_msm_bounded_vartime(&[term], scratch, window, bits),
                    Err(msm::Error::ScalarRange)
                ));
            }
            assert!(matches!(
                weighted_msm_bounded_vartime(&[], scratch, window, 257),
                Err(msm::Error::ScalarBits)
            ));
            let residue = Term {
                point: AffinePoint::GENERATOR,
                scalar: -Scalar::ONE,
            };
            assert!(matches!(
                weighted_msm_bounded_vartime(&[residue], scratch, window, 128),
                Err(msm::Error::ScalarRange)
            ));
            let negative = Term {
                point: -AffinePoint::GENERATOR,
                scalar: Scalar::ONE,
            };
            let actual = weighted_msm_bounded_vartime(&[negative], scratch, window, 1).unwrap();
            assert_eq!(actual.to_projective(), -ProjectivePoint::GENERATOR);
            let cancel = Term {
                point: AffinePoint::GENERATOR,
                scalar: Scalar::ONE,
            };
            assert!(
                weighted_msm_bounded_vartime(&[negative, cancel], scratch, window, 1)
                    .unwrap()
                    .is_identity()
            );
            assert!(matches!(
                weighted_msm_bounded_vartime(&[Term::ZERO; 3], scratch, window, 1),
                Err(msm::Error::Capacity)
            ));
        });
    }

    fn oracle_digit(scalar: Scalar, offset: usize, width: usize) -> Scalar {
        let bytes = scalar.to_bytes();
        let mut digit = Scalar::ZERO;
        for bit in (offset..(offset + width).min(256)).rev() {
            digit = digit + digit;
            if bytes[31 - bit / 8] & (1 << (bit % 8)) != 0 {
                digit += Scalar::ONE;
            }
        }
        digit
    }

    #[test]
    fn radix4_retains_four_independent_outputs_and_clears_unused_lanes() {
        let terms = original_terms(201);
        for digit_bits in [1, 8, 13, 16, 32, 64, 255, 256] {
            let columns = 256usize.div_ceil(digit_bits);
            for w in [5, 6, 7] {
                let window = Window::new(w).unwrap();
                with_scratch(terms.len(), window, true, |scratch| {
                    for (first, count) in [(0, columns.min(4)), (columns - 1, 1)] {
                        let actual = weighted_msm_radix4_vartime(
                            &terms, scratch, window, digit_bits, first, count,
                        )
                        .unwrap();
                        for lane in 0..4 {
                            let expected = if lane >= count {
                                ProjectivePoint::IDENTITY
                            } else {
                                terms.iter().fold(ProjectivePoint::IDENTITY, |sum, term| {
                                    sum + term.point
                                        * oracle_digit(
                                            term.scalar,
                                            (first + lane) * digit_bits,
                                            digit_bits,
                                        )
                                })
                            };
                            assert_eq!(
                                actual[lane].to_projective(),
                                expected,
                                "b{digit_bits}/w{w}/first{first}/lane{lane}"
                            );
                        }
                    }
                    assert!(
                        weighted_msm_radix4_vartime(
                            &[],
                            scratch,
                            window,
                            digit_bits,
                            0,
                            columns.min(4),
                        )
                        .unwrap()
                        .iter()
                        .all(PublicSimdPoint::is_identity)
                    );
                    assert!(
                        weighted_msm_radix4_vartime(
                            &terms, scratch, window, digit_bits, columns, 0,
                        )
                        .unwrap()
                        .iter()
                        .all(PublicSimdPoint::is_identity)
                    );
                });
            }
        }
        let window = Window::new(5).unwrap();
        with_scratch(1, window, true, |scratch| {
            for (bits, first, count) in [(0, 0, 1), (257, 0, 1), (8, 32, 1), (8, 0, 5)] {
                assert!(matches!(
                    weighted_msm_radix4_vartime(&terms[..1], scratch, window, bits, first, count),
                    Err(msm::Error::ScalarBits)
                ));
            }
            assert!(matches!(
                weighted_msm_radix4_vartime(&terms[..2], scratch, window, 8, 0, 4),
                Err(msm::Error::Capacity)
            ));
        });
    }

    #[test]
    fn streamed_radix4_matches_bucket_chains_with_exact_compact_scratch_and_stale_tails() {
        let all_terms = original_terms(201);
        for digit_bits in [8, 16, 32] {
            let columns = 256 / digit_bits;
            for width in 2..=8 {
                let window = Window::new(width).unwrap();
                let count = if (5..=7).contains(&width) { 201 } else { 17 };
                let terms = &all_terms[..count];
                with_scratch(count, window, true, |control| {
                    with_streamed_scratch(count, window, digit_bits, |streamed| {
                        for (first, lanes) in [(0, 4), (columns - 4, 3), (columns - 1, 1)] {
                            let (expected, reference) = weighted_msm_radix4_with_stats_vartime(
                                terms, control, window, digit_bits, first, lanes,
                            )
                            .unwrap();
                            let (actual, stats) = weighted_msm_radix4_streamed_with_stats_vartime(
                                terms, streamed, window, digit_bits, first, lanes,
                            )
                            .unwrap();
                            for lane in 0..4 {
                                assert_eq!(
                                    actual[lane].to_projective(),
                                    expected[lane].to_projective(),
                                    "b{digit_bits}/w{width}/first{first}/lane{lane}"
                                );
                            }
                            assert_eq!(stats.prepared_affines, count);
                            assert_eq!(stats.groups, reference.groups);
                            assert_eq!(
                                stats.first_assignments + stats.mixed_lanes,
                                reference.first_assignments + reference.mixed_lanes
                            );
                        }
                        // Change the packed group stride while retaining all
                        // previous buffer bytes and bucket contents.
                        let fewer = &terms[..count - 1];
                        let expected =
                            weighted_msm_radix4_vartime(fewer, control, window, digit_bits, 1, 2)
                                .unwrap();
                        let actual = weighted_msm_radix4_streamed_vartime(
                            fewer, streamed, window, digit_bits, 1, 2,
                        )
                        .unwrap();
                        for lane in 0..4 {
                            assert_eq!(
                                actual[lane].to_projective(),
                                expected[lane].to_projective()
                            );
                        }
                        assert!(
                            weighted_msm_radix4_streamed_vartime(
                                &[],
                                streamed,
                                window,
                                digit_bits,
                                0,
                                4,
                            )
                            .unwrap()
                            .iter()
                            .all(PublicSimdPoint::is_identity)
                        );
                        assert!(
                            weighted_msm_radix4_streamed_vartime(
                                terms, streamed, window, digit_bits, columns, 0,
                            )
                            .unwrap()
                            .iter()
                            .all(PublicSimdPoint::is_identity)
                        );
                    });
                });
                let scalar = maximal(digit_bits);
                let term = Term {
                    point: AffinePoint::GENERATOR,
                    scalar,
                };
                with_streamed_scratch(1, window, digit_bits, |streamed| {
                    let actual = weighted_msm_radix4_streamed_vartime(
                        &[term],
                        streamed,
                        window,
                        digit_bits,
                        0,
                        4,
                    )
                    .unwrap();
                    assert_eq!(
                        actual[0].to_projective(),
                        ProjectivePoint::GENERATOR * scalar
                    );
                    assert!(actual[1..].iter().all(PublicSimdPoint::is_identity));
                });
            }
        }
    }

    #[test]
    fn streamed_first_assignment_z1_cancellation_and_capacity_checks_are_exact() {
        let points = [
            ProjectivePoint::GENERATOR,
            -ProjectivePoint::GENERATOR,
            ProjectivePoint::GENERATOR.double(),
            ProjectivePoint::IDENTITY,
            -ProjectivePoint::GENERATOR.double(),
        ];
        let terms = points.map(|point| Term {
            point: point.to_affine(),
            scalar: maximal(128),
        });
        for digit_bits in [8, 16, 32] {
            for width in 2..=8 {
                let window = Window::new(width).unwrap();
                with_streamed_scratch(terms.len(), window, digit_bits, |scratch| {
                    let (actual, stats) = weighted_msm_radix4_streamed_with_stats_vartime(
                        &terms, scratch, window, digit_bits, 0, 4,
                    )
                    .unwrap();
                    assert!(actual.iter().all(PublicSimdPoint::is_identity));
                    assert!(stats.affine_z1_calls > 0 && stats.affine_z1_lanes > 0);
                    let zeros = [Term {
                        point: AffinePoint::GENERATOR,
                        scalar: Scalar::ZERO,
                    }; 5];
                    assert!(
                        weighted_msm_radix4_streamed_vartime(
                            &zeros, scratch, window, digit_bits, 0, 4,
                        )
                        .unwrap()
                        .iter()
                        .all(PublicSimdPoint::is_identity)
                    );
                    let slots = scratch.encodings.len();
                    let affines = scratch.affine.len();
                    let buckets = scratch.buckets.len();
                    for reduced in 0..3 {
                        let mut short = Workspace {
                            encodings: &mut scratch.encodings[..slots - usize::from(reduced == 0)],
                            affine: &mut scratch.affine[..affines - usize::from(reduced == 1)],
                            buckets: &mut scratch.buckets[..buckets - usize::from(reduced == 2)],
                        };
                        assert!(matches!(
                            weighted_msm_radix4_streamed_vartime(
                                &terms, &mut short, window, digit_bits, 0, 4,
                            ),
                            Err(msm::Error::Capacity)
                        ));
                    }
                    for (bits, first, lanes) in [
                        (0, 0, 4),
                        (7, 0, 4),
                        (64, 0, 4),
                        (usize::MAX, 0, 4),
                        (digit_bits, 256 / digit_bits, 1),
                        (digit_bits, 0, 5),
                        (digit_bits, usize::MAX, 1),
                        (digit_bits, 0, usize::MAX),
                    ] {
                        assert!(matches!(
                            weighted_msm_radix4_streamed_vartime(
                                &terms, scratch, window, bits, first, lanes,
                            ),
                            Err(msm::Error::ScalarBits)
                        ));
                    }
                });
            }
        }
    }

    #[test]
    fn broadcast_mixed_add_preserves_all_active_sign_masks_and_checked_z1_fallback() {
        let g = ProjectivePoint::GENERATOR;
        let inputs = [g, -g, ProjectivePoint::IDENTITY, g.double()];
        let initial = inputs.map(|point| {
            PublicSimdPoint::from_affine(&PublicSimdAffine::from_affine(&point.to_affine()), false)
        });
        for general in [false, true] {
            let packed = PublicSimdPoint4::from_points(&initial);
            let packed = if general { packed.double() } else { packed };
            let bases = inputs.map(|point| if general { point.double() } else { point });
            for addend in [ProjectivePoint::IDENTITY, g, -g, g.endomorphism()] {
                let affine = PublicSimdAffine::from_affine(&addend.to_affine());
                let unchanged = bases.map(|point| point.to_affine());
                let positive = bases.map(|point| (point + addend).to_affine());
                let negative = bases.map(|point| (point - addend).to_affine());
                for active in 0u8..16 {
                    for signs in 0u8..16 {
                        let actual = packed
                            .add_affine_broadcast(&affine, active, signs)
                            .to_points();
                        let checked = packed
                            .add_affine_z1_broadcast(&affine, active, signs)
                            .to_points();
                        let actual = PublicSimdPoint::batch_to_affine(&actual);
                        let checked = PublicSimdPoint::batch_to_affine(&checked);
                        for lane in 0..4 {
                            let expected = if active & (1 << lane) == 0 {
                                unchanged[lane]
                            } else if signs & (1 << lane) == 0 {
                                positive[lane]
                            } else {
                                negative[lane]
                            };
                            assert_eq!(
                                actual[lane], expected,
                                "general{general}/active{active}/signs{signs}/lane{lane}"
                            );
                            assert_eq!(
                                checked[lane], expected,
                                "checked general{general}/active{active}/signs{signs}/lane{lane}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn public_point_helpers_and_batch_normalization_match_exceptional_group_cases() {
        let ordinary = [
            ProjectivePoint::IDENTITY,
            ProjectivePoint::GENERATOR,
            -ProjectivePoint::GENERATOR,
            ProjectivePoint::GENERATOR.double(),
            ProjectivePoint::GENERATOR.endomorphism(),
        ];
        let points = ordinary.map(|point| {
            PublicSimdPoint::from_affine(&PublicSimdAffine::from_affine(&point.to_affine()), false)
                .double()
        });
        let normalized = PublicSimdPoint::batch_to_affine(&points);
        for (i, point) in points.iter().enumerate() {
            assert_eq!(normalized[i], ordinary[i].double().to_affine());
            assert_eq!(point.negate().to_projective(), -ordinary[i].double());
            for j in 0..points.len() {
                let sum = point.add(&points[j]);
                let expected = (ordinary[i] + ordinary[j]).double();
                assert_eq!(sum.to_projective(), expected);
                assert_eq!(sum.is_identity(), bool::from(expected.is_identity()));
            }
        }
        assert!(
            PublicSimdPoint::batch_to_affine(&[PublicSimdPoint::IDENTITY; 4])
                .iter()
                .all(|point| bool::from(point.is_identity()))
        );
        assert_eq!(
            PublicSimdPoint::batch_to_affine::<0>(&[]),
            [AffinePoint::IDENTITY; 0]
        );
    }
}
