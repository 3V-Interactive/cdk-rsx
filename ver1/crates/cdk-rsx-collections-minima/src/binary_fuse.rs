// SPDX-License-Identifier: Apache-2.0
//! Immutable 3-wise binary fuse filters with 16-bit fingerprints.
//!
//! The hypergraph is a chain of power-of-two segments: each key has one cell
//! in each of three consecutive segments, not three global XOR3 partitions.
//! Degree-one peeling gives a distinct pivot for every edge. In reverse peel
//! order, assigning that pivot makes the XOR of its three cells equal the
//! key's fingerprint without changing an already satisfied edge.
//!
//! Construction follows Graf and Lemire, *Binary Fuse Filters: Fast and
//! Smaller Than Xor Filters*, <https://arxiv.org/abs/2201.01174>. Addressing,
//! fingerprinting and the seed sequence are adapted from FastFilter's
//! Apache-2.0 reference implementation (Thomas Mueller Graf and Daniel Lemire),
//! revision 5b6b321aa5c0c8ef5b5fb3145206f07f3754a0a1:
//! <https://github.com/FastFilter/xor_singleheader/blob/5b6b321aa5c0c8ef5b5fb3145206f07f3754a0a1/include/binaryfusefilter.h>.
//! This Rust implementation changes sizing to pinned integer arithmetic,
//! rejects duplicate keys and base-hash collisions, uses wider degree counts,
//! bounds construction, and stores only the resulting LE cells in Minima.
//! The reference is Apache-2.0, as is this package.
//!
//! XXH64(seed=0) hashes canonical `FixedKey` bytes; reference Murmur finalization
//! with a saved seed then selects cells and a fingerprint. A positive answer
//! needs an exact lookup. The nominal false-positive probability is 2^-16 for
//! uniform independent nonmember hashes, not an adversarial or per-set bound.
//! Insert/delete are unsupported: replace the complete filter when the exact
//! set changes. Queries allocate no persistent cache. Descriptors remain Nyxus
//! data; flat LE u16 cells occupy aligned nodes in exclusive stable blocks.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("binary_fuse.rs");

use crate::hash::{XXH64_POLICY, hash_key};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

const CELLS_PER_NODE: u32 = (NODE_BYTES / 2) as u32;
const _: () = assert!(NODE_BYTES.is_multiple_of(2));

/// Convenience-batch admission. Caller-owned scratch supports larger batches.
pub const BINARY_FUSE_MAX_BATCH_KEYS: usize = 4096;

/// Pin this policy and the key contract in the owning memory admission.
pub const BINARY_FUSE_POLICY: [u8; 32] = crate::contract(
    "MinimaBinaryFuse3/u16-le/xxh64-seed0/murmur64/splitmix64/integer-geometry/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY, XXH64_POLICY],
);

/// Finite construction limits. No stable payload exists until peeling and
/// independent verification of every original key have succeeded.
#[derive(Clone, Copy, Debug)]
pub struct BinaryFuseBuildConfig {
    pub max_entries: usize,
    pub max_cells: u32,
    pub max_attempts: u16,
    /// Requested extra vector backing bytes: 17*n + 18*cells. Excludes the
    /// caller's input Vec, node workspace, allocator overhead and fixed stack.
    pub max_work_bytes: usize,
    /// Initial SplitMix64 counter, not the final persisted query seed.
    pub seed: u64,
}

