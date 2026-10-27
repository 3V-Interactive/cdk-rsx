//! Dense HyperLogLog with explicit stable access and Ertl's improved raw estimator.
//!
//! The storage contract is one byte per register in one exclusive 64 KiB block.
//! The highest P bits of pinned XXH64 select a register; the remaining bits give
//! the leading-zero rank, capped at 65-P. Keys use their exact `FixedKey` bytes.
//! Neither membership queries nor deletion can be derived from this sketch.
//!
//! Estimation follows Algorithm 6 of Otmar Ertl, *New cardinality estimation
//! algorithms for HyperLogLog sketches*, using a histogram and its sigma/tau
//! corrections: <https://oertl.github.io/hyperloglog-sketch-estimation-paper/paper/paper.pdf>.
//! The nominal relative error is 1.04/sqrt(m), a statistical reference rather
//! than a bound for any particular set or adversarial input.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("hll.rs");

use crate::hash::{XXH64_POLICY, hash_encoded_key};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

/// Bounded convenience-batch size. Its transient grouping vector uses four
/// bytes per key, in addition to the explicitly supplied node workspace.
pub const HLL_MAX_BATCH_KEYS: usize = 4096;

/// Whether the saved registers can produce a finite cardinality estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HllEstimateStatus {
    Estimated,
    /// Every register reached the maximum rank of the 64-bit hash contract.
    /// The sketch no longer distinguishes larger cardinalities.
    HashSpaceSaturated,
}

/// Estimate and diagnostics. `estimate` is positive infinity only when status
/// is `HashSpaceSaturated`. Nominal error assumes uniform hashes and describes
/// standard error in the usual operating range, never a confidence guarantee.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HllEstimate {
    pub estimate: f64,
    pub nominal_relative_error: f64,
    pub zero_registers: u32,
    pub saturated_registers: u32,
    pub status: HllEstimateStatus,
}

/// Actual grouped page work; hashing and in-place page grouping are additional work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HllBatchStats {
    pub observations: u32,
    pub registers_increased: u32,
    pub pages_read: u32,
    pub pages_written: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HllMergeStats {
    pub registers_increased: u32,
    /// Both source and destination reads are included.
    pub pages_read: u32,
    pub pages_written: u32,
}

/// Caller-owned batch grouping scratch. Only the first `keys.len()` entries
/// are overwritten. Entries are transient and have no stable representation.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct HllBatchEntry {
    register: u16,
    rank: u8,
}

/// Move-only, retained descriptor. Empty sketches claim no stable block.
/// P=12/14/16 use 4,096/16,384/65,536 register bytes; every allocated sketch
/// owns one whole 64 KiB block even when it uses only a prefix.
/// Invalid precision or an oversized key rejects when the constructor is built:
/// ```compile_fail
/// use cdk_rsx_collections_minima::{Arena, MinimaHll};
/// use cdk_rsx_platform::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let _ = MinimaHll::<u64, 7>::new(&mut arena, 0);
/// ```
/// ```compile_fail
/// use cdk_rsx_collections_minima::{Arena, FixedBytes, MinimaHll};
/// use cdk_rsx_platform::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let _ = MinimaHll::<FixedBytes<4097>>::new(&mut arena, 0);
/// ```
#[repr(C)]
pub struct MinimaHll<K: FixedKey, const P: u8 = 12> {
    collection: Collection,
    seed: u64,
    key: PhantomData<fn() -> K>,
}

