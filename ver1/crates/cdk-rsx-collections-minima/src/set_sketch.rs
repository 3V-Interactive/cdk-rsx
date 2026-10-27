//! SetSketch with independent exponential hashes (Ertl, 2021, equation 6).
//!
//! This is the uncorrelated SetSketch distribution, without the ordered-update
//! acceleration. An observation hashes every register; a conservative page
//! bound skips logarithms for candidates that cannot increase it. Registers are LE u16;
//! the base is `BASE_MILLI / 1000`, the exponential rate is 20, and values are
//! clamped to `0..=MAX_RANK`. Estimation uses Appendix B's corrected estimator
//! and Section 3.2's one-dimensional joint likelihood, not HLL or inclusion /
//! exclusion. There is no membership, enumeration, deletion or exact count API.
//!
//! The 52-bit midpoint exponential variates are deterministic from pinned
//! XXH64. Statistical accuracy assumes uniform hashes and is not an adversarial
//! bound. Very large cardinalities eventually exhaust that finite hash source.
//! Every nonempty allocation owns at least one complete 64 KiB block, regardless
//! of the register payload. Scratch is exactly the caller's borrowed workspace;
//! joint queries / merges require a second borrowed node buffer.
//!
//! Independently implemented from <https://arxiv.org/abs/2101.00314v3>.
//! See `set_sketch_provenance.md`; no research-only reference code is included.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("set_sketch.rs");