impl Default for BinaryFuseBuildConfig {
    fn default() -> Self {
        Self {
            max_entries: 1_048_576,
            max_cells: 2_097_152,
            max_attempts: 16,
            max_work_bytes: 128 * 1024 * 1024,
            seed: 0x726b_2b9d_438b_9d4d,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BinaryFuseBuildError {
    InvalidConfig,
    Capacity,
    WorkLimit,
    DuplicateKey,
    /// Distinct canonical keys have the same XXH64 base hash. Reseeding the
    /// bijective reference mixer cannot distinguish them; do not retry.
    HashCollision,
    AttemptsExhausted {
        attempts: u16,
    },
    Storage(Error),
}
impl From<Error> for BinaryFuseBuildError {
    fn from(error: Error) -> Self {
        Self::Storage(error)
    }
}
impl core::fmt::Display for BinaryFuseBuildError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for BinaryFuseBuildError {}
pub type BinaryFuseBuildResult<T> = core::result::Result<T, BinaryFuseBuildError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinaryFuseBuildStats {
    pub entries: u64,
    pub fingerprint_cells: u32,
    pub segment_length: u32,
    /// Number of possible starting segments. There are two additional segments.
    pub segment_count: u32,
    pub attempts: u16,
    pub work_bytes: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BinaryFuseQueryStats {
    pub keys: usize,
    pub pages_read: usize,
    pub bytes_read: usize,
}

/// Transient caller-owned scratch for three cell addresses per batch key.
/// It grants no owner capability and has no persistent-data implementation.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct BinaryFuseBatchCell {
    cell: u32,
    query: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Geometry {
    segment_length: u32,
    segment_count: u32,
    cells: u32,
}
impl Geometry {
    /// Same chained-segment address function as binary_fuse16_hash_batch.
    /// Power-of-two L means XOR changes only a cell's offset inside its segment.
    #[inline]
    fn addresses(self, hash: u64) -> [u32; 3] {
        let length = self.segment_length;
        let mask = length - 1;
        let range = u64::from(self.segment_count) * u64::from(length);
        let first = ((u128::from(hash) * u128::from(range)) >> 64) as u32;
        [
            first,
            (first + length) ^ ((hash >> 18) as u32 & mask),
            (first + 2 * length) ^ (hash as u32 & mask),
        ]
    }
}

/// Move-only descriptor. No key, builder, workspace or provider is retained.
/// All key widths must fit the shared node workspace, checked at construction.
#[repr(C)]
pub struct FrozenBinaryFuse<K: FixedKey> {
    collection: Collection,
    entries: u64,
    seed: u64,
    geometry: Geometry,
    attempts: u16,
    key: PhantomData<fn() -> K>,
}

// SAFETY: Collection owns only its retained authority/directory. All remaining
// fields are inline integers or a zero-sized type marker; no K is persisted.
unsafe impl<K: FixedKey> NyxusData for FrozenBinaryFuse<K> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey> FrozenBinaryFuse<K> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaFrozenBinaryFuse/FixedKey/v1",
        &[],
        &[BINARY_FUSE_POLICY, K::CONTRACT],
    );

    /// Build from the complete set. Duplicate keys are errors. Sorting consumes
    /// the supplied Vec without copying K. Scratch vectors use fallible exact
    /// reservations and are admitted before any owner or stable allocation.
    /// `max_attempts` bounds reseeding; no unbounded retry or geometry growth.
    ///
    /// Every key is checked against the completed transient cell array before
    /// successful trusted-provider writes publish the returned descriptor.
    /// Expected builder/admission errors leave an existing filter untouched.
    /// After payload writes begin, any storage fault traps for IC rollback.
    pub fn build(
        storage: &mut dyn Storage,
        mut keys: Vec<K>,
        config: BinaryFuseBuildConfig,
        workspace: &mut Workspace,
    ) -> BinaryFuseBuildResult<Self> {
        const {
            assert!(
                K::WIDTH <= NODE_BYTES,
                "binary fuse key exceeds shared workspace"
            );
        }
        if config.max_attempts == 0 {
            return Err(BinaryFuseBuildError::InvalidConfig);
        }
        if keys.len() > config.max_entries || keys.len() > u32::MAX as usize {
            return Err(BinaryFuseBuildError::Capacity);
        }
        let geometry = geometry(keys.len())?;
        if geometry.cells > config.max_cells {
            return Err(BinaryFuseBuildError::Capacity);
        }
        let work_bytes = work_bytes(keys.len(), geometry.cells)?;
        if work_bytes > config.max_work_bytes {
            return Err(BinaryFuseBuildError::WorkLimit);
        }
        keys.sort_unstable();
        if keys.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(BinaryFuseBuildError::DuplicateKey);
        }
        if keys.is_empty() {
            return Ok(Self {
                collection: Collection::new(storage)?,
                entries: 0,
                seed: config.seed,
                geometry,
                attempts: 0,
                key: PhantomData,
            });
        }

        let mut base_hashes = reserved::<u64>(keys.len())?;
        for key in &keys {
            base_hashes.push(hash_key(key, 0, workspace));
        }
        base_hashes.sort_unstable();
        if base_hashes.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(BinaryFuseBuildError::HashCollision);
        }
        let mut builder = Builder::new(keys.len(), geometry)?;
        let mut counter = config.seed;
        for attempt in 1..=config.max_attempts {
            let seed = next_seed(&mut counter);
            if !builder.peel(&base_hashes, seed) {
                continue;
            }
            // Independently re-encode every original key, rather than trusting
            // the peel stack's coverage, pivot bookkeeping or saved hashes.
            for key in &keys {
                let hash = mix(hash_key(key, 0, workspace), seed);
                assert!(
                    contains_hash(&builder.fingerprints, geometry, hash),
                    "binary fuse construction verification failed"
                );
            }
            let mut collection = Collection::new(storage)?;
            // A capacity rejection here drops the unpublished owner, including
            // every block already claimed for it. Stable high-water may have grown,
            // but no old descriptor or payload is changed.
            collection.ensure_nodes(
                storage,
                u64::from(geometry.cells).div_ceil(CELLS_PER_NODE as u64),
            )?;
            let fingerprints = builder.fingerprints;
            for (page, cells) in fingerprints.chunks(CELLS_PER_NODE as usize).enumerate() {
                let bytes = &mut workspace.bytes_mut()[..cells.len() * 2];
                for (index, value) in cells.iter().enumerate() {
                    bytes[2 * index..2 * index + 2].copy_from_slice(&value.to_le_bytes());
                }
                collection
                    .write_at(storage, page as u64 * NODE_BYTES as u64, bytes)
                    .unwrap_or_else(|error| panic!("binary fuse stable write failed: {error}"));
            }
            return Ok(Self {
                collection,
                entries: keys.len() as u64,
                seed,
                geometry,
                attempts: attempt,
                key: PhantomData,
            });
        }
        Err(BinaryFuseBuildError::AttemptsExhausted {
            attempts: config.max_attempts,
        })
    }