// SAFETY: only the retained, move-only Collection and inline seed are owned.
// No K, provider, workspace, vtable or borrowed byte view is retained.
unsafe impl<K: FixedKey, const P: u8> NyxusData for MinimaHll<K, P> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey, const P: u8> MinimaHll<K, P> {
    pub const REGISTER_COUNT: usize = {
        assert!(P >= 8 && P <= 16, "HLL precision must be in 8..=16");
        1usize << P
    };
    pub const MAX_RANK: u8 = 65 - P;
    pub const PAGE_COUNT: usize = Self::REGISTER_COUNT.div_ceil(NODE_BYTES);
    /// Retained admission carries this complete type contract automatically.
    /// Precision, encoding, hashing and estimator semantics are all pinned;
    /// the immutable per-descriptor seed is retained with the collection.
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaDenseHll/ErtlImprovedRaw/v1",
        &["XXH64/highest-P-index/remaining-rank/byte-register"],
        &[
            SOURCE_POLICY,
            crate::MINIMA_POLICY,
            K::CONTRACT,
            XXH64_POLICY,
            crate::width_contract("dense-hll-register-count", Self::REGISTER_COUNT, &[]),
        ],
    );

    pub fn new(storage: &mut dyn Storage, seed: u64) -> Result<Self> {
        const {
            assert!(P >= 8 && P <= 16, "HLL precision must be in 8..=16");
            assert!(K::WIDTH <= NODE_BYTES, "HLL key exceeds shared workspace");
        }
        Ok(Self {
            collection: Collection::new(storage)?,
            seed,
            key: PhantomData,
        })
    }

    pub const fn seed(&self) -> u64 {
        self.seed
    }

    pub const fn identity(&self) -> CollectionId {
        self.collection.identity()
    }

    pub fn allocated_blocks(&self) -> usize {
        self.collection.block_count()
    }

    pub fn nominal_relative_error() -> f64 {
        1.04 / (Self::REGISTER_COUNT as f64).sqrt()
    }

    /// Observe one key, fetching exactly one register byte and writing one byte
    /// only when its rank increases. The workspace is borrowed, never cached.
    pub fn observe(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace<'_>,
    ) -> Result<bool> {
        self.observe_with_scratch(storage, key, workspace.bytes_mut())
    }

    /// Narrow scalar workspace: only max(K::WIDTH, 1) bytes are required. This
    /// supports scalar-only callers without constructing a 4 KiB node buffer.
    pub fn observe_with_scratch(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        scratch: &mut [u8],
    ) -> Result<bool> {
        if scratch.len() < K::WIDTH.max(1) {
            return Err(Error::Bounds);
        }
        self.collection.validate(storage)?;
        key.encode(&mut scratch[..K::WIDTH]);
        let (register, rank) =
            Self::split_hash(hash_encoded_key::<K>(&scratch[..K::WIDTH], self.seed));
        // Every admitted precision fits one block; only new/cleared sketches
        // lack it. No public operation can leave a partially allocated sketch.
        let old = if self.collection.block_count() == 0 {
            self.collection
                .ensure_nodes(storage, Self::PAGE_COUNT as u64)?;
            0
        } else {
            self.collection
                .read_at(storage, register as u64, &mut scratch[..1])
                .expect("HLL admitted register read");
            assert!(scratch[0] <= Self::MAX_RANK, "corrupt HLL register rank");
            scratch[0]
        };
        if rank <= old {
            return Ok(false);
        }
        self.collection
            .write_at(storage, register as u64, &[rank])
            .expect("HLL admitted register write");
        Ok(true)
    }

    /// Hash and group a bounded batch, then fetch one bounding register span per
    /// touched 4 KiB page. Write only the bounding span of increased registers.
    /// This convenience form allocates a transient four-byte entry per key.
    pub fn observe_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        workspace: &mut Workspace<'_>,
    ) -> Result<HllBatchStats> {
        Self::check_batch(keys.len())?;
        let mut scratch = Vec::new();
        scratch
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        scratch.resize(keys.len(), HllBatchEntry::default());
        self.observe_many_with_scratch(storage, keys, &mut scratch, workspace)
    }

    /// The same grouping algorithm using explicitly borrowed reusable entries.
    pub fn observe_many_with_scratch(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        scratch: &mut [HllBatchEntry],
        workspace: &mut Workspace<'_>,
    ) -> Result<HllBatchStats> {
        Self::check_batch(keys.len())?;
        if scratch.len() < keys.len() {
            return Err(Error::Bounds);
        }
        self.collection.validate(storage)?;
        let mut stats = HllBatchStats {
            observations: keys.len() as u32,
            ..HllBatchStats::default()
        };
        if keys.is_empty() {
            return Ok(stats);
        }
        let entries = &mut scratch[..keys.len()];
        for (entry, key) in entries.iter_mut().zip(keys) {
            let (register, rank) =
                Self::split_hash(crate::hash::hash_key(key, self.seed, workspace));
            *entry = HllBatchEntry { register, rank };
        }
        // Only page order is needed. A bounded counting partition avoids a
        // full register comparison sort, including all sorting for one page.
        let mut ends = [0usize; 16];
        for entry in entries.iter() {
            ends[usize::from(entry.register) / NODE_BYTES] += 1;
        }
        for page in 1..Self::PAGE_COUNT {
            ends[page] += ends[page - 1];
        }
        if Self::PAGE_COUNT != 1 {
            let mut next = [0usize; 16];
            next[1..Self::PAGE_COUNT].copy_from_slice(&ends[..Self::PAGE_COUNT - 1]);
            for page in 0..Self::PAGE_COUNT {
                while next[page] < ends[page] {
                    let at = next[page];
                    let target = usize::from(entries[at].register) / NODE_BYTES;
                    if target == page {
                        next[page] += 1;
                    } else {
                        entries.swap(at, next[target]);
                        next[target] += 1;
                    }
                }
            }
        }
        let populated = self.collection.block_count() != 0;
        if !populated {
            self.collection
                .ensure_nodes(storage, Self::PAGE_COUNT as u64)?;
        }
        let mut at = 0;
        for &end in &ends[..Self::PAGE_COUNT] {
            if at == end {
                continue;
            }
            let group = &entries[at..end];
            let mut first = usize::MAX;
            let mut last = 0;
            for entry in group {
                first = first.min(usize::from(entry.register));
                last = last.max(usize::from(entry.register));
            }
            let bytes = &mut workspace.bytes_mut()[..last - first + 1];
            if populated {
                self.collection
                    .read_at(storage, first as u64, bytes)
                    .expect("HLL admitted batch span read");
                stats.pages_read += 1;
            } else {
                // ensure_nodes just claimed the sole block and initialized
                // all its registers. This is not a logical truncate/regrow.
                bytes.fill(0);
            }
            let mut changed_first = bytes.len();
            let mut changed_end = 0;
            // Validate touched original ranks before using a scratch-only high
            // bit to count each changed register once. Untouched bytes retain
            // their exact value, including corruption outside this operation.
            for entry in group {
                assert!(
                    bytes[usize::from(entry.register) - first] <= Self::MAX_RANK,
                    "corrupt HLL register rank"
                );
            }
            for entry in group {
                let offset = usize::from(entry.register) - first;
                let old = &mut bytes[offset];
                if entry.rank > (*old & 0x7f) {
                    stats.registers_increased += u32::from(*old & 0x80 == 0);
                    *old = entry.rank | 0x80;
                    changed_first = changed_first.min(offset);
                    changed_end = changed_end.max(offset + 1);
                }
            }
            if changed_end != 0 {
                for entry in group {
                    bytes[usize::from(entry.register) - first] &= 0x7f;
                }
                self.collection
                    .write_at(
                        storage,
                        (first + changed_first) as u64,
                        &bytes[changed_first..changed_end],
                    )
                    .expect("HLL admitted batch span write");
                stats.pages_written += 1;
            }
            at = end;
        }
        Ok(stats)
    }

    /// Scan register pages into a bounded stack histogram, then apply Ertl's
    /// improved raw estimator (Algorithm 6). No register cache is retained.
    pub fn estimate(
        &self,
        storage: &dyn Storage,
        workspace: &mut Workspace<'_>,
    ) -> Result<HllEstimate> {
        self.collection.validate(storage)?;
        if self.collection.block_count() != 0 && Self::REGISTER_COUNT >= NODE_BYTES {
            // Every stored byte indexes this histogram without a per-register
            // validity branch. Validate after each page so a corrupt rank still
            // wins over a read error in any later page.
            let mut counts = [0u32; 256];
            for page in 0..Self::PAGE_COUNT {
                let bytes = self.collection.read_node(storage, page as u64, workspace)?;
                for &rank in bytes {
                    counts[usize::from(rank)] += 1;
                }
                if counts[usize::from(Self::MAX_RANK) + 1..]
                    .iter()
                    .any(|&count| count != 0)
                {
                    return Err(Error::Corrupt("HLL register rank"));
                }
            }
            return Ok(Self::estimate_counts((&counts[..66]).try_into().unwrap()));
        }
        let mut counts = [0u32; 66];
        if self.collection.block_count() == 0 {
            counts[0] = Self::REGISTER_COUNT as u32;
        } else {
            let bytes = &mut workspace.bytes_mut()[..Self::REGISTER_COUNT];
            self.collection.read_at(storage, 0, bytes)?;
            for &rank in bytes.iter() {
                if rank > Self::MAX_RANK {
                    return Err(Error::Corrupt("HLL register rank"));
                }
                counts[usize::from(rank)] += 1;
            }
        }
        Ok(Self::estimate_counts(&counts))
    }

    /// Register-wise union with two explicit node buffers. Precision and key
    /// encoding are checked through the compiled contract; hash version is
    /// fixed by that contract and the retained seeds must agree. All checks run
    /// before allocation or writes. Each nonempty page pair is read once.
    pub fn merge<Q: FixedKey, const R: u8>(
        &mut self,
        storage: &mut dyn Storage,
        other: &MinimaHll<Q, R>,
        workspace: &mut Workspace<'_>,
        other_workspace: &mut Workspace<'_>,
    ) -> Result<HllMergeStats> {
        if Self::CONTRACT != MinimaHll::<Q, R>::CONTRACT || self.seed != other.seed {
            return Err(Error::InvalidInput(
                "incompatible HLL merge contract or seed",
            ));
        }
        self.collection.validate(storage)?;
        other.collection.validate(storage)?;
        let mut stats = HllMergeStats::default();
        if other.collection.block_count() == 0 {
            return Ok(stats);
        }
        let populated = self.collection.block_count() != 0;
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)?;
        for page in 0..Self::PAGE_COUNT {
            let used = (Self::REGISTER_COUNT - page * NODE_BYTES).min(NODE_BYTES);
            let at = (page * NODE_BYTES) as u64;
            if populated {
                self.collection
                    .read_at(storage, at, &mut workspace.bytes_mut()[..used])
                    .expect("HLL admitted merge destination read");
                stats.pages_read += 1;
            }
            let source = &mut other_workspace.bytes_mut()[..used];
            other
                .collection
                .read_at(storage, at, source)
                .expect("HLL admitted merge source read");
            stats.pages_read += 1;
            let mut changed_first = used;
            let mut changed_end = 0;
            let result = if populated {
                let destination = &mut workspace.bytes_mut()[..used];
                for (index, (old, &rank)) in destination.iter_mut().zip(source.iter()).enumerate() {
                    assert!(
                        *old <= Self::MAX_RANK && rank <= Self::MAX_RANK,
                        "corrupt HLL register rank"
                    );
                    if rank > *old {
                        *old = rank;
                        changed_first = changed_first.min(index);
                        changed_end = index + 1;
                        stats.registers_increased += 1;
                    }
                }
                destination
            } else {
                // Only genuinely new zero blocks take this path. The checked
                // source is already the exact proposed destination image.
                for (index, &rank) in source.iter().enumerate() {
                    assert!(rank <= Self::MAX_RANK, "corrupt HLL register rank");
                    if rank != 0 {
                        changed_first = changed_first.min(index);
                        changed_end = index + 1;
                        stats.registers_increased += 1;
                    }
                }
                source
            };
            if changed_end != 0 {
                self.collection
                    .write_at(
                        storage,
                        at + changed_first as u64,
                        &result[changed_first..changed_end],
                    )
                    .expect("HLL admitted merge page write");
                stats.pages_written += 1;
            }
        }
        Ok(stats)
    }

    /// Release only this sketch's whole owned block. Future observations retain
    /// the same seed and lazily allocate a clean block through the authority.
    pub fn clear(&mut self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.truncate_nodes(storage, 0)
    }

    fn check_batch(count: usize) -> Result<()> {
        if count > HLL_MAX_BATCH_KEYS {
            Err(Error::Capacity)
        } else {
            Ok(())
        }
    }

    fn split_hash(hash: u64) -> (u16, u8) {
        let register = (hash >> (64 - P)) as u16;
        let rank = ((hash << P).leading_zeros() + 1).min(u32::from(Self::MAX_RANK)) as u8;
        (register, rank)
    }

    fn estimate_counts(counts: &[u32; 66]) -> HllEstimate {
        let m = Self::REGISTER_COUNT as f64;
        let zero_registers = counts[0];
        let saturated_registers = counts[usize::from(Self::MAX_RANK)];
        let (estimate, status) = if zero_registers == Self::REGISTER_COUNT as u32 {
            (0.0, HllEstimateStatus::Estimated)
        } else if saturated_registers == Self::REGISTER_COUNT as u32 {
            (f64::INFINITY, HllEstimateStatus::HashSpaceSaturated)
        } else {
            let mut z = m * tau(1.0 - f64::from(saturated_registers) / m);
            for rank in (1..Self::MAX_RANK).rev() {
                z = 0.5 * (z + f64::from(counts[usize::from(rank)]));
            }
            z += m * sigma(f64::from(zero_registers) / m);
            // alpha_infinity = 1/(2 ln(2)); no cardinality-range switch,
            // empirical bias table or 32-bit large-range correction is used.
            (
                0.721_347_520_444_481_7 * m * m / z,
                HllEstimateStatus::Estimated,
            )
        };
        HllEstimate {
            estimate,
            nominal_relative_error: Self::nominal_relative_error(),
            zero_registers,
            saturated_registers,
            status,
        }
    }
}

// Ertl Algorithm 6. IEEE binary64 operations, including square root, are used
// without fused arithmetic or target-width integer dependence.
fn sigma(mut x: f64) -> f64 {
    if x == 1.0 {
        return f64::INFINITY;
    }
    let mut y = 1.0;
    let mut z = x;
    loop {
        x *= x;
        let previous = z;
        z += x * y;
        y *= 2.0;
        if z == previous {
            return z;
        }
    }
}

fn tau(mut x: f64) -> f64 {
    if x == 0.0 || x == 1.0 {
        return 0.0;
    }
    let mut y = 1.0;
    let mut z = 1.0 - x;
    loop {
        x = x.sqrt();
        let previous = z;
        y *= 0.5;
        let remaining = 1.0 - x;
        z -= remaining * remaining * y;
        if z == previous {
            return z / 3.0;
        }
    }
}

#[cfg(test)]
#[path = "hll_tests.rs"]
mod tests;