use crate::hash::{XXH64_POLICY, Xxh64Pair, Xxh64Word, hash_key};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetSketchStatus {
    Estimated,
    RegisterRangeSaturated,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetSketchEstimate {
    pub estimate: f64,
    pub nominal_relative_error: f64,
    pub zero_registers: u32,
    pub saturated_registers: u32,
    pub status: SetSketchStatus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SetSketchUpdate {
    pub registers_increased: u32,
    pub pages_read: u32,
    pub pages_written: u32,
}

pub const SET_SKETCH_MAX_BATCH: usize = 4096;
pub const SET_SKETCH_MAX_JOINT_BATCH: usize = 4096;

/// Caller-owned transient preparation, overwritten for every admitted key.
/// It holds only a prepared hash lane, with no retained collection authority.
pub struct SetSketchBatchEntry {
    hashes: Xxh64Pair,
}
impl Default for SetSketchBatchEntry {
    fn default() -> Self {
        Self {
            hashes: Xxh64Pair::new(0, 0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SetSketchJointEstimate {
    pub left: f64,
    pub right: f64,
    pub union: f64,
    pub intersection: f64,
    /// By convention two empty sets have Jaccard similarity one.
    pub jaccard: f64,
    pub left_greater_registers: u32,
    pub right_greater_registers: u32,
    pub equal_registers: u32,
}

/// Move-only retained descriptor; no provider, ordinary allocator container,
/// register cache, function pointer or borrowed workspace is retained.
/// `M` is bounded to 32,768, so the LE u16 payload is at most one 64 KiB block.
///
/// ```compile_fail
/// use cdk_rsx_collections_minima::{Arena, set_sketch::SetSketch};
/// use cdk_rsx_platform::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let _ = SetSketch::<u64, 0>::new(&mut arena, 0);
/// ```
#[repr(C)]
pub struct SetSketch<
    K: FixedKey,
    const M: usize = 1024,
    const BASE_MILLI: u32 = 1001,
    const MAX_RANK: u16 = 65_535,
> {
    collection: Collection,
    seed: u64,
    key: PhantomData<fn() -> K>,
}

// SAFETY: Collection owns retained Nyxus authority and blocks; remaining fields
// are inline integers / a non-owning phantom. No K instance is persisted.
unsafe impl<K: FixedKey, const M: usize, const B: u32, const Q: u16> NyxusData
    for SetSketch<K, M, B, Q>
{
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey, const M: usize, const B: u32, const Q: u16> SetSketch<K, M, B, Q> {
    pub const REGISTER_COUNT: usize = {
        assert!(M >= 16 && M <= 32_768, "SetSketch M must be in 16..=32768");
        assert!(
            B >= 1001 && B <= 2000,
            "SetSketch base must be in 1.001..=2"
        );
        assert!(Q >= 2, "SetSketch maximum rank must be at least two");
        M
    };
    pub const PAYLOAD_BYTES: usize = Self::REGISTER_COUNT * 2;
    pub const PAGE_COUNT: usize = Self::PAYLOAD_BYTES.div_ceil(NODE_BYTES);
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaSetSketch/IndependentExponential/CorrectedCardinality/JointML/v1",
        &["LE-u16/register-max/rate20/xxh64(key);xxh64(LE-keyhash,LE-register)/52-midpoint"],
        &[
            SOURCE_POLICY,
            K::CONTRACT,
            XXH64_POLICY,
            crate::width_contract("set-sketch-registers", Self::REGISTER_COUNT, &[]),
            crate::width_contract("set-sketch-base-milli", B as usize, &[]),
            crate::width_contract("set-sketch-max-rank", Q as usize, &[]),
            crate::MINIMA_POLICY,
        ],
    );

    pub fn new(storage: &mut dyn Storage, seed: u64) -> Result<Self> {
        const {
            assert!(M >= 16 && M <= 32_768, "SetSketch M must be in 16..=32768");
            assert!(
                B >= 1001 && B <= 2000,
                "SetSketch base must be in 1.001..=2"
            );
            assert!(Q >= 2, "SetSketch maximum rank must be at least two");
            assert!(K::WIDTH <= NODE_BYTES, "SetSketch key exceeds workspace");
        }
        Ok(Self {
            collection: Collection::new(storage)?,
            seed,
            key: PhantomData,
        })
    }

    pub const fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub fn allocated_blocks(&self) -> usize {
        self.collection.block_count()
    }
    pub fn base() -> f64 {
        B as f64 / 1000.0
    }
    pub fn nominal_relative_error() -> f64 {
        let b = Self::base();
        (((b + 1.0) / (b - 1.0) * b.ln() - 1.0) / M as f64).sqrt()
    }

    /// O(M) independent-hash update. Reads each used node once; only changed
    /// nodes are written. Duplicate observations produce no further writes.
    pub fn observe(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace<'_>,
    ) -> Result<SetSketchUpdate> {
        self.collection.validate(storage)?;
        let key_hash = hash_key(key, self.seed, workspace);
        let hashes = Xxh64Pair::new(key_hash, self.seed ^ 0x5365_7453_6b65_7463);
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)?;
        let mut stats = SetSketchUpdate::default();
        let log_base = Self::base().ln();
        for page in 0..Self::PAGE_COUNT {
            let first = page * (NODE_BYTES / 2);
            let used = (M - first).min(NODE_BYTES / 2);
            self.collection
                .read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut workspace.bytes_mut()[..used * 2],
                )
                .expect("SetSketch admitted observation read");
            stats.pages_read += 1;
            let bytes = workspace.bytes_mut();
            let minimum = bytes[..used * 2]
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes(pair.try_into().unwrap()))
                .min()
                .unwrap();
            let cutoff = Self::uniform_cutoff(minimum, log_base);
            let mut changed = false;
            for register in 0..used {
                let offset = register * 2;
                let old = u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap());
                assert!(old <= Q, "corrupt SetSketch rank");
                if old == Q {
                    continue;
                }
                let hash = hashes.hash((first + register) as u64);
                let uniform = ((hash >> 12) as f64 + 0.5) * (1.0 / 4_503_599_627_370_496.0);
                if uniform > cutoff {
                    continue;
                }
                let rank = Self::rank(uniform, log_base);
                if rank > old {
                    bytes[offset..offset + 2].copy_from_slice(&rank.to_le_bytes());
                    stats.registers_increased += 1;
                    changed = true;
                }
            }
            if changed {
                self.collection
                    .write_at(
                        storage,
                        (page * NODE_BYTES) as u64,
                        &workspace.bytes()[..used * 2],
                    )
                    .expect("SetSketch admitted observation write");
                stats.pages_written += 1;
            }
        }
        Ok(stats)
    }

    /// Apply at most 4096 keys with reusable caller-owned preparation. Each
    /// active payload page is read/written at most once. For every register,
    /// keys retain their input order, so `registers_increased` equals the sum
    /// of the scalar increases, including intermediate increases. Page counts
    /// describe actual batch traffic. Hashes/ranks and max-union are unchanged.
    pub fn observe_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        scratch: &mut [SetSketchBatchEntry],
        workspace: &mut Workspace<'_>,
    ) -> Result<SetSketchUpdate> {
        if keys.len() > SET_SKETCH_MAX_BATCH || scratch.len() < keys.len() {
            return Err(Error::Capacity);
        }
        self.collection.validate(storage)?;
        let scratch = &mut scratch[..keys.len()];
        for (entry, key) in scratch.iter_mut().zip(keys) {
            let key_hash = hash_key(key, self.seed, workspace);
            entry.hashes = Xxh64Pair::new(key_hash, self.seed ^ 0x5365_7453_6b65_7463);
        }
        let mut stats = SetSketchUpdate::default();
        if keys.is_empty() {
            return Ok(stats);
        }
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)
            .expect("SetSketch admitted batch allocation");
        let log_base = Self::base().ln();
        for page in 0..Self::PAGE_COUNT {
            let first = page * (NODE_BYTES / 2);
            let used = (M - first).min(NODE_BYTES / 2);
            self.collection
                .read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut workspace.bytes_mut()[..used * 2],
                )
                .expect("SetSketch admitted batch read");
            stats.pages_read += 1;
            let bytes = workspace.bytes_mut();
            let minimum = bytes[..used * 2]
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes(pair.try_into().unwrap()))
                .min()
                .unwrap();
            let page_cutoff = Self::uniform_cutoff(minimum, log_base);
            let mut changed = false;
            for register in 0..used {
                let at = register * 2;
                let mut old = u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
                assert!(old <= Q, "corrupt SetSketch rank");
                let index_hash = Xxh64Word::new((first + register) as u64);
                // Start with the already computed page bound. Tighten only
                // after an actual increase: duplicate batches add no exp calls
                // or rank-indexed cache, while fresh batches need not keep
                // evaluating logarithms against their initial zero minimum.
                let mut cutoff = page_cutoff;
                for entry in scratch.iter() {
                    if old == Q {
                        break;
                    }
                    let hash = entry.hashes.hash_prepared_second(&index_hash);
                    let uniform = ((hash >> 12) as f64 + 0.5) * (1.0 / 4_503_599_627_370_496.0);
                    if uniform > cutoff {
                        continue;
                    }
                    let rank = Self::rank(uniform, log_base);
                    if rank > old {
                        old = rank;
                        stats.registers_increased += 1;
                        changed = true;
                        if rank == Q {
                            break;
                        }
                        if keys.len() > 1 {
                            cutoff = Self::uniform_cutoff(rank, log_base);
                        }
                    }
                }
                bytes[at..at + 2].copy_from_slice(&old.to_le_bytes());
            }
            if changed {
                self.collection
                    .write_at(
                        storage,
                        (page * NODE_BYTES) as u64,
                        &workspace.bytes()[..used * 2],
                    )
                    .expect("SetSketch admitted batch write");
                stats.pages_written += 1;
            }
        }
        Ok(stats)
    }

    /// Appendix B's finite-register corrected cardinality estimator. No
    /// histogram or heap scratch is needed: one scan collects its sufficient
    /// sum, zero count and saturated count. Series have an explicit work bound.
    pub fn estimate(
        &self,
        storage: &dyn Storage,
        workspace: &mut Workspace<'_>,
    ) -> Result<SetSketchEstimate> {
        self.collection.validate(storage)?;
        let mut sums = EstimateSums::default();
        if self.allocated_blocks() == 0 {
            sums.zero = M as u32;
        } else {
            let log_base = Self::base().ln();
            for page in 0..Self::PAGE_COUNT {
                let used = (M - page * (NODE_BYTES / 2)).min(NODE_BYTES / 2);
                self.collection.read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut workspace.bytes_mut()[..used * 2],
                )?;
                for pair in workspace.bytes()[..used * 2].chunks_exact(2) {
                    let rank = u16::from_le_bytes(pair.try_into().unwrap());
                    sums.add(rank, Q, log_base)?;
                }
            }
        }
        Ok(Self::estimate_sums(sums))
    }

    fn estimate_sums(sums: EstimateSums) -> SetSketchEstimate {
        let (estimate, status) = if sums.zero == M as u32 {
            (0.0, SetSketchStatus::Estimated)
        } else if sums.saturated == M as u32 {
            (f64::INFINITY, SetSketchStatus::RegisterRangeSaturated)
        } else {
            let b = Self::base();
            let m = M as f64;
            let denominator = m * sigma(b, f64::from(sums.zero) / m)
                + sums.sum
                + m * (-f64::from(Q - 1) * b.ln()).exp()
                    * tau(b, 1.0 - f64::from(sums.saturated) / m);
            (
                m * (1.0 - 1.0 / b) / (20.0 * b.ln() * denominator),
                SetSketchStatus::Estimated,
            )
        };
        SetSketchEstimate {
            estimate,
            nominal_relative_error: Self::nominal_relative_error(),
            zero_registers: sums.zero,
            saturated_registers: sums.saturated,
            status,
        }
    }

    /// Section 3.2's joint likelihood, using the two corrected cardinalities.
    /// Returns a bounded optimization result, with the paper's approximation
    /// for b<=2. Joint estimation rejects register saturation before interpreting
    /// the comparisons; it does not infer overlap by inclusion / exclusion.
    pub fn joint<QK: FixedKey, const N: usize, const C: u32, const R: u16>(
        &self,
        storage: &dyn Storage,
        other: &SetSketch<QK, N, C, R>,
        other_workspace: &mut Workspace<'_>,
        workspace: &mut Workspace<'_>,
    ) -> Result<SetSketchJointEstimate> {
        self.compatible(other)?;
        self.collection.validate(storage)?;
        other.collection.validate(storage)?;
        let mut left_sums = EstimateSums::default();
        let mut right_sums = EstimateSums::default();
        let log_base = Self::base().ln();
        let mut counts = [0u32; 3];
        let mut equal_prefix = true;
        for page in 0..Self::PAGE_COUNT {
            let used = (M - page * (NODE_BYTES / 2)).min(NODE_BYTES / 2);
            let left_bytes = if self.allocated_blocks() == 0 {
                None
            } else {
                self.collection.read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut workspace.bytes_mut()[..used * 2],
                )?;
                Some(workspace.bytes())
            };
            let right_bytes = if other.allocated_blocks() == 0 {
                None
            } else {
                other.collection.read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut other_workspace.bytes_mut()[..used * 2],
                )?;
                Some(other_workspace.bytes())
            };
            if equal_prefix
                && match (left_bytes, right_bytes) {
                    (Some(left), Some(right)) => left[..used * 2] == right[..used * 2],
                    (None, None) => true,
                    _ => false,
                }
            {
                // Byte equality proves the same register terms. Accumulate
                // only the left prefix, retaining its original addition order.
                if let Some(bytes) = left_bytes {
                    for pair in bytes[..used * 2].chunks_exact(2) {
                        left_sums.add(u16::from_le_bytes(pair.try_into().unwrap()), Q, log_base)?;
                    }
                } else {
                    left_sums.zero += used as u32;
                }
                counts[2] += used as u32;
                continue;
            }
            if equal_prefix {
                // The skipped right prefix is bit-for-bit this exact partial
                // sum, not a reassociated sum of per-page cardinalities.
                right_sums = left_sums;
                equal_prefix = false;
            }
            for register in 0..used {
                let at = register * 2;
                let a = left_bytes.map_or(0, |bytes| {
                    u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
                });
                let b = right_bytes.map_or(0, |bytes| {
                    u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
                });
                left_sums.add(a, Q, log_base)?;
                right_sums.add(b, Q, log_base)?;
                counts[match a.cmp(&b) {
                    core::cmp::Ordering::Greater => 0,
                    core::cmp::Ordering::Less => 1,
                    core::cmp::Ordering::Equal => 2,
                }] += 1;
            }
        }
        if equal_prefix {
            right_sums = left_sums;
        }
        if left_sums.saturated != 0 || right_sums.saturated != 0 {
            return Err(Error::InvalidInput("SetSketch joint saturated registers"));
        }
        let left = Self::estimate_sums(left_sums);
        let right = if equal_prefix {
            left
        } else {
            Self::estimate_sums(right_sums)
        };
        Ok(Self::joint_estimate(left.estimate, right.estimate, counts))
    }

    /// Compare one cohort with at most 4096 others, preserving their order and
    /// duplicates. The reference payload and corrected cardinality are read and
    /// calculated once. Each peer retains the scalar joint estimator's register
    /// order, comparisons and likelihood; no stable payload is cached.
    ///
    /// A singleton uses `joint`. References fitting one node reuse the supplied
    /// second workspace; larger references allocate at most 64 KiB of transient
    /// bytes. The explicit scratch form lets callers reuse those bytes too.
    pub fn joint_many<QK: FixedKey, const N: usize, const C: u32, const R: u16>(
        &self,
        storage: &dyn Storage,
        others: &[&SetSketch<QK, N, C, R>],
        output: &mut [SetSketchJointEstimate],
        other_workspace: &mut Workspace<'_>,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if others.len() > SET_SKETCH_MAX_JOINT_BATCH {
            return Err(Error::Capacity);
        }
        if output.len() != others.len() {
            return Err(Error::Bounds);
        }
        if others.is_empty() {
            return self.collection.validate(storage);
        }
        if others.len() == 1 {
            output[0] = self.joint(storage, others[0], other_workspace, workspace)?;
            return Ok(());
        }
        if Self::PAYLOAD_BYTES <= NODE_BYTES {
            return self.joint_many_with_scratch(
                storage,
                others,
                output,
                other_workspace.bytes_mut(),
                workspace,
            );
        }
        let mut reference = Vec::new();
        reference
            .try_reserve_exact(Self::PAYLOAD_BYTES)
            .map_err(|_| Error::Capacity)?;
        reference.resize(Self::PAYLOAD_BYTES, 0);
        self.joint_many_with_scratch(storage, others, output, &mut reference, workspace)
    }

    /// Joint estimates with at least `PAYLOAD_BYTES` reusable reference bytes.
    /// Only that scratch prefix is overwritten; no authority is retained in it.
    /// Capacity, lengths, all contracts, seeds and providers are checked before
    /// output changes. A later read, corrupt rank or saturation error can leave
    /// a completed prefix in output. The operation never writes stable state.
    pub fn joint_many_with_scratch<QK: FixedKey, const N: usize, const C: u32, const R: u16>(
        &self,
        storage: &dyn Storage,
        others: &[&SetSketch<QK, N, C, R>],
        output: &mut [SetSketchJointEstimate],
        reference: &mut [u8],
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if others.len() > SET_SKETCH_MAX_JOINT_BATCH {
            return Err(Error::Capacity);
        }
        if output.len() != others.len() || reference.len() < Self::PAYLOAD_BYTES {
            return Err(Error::Bounds);
        }
        self.collection.validate(storage)?;
        for other in others {
            self.compatible(other)?;
            other.collection.validate(storage)?;
        }
        if others.is_empty() {
            return Ok(());
        }
        let reference = &mut reference[..Self::PAYLOAD_BYTES];
        if self.allocated_blocks() == 0 {
            reference.fill(0);
        } else {
            for (page, bytes) in reference.chunks_mut(NODE_BYTES).enumerate() {
                self.collection
                    .read_at(storage, (page * NODE_BYTES) as u64, bytes)?;
            }
        }
        let log_base = Self::base().ln();
        let mut left_sums = EstimateSums::default();
        for pair in reference.chunks_exact(2) {
            left_sums.add(u16::from_le_bytes(pair.try_into().unwrap()), Q, log_base)?;
        }
        if left_sums.saturated != 0 {
            return Err(Error::InvalidInput("SetSketch joint saturated registers"));
        }
        let left = Self::estimate_sums(left_sums).estimate;
        for (other, result) in others.iter().zip(output) {
            let mut right_sums = EstimateSums::default();
            let mut counts = [0u32; 3];
            let mut equal_prefix = true;
            for (page, left_bytes) in reference.chunks(NODE_BYTES).enumerate() {
                let right_bytes = if other.allocated_blocks() == 0 {
                    None
                } else {
                    other.collection.read_at(
                        storage,
                        (page * NODE_BYTES) as u64,
                        &mut workspace.bytes_mut()[..left_bytes.len()],
                    )?;
                    Some(workspace.bytes())
                };
                if equal_prefix
                    && right_bytes.is_some_and(|bytes| bytes[..left_bytes.len()] == *left_bytes)
                {
                    // Reference validation already proved every equal rank.
                    // No stable reread, exponential table or peer copy needed.
                    counts[2] += (left_bytes.len() / 2) as u32;
                    continue;
                }
                if equal_prefix {
                    // Only a later differing page needs the omitted terms.
                    // Replay saved bytes once in the old register order; every
                    // right-hand exponential is still evaluated at most once.
                    for pair in reference[..page * NODE_BYTES].chunks_exact(2) {
                        right_sums.add(
                            u16::from_le_bytes(pair.try_into().unwrap()),
                            Q,
                            log_base,
                        )?;
                    }
                    equal_prefix = false;
                }
                for (register, pair) in left_bytes.chunks_exact(2).enumerate() {
                    let a = u16::from_le_bytes(pair.try_into().unwrap());
                    let at = register * 2;
                    let b = right_bytes.map_or(0, |bytes| {
                        u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
                    });
                    right_sums.add(b, Q, log_base)?;
                    counts[match a.cmp(&b) {
                        core::cmp::Ordering::Greater => 0,
                        core::cmp::Ordering::Less => 1,
                        core::cmp::Ordering::Equal => 2,
                    }] += 1;
                }
            }
            if equal_prefix {
                right_sums = left_sums;
            }
            if right_sums.saturated != 0 {
                return Err(Error::InvalidInput("SetSketch joint saturated registers"));
            }
            let right = if equal_prefix {
                left
            } else {
                Self::estimate_sums(right_sums).estimate
            };
            *result = Self::joint_estimate(left, right, counts);
        }
        Ok(())
    }

    fn joint_estimate(a: f64, b: f64, counts: [u32; 3]) -> SetSketchJointEstimate {
        let jaccard = if a == 0.0 || b == 0.0 {
            if a == b { 1.0 } else { 0.0 }
        } else {
            joint_maximum(Self::base(), a / (a + b), counts)
        };
        let union = (a + b) / (1.0 + jaccard);
        SetSketchJointEstimate {
            left: a,
            right: b,
            union,
            intersection: union * jaccard,
            jaccard,
            left_greater_registers: counts[0],
            right_greater_registers: counts[1],
            equal_registers: counts[2],
        }
    }

    /// Exact register union. Contract, seed and both authorities are checked
    /// before allocation or mutation. Two borrowed buffers bound transient work.
    pub fn merge<QK: FixedKey, const N: usize, const C: u32, const R: u16>(
        &mut self,
        storage: &mut dyn Storage,
        other: &SetSketch<QK, N, C, R>,
        other_workspace: &mut Workspace<'_>,
        workspace: &mut Workspace<'_>,
    ) -> Result<SetSketchUpdate> {
        self.compatible(other)?;
        self.collection.validate(storage)?;
        other.collection.validate(storage)?;
        let mut stats = SetSketchUpdate::default();
        if other.allocated_blocks() == 0 {
            return Ok(stats);
        }
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)?;
        for page in 0..Self::PAGE_COUNT {
            let used = (M - page * (NODE_BYTES / 2)).min(NODE_BYTES / 2);
            self.collection
                .read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut workspace.bytes_mut()[..used * 2],
                )
                .expect("SetSketch admitted merge destination read");
            other
                .collection
                .read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut other_workspace.bytes_mut()[..used * 2],
                )
                .expect("SetSketch admitted merge source read");
            let source = other_workspace.bytes();
            stats.pages_read += 2;
            let destination = workspace.bytes_mut();
            let mut changed = false;
            for (old, new) in destination[..used * 2]
                .chunks_exact_mut(2)
                .zip(source[..used * 2].chunks_exact(2))
            {
                let a = u16::from_le_bytes((&*old).try_into().unwrap());
                let b = u16::from_le_bytes(new.try_into().unwrap());
                assert!(a <= Q && b <= Q, "corrupt SetSketch rank");
                if b > a {
                    old.copy_from_slice(&b.to_le_bytes());
                    stats.registers_increased += 1;
                    changed = true;
                }
            }
            if changed {
                self.collection
                    .write_at(
                        storage,
                        (page * NODE_BYTES) as u64,
                        &workspace.bytes()[..used * 2],
                    )
                    .expect("SetSketch admitted merge write");
                stats.pages_written += 1;
            }
        }
        Ok(stats)
    }

    pub fn clear(&mut self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.truncate_nodes(storage, 0)
    }

    fn compatible<QK: FixedKey, const N: usize, const C: u32, const R: u16>(
        &self,
        other: &SetSketch<QK, N, C, R>,
    ) -> Result<()> {
        if Self::CONTRACT != SetSketch::<QK, N, C, R>::CONTRACT || self.seed != other.seed {
            Err(Error::InvalidInput(
                "incompatible SetSketch contract or seed",
            ))
        } else {
            Ok(())
        }
    }

    fn uniform_cutoff(minimum: u16, log_base: f64) -> f64 {
        // -ln(1-u) >= u. If u > 20*b^(-(minimum-1)), the exact
        // candidate is below minimum. One rank of slack protects the
        // floating-point comparison; possible increases keep the original
        // logarithms and rounding. No sampled values or keys are cached.
        20.0 * (-f64::from(minimum.saturating_sub(1)) * log_base).exp()
    }

    fn rank(uniform: f64, log_base: f64) -> u16 {
        // The 52-bit midpoints avoid both endpoints, including the largest
        // value 1-2^-53. Use U through -ln(1-U).
        let exponential = -(-uniform).ln_1p() / 20.0;
        (1.0 - exponential.ln() / log_base)
            .floor()
            .clamp(0.0, f64::from(Q)) as u16
    }
}

