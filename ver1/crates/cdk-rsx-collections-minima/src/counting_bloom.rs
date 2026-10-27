//! A deletable, 512-byte blocked counting Bloom filter.
//!
//! Each block has eight banks of 32 little-endian `u16` counters. Pinned XXH64
//! hashes exact `FixedKey` bytes with the descriptor's immutable seed. The high
//! 32 hash bits select a block by multiply-high; the low bits select one counter
//! in each bank using the [Parquet split-block salts and multiply/shift rule](https://parquet.apache.org/docs/file-format/bloomfilter/).
//! This replaces Parquet's bits with counters; it is not a Parquet file format.
//! Counting filters increment, test and decrement counters as described in
//! [Fan et al., section 2.1](https://www.cs.cmu.edu/~binfan/papers/conext14_cuckoofilter.pdf).
//!
//! The caller owns the authoritative exact set. Call `insert` exactly once for
//! each successful absent-to-present transition and `remove_known_present`
//! exactly once for each successful present-to-absent transition. Skip failed
//! duplicate insertions and absent removals. A positive `may_contain` result
//! cannot prove either transition, even when every selected counter is nonzero.
//! Removing a false positive or repeating a removal can erase another key's
//! contribution. No key identities, receipts or exact membership are cached.
//! These are semantic preconditions, not Rust memory-safety preconditions.
//!
//! Keep the exact set and filter in the same synchronous IC update. For example:
//! ```text
//! if exact_set.insert(key) {
//!     filter.insert(storage, &key, workspace).expect("exact set/filter insert");
//! }
//! if exact_set.remove(&key) {
//!     filter.remove_known_present(storage, &key, workspace)
//!         .expect("exact set/filter remove");
//! }
//! ```
//! Trapping on a filter rejection after changing the exact set is necessary:
//! returning an error from that update could commit the set change alone. All
//! storage failures inside a mutation trap. The IC supplies whole-update
//! rollback; there is no local transaction or undo journal. Counter overflow or
//! underflow rejects before any payload write or allocation. Counters never
//! wrap or saturate. Under this coupling, live exact keys have no false negatives.
//!
//! Scalar operations fetch one 512-byte block. Batches hash and sort explicitly,
//! then fetch one bounding span per touched logical 4 KiB node. Mutation batches
//! preflight *all* counters before committing any write. Transient scratch holds
//! proposed block images for small batches, a bounded dense matrix for dense
//! filters, or counter addresses and final values for sparse large filters.
//! There is no undo before-image. Committing
//! adjacent selected blocks/counters needs no second read. Include hashing,
//! sorting, scratch and the remaining exact lookups in performance comparisons.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("counting_bloom.rs");

use crate::hash::{XXH64_POLICY, hash_key};
use crate::{Collection, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

const FILTER_BYTES: usize = 512;
const COUNTERS_PER_BLOCK: u64 = 256;
const BLOCKS_PER_NODE: u32 = (NODE_BYTES / FILTER_BYTES) as u32;
const BLOCKS_PER_ALLOCATION: u32 = crate::BLOCK_BYTES as u32 / FILTER_BYTES as u32;
const COUNTERS_PER_NODE: u64 = (NODE_BYTES / 2) as u64;
// Small batches can afford complete proposed block images. This saves the
// eight mostly isolated stable writes per key without unbounded page scratch.
const IMAGE_BATCH_KEYS: usize = 64;
const DENSE_BATCH_KEYS: usize = 256;
const DENSE_MAX_BLOCKS: u32 = 128;
const SALTS: [u32; 8] = [
    0x47b6_137b,
    0x4497_4d91,
    0x8824_ad5b,
    0xa2b7_289d,
    0x7054_95c7,
    0x2df1_424b,
    0x9efc_4947,
    0x5c6b_fb31,
];
const _: () = assert!(NODE_BYTES.is_multiple_of(FILTER_BYTES));
const _: () = assert!(FILTER_BYTES == SALTS.len() * 32 * 2);
const _: () = assert!(FILTER_BYTES as u64 == COUNTERS_PER_BLOCK * 2);

/// Hard bound for each mutation or query batch.
pub const COUNTING_BLOOM_MAX_BATCH_KEYS: usize = 1024;
const _: () = assert!(COUNTING_BLOOM_MAX_BATCH_KEYS <= u16::MAX as usize);

/// Complete algorithm, storage layout and hash interpretation input. Include
/// this collection's complete typed `CONTRACT` in owner admission.
pub const COUNTING_BLOOM_POLICY: [u8; 32] = crate::contract(
    "MinimaBlockedCountingBloom/512B/8x32xu16/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY, XXH64_POLICY],
);

/// Actual batch access work. These counts exclude hashing, sorting, allocation
/// initialization and any authoritative exact-set operation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountingBloomBatchStats {
    pub keys: u32,
    pub counters_changed: u32,
    pub nodes_read: u32,
    pub spans_written: u32,
}