    /// Publish a verified replacement by one descriptor move, retiring the old
    /// whole blocks afterward. Peak stable ownership includes both filters.
    pub fn replace(
        &mut self,
        storage: &mut dyn Storage,
        keys: Vec<K>,
        config: BinaryFuseBuildConfig,
        workspace: &mut Workspace,
    ) -> BinaryFuseBuildResult<()> {
        self.collection.validate(storage)?;
        let replacement = Self::build(storage, keys, config, workspace)?;
        *self = replacement;
        Ok(())
    }

    pub const fn len(&self) -> u64 {
        self.entries
    }
    pub const fn is_empty(&self) -> bool {
        self.entries == 0
    }
    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub const fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub fn block_count(&self) -> usize {
        self.collection.block_count()
    }
    pub const fn fingerprint_bytes(&self) -> u64 {
        self.geometry.cells as u64 * 2
    }
    pub fn stats(&self) -> BinaryFuseBuildStats {
        BinaryFuseBuildStats {
            entries: self.entries,
            fingerprint_cells: self.geometry.cells,
            segment_length: self.geometry.segment_length,
            segment_count: self.geometry.segment_count,
            attempts: self.attempts,
            work_bytes: work_bytes(self.entries as usize, self.geometry.cells).unwrap(),
        }
    }

