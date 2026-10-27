//! Public-input four-lane SIMD128 Pippenger experiment. It uses the exact
//! standard BIP340 transcript and full-field weights. Four distinct occupied
//! bucket updates share point/field operations; a bounded descriptor queue
//! defers public collisions. Bucket sums retain four exact digit-weight streams.
//! Native execution is a checked four-lane model, not a Wasm performance result.

use crate::{AffinePoint, Coefficients, Error, Item, Scalar, msm, schnorr_hints};
pub use k256::{PublicField4, PublicSimdAffine};
#[cfg(not(feature = "wasm-msm-xyzz"))]
pub use k256::{PublicSimdPoint, PublicSimdPoint4};
#[cfg(feature = "wasm-msm-xyzz")]
pub use k256::{PublicXyzzPoint as PublicSimdPoint, PublicXyzzPoint4 as PublicSimdPoint4};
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

/// Store one centered digit per byte when a bounded schedule fits the existing
/// encoding slot. The two leading zero bits supplied by the bounded API consume
/// every carry. Each signed digit is in [-128,127], including W8's -128 edge.
fn recode_byte_digits(bytes: &[u8; 32], output: &mut EncodedScalar, width: usize, groups: usize) {
    let mask = (1usize << width) - 1;
    let mut carry = 0;
    for (group, digit) in output[..groups].iter_mut().enumerate() {
        let offset = group * width;
        let source = offset / 8;
        let mut raw = if source < 32 {
            usize::from(bytes[31 - source])
        } else {
            0
        };
        if source + 1 < 32 {
            raw |= usize::from(bytes[30 - source]) << 8;
        }
        let value = ((raw >> (offset % 8)) & mask) + carry;
        carry = usize::from(value >= 1 << (width - 1));
        *digit = (value as i16 - (carry << width) as i16) as u8;
    }
    debug_assert_eq!(carry, 0);
}

fn prepare_byte_digits(terms: &[Term], scratch: &mut Workspace<'_>, width: usize, groups: usize) {
    for (i, term) in terms.iter().enumerate() {
        scratch.affine[i] = PublicSimdAffine::from_affine(&term.point);
        recode_byte_digits(
            &term.scalar.to_bytes().into(),
            &mut scratch.encodings[i],
            width,
            groups,
        );
    }
}