#[derive(Clone, Copy)]
struct CounterPatch(u64);

impl CounterPatch {
    // At most (2^31-1) blocks of 256 counters need only 39 address
    // bits. The low 16 bits hold a contribution or a proposed final u16.
    fn new(counter: u64) -> Self {
        Self((counter << 16) | 1)
    }

    fn counter(self) -> u64 {
        self.0 >> 16
    }

    fn value(self) -> u16 {
        self.0 as u16
    }

    fn set_value(&mut self, value: u16) {
        self.0 = (self.0 & !u64::from(u16::MAX)) | u64::from(value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct QueryProbe {
    block: u32,
    low_hash: u32,
    output: u32,
}

/// Reusable caller-owned transient batch preparation. There is deliberately no
/// `NyxusData` implementation. Mutation capacity is at most 8 eight-byte
/// patches per key (64 KiB); query capacity is twelve bytes per key (12 KiB).
/// Batches of 2..=64 mutations instead use at most 32 KiB of proposed block
/// images and twelve preparation bytes per key. Using multiple paths can retain
/// their separate capacities. Dense batches of at least 256 keys on filters of
/// at most 128 blocks use a 64 KiB proposed u16 matrix, twelve preparation bytes
/// per key and a 32-byte per-block touched-counter bitmap. No sorting or
/// counter-address patches are needed there. The borrowed node workspace remains
/// 4 KiB. No original payload image is retained for rollback.
#[derive(Default)]
pub struct CountingBloomBatchScratch {
    patches: Vec<CounterPatch>,
    probes: Vec<QueryProbe>,
    images: Vec<[u8; FILTER_BYTES]>,
    dense: Vec<u16>,
}

const _: () = {
    assert!(core::mem::size_of::<CounterPatch>() == 8);
    assert!((1u64 << 31) * COUNTERS_PER_BLOCK <= u64::MAX >> 16);
};
const _: () = assert!(core::mem::size_of::<QueryProbe>() == 12);

impl CountingBloomBatchScratch {
    pub const fn new() -> Self {
        Self {
            patches: Vec::new(),
            probes: Vec::new(),
            images: Vec::new(),
            dense: Vec::new(),
        }
    }
}

/// Move-only retained descriptor; payload counters live in exclusively owned
/// 64 KiB stable blocks. Construction allocates no payload. The first successful
/// insertion allocates the complete configured counter array, rounded up to
/// whole blocks. Deletion keeps that allocation available for later insertions.
/// The filter cannot determine exact membership or cardinality.
#[repr(C)]
pub struct BlockedCountingBloom<K: FixedKey> {
    nodes: Collection,
    seed: u64,
    filter_blocks: u32,
    key: PhantomData<fn() -> K>,
}

// SAFETY: the retained, move-only Collection and inline seed/count own the
// complete descriptor. No K, transient scratch, provider or loan is retained.
unsafe impl<K: FixedKey> NyxusData for BlockedCountingBloom<K> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey> BlockedCountingBloom<K> {
    /// Pins canonical key bytes, XXH64, seed interpretation, bank geometry,
    /// endian encoding, overflow rules and the complete descriptor source.
    /// Actual seed and block count are immutable retained descriptor fields.
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaBlockedCountingBloomKey/v1",
        &[],
        &[COUNTING_BLOOM_POLICY, K::CONTRACT],
    );

    /// Block count must be in `1..2^31`. Sizing controls false positives, not
    /// correctness; no false-positive rate is promised for any particular set.
    pub fn new(storage: &mut dyn Storage, filter_blocks: u32, seed: u64) -> Result<Self> {
        const {
            assert!(
                K::WIDTH <= NODE_BYTES,
                "counting Bloom key exceeds workspace"
            );
        }
        if filter_blocks == 0 || filter_blocks >= 1 << 31 {
            return Err(Error::InvalidInput("counting Bloom block count"));
        }
        Ok(Self {
            nodes: Collection::new(storage)?,
            seed,
            filter_blocks,
            key: PhantomData,
        })
    }

    pub const fn seed(&self) -> u64 {
        self.seed
    }

    pub const fn filter_block_count(&self) -> u32 {
        self.filter_blocks
    }

    pub fn counter_bytes(&self) -> u64 {
        u64::from(self.filter_blocks) * FILTER_BYTES as u64
    }

    /// Exclusive physical 64 KiB blocks, including unused final padding.
    pub fn block_count(&self) -> usize {
        self.nodes.block_count()
    }

    /// Record one successful insertion into the authoritative exact set.
    /// A duplicate set insertion must skip this call. Preflight all eight
    /// counters; `Error::Overflow` leaves payload and allocation unchanged.
    pub fn insert(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        self.mutate(storage, key, true, workspace)
    }

    /// Record one successful removal from the authoritative exact set. A Bloom
    /// positive is never sufficient evidence. Underflow catches some invalid
    /// removals but cannot detect false positives or repeated removals in
    /// general. Rejection leaves payload and allocation unchanged.
    pub fn remove_known_present(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        self.mutate(storage, key, false, workspace)
    }

    fn mutate(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        inserting: bool,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        self.nodes.validate(storage)?;
        let (block, low_hash) = self.prepare(key, workspace);
        let unallocated = self.nodes.block_count() == 0;
        if unallocated && !inserting {
            return Err(underflow());
        }
        let bytes = &mut workspace.bytes_mut()[..FILTER_BYTES];
        let at = u64::from(block) * FILTER_BYTES as u64;
        if unallocated {
            bytes.fill(0);
        } else {
            self.nodes
                .read_at(storage, at, bytes)
                .expect("counting Bloom mutation read");
        }
        for (bank, salt) in SALTS.iter().enumerate() {
            let offset = counter_offset(bank, low_hash, *salt);
            let old = counter(bytes, offset);
            let next = update(old, 1, inserting)?;
            bytes[offset..offset + 2].copy_from_slice(&next.to_le_bytes());
        }
        if unallocated {
            self.allocate(storage);
        }
        self.nodes
            .write_at(storage, at, bytes)
            .expect("counting Bloom mutation write");
        Ok(())
    }

    /// `false` means definitely absent under the exact-set coupling contract.
    /// `true` is only a candidate and requires an authoritative exact lookup.
    pub fn may_contain(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace<'_>,
    ) -> Result<bool> {
        self.nodes.validate(storage)?;
        if self.nodes.block_count() == 0 {
            return Ok(false);
        }
        let (block, low_hash) = self.prepare(key, workspace);
        let bytes = &mut workspace.bytes_mut()[..FILTER_BYTES];
        self.nodes
            .read_at(storage, u64::from(block) * FILTER_BYTES as u64, bytes)?;
        Ok(check_block(bytes, low_hash))
    }

    /// Record only successful, distinct exact-set insertion transitions. This
    /// convenience form allocates bounded transient scratch. All counter
    /// overflow checks finish before any allocation or payload write.
    pub fn insert_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        workspace: &mut Workspace<'_>,
    ) -> Result<CountingBloomBatchStats> {
        self.insert_many_with_scratch(
            storage,
            keys,
            &mut CountingBloomBatchScratch::new(),
            workspace,
        )
    }

    pub fn insert_many_with_scratch(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        scratch: &mut CountingBloomBatchScratch,
        workspace: &mut Workspace<'_>,
    ) -> Result<CountingBloomBatchStats> {
        self.mutate_many(storage, keys, true, scratch, workspace)
    }

    /// Record only successful, distinct exact-set removal transitions. Never
    /// construct this batch from filter positives. All underflow checks finish
    /// before any write, including when different keys share a counter.
    pub fn remove_known_present_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        workspace: &mut Workspace<'_>,
    ) -> Result<CountingBloomBatchStats> {
        self.remove_known_present_many_with_scratch(
            storage,
            keys,
            &mut CountingBloomBatchScratch::new(),
            workspace,
        )
    }