    /// Fetch one minimum bounding span per distinct 4 KiB page among the three
    /// cells (one to three reads). No earlier header read or private cache.
    pub fn may_contain(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        if self.is_empty() {
            self.collection.validate(storage)?;
            return Ok(false);
        }
        let hash = mix(hash_key(key, 0, workspace), self.seed);
        let cells = self.geometry.addresses(hash);
        let mut answer = fingerprint(hash);
        let mut first = 0;
        while first < 3 {
            let mut end = first + 1;
            while end < 3 && cells[end] / CELLS_PER_NODE == cells[first] / CELLS_PER_NODE {
                end += 1;
            }
            let low = cells[first];
            let span = ((cells[end - 1] - low + 1) * 2) as usize;
            let bytes = &mut workspace.bytes_mut()[..span];
            self.collection
                .read_at(storage, u64::from(low) * 2, bytes)?;
            for cell in &cells[first..end] {
                let at = ((cell - low) * 2) as usize;
                answer ^= u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
            }
            first = end;
        }
        Ok(answer == 0)
    }

    /// Convenience batch with at most 4096 keys and at most 26 bytes of
    /// transient scratch per key. Hashing and sorting are included work.
    /// Output preserves input order; every distinct source page is read once.
    pub fn may_contain_many(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        out: &mut [bool],
        workspace: &mut Workspace,
    ) -> Result<BinaryFuseQueryStats> {
        if keys.len() != out.len() {
            return Err(Error::Bounds);
        }
        if keys.len() > BINARY_FUSE_MAX_BATCH_KEYS {
            return Err(Error::Capacity);
        }
        if self.is_empty() || keys.is_empty() {
            self.collection.validate(storage)?;
            out.fill(false);
            return Ok(BinaryFuseQueryStats {
                keys: keys.len(),
                ..Default::default()
            });
        }
        if keys.len() == 1 {
            let mut cells = [BinaryFuseBatchCell::default(); 3];
            let mut answers = [0u16; 1];
            return self.may_contain_many_with_scratch(
                storage,
                keys,
                out,
                &mut cells,
                &mut answers,
                workspace,
            );
        }
        let mut cells =
            reserved::<BinaryFuseBatchCell>(3 * keys.len()).map_err(|_| Error::Capacity)?;
        cells.resize(3 * keys.len(), BinaryFuseBatchCell::default());
        let mut answers = reserved::<u16>(keys.len()).map_err(|_| Error::Capacity)?;
        answers.resize(keys.len(), 0);
        self.may_contain_many_with_scratch(storage, keys, out, &mut cells, &mut answers, workspace)
    }

    /// Allocation-free batch using at least 3*keys.len() cell entries and
    /// keys.len() fingerprint accumulators. Only these prefixes are changed.
    /// A supplied scratch size bounds the work; the key count must fit u32.
    pub fn may_contain_many_with_scratch(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        out: &mut [bool],
        cells: &mut [BinaryFuseBatchCell],
        answers: &mut [u16],
        workspace: &mut Workspace,
    ) -> Result<BinaryFuseQueryStats> {
        let count = keys.len().checked_mul(3).ok_or(Error::Capacity)?;
        if keys.len() > u32::MAX as usize {
            return Err(Error::Capacity);
        }
        if keys.len() != out.len() || cells.len() < count || answers.len() < keys.len() {
            return Err(Error::Bounds);
        }
        self.collection.validate(storage)?;
        let mut stats = BinaryFuseQueryStats {
            keys: keys.len(),
            ..Default::default()
        };
        if self.is_empty() || keys.is_empty() {
            out.fill(false);
            return Ok(stats);
        }
        let cells = &mut cells[..count];
        let answers = &mut answers[..keys.len()];
        for (query, key) in keys.iter().enumerate() {
            let hash = mix(hash_key(key, 0, workspace), self.seed);
            answers[query] = fingerprint(hash);
            for (position, cell) in self.geometry.addresses(hash).into_iter().enumerate() {
                cells[3 * query + position] = BinaryFuseBatchCell {
                    cell,
                    query: query as u32,
                };
            }
        }
        cells.sort_unstable_by_key(|entry| entry.cell);
        let mut first = 0;
        while first < cells.len() {
            let mut end = first + 1;
            while end < cells.len()
                && cells[end].cell / CELLS_PER_NODE == cells[first].cell / CELLS_PER_NODE
            {
                end += 1;
            }
            let low = cells[first].cell;
            let span = ((cells[end - 1].cell - low + 1) * 2) as usize;
            let bytes = &mut workspace.bytes_mut()[..span];
            self.collection
                .read_at(storage, u64::from(low) * 2, bytes)?;
            stats.pages_read += 1;
            stats.bytes_read += span;
            for entry in &cells[first..end] {
                let at = ((entry.cell - low) * 2) as usize;
                answers[entry.query as usize] ^=
                    u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
            }
            first = end;
        }
        for (out, answer) in out.iter_mut().zip(answers) {
            *out = *answer == 0;
        }
        Ok(stats)
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.retire(storage)
    }
}