#[inline(always)]
fn signed_digit<const BYTE_DIGITS: bool>(
    bytes: &EncodedScalar,
    group: usize,
    width: usize,
) -> (usize, bool) {
    if BYTE_DIGITS {
        let digit = bytes[group] as i8;
        (usize::from(digit.unsigned_abs()), digit < 0)
    } else {
        let digit = msm::digit(bytes, group * width, width);
        let negative = digit & (1 << (width - 1)) != 0;
        (
            if negative {
                (1 << width) - digit
            } else {
                digit
            },
            negative,
        )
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
    let (doubled, tripled) = running.double_and_triple();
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
        weighted_msm_bucket_chains::<true, false, false>(terms, scratch, config, bits)
    } else {
        weighted_msm_bucket_chains::<false, false, false>(terms, scratch, config, bits)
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
    // The certificate's bounded W6/W7 schedules fit one signed digit per byte.
    // Select the encoding once; neither bucket scan carries a format branch.
    // Narrow windows retain the packed representation when more digits need to
    // fit, and standard/full-width GLV calls always retain their original path.
    let byte_digits = bits.div_ceil(usize::from(window.bits())) <= msm::ENCODING_BYTES;
    match (terms.len() <= 8 * config.buckets(), byte_digits) {
        (true, true) => {
            weighted_msm_bucket_chains::<true, true, true>(terms, scratch, config, bits)
        }
        (false, true) => {
            weighted_msm_bucket_chains::<false, true, true>(terms, scratch, config, bits)
        }
        (true, false) => {
            weighted_msm_bucket_chains::<true, true, false>(terms, scratch, config, bits)
        }
        (false, false) => {
            weighted_msm_bucket_chains::<false, true, false>(terms, scratch, config, bits)
        }
    }
}

// Each descriptor is (affine index << 1) | sign. 2002 GLV slots fit in
// u16 without using the sentinel; links always point to an earlier input.
const NO_LINK: u16 = u16::MAX;
const _: () = assert!(8 * msm::MAX_TERMS < u16::MAX as usize);

fn longest_chain_order<const HEADS: usize, const LINKS: usize>(
    heads: &[u16; HEADS],
    links: &[u16; LINKS],
    highest: usize,
    order: &mut [u32; HEADS],
) -> usize {
    const {
        assert!(HEADS <= u16::MAX as usize && LINKS <= u16::MAX as usize);
    }
    let mut used = 0;
    for (bucket, head) in heads[..highest].iter().enumerate() {
        let mut entry = *head;
        let mut length = 0u32;
        while entry != NO_LINK {
            length += 1;
            entry = links[usize::from(entry >> 1)];
        }
        if length != 0 {
            // Private head/link capacities fit u16. Sorting packed keys avoids
            // point reads or comparator lookups into the chain graph.
            order[used] = (length << 16) | bucket as u32;
            used += 1;
        }
    }
    order[..used].sort_unstable();
    used
}

fn accumulate_chains<
    const AFFINITY: bool,
    const LONGEST: bool,
    const HEADS: usize,
    const LINKS: usize,
>(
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

    // Only the bounded MSM selects this candidate. The affine-first pass has
    // already removed its cheap second assignments, so order the actual
    // remaining work. Descending lengths reduce the final underfilled rounds.
    // Default/full-width and four-column controls keep their original order.
    let mut order = [0u32; HEADS];
    let ordered = if LONGEST {
        longest_chain_order(heads, links, highest, &mut order)
    } else {
        0
    };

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
            let bucket = if LONGEST {
                if next == ordered {
                    continue;
                }
                (order[ordered - next - 1] & 0xffff) as usize
            } else {
                while next < highest && heads[next] == NO_LINK {
                    next += 1;
                }
                if next == highest {
                    continue;
                }
                next
            };
            buckets[lane] = bucket;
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
        #[cfg(feature = "wasm-msm-xyzz")]
        point.add_affine_masked_indexed_assign(scratch.affine, &inputs, active, negative);
        #[cfg(not(feature = "wasm-msm-xyzz"))]
        {
            point = point.add_affine_masked_indexed(scratch.affine, &inputs, active, negative);
        }
        stats.vector_mixed_calls += 1;
        stats.mixed_lanes += active.count_ones() as usize;
        if finish != 0 {
            point.scatter_masked(scratch.buckets, &buckets, finish);
            active &= !finish;
            // Finished lanes retain bounded coordinates. Masked additions
            // preserve them, no later scatter reads an inactive lane, and a
            // refill overwrites the lane before it becomes active again.
        }
    }
}

fn weighted_msm_bucket_chains<
    const AFFINITY: bool,
    const LONGEST: bool,
    const BYTE_DIGITS: bool,