    pub fn remove_known_present_many_with_scratch(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        scratch: &mut CountingBloomBatchScratch,
        workspace: &mut Workspace<'_>,
    ) -> Result<CountingBloomBatchStats> {
        self.mutate_many(storage, keys, false, scratch, workspace)
    }

    fn mutate_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        inserting: bool,
        scratch: &mut CountingBloomBatchScratch,
        workspace: &mut Workspace<'_>,
    ) -> Result<CountingBloomBatchStats> {
        check_batch(keys.len())?;
        self.nodes.validate(storage)?;
        let stats = CountingBloomBatchStats {
            keys: keys.len() as u32,
            ..CountingBloomBatchStats::default()
        };
        if keys.is_empty() {
            return Ok(stats);
        }
        let unallocated = self.nodes.block_count() == 0;
        if unallocated && !inserting {
            return Err(underflow());
        }
        if let [key] = keys {
            // The eight banks are disjoint and already ordered by address.
            // A singleton needs neither allocation nor a sorting/compaction
            // pass; it uses the same preflight and exact commit spans below.
            let (block, low_hash) = self.prepare(key, workspace);
            let mut patches = core::array::from_fn::<_, 8, _>(|bank| {
                CounterPatch::new(
                    u64::from(block) * COUNTERS_PER_BLOCK
                        + (counter_offset(bank, low_hash, SALTS[bank]) / 2) as u64,
                )
            });
            return self.apply_patches(
                storage,
                &mut patches,
                unallocated,
                inserting,
                workspace,
                stats,
            );
        }
        if keys.len() <= IMAGE_BATCH_KEYS {
            return self.mutate_images(storage, keys, unallocated, inserting, scratch, workspace);
        }
        if keys.len() >= DENSE_BATCH_KEYS && self.filter_blocks <= DENSE_MAX_BLOCKS {
            return self.mutate_dense(storage, keys, unallocated, inserting, scratch, workspace);
        }
        let patches = &mut scratch.patches;
        patches.clear();
        patches
            .try_reserve_exact(keys.len() * SALTS.len())
            .map_err(|_| Error::Capacity)?;
        for key in keys {
            let (block, low_hash) = self.prepare(key, workspace);
            for (bank, salt) in SALTS.iter().enumerate() {
                patches.push(CounterPatch::new(
                    u64::from(block) * COUNTERS_PER_BLOCK
                        + (counter_offset(bank, low_hash, *salt) / 2) as u64,
                ));
            }
        }
        patches.sort_unstable_by_key(|patch| patch.counter());
        // Combine contributions, never keys: colliding distinct keys must each
        // be counted. At most MAX_BATCH_KEYS contributions reach any counter.
        let mut used = 0;
        for at in 0..patches.len() {
            if used != 0 && patches[used - 1].counter() == patches[at].counter() {
                let value = patches[used - 1].value() + 1;
                patches[used - 1].set_value(value);
            } else {
                patches[used] = patches[at];
                used += 1;
            }
        }
        patches.truncate(used);
        self.apply_patches(storage, patches, unallocated, inserting, workspace, stats)
    }

    fn mutate_images(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        unallocated: bool,
        inserting: bool,
        scratch: &mut CountingBloomBatchScratch,
        workspace: &mut Workspace<'_>,
    ) -> Result<CountingBloomBatchStats> {
        let CountingBloomBatchScratch { probes, images, .. } = scratch;
        probes.clear();
        probes
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        images.clear();
        images
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        for key in keys {
            let (block, low_hash) = self.prepare(key, workspace);
            probes.push(QueryProbe {
                block,
                low_hash,
                output: 0,
            });
        }
        probes.sort_unstable_by_key(|probe| probe.block);
        let mut stats = CountingBloomBatchStats {
            keys: keys.len() as u32,
            ..CountingBloomBatchStats::default()
        };
        let mut at = 0;
        let mut blocks = [0u32; IMAGE_BATCH_KEYS];
        while at < probes.len() {
            let first = probes[at].block;
            let page = first / BLOCKS_PER_NODE;
            let end =
                at + probes[at..].partition_point(|probe| probe.block / BLOCKS_PER_NODE == page);
            let span = (probes[end - 1].block - first + 1) as usize * FILTER_BYTES;
            let bytes = &mut workspace.bytes_mut()[..span];
            if !unallocated {
                self.nodes
                    .read_at(storage, u64::from(first) * FILTER_BYTES as u64, bytes)
                    .expect("counting Bloom image preflight read");
                stats.nodes_read += 1;
            }
            while at < end {
                let block = probes[at].block;
                let offset = (block - first) as usize * FILTER_BYTES;
                let mut next = if unallocated {
                    [0; FILTER_BYTES]
                } else {
                    bytes[offset..offset + FILTER_BYTES].try_into().unwrap()
                };
                let mut touched = [0u32; SALTS.len()];
                while at < end && probes[at].block == block {
                    for (bank, salt) in SALTS.iter().enumerate() {
                        let offset = counter_offset(bank, probes[at].low_hash, *salt);
                        let value = update(counter(&next, offset), 1, inserting)?;
                        next[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
                        touched[bank] |= 1 << (offset / 2 % 32);
                    }
                    at += 1;
                }
                stats.counters_changed += touched.iter().map(|bits| bits.count_ones()).sum::<u32>();
                blocks[images.len()] = block;
                images.push(next);
            }
        }
        // All images are complete proposed results and every counter has been
        // checked. Allocation and commits start only after global preflight.
        if unallocated {
            self.allocate(storage);
        }
        let mut at = 0;
        while at < images.len() {
            let first = at;
            at += 1;
            while at < images.len()
                && blocks[at] == blocks[at - 1] + 1
                && blocks[at] / BLOCKS_PER_ALLOCATION == blocks[first] / BLOCKS_PER_ALLOCATION
            {
                at += 1;
            }
            self.nodes
                .write_at(
                    storage,
                    u64::from(blocks[first]) * FILTER_BYTES as u64,
                    images[first..at].as_flattened(),
                )
                .expect("counting Bloom image commit write");
            stats.spans_written += 1;
        }
        Ok(stats)
    }

    fn mutate_dense(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        unallocated: bool,
        inserting: bool,
        scratch: &mut CountingBloomBatchScratch,
        workspace: &mut Workspace<'_>,
    ) -> Result<CountingBloomBatchStats> {
        let CountingBloomBatchScratch { probes, dense, .. } = scratch;
        probes.clear();
        probes
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        let counters = self.filter_blocks as usize * COUNTERS_PER_BLOCK as usize;
        // Keep initialized reusable backing. Selected populated pages are
        // overwritten by their authoritative reads before any value is used.
        if unallocated {
            dense.clear();
        }
        dense
            .try_reserve_exact(counters.saturating_sub(dense.len()))
            .map_err(|_| Error::Capacity)?;
        dense.resize(counters, 0);
        // Each input belongs to one block. Partitioning by block lets one
        // 32-byte bank mask count changed counters, then be reused, instead of
        // retaining a 4 KiB bitmap for the complete filter on the stack.
        let mut heads = [u32::MAX; DENSE_MAX_BLOCKS as usize];
        let mut pages = 0u16;
        for key in keys {
            let (block, low_hash) = self.prepare(key, workspace);
            probes.push(QueryProbe {
                block,
                low_hash,
                output: heads[block as usize],
            });
            heads[block as usize] = (probes.len() - 1) as u32;
            pages |= 1u16 << (block / BLOCKS_PER_NODE);
        }
        let mut stats = CountingBloomBatchStats {
            keys: keys.len() as u32,
            ..CountingBloomBatchStats::default()
        };
        let counters_per_page = NODE_BYTES / 2;
        let page_count = counters.div_ceil(counters_per_page);
        for page in 0..page_count {
            if pages & (1u16 << page) == 0 {
                continue;
            }
            let first = page * counters_per_page;
            let end = (first + counters_per_page).min(counters);
            let values = &mut dense[first..end];
            if !unallocated {
                self.nodes
                    .read_at(storage, (page * NODE_BYTES) as u64, dense_bytes_mut(values))
                    .expect("counting Bloom dense preflight read");
                stats.nodes_read += 1;
            }
            for (within_page, values) in values
                .chunks_exact_mut(COUNTERS_PER_BLOCK as usize)
                .enumerate()
            {
                let block = page * BLOCKS_PER_NODE as usize + within_page;
                let mut at = heads[block];
                if at == u32::MAX {
                    continue;
                }
                let mut touched = [0u32; SALTS.len()];
                while at != u32::MAX {
                    let probe = probes[at as usize];
                    for (bank, salt) in SALTS.iter().enumerate() {
                        let offset = counter_offset(bank, probe.low_hash, *salt) / 2;
                        values[offset] = update(values[offset], 1, inserting)?;
                        touched[bank] |= 1u32 << (offset % 32);
                    }
                    at = probe.output;
                }
                stats.counters_changed += touched.iter().map(|bits| bits.count_ones()).sum::<u32>();
            }
        }
        // All selected pages hold complete proposed results. Check arithmetic
        // on each source page before reading a later page, then commit only
        // after every touched counter has passed. Untouched pages are skipped.
        if unallocated {
            self.allocate(storage);
        }
        let mut page = 0;
        while page < page_count {
            if pages & (1u16 << page) == 0 {
                page += 1;
                continue;
            }
            let first = page;
            page += 1;
            while page < page_count && pages & (1u16 << page) != 0 {
                page += 1;
            }
            let end = (page * counters_per_page).min(counters);
            self.nodes
                .write_at(
                    storage,
                    (first * NODE_BYTES) as u64,
                    dense_bytes(&dense[first * counters_per_page..end]),
                )
                .expect("counting Bloom dense commit write");
            stats.spans_written += 1;
        }
        Ok(stats)
    }

    fn apply_patches(
        &mut self,
        storage: &mut dyn Storage,
        patches: &mut [CounterPatch],
        unallocated: bool,
        inserting: bool,
        workspace: &mut Workspace<'_>,
        mut stats: CountingBloomBatchStats,
    ) -> Result<CountingBloomBatchStats> {
        if !unallocated {
            let mut at = 0;
            while at < patches.len() {
                let first = patches[at].counter();
                let end = at
                    + patches[at..].partition_point(|patch| {
                        patch.counter() / COUNTERS_PER_NODE == first / COUNTERS_PER_NODE
                    });
                let span = ((patches[end - 1].counter() - first + 1) * 2) as usize;
                let bytes = &mut workspace.bytes_mut()[..span];
                self.nodes
                    .read_at(storage, first * 2, bytes)
                    .expect("counting Bloom batch preflight read");
                stats.nodes_read += 1;
                for patch in &mut patches[at..end] {
                    let offset = ((patch.counter() - first) * 2) as usize;
                    patch.set_value(update(counter(bytes, offset), patch.value(), inserting)?);
                }
                at = end;
            }
        }
        // An unallocated insertion starts at exact zeros. Its combined
        // contributions are already the final values and are <=1024, so no
        // zero-filled node scratch or per-counter addition is needed.
        // Only proposed final values remain; there are no before-images and no
        // persistent mutation has occurred. Every later failure must trap.
        if unallocated {
            self.allocate(storage);
        }
        stats.counters_changed = patches.len() as u32;
        let mut at = 0;
        while at < patches.len() {
            let first = patches[at].counter();
            let mut len = 0;
            while at < patches.len()
                && patches[at].counter() == first + len as u64
                && patches[at].counter() / COUNTERS_PER_NODE == first / COUNTERS_PER_NODE
            {
                workspace.bytes_mut()[len * 2..len * 2 + 2]
                    .copy_from_slice(&patches[at].value().to_le_bytes());
                at += 1;
                len += 1;
            }
            self.nodes
                .write_at(storage, first * 2, &workspace.bytes()[..len * 2])
                .expect("counting Bloom batch commit write");
            stats.spans_written += 1;
        }
        Ok(stats)
    }

    /// Hash and group queries, fetching each touched 4 KiB node once. Output
    /// order matches keys, including duplicate queries. Length and batch bounds
    /// reject before output changes or payload reads.
    pub fn may_contain_many(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        out: &mut [bool],
        workspace: &mut Workspace<'_>,
    ) -> Result<CountingBloomBatchStats> {
        self.may_contain_many_with_scratch(
            storage,
            keys,
            out,
            &mut CountingBloomBatchScratch::new(),
            workspace,
        )
    }

    pub fn may_contain_many_with_scratch(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        out: &mut [bool],
        scratch: &mut CountingBloomBatchScratch,
        workspace: &mut Workspace<'_>,
    ) -> Result<CountingBloomBatchStats> {
        check_batch(keys.len())?;
        if keys.len() != out.len() {
            return Err(Error::InvalidInput("counting Bloom output length"));
        }
        self.nodes.validate(storage)?;
        let mut stats = CountingBloomBatchStats {
            keys: keys.len() as u32,
            ..CountingBloomBatchStats::default()
        };
        if self.nodes.block_count() == 0 {
            out.fill(false);
            return Ok(stats);
        }
        if let [key] = keys {
            let (block, low_hash) = self.prepare(key, workspace);
            let bytes = &mut workspace.bytes_mut()[..FILTER_BYTES];
            self.nodes
                .read_at(storage, u64::from(block) * FILTER_BYTES as u64, bytes)?;
            out[0] = check_block(bytes, low_hash);
            stats.nodes_read = 1;
            return Ok(stats);
        }
        let probes = &mut scratch.probes;
        probes.clear();
        probes
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        for (output, key) in keys.iter().enumerate() {
            let (block, low_hash) = self.prepare(key, workspace);
            probes.push(QueryProbe {
                block,
                low_hash,
                output: output as u32,
            });
        }
        probes.sort_unstable_by_key(|probe| probe.block);
        let mut at = 0;
        while at < probes.len() {
            let first = probes[at].block;
            let end = at
                + probes[at..].partition_point(|probe| {
                    probe.block / BLOCKS_PER_NODE == first / BLOCKS_PER_NODE
                });
            let span = (probes[end - 1].block - first + 1) as usize * FILTER_BYTES;
            let bytes = &mut workspace.bytes_mut()[..span];
            self.nodes
                .read_at(storage, u64::from(first) * FILTER_BYTES as u64, bytes)?;
            stats.nodes_read += 1;
            for probe in &probes[at..end] {
                let offset = (probe.block - first) as usize * FILTER_BYTES;
                out[probe.output as usize] =
                    check_block(&bytes[offset..offset + FILTER_BYTES], probe.low_hash);
            }
            at = end;
        }
        Ok(stats)
    }

    fn prepare(&self, key: &K, workspace: &mut Workspace<'_>) -> (u32, u32) {
        let hash = hash_key(key, self.seed, workspace);
        (
            (((hash >> 32) * u64::from(self.filter_blocks)) >> 32) as u32,
            hash as u32,
        )
    }

    fn allocate(&mut self, storage: &mut dyn Storage) {
        self.nodes
            .ensure_nodes(storage, self.counter_bytes().div_ceil(NODE_BYTES as u64))
            .expect("counting Bloom payload allocation");
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.nodes.retire(storage)
    }
}