/// Integer sizing deliberately avoids target-specific log/round results.
/// With b=floor(log2(n)), use max(1.125, .875 + 4.983/b) cells per key;
/// 4.983 is a conservative rounding of .25*log2(1_000_000).
/// Segment exponent approximates log_3.33(n)+2.25 using .577*b+2.25.
/// As in the reference, shrink L>256 until at least 34 segments fit.
fn geometry(entries: usize) -> BinaryFuseBuildResult<Geometry> {
    if entries == 0 {
        return Ok(Geometry::default());
    }
    let n = entries as u64;
    let b = n.ilog2().max(1);
    let numerator = (875 * u64::from(b) + 4983).max(1125 * u64::from(b));
    let capacity = n
        .checked_mul(numerator)
        .ok_or(BinaryFuseBuildError::Capacity)?
        .div_ceil(1000 * u64::from(b));
    let mut length = 1u64 << ((577 * b + 2250) / 1000).min(18);
    while length > 256 && capacity.div_ceil(length) < 34 {
        length /= 2;
    }
    let segment_count = capacity.div_ceil(length).saturating_sub(2).max(1);
    let cells = (segment_count + 2)
        .checked_mul(length)
        .ok_or(BinaryFuseBuildError::Capacity)?;
    Ok(Geometry {
        segment_length: length as u32,
        segment_count: u32::try_from(segment_count).map_err(|_| BinaryFuseBuildError::Capacity)?,
        cells: u32::try_from(cells).map_err(|_| BinaryFuseBuildError::Capacity)?,
    })
}

fn work_bytes(entries: usize, cells: u32) -> BinaryFuseBuildResult<usize> {
    entries
        .checked_mul(17)
        .and_then(|bytes| {
            (cells as usize)
                .checked_mul(18)
                .and_then(|tail| bytes.checked_add(tail))
        })
        .ok_or(BinaryFuseBuildError::Capacity)
}

fn reserved<T>(len: usize) -> BinaryFuseBuildResult<Vec<T>> {
    let mut result = Vec::new();
    result
        .try_reserve_exact(len)
        .map_err(|_| BinaryFuseBuildError::Capacity)?;
    Ok(result)
}
fn zeroed<T: Default + Clone>(len: usize) -> BinaryFuseBuildResult<Vec<T>> {
    let mut result = reserved(len)?;
    result.resize(len, T::default());
    Ok(result)
}