>(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    config: Config,
    bits: usize,
) -> Result<(PublicSimdPoint, Stats), msm::Error> {
    if !scratch.supports(terms.len(), config) {
        return Err(msm::Error::Capacity);
    }
    let used = config.encodings(terms.len());
    let width = usize::from(config.window.bits());
    let groups = bits.div_ceil(width);
    if BYTE_DIGITS {
        debug_assert!(!config.glv);
        prepare_byte_digits(terms, scratch, width, groups);
    } else {
        prepare_terms(terms, scratch, config, bits);
    }
    // The declared bound can widen after equal bases are folded even when
    // almost all actual top digits remain tiny. Size the four-way sharding
    // from the exact recoded magnitudes, including signs and final carry,
    // rather than from the unused capacity of the top window.
    let top_maximum = scratch.encodings[..used]
        .iter()
        .map(|bytes| signed_digit::<BYTE_DIGITS>(bytes, groups - 1, width).0)
        .max()
        .unwrap_or(0);
    let top_fits_shards = 4 * top_maximum <= config.buckets();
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
        let shard_top = group + 1 == groups && top_fits_shards;
        stats.sharded_top_groups += usize::from(shard_top);
        let mut next_shard = 0;
        let mut occupied = [0u64; 2];
        let mut heads = [NO_LINK; 128];
        let mut highest = 0;
        for i in 0..used {
            let bytes = &scratch.encodings[i];
            let (magnitude, digit_negative) = signed_digit::<BYTE_DIGITS>(bytes, group, width);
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
        accumulate_chains::<AFFINITY, LONGEST, 128, { 2 * msm::MAX_TERMS }>(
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
            accumulate_chains::<true, false, 512, { 4 * msm::MAX_TERMS }>(
                scratch, &mut heads, &links, highest, &mut stats,
            );
        } else {
            accumulate_chains::<false, false, 512, { 4 * msm::MAX_TERMS }>(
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
#[path = "simd_msm/byte_digits_tests.rs"]
mod byte_digits_tests;

#[cfg(test)]
#[path = "simd_msm/adversarial_tests.rs"]
mod adversarial_tests;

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

    fn chain_lifecycle<const AFFINITY: bool, const LONGEST: bool>(form: usize) {
        let lengths = [0usize, 1, 3, 8, 2, 7, 1, 11];
        let mut links = [NO_LINK; 64];
        let mut heads = [NO_LINK; 8];
        let mut encodings = [];
        let mut affine = [PublicSimdAffine::IDENTITY; 64];
        let mut buckets = [PublicSimdPoint::IDENTITY; 8];
        let mut expected = [ProjectivePoint::IDENTITY; 8];
        let mut next = 0;
        for (bucket, length) in lengths.into_iter().enumerate() {
            let base = ProjectivePoint::GENERATOR * Scalar::from((bucket + 1) as u64);
            expected[bucket] = if form == 2 || form == 0 && bucket % 3 == 0 {
                ProjectivePoint::IDENTITY
            } else {
                base
            };
            buckets[bucket] = PublicSimdPoint::from_affine(
                &PublicSimdAffine::from_affine(&expected[bucket].to_affine()),
                false,
            );
            for turn in 0..length {
                let input = if form == 2 {
                    ProjectivePoint::IDENTITY
                } else if form == 1 {
                    match turn % 3 {
                        0 => -base,
                        1 => base,
                        _ => ProjectivePoint::IDENTITY,
                    }
                } else {
                    match (turn + bucket) % 4 {
                        0 => base,
                        1 => -base,
                        2 => ProjectivePoint::IDENTITY,
                        _ => base.double(),
                    }
                };
                let negative = form == 0 && (turn + bucket) % 3 == 0;
                affine[next] = PublicSimdAffine::from_affine(&input.to_affine());
                links[next] = heads[bucket];
                heads[bucket] = ((next as u16) << 1) | u16::from(negative);
                expected[bucket] += if negative { -input } else { input };
                next += 1;
            }
        }
        let mut scratch = Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        };
        let mut stats = Stats::default();
        accumulate_chains::<AFFINITY, LONGEST, 8, 64>(
            &mut scratch,
            &mut heads,
            &links,
            8,
            &mut stats,
        );
        assert!(heads.iter().all(|head| *head == NO_LINK));
        assert_eq!(stats.mixed_lanes, lengths.iter().sum::<usize>());
        for (bucket, expected) in expected.iter().enumerate() {
            assert_eq!(
                scratch.buckets[bucket].to_projective(),
                *expected,
                "affinity{AFFINITY}/longest{LONGEST}/form{form}/bucket{bucket}"
            );
        }
    }

    #[test]
    fn finished_chain_lanes_remain_masked_through_reactivation_and_cancellation() {
        for form in 0..3 {
            chain_lifecycle::<false, false>(form);
            chain_lifecycle::<true, false>(form);
            chain_lifecycle::<false, true>(form);
            chain_lifecycle::<true, true>(form);
        }
    }

    fn unequal_chain_schedule<const AFFINITY: bool, const LONGEST: bool>() -> Stats {
        let lengths = [10usize, 10, 1, 1, 1, 1, 10, 10];
        let mut links = [NO_LINK; 64];
        let mut heads = [NO_LINK; 8];
        let mut encodings = [];
        let generator = ProjectivePoint::GENERATOR;
        let affine_g = PublicSimdAffine::from_affine(&AffinePoint::GENERATOR);
        let mut affine = [affine_g; 64];
        let mut buckets = [PublicSimdPoint::IDENTITY; 8];
        let mut expected = [ProjectivePoint::IDENTITY; 8];
        let mut input = 0;
        for (bucket, length) in lengths.into_iter().enumerate() {
            expected[bucket] = generator * Scalar::from((bucket + 1) as u64);
            buckets[bucket] = PublicSimdPoint::from_affine(
                &PublicSimdAffine::from_affine(&expected[bucket].to_affine()),
                false,
            );
            for turn in 0..length + usize::from(AFFINITY) {
                let negative = (bucket + turn) % 2 == 0;
                links[input] = heads[bucket];
                heads[bucket] = ((input as u16) << 1) | u16::from(negative);
                expected[bucket] += if negative { -generator } else { generator };
                input += 1;
            }
        }
        let mut scratch = Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        };
        let mut stats = Stats::default();
        accumulate_chains::<AFFINITY, LONGEST, 8, 64>(
            &mut scratch,
            &mut heads,
            &links,
            8,
            &mut stats,
        );
        assert!(heads.iter().all(|head| *head == NO_LINK));
        assert_eq!(stats.mixed_lanes, input);
        for (bucket, expected) in expected.iter().enumerate() {
            assert_eq!(
                scratch.buckets[bucket].to_projective(),
                *expected,
                "affinity{AFFINITY}/longest{LONGEST}/bucket{bucket}"
            );
        }
        stats
    }

    #[test]
    fn longest_first_chains_preserve_results_and_reduce_underfilled_tail_rounds() {
        let original = unequal_chain_schedule::<false, false>();
        let ordered = unequal_chain_schedule::<false, true>();
        assert_eq!(ordered.vector_mixed_calls + 1, original.vector_mixed_calls);
        assert_eq!(ordered.mixed_lanes, original.mixed_lanes);
        let original = unequal_chain_schedule::<true, false>();
        let ordered = unequal_chain_schedule::<true, true>();
        assert_eq!(ordered.vector_mixed_calls + 1, original.vector_mixed_calls);
        assert_eq!(ordered.mixed_lanes, original.mixed_lanes);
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
    fn top_shards_follow_actual_digits_after_wider_bounds_and_at_capacity_edges() {
        for scalar_bits in [150, 151, 152] {
            let terms: Vec<_> = original_terms(217)
                .into_iter()
                .enumerate()
                .map(|(i, term)| Term {
                    point: if i == 0 {
                        AffinePoint::GENERATOR
                    } else {
                        term.point
                    },
                    scalar: if i == 0 {
                        maximal(scalar_bits)
                    } else {
                        maximal(147)
                    },
                })
                .collect();
            let expected = terms.iter().fold(ProjectivePoint::IDENTITY, |sum, term| {
                sum + term.point * term.scalar
            });
            for width in 2..=8 {
                let window = Window::new(width).unwrap();
                with_scratch(terms.len(), window, false, |scratch| {
                    let (actual, stats) = weighted_msm_bounded_with_stats_vartime(
                        &terms,
                        scratch,
                        window,
                        scalar_bits,
                    )
                    .unwrap();
                    assert_eq!(
                        actual.to_projective(),
                        expected,
                        "bits{scalar_bits}/w{width}"
                    );
                    if width == 7 {
                        // Top magnitudes are respectively 8,16,32. Four
                        // shards fit exactly at 16, and must not fit at 32.
                        assert_eq!(stats.sharded_top_groups, usize::from(scalar_bits <= 151));
                        let groups = (scalar_bits + 2).div_ceil(7);
                        let remaining = scalar_bits + 2 - (groups - 1) * 7;
                        assert!(4 * (1usize << remaining) > 64);
                    }
                    let (one, _) = weighted_msm_bounded_with_stats_vartime(
                        &terms[..1],
                        scratch,
                        window,
                        scalar_bits,
                    )
                    .unwrap();
                    assert_eq!(
                        one.to_projective(),
                        ProjectivePoint::GENERATOR * maximal(scalar_bits)
                    );
                    let (zero, stats) = weighted_msm_bounded_with_stats_vartime(
                        &[Term::ZERO; 5],
                        scratch,
                        window,
                        scalar_bits,
                    )
                    .unwrap();
                    assert!(zero.is_identity());
                    assert_eq!(stats.sharded_top_groups, 1);
                    let (empty, stats) =
                        weighted_msm_bounded_with_stats_vartime(&[], scratch, window, scalar_bits)
                            .unwrap();
                    assert!(empty.is_identity());
                    assert_eq!(stats.sharded_top_groups, 1);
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