#[derive(Clone, Copy, Default)]
struct EstimateSums {
    sum: f64,
    zero: u32,
    saturated: u32,
}
impl EstimateSums {
    fn add(&mut self, rank: u16, maximum: u16, log_base: f64) -> Result<()> {
        if rank > maximum {
            return Err(Error::Corrupt("SetSketch rank"));
        }
        if rank == 0 {
            self.zero += 1;
        } else if rank == maximum {
            self.saturated += 1;
        } else {
            self.sum += (-f64::from(rank) * log_base).exp();
        }
        Ok(())
    }
}

// Appendix B, positive series forms. A minimum base of 1.001 and bounded M
// imply convergence well before 131,072 terms. There is no data-dependent
// unbounded retry or hidden lookup table.
fn sigma(b: f64, x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    if x == 1.0 {
        return f64::INFINITY;
    }
    let log_x = x.ln();
    let mut factor = 1.0;
    let mut sum = 0.0;
    for _ in 0..131_072 {
        let term = factor * (log_x * factor).exp() * (-(log_x * factor * (b - 1.0)).exp_m1());
        let next = sum + term;
        if next == sum {
            return sum;
        }
        sum = next;
        factor *= b;
    }
    panic!("SetSketch sigma convergence contract")
}

fn tau(b: f64, x: f64) -> f64 {
    if x == 0.0 || x == 1.0 {
        return 0.0;
    }
    let log_x = x.ln();
    let mut factor = 1.0 / b;
    let mut sum = 0.0;
    for _ in 0..131_072 {
        let term = factor * (log_x * factor).exp() * (-(log_x * factor * (b - 1.0)).exp_m1());
        let next = sum + term;
        if next == sum {
            return sum;
        }
        sum = next;
        factor /= b;
    }
    panic!("SetSketch tau convergence contract")
}