struct Builder {
    geometry: Geometry,
    order: Vec<u64>,
    pivot: Vec<u8>,
    degrees: Vec<u32>,
    xor_hashes: Vec<u64>,
    singletons: Vec<u32>,
    fingerprints: Vec<u16>,
    attempted: bool,
}
impl Builder {
    fn new(entries: usize, geometry: Geometry) -> BinaryFuseBuildResult<Self> {
        let cells = geometry.cells as usize;
        Ok(Self {
            geometry,
            order: reserved(entries)?,
            pivot: reserved(entries)?,
            degrees: zeroed(cells)?,
            xor_hashes: zeroed(cells)?,
            singletons: reserved(cells)?,
            fingerprints: zeroed(cells)?,
            attempted: false,
        })
    }

    fn peel(&mut self, base_hashes: &[u64], seed: u64) -> bool {
        self.order.clear();
        self.pivot.clear();
        // Builder::new already initializes these arrays. Preserve the full
        // clear on every retry, including an earlier unsuccessful peel.
        if self.attempted {
            self.degrees.fill(0);
            self.xor_hashes.fill(0);
            self.fingerprints.fill(0);
        }
        self.attempted = true;
        self.singletons.clear();
        self.order
            .extend(base_hashes.iter().map(|&hash| mix(hash, seed)));
        // Sorting by the full hash also sorts by the starting segment because
        // multiply-high reduction is monotone. This reuses the peel buffer.
        self.order.sort_unstable();
        for &hash in &self.order {
            for cell in self.geometry.addresses(hash) {
                self.degrees[cell as usize] += 1;
                self.xor_hashes[cell as usize] ^= hash;
            }
        }
        for (cell, &degree) in self.degrees.iter().enumerate() {
            if degree == 1 {
                self.singletons.push(cell as u32);
            }
        }
        self.order.clear();
        while let Some(cell) = self.singletons.pop() {
            if self.degrees[cell as usize] != 1 {
                continue;
            }
            let hash = self.xor_hashes[cell as usize];
            let cells = self.geometry.addresses(hash);
            let pivot = cells
                .iter()
                .position(|&candidate| candidate == cell)
                .unwrap();
            self.order.push(hash);
            self.pivot.push(pivot as u8);
            self.degrees[cell as usize] = 0;
            // Cyclic order agrees with the reference peel. A vertex crosses
            // degree one at most once, so the singleton stack fits cells slots.
            for position in [(pivot + 1) % 3, (pivot + 2) % 3] {
                let other = cells[position] as usize;
                self.degrees[other] -= 1;
                self.xor_hashes[other] ^= hash;
                if self.degrees[other] == 1 {
                    self.singletons.push(other as u32);
                }
            }
        }
        if self.order.len() != base_hashes.len() {
            return false;
        }
        for (&hash, &pivot) in self.order.iter().zip(&self.pivot).rev() {
            let cells = self.geometry.addresses(hash);
            self.fingerprints[cells[pivot as usize] as usize] = fingerprint(hash)
                ^ self.fingerprints[cells[(usize::from(pivot) + 1) % 3] as usize]
                ^ self.fingerprints[cells[(usize::from(pivot) + 2) % 3] as usize];
        }
        true
    }
}

#[inline]
fn mix(key_hash: u64, seed: u64) -> u64 {
    let mut hash = key_hash.wrapping_add(seed);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xff51_afd7_ed55_8ccd);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    hash ^ (hash >> 33)
}
#[inline]
fn fingerprint(hash: u64) -> u16 {
    (hash ^ (hash >> 32)) as u16
}
fn next_seed(counter: &mut u64) -> u64 {
    *counter = counter.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut hash = *counter;
    hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    hash ^ (hash >> 31)
}
fn contains_hash(cells: &[u16], geometry: Geometry, hash: u64) -> bool {
    let [a, b, c] = geometry.addresses(hash);
    cells[a as usize] ^ cells[b as usize] ^ cells[c as usize] == fingerprint(hash)
}

#[cfg(test)]
#[path = "binary_fuse_tests.rs"]
mod tests;

/*
License for the reference-derived addressing, fingerprint and seed formulas.
Adapted and changed for Rust/Minima as documented at the top of this file.

                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   Copyright 2019 Daniel Lemire

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.

*/