fn check_batch(len: usize) -> Result<()> {
    if len > COUNTING_BLOOM_MAX_BATCH_KEYS {
        Err(Error::InvalidInput("counting Bloom batch too large"))
    } else {
        Ok(())
    }
}

fn underflow() -> Error {
    Error::InvalidInput("counting Bloom counter underflow")
}

fn update(old: u16, amount: u16, inserting: bool) -> Result<u16> {
    if inserting {
        old.checked_add(amount).ok_or(Error::Overflow)
    } else {
        old.checked_sub(amount).ok_or_else(underflow)
    }
}

fn counter_offset(bank: usize, low_hash: u32, salt: u32) -> usize {
    (bank * 32 + (low_hash.wrapping_mul(salt) >> 27) as usize) * 2
}

fn counter(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
}

fn check_block(bytes: &[u8], low_hash: u32) -> bool {
    SALTS
        .iter()
        .enumerate()
        .all(|(bank, salt)| counter(bytes, counter_offset(bank, low_hash, *salt)) != 0)
}

fn dense_bytes(values: &[u16]) -> &[u8] {
    const {
        assert!(
            cfg!(target_endian = "little"),
            "counting Bloom requires little endian"
        );
    }
    // SAFETY: initialized u16s have no padding. On the compiled LE target,
    // their immutable object bytes are exactly the fixed counter encoding.
    unsafe { core::slice::from_raw_parts(values.as_ptr().cast(), core::mem::size_of_val(values)) }
}
fn dense_bytes_mut(values: &mut [u16]) -> &mut [u8] {
    const {
        assert!(
            cfg!(target_endian = "little"),
            "counting Bloom requires little endian"
        );
    }
    // SAFETY: every u16 bit pattern is valid, with no padding. The unique byte
    // loan covers only this initialized slice and ends before typed access.
    unsafe {
        core::slice::from_raw_parts_mut(values.as_mut_ptr().cast(), core::mem::size_of_val(values))
    }
}

#[cfg(test)]
#[path = "counting_bloom_tests.rs"]
mod tests;