fn joint_maximum(b: f64, u: f64, counts: [u32; 3]) -> f64 {
    let v = 1.0 - u;
    let upper = (u / v).min(v / u);
    // Identical finite register estimates produce u=1/2. With only equality
    // observations, J=1 gives probability one and log-likelihood zero, the
    // exact upper bound. The old endpoint/tie loop therefore also selects 1.
    // Keep non-finite/extreme cardinality ratios on the ordinary arithmetic.
    if u == 0.5 && counts[0] == 0 && counts[1] == 0 && counts[2] != 0 {
        return 1.0;
    }
    let log_base = b.ln();
    let likelihood = |j: f64| {
        let p = |x: f64| -(-x.max(0.0) * (1.0 - 1.0 / b)).ln_1p() / log_base;
        let greater = p(u - v * j);
        let less = p(v - u * j);
        let probabilities = [greater, less, (1.0 - greater - less).max(0.0)];
        let mut value = 0.0;
        for (count, probability) in counts.into_iter().zip(probabilities) {
            if count != 0 {
                value += f64::from(count) * probability.ln();
            }
        }
        value
    };
    // Fixed-iteration ternary search is sufficient for the concave likelihood.
    // Endpoints are explicitly compared to retain exact empty/identical limits.
    let (mut low, mut high) = (0.0, upper);
    for _ in 0..100 {
        let a = low + (high - low) / 3.0;
        let c = high - (high - low) / 3.0;
        if likelihood(a) < likelihood(c) {
            if a.to_bits() == low.to_bits() && a.is_finite() {
                // The selected update leaves both bounds unchanged. All
                // remaining old iterations repeat the same comparison.
                break;
            }
            low = a;
        } else {
            if c.to_bits() == high.to_bits() && c.is_finite() {
                // Preserve the old '<' tie branch before checking its fixed
                // point; stopping on equal scores alone would be incorrect.
                break;
            }
            high = c;
        }
    }
    let mut best = (low + high) / 2.0;
    let mut best_value = likelihood(best);
    for candidate in [0.0, upper] {
        let value = likelihood(candidate);
        if value >= best_value {
            best = candidate;
            best_value = value;
        }
    }
    best
}

#[cfg(test)]
#[path = "set_sketch_tests.rs"]
mod tests;
