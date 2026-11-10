//! Positive weighted Count-Min Sketch with four rows of 2,048 `u64` counters.
//!
//! The matrix occupies exactly one exclusive 64 KiB stable block. Counters are
//! row-major, little endian; its retained descriptor contains no counter cache.
//! Each row hashes the canonical `FixedKey` bytes with a separately domain-
//! seeded, pinned XXH64 invocation. This practical separation is not a proof of
//! independent universal hashes and makes no adversarial probability guarantee.
//!
//! Positive updates and additive merges preserve the usual no-underestimation
//! property. Estimates can overcount collisions and cannot enumerate keys.
//! The original algorithm and its independent-hash analysis are described by
//! Cormode and Muthukrishnan, *An Improved Data Stream Summary: The Count-Min
//! Sketch and its Applications*:
//! <https://www.cs.umass.edu/~mcgregor/711S18/countmin.pdf>.
//!
//! Arithmetic overflow rejects before any counter write or lazy allocation.
//! Commit failures trap, relying on IC rollback; staged values are planned new
//! counters, never an undo journal. Native callers must discard an aborted image.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("count_min.rs");

use crate::hash::{XXH64_POLICY, Xxh64Word, hash_encoded_key};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

pub const COUNT_MIN_ROWS: usize = 4;
pub const COUNT_MIN_WIDTH: usize = 2048;
pub const COUNT_MIN_COUNTERS: usize = COUNT_MIN_ROWS * COUNT_MIN_WIDTH;
pub const COUNT_MIN_BYTES: usize = COUNT_MIN_COUNTERS * 8;
pub const COUNT_MIN_PAGES: usize = COUNT_MIN_BYTES / NODE_BYTES;
/// Batches are bounded to 4,096 updates. Sparse grouping scratch uses four
/// 16-byte entries per update; dense scratch uses one 64 KiB next matrix.
pub const COUNT_MIN_MAX_BATCH_UPDATES: usize = 4096;
/// Grouped estimates accept at most 4,096 keys. Their transient page grouping
/// uses four four-byte entries per key, in addition to the caller's outputs.
pub const COUNT_MIN_MAX_BATCH_QUERIES: usize = 4096;
/// Convenience crossover selected by matched IC calls. Explicit scratch
/// methods let callers choose either access pattern for their own workload.
pub const COUNT_MIN_DENSE_BATCH_UPDATES: usize = 256;

const COUNTERS_PER_PAGE: usize = NODE_BYTES / 8;
// Distinct row seeds for every retained seed: seed XOR ROW_DOMAINS[row].
// These constants, seed derivation, full XXH64 calls and low-11-bit reduction
// form one frozen interpretation contract; they are not double hashing.
const ROW_DOMAINS: [u64; COUNT_MIN_ROWS] = [
    0x243f_6a88_85a3_08d3,
    0x1319_8a2e_0370_7344,
    0xa409_3822_299f_31d0,
    0x082e_fa98_ec4e_6c89,
];
const _: () = {
    assert!(COUNT_MIN_BYTES == 65_536);
    assert!(COUNT_MIN_WIDTH.is_power_of_two());
    assert!(COUNT_MIN_COUNTERS <= u16::MAX as usize);
    assert!(COUNT_MIN_WIDTH.is_multiple_of(COUNTERS_PER_PAGE));
    assert!(COUNT_MIN_MAX_BATCH_QUERIES <= u16::MAX as usize);
    assert!((COUNT_MIN_COUNTERS - 1) * 8 <= u16::MAX as usize);
    assert!(u16::MAX as usize / NODE_BYTES < COUNT_MIN_PAGES);
};

/// Actual stable traffic, excluding allocation/zeroing by the block authority.
/// Each read page is fetched once during preflight. Sparse writes are contiguous
/// changed-counter runs; dense writes cover each changed page completely and
/// combine consecutive pages into one provider call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountMinBatchStats {
    pub updates: u32,
    pub counters_added: u32,
    pub pages_read: u32,
    pub pages_written: u32,
    pub write_calls: u32,
    pub bytes_read: u32,
    pub bytes_written: u32,
}

/// Actual stable traffic, excluding block allocation/zeroing. `pages_read`
/// includes both source and destination pages, each read at most once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CountMinMergeStats {
    pub counters_added: u32,
    pub pages_read: u32,
    pub pages_written: u32,
    pub write_calls: u32,
    pub bytes_read: u32,
    pub bytes_written: u32,
}

/// Borrowed transient batch scratch, not a persistent or prepared capability.
/// Only the requested prefix is overwritten. The private counter/value fields
/// are rebuilt from this call's keys, weights and immutable hash configuration.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CountMinBatchEntry {
    value: u64,
    counter: u16,
}
const _: () = assert!(core::mem::size_of::<CountMinBatchEntry>() == 16);

/// Borrowed transient query grouping, rebuilt from the current keys and hash
/// configuration. Byte offsets fit u16 exactly: 8191 * 8 = 65528. Dividing any
/// u16 offset by the 4096-byte node size fits the sixteen page buckets directly.
/// Output positions keep duplicate and unordered keys distinct.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CountMinQueryEntry {
    offset: u16,
    input: u16,
}
const _: () = assert!(core::mem::size_of::<CountMinQueryEntry>() == 4);

#[derive(Clone, Copy, Default)]
struct Span {
    first: u16,
    end: u16,
}

/// Move-only Nyxus descriptor owning one lazy matrix block. Keep this and the
/// shared Minima `Root` in private root-attached Nyxus Data; storage, workspace
/// and transient scratch are borrowed per operation and never retained.
#[repr(C)]
pub struct CountMinSketch<K: FixedKey> {
    collection: Collection,
    seed: u64,
    key: PhantomData<fn() -> K>,
}

// SAFETY: only the move-only retained Collection and inline immutable seed are
// owned. No decoded K, provider, workspace, transient scratch or code pointer
// is retained. CONTRACT pins canonical key bytes and all counter/hash semantics.
unsafe impl<K: FixedKey> NyxusData for CountMinSketch<K> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey> CountMinSketch<K> {
    /// This contract includes the collection implementation and logical key
    /// interpretation; retained admission carries it automatically. The
    /// per-descriptor seed is retained unchanged.
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaCountMin/4x2048/u64-le/positive/v1",
        &[],
        &[
            SOURCE_POLICY,
            crate::MINIMA_POLICY,
            K::CONTRACT,
            XXH64_POLICY,
        ],
    );

    pub fn new(storage: &mut dyn Storage, seed: u64) -> Result<Self> {
        const {
            assert!(K::WIDTH <= NODE_BYTES, "Count-Min key exceeds workspace");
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

    /// Add a strictly positive weight. A populated matrix reads four exact
    /// eight-byte counters, preflights all four sums, then writes four counters.
    /// A lazy empty matrix needs no payload read. Zero weight rejects.
    pub fn add(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        positive_weight: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if positive_weight == 0 {
            return Err(Error::InvalidInput("Count-Min weight must be positive"));
        }
        let counters = self.counters(key, workspace);
        let mut next = [positive_weight; COUNT_MIN_ROWS];
        let populated = self.collection.block_count() != 0;
        if !populated {
            self.collection.validate(storage)?;
        } else {
            for (index, counter) in counters.iter().enumerate() {
                let bytes = &mut workspace.bytes_mut()[..8];
                self.collection
                    .read_at(storage, u64::from(*counter) * 8, bytes)?;
                next[index] = decode(bytes)
                    .checked_add(positive_weight)
                    .ok_or(Error::Overflow)?;
            }
        }
        if !populated {
            self.collection
                .ensure_nodes(storage, COUNT_MIN_PAGES as u64)?;
        }
        for (counter, value) in counters.iter().zip(next) {
            self.collection
                .write_at(storage, u64::from(*counter) * 8, &value.to_le_bytes())
                .expect("Count-Min admitted counter write");
        }
        Ok(())
    }

    /// Return the minimum of all four row counters. For accepted positive
    /// updates this never underestimates the exact frequency, but collisions
    /// can overestimate it. A lazy empty sketch returns zero without fetching.
    pub fn estimate(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        if self.collection.block_count() == 0 {
            self.collection.validate(storage)?;
            return Ok(0);
        }
        if K::WIDTH == 8 {
            let bytes = &mut workspace.bytes_mut()[..8];
            key.encode(bytes);
            let prepared = Xxh64Word::new(u64::from_le_bytes(bytes.try_into().unwrap()));
            // Keep only the seed-independent lane in transient scalars. A zero
            // row can now finish before hashing any later row, as well as
            // before reading it. The key bytes may be overwritten by reads.
            let counters = ROW_DOMAINS.iter().enumerate().map(|(row, domain)| {
                let column = prepared.hash(self.seed ^ domain) as usize & (COUNT_MIN_WIDTH - 1);
                (row * COUNT_MIN_WIDTH + column) as u16
            });
            return self.estimate_counters(storage, counters, workspace);
        }
        self.estimate_counters(
            storage,
            self.counters(key, workspace).into_iter(),
            workspace,
        )
    }

    fn estimate_counters(
        &self,
        storage: &dyn Storage,
        counters: impl Iterator<Item = u16>,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        let mut estimate = u64::MAX;
        for counter in counters {
            let bytes = &mut workspace.bytes_mut()[..8];
            self.collection
                .read_at(storage, u64::from(counter) * 8, bytes)?;
            estimate = estimate.min(decode(bytes));
            if estimate == 0 {
                break;
            }
        }
        Ok(estimate)
    }

    /// Required grouping entries for a bounded estimate batch.
    pub fn estimate_scratch_len(queries: usize) -> Result<usize> {
        if queries > COUNT_MIN_MAX_BATCH_QUERIES {
            Err(Error::Capacity)
        } else {
            Ok(queries * COUNT_MIN_ROWS)
        }
    }

    /// Estimate arbitrary keys in their original order, including duplicates.
    /// Hashing and bounded page grouping are part of the operation. Each active
    /// logical page is read once, using only its requested bounding span; keys
    /// whose minimum becomes zero do not require later-row reads. Singletons
    /// use the normal scalar path without allocating grouping scratch.
    ///
    /// Bounds and provider validation precede output changes. A backend read
    /// failure can leave a completed prefix of page groups reflected in output.
    pub fn estimate_many(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        output: &mut [u64],
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let count = Self::estimate_scratch_len(keys.len())?;
        if output.len() != keys.len() {
            return Err(Error::Bounds);
        }
        if keys.len() == 1 {
            output[0] = self.estimate(storage, &keys[0], workspace)?;
            return Ok(());
        }
        if keys.is_empty() || self.collection.block_count() == 0 {
            self.collection.validate(storage)?;
            output.fill(0);
            return Ok(());
        }
        let mut scratch = Vec::new();
        scratch
            .try_reserve_exact(count)
            .map_err(|_| Error::Capacity)?;
        scratch.resize(count, CountMinQueryEntry::default());
        self.estimate_many_with_scratch(storage, keys, output, &mut scratch, workspace)
    }

    /// Grouped estimates using at least four reusable entries per key. Only
    /// that prefix is overwritten. No stable payload or prepared identity is
    /// cached; canonical key bytes and all row hashes are rebuilt on each call.
    pub fn estimate_many_with_scratch(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        output: &mut [u64],
        scratch: &mut [CountMinQueryEntry],
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let count = Self::estimate_scratch_len(keys.len())?;
        if output.len() != keys.len() || scratch.len() < count {
            return Err(Error::Bounds);
        }
        self.collection.validate(storage)?;
        if keys.is_empty() || self.collection.block_count() == 0 {
            output.fill(0);
            return Ok(());
        }
        let entries = &mut scratch[..count];
        for (input, (key, row_entries)) in keys
            .iter()
            .zip(entries.chunks_exact_mut(COUNT_MIN_ROWS))
            .enumerate()
        {
            for (entry, counter) in row_entries.iter_mut().zip(self.counters(key, workspace)) {
                *entry = CountMinQueryEntry {
                    offset: counter * 8,
                    input: input as u16,
                };
            }
        }
        // Only page order is needed. A bounded counting partition avoids a
        // complete counter comparison sort and keeps row order for zero exits.
        let mut ends = [0usize; COUNT_MIN_PAGES];
        for entry in entries.iter() {
            ends[usize::from(entry.offset) / NODE_BYTES] += 1;
        }
        for page in 1..COUNT_MIN_PAGES {
            ends[page] += ends[page - 1];
        }
        let mut next = [0usize; COUNT_MIN_PAGES];
        next[1..].copy_from_slice(&ends[..COUNT_MIN_PAGES - 1]);
        for page in 0..COUNT_MIN_PAGES {
            while next[page] < ends[page] {
                let at = next[page];
                let target = usize::from(entries[at].offset) / NODE_BYTES;
                if target == page {
                    next[page] += 1;
                } else {
                    entries.swap(at, next[target]);
                    next[target] += 1;
                }
            }
        }
        output.fill(u64::MAX);
        let mut at = 0;
        for end in ends {
            let group = &entries[at..end];
            let mut first = u16::MAX;
            let mut last = 0;
            for entry in group {
                if output[usize::from(entry.input)] != 0 {
                    first = first.min(entry.offset);
                    last = last.max(entry.offset);
                }
            }
            if first != u16::MAX {
                let span = usize::from(last) - usize::from(first) + 8;
                let bytes = &mut workspace.bytes_mut()[..span];
                self.collection.read_at(storage, u64::from(first), bytes)?;
                for entry in group {
                    let estimate = &mut output[usize::from(entry.input)];
                    if *estimate != 0 {
                        let offset = usize::from(entry.offset) - usize::from(first);
                        *estimate = (*estimate).min(decode(&bytes[offset..offset + 8]));
                    }
                }
            }
            at = end;
        }
        Ok(())
    }

    /// Required entry count for a bounded batch, including all four rows.
    pub fn batch_scratch_len(updates: usize) -> Result<usize> {
        if updates > COUNT_MIN_MAX_BATCH_UPDATES {
            Err(Error::Capacity)
        } else {
            Ok(updates * COUNT_MIN_ROWS)
        }
    }

    /// Bounded convenience form. Batches of at least 256 updates allocate a
    /// 64 KiB next matrix and use dense page access. Smaller batches allocate
    /// 64 grouping bytes per update. Preparation and allocation are real work.
    pub fn add_many(
        &mut self,
        storage: &mut dyn Storage,
        updates: &[(K, u64)],
        workspace: &mut Workspace<'_>,
    ) -> Result<CountMinBatchStats> {
        let count = Self::batch_scratch_len(updates.len())?;
        if updates.len() >= COUNT_MIN_DENSE_BATCH_UPDATES {
            let mut scratch = Vec::new();
            scratch
                .try_reserve_exact(COUNT_MIN_COUNTERS)
                .map_err(|_| Error::Capacity)?;
            scratch.resize(COUNT_MIN_COUNTERS, 0u64);
            return self.add_many_dense_with_scratch(storage, updates, &mut scratch, workspace);
        }
        let mut scratch = Vec::new();
        scratch
            .try_reserve_exact(count)
            .map_err(|_| Error::Capacity)?;
        scratch.resize(count, CountMinBatchEntry::default());
        self.add_many_with_scratch(storage, updates, &mut scratch, workspace)
    }

    /// Group all row updates by page and counter, summing duplicate/colliding
    /// deltas before storage access. All sums and every saved counter are
    /// preflighted before allocation or writes. Scratch then contains planned
    /// next values, committed as sorted contiguous runs without rereading.
    pub fn add_many_with_scratch(
        &mut self,
        storage: &mut dyn Storage,
        updates: &[(K, u64)],
        scratch: &mut [CountMinBatchEntry],
        workspace: &mut Workspace<'_>,
    ) -> Result<CountMinBatchStats> {
        let count = Self::batch_scratch_len(updates.len())?;
        if scratch.len() < count {
            return Err(Error::Bounds);
        }
        self.collection.validate(storage)?;
        let mut stats = CountMinBatchStats {
            updates: updates.len() as u32,
            ..CountMinBatchStats::default()
        };
        let entries = &mut scratch[..count];
        for ((key, weight), row_entries) in
            updates.iter().zip(entries.chunks_exact_mut(COUNT_MIN_ROWS))
        {
            if *weight == 0 {
                return Err(Error::InvalidInput("Count-Min weight must be positive"));
            }
            for (entry, counter) in row_entries.iter_mut().zip(self.counters(key, workspace)) {
                *entry = CountMinBatchEntry {
                    value: *weight,
                    counter,
                };
            }
        }
        if entries.is_empty() {
            return Ok(stats);
        }
        entries.sort_unstable_by_key(|entry| entry.counter);
        let mut used = 0;
        for at in 0..entries.len() {
            let entry = entries[at];
            if used != 0 && entries[used - 1].counter == entry.counter {
                entries[used - 1].value = entries[used - 1]
                    .value
                    .checked_add(entry.value)
                    .ok_or(Error::Overflow)?;
            } else {
                entries[used] = entry;
                used += 1;
            }
        }
        let entries = &mut entries[..used];
        stats.counters_added = used as u32;
        let populated = self.collection.block_count() != 0;
        if populated {
            let mut at = 0;
            while at < used {
                let first = usize::from(entries[at].counter);
                let page_end = (first / COUNTERS_PER_PAGE + 1) * COUNTERS_PER_PAGE;
                let end = at
                    + entries[at..].partition_point(|entry| usize::from(entry.counter) < page_end);
                let bytes_len = (usize::from(entries[end - 1].counter) - first + 1) * 8;
                let bytes = &mut workspace.bytes_mut()[..bytes_len];
                self.collection
                    .read_at(storage, (first * 8) as u64, bytes)?;
                stats.pages_read += 1;
                stats.bytes_read += bytes_len as u32;
                for entry in &mut entries[at..end] {
                    let offset = (usize::from(entry.counter) - first) * 8;
                    entry.value = decode(&bytes[offset..offset + 8])
                        .checked_add(entry.value)
                        .ok_or(Error::Overflow)?;
                }
                at = end;
            }
        }
        if !populated {
            self.collection
                .ensure_nodes(storage, COUNT_MIN_PAGES as u64)?;
        }
        let mut at = 0;
        let mut previous_page = usize::MAX;
        while at < used {
            let first = usize::from(entries[at].counter);
            let page = first / COUNTERS_PER_PAGE;
            let mut end = at + 1;
            while end < used
                && usize::from(entries[end].counter) == first + end - at
                && usize::from(entries[end].counter) / COUNTERS_PER_PAGE == page
            {
                end += 1;
            }
            let bytes_len = (end - at) * 8;
            let bytes = &mut workspace.bytes_mut()[..bytes_len];
            for (entry, out) in entries[at..end].iter().zip(bytes.chunks_exact_mut(8)) {
                out.copy_from_slice(&entry.value.to_le_bytes());
            }
            self.collection
                .write_at(storage, (first * 8) as u64, bytes)
                .expect("Count-Min admitted batch run write");
            stats.write_calls += 1;
            stats.bytes_written += bytes_len as u32;
            if page != previous_page {
                stats.pages_written += 1;
                previous_page = page;
            }
            at = end;
        }
        Ok(stats)
    }

    /// Dense alternative using 8,192 caller-owned `u64` next-counter slots
    /// (64 KiB) and a 1 KiB transient touched-counter bitset. Populated matrices
    /// read all sixteen nodes once. Hash all updates into the staged matrix,
    /// reject any overflow, then write each changed node once. No old counter
    /// journal, reread, sorting or per-counter stable write is needed.
    pub fn add_many_dense_with_scratch(
        &mut self,
        storage: &mut dyn Storage,
        updates: &[(K, u64)],
        scratch: &mut [u64],
        workspace: &mut Workspace<'_>,
    ) -> Result<CountMinBatchStats> {
        Self::batch_scratch_len(updates.len())?;
        if scratch.len() < COUNT_MIN_COUNTERS {
            return Err(Error::Bounds);
        }
        if updates.iter().any(|(_, weight)| *weight == 0) {
            return Err(Error::InvalidInput("Count-Min weight must be positive"));
        }
        self.collection.validate(storage)?;
        let mut stats = CountMinBatchStats {
            updates: updates.len() as u32,
            ..CountMinBatchStats::default()
        };
        if updates.is_empty() {
            return Ok(stats);
        }
        let next = &mut scratch[..COUNT_MIN_COUNTERS];
        let populated = self.collection.block_count() != 0;
        if populated {
            self.read_matrix(storage, next)?;
            stats.pages_read = COUNT_MIN_PAGES as u32;
            stats.bytes_read = COUNT_MIN_BYTES as u32;
        } else {
            next.fill(0);
        }
        let mut touched = [0u64; COUNT_MIN_COUNTERS / 64];
        let mut pages = 0u16;
        for (key, weight) in updates {
            for counter in self.counters(key, workspace) {
                let counter = usize::from(counter);
                next[counter] = next[counter].checked_add(*weight).ok_or(Error::Overflow)?;
                touched[counter / 64] |= 1u64 << (counter % 64);
                pages |= 1u16 << (counter / COUNTERS_PER_PAGE);
            }
        }
        stats.counters_added = touched.iter().map(|word| word.count_ones()).sum();
        if !populated {
            self.collection
                .ensure_nodes(storage, COUNT_MIN_PAGES as u64)?;
        }
        let mut page = 0;
        while page < COUNT_MIN_PAGES {
            if pages & (1u16 << page) == 0 {
                page += 1;
                continue;
            }
            let first = page;
            page += 1;
            while page < COUNT_MIN_PAGES && pages & (1u16 << page) != 0 {
                page += 1;
            }
            self.collection
                .write_at(
                    storage,
                    (first * NODE_BYTES) as u64,
                    counter_bytes(&next[first * COUNTERS_PER_PAGE..page * COUNTERS_PER_PAGE]),
                )
                .expect("Count-Min admitted dense batch page run write");
            stats.pages_written += (page - first) as u32;
            stats.write_calls += 1;
            stats.bytes_written += ((page - first) * NODE_BYTES) as u32;
        }
        Ok(stats)
    }

    /// Add a compatible matrix, allocating bounded 64 KiB transient scratch.
    /// Merge is additive, not idempotent: repeating it adds the source again.
    /// Key contracts and retained seeds must agree before any storage access.
    pub fn merge<Q: FixedKey>(
        &mut self,
        storage: &mut dyn Storage,
        other: &CountMinSketch<Q>,
        workspace: &mut Workspace<'_>,
    ) -> Result<CountMinMergeStats> {
        self.validate_merge(storage, other)?;
        if other.collection.block_count() == 0 {
            return Ok(CountMinMergeStats::default());
        }
        let mut scratch = Vec::new();
        scratch
            .try_reserve_exact(COUNT_MIN_COUNTERS)
            .map_err(|_| Error::Capacity)?;
        scratch.resize(COUNT_MIN_COUNTERS, 0u64);
        self.merge_inner(storage, other, &mut scratch, workspace)
    }

    /// Merge using 8,192 caller-owned `u64` next-counter slots (64 KiB), plus
    /// one reused node workspace. The scratch contains no old-value journal.
    /// Every source/destination page is fetched at most once; after global
    /// overflow preflight, adjacent bounding spans share a write call.
    pub fn merge_with_scratch<Q: FixedKey>(
        &mut self,
        storage: &mut dyn Storage,
        other: &CountMinSketch<Q>,
        scratch: &mut [u64],
        workspace: &mut Workspace<'_>,
    ) -> Result<CountMinMergeStats> {
        if scratch.len() < COUNT_MIN_COUNTERS {
            return Err(Error::Bounds);
        }
        self.validate_merge(storage, other)?;
        if other.collection.block_count() == 0 {
            return Ok(CountMinMergeStats::default());
        }
        self.merge_inner(
            storage,
            other,
            &mut scratch[..COUNT_MIN_COUNTERS],
            workspace,
        )
    }

    /// Consume the descriptor and release only its whole owned block. There
    /// is no decrement, deletion or in-place reset operation.
    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.retire(storage)
    }

    fn counters(&self, key: &K, workspace: &mut Workspace<'_>) -> [u16; COUNT_MIN_ROWS] {
        const {
            assert!(K::WIDTH <= NODE_BYTES, "Count-Min key exceeds workspace");
        }
        let bytes = &mut workspace.bytes_mut()[..K::WIDTH];
        key.encode(bytes);
        if K::WIDTH == 8 {
            let prepared = Xxh64Word::new(u64::from_le_bytes(bytes.try_into().unwrap()));
            return core::array::from_fn(|row| {
                let column =
                    (prepared.hash(self.seed ^ ROW_DOMAINS[row]) as usize) & (COUNT_MIN_WIDTH - 1);
                (row * COUNT_MIN_WIDTH + column) as u16
            });
        }
        core::array::from_fn(|row| {
            let column = (hash_encoded_key::<K>(bytes, self.seed ^ ROW_DOMAINS[row]) as usize)
                & (COUNT_MIN_WIDTH - 1);
            (row * COUNT_MIN_WIDTH + column) as u16
        })
    }

    fn validate_merge<Q: FixedKey>(
        &self,
        storage: &dyn Storage,
        other: &CountMinSketch<Q>,
    ) -> Result<()> {
        if Self::CONTRACT != CountMinSketch::<Q>::CONTRACT || self.seed != other.seed {
            return Err(Error::InvalidInput(
                "incompatible Count-Min contract or seed",
            ));
        }
        self.collection.validate(storage)?;
        other.collection.validate(storage)
    }

    fn merge_inner<Q: FixedKey>(
        &mut self,
        storage: &mut dyn Storage,
        other: &CountMinSketch<Q>,
        scratch: &mut [u64],
        workspace: &mut Workspace<'_>,
    ) -> Result<CountMinMergeStats> {
        let mut stats = CountMinMergeStats::default();
        let mut spans = [Span::default(); COUNT_MIN_PAGES];
        let populated = self.collection.block_count() != 0;
        for (page, span) in spans.iter_mut().enumerate() {
            let values = &mut scratch[page * COUNTERS_PER_PAGE..(page + 1) * COUNTERS_PER_PAGE];
            other.collection.read_at(
                storage,
                (page * NODE_BYTES) as u64,
                counter_bytes_mut(values),
            )?;
            stats.pages_read += 1;
            stats.bytes_read += NODE_BYTES as u32;
            if values[0] != 0 && values[COUNTERS_PER_PAGE - 1] != 0 {
                // Nonzero endpoints already prove the bounding span is the
                // complete node. Interior zeros still matter for the exact
                // count, but cannot change either span boundary.
                span.first = 0;
                span.end = COUNTERS_PER_PAGE as u16;
                for value in values.iter() {
                    stats.counters_added += u32::from(*value != 0);
                }
            } else {
                span.first = COUNTERS_PER_PAGE as u16;
                for (index, value) in values.iter().enumerate() {
                    if *value != 0 {
                        span.first = span.first.min(index as u16);
                        span.end = index as u16 + 1;
                        stats.counters_added += 1;
                    }
                }
            }
            if populated && span.end != 0 {
                let first = usize::from(span.first);
                let end = usize::from(span.end);
                if first == 0 && end == COUNTERS_PER_PAGE {
                    let bytes = self.collection.read_node(storage, page as u64, workspace)?;
                    stats.pages_read += 1;
                    stats.bytes_read += NODE_BYTES as u32;
                    for (value, encoded) in values.iter_mut().zip(bytes.chunks_exact(8)) {
                        *value = value.checked_add(decode(encoded)).ok_or(Error::Overflow)?;
                    }
                    continue;
                }
                let bytes_len = (end - first) * 8;
                let bytes = &mut workspace.bytes_mut()[..bytes_len];
                self.collection
                    .read_at(storage, (page * NODE_BYTES + first * 8) as u64, bytes)?;
                stats.pages_read += 1;
                stats.bytes_read += bytes_len as u32;
                for (value, encoded) in values[first..end].iter_mut().zip(bytes.chunks_exact(8)) {
                    *value = value.checked_add(decode(encoded)).ok_or(Error::Overflow)?;
                }
            }
        }
        if stats.counters_added == 0 {
            return Ok(stats);
        }
        if !populated {
            self.collection
                .ensure_nodes(storage, COUNT_MIN_PAGES as u64)?;
        }
        let mut page = 0;
        while page < COUNT_MIN_PAGES {
            let span = spans[page];
            if span.end == 0 {
                page += 1;
                continue;
            }
            let first = page * COUNTERS_PER_PAGE + usize::from(span.first);
            let mut end = page * COUNTERS_PER_PAGE + usize::from(span.end);
            stats.pages_written += 1;
            page += 1;
            while page < COUNT_MIN_PAGES
                && spans[page].end != 0
                && end == page * COUNTERS_PER_PAGE + usize::from(spans[page].first)
            {
                end = page * COUNTERS_PER_PAGE + usize::from(spans[page].end);
                stats.pages_written += 1;
                page += 1;
            }
            self.collection
                .write_at(
                    storage,
                    (first * 8) as u64,
                    counter_bytes(&scratch[first..end]),
                )
                .expect("Count-Min admitted merge span write");
            stats.write_calls += 1;
            stats.bytes_written += ((end - first) * 8) as u32;
        }
        Ok(stats)
    }

    fn read_matrix(&self, storage: &dyn Storage, values: &mut [u64]) -> Result<()> {
        // Retain one provider read per logical 4 KiB source granule. Reading
        // directly into initialized counters avoids a second decode/copy pass.
        for (page, bytes) in counter_bytes_mut(values)
            .chunks_exact_mut(NODE_BYTES)
            .enumerate()
        {
            self.collection
                .read_at(storage, (page * NODE_BYTES) as u64, bytes)?;
        }
        Ok(())
    }
}

fn counter_bytes(values: &[u64]) -> &[u8] {
    const {
        assert!(
            cfg!(target_endian = "little"),
            "Count-Min requires a little-endian target"
        );
    }
    // SAFETY: u64 has no padding, every element is initialized, and the byte
    // view shares the input's immutable lifetime. On the supported LE targets
    // its object representation is exactly the frozen u64-le matrix encoding.
    unsafe { core::slice::from_raw_parts(values.as_ptr().cast(), core::mem::size_of_val(values)) }
}

fn counter_bytes_mut(values: &mut [u64]) -> &mut [u8] {
    const {
        assert!(
            cfg!(target_endian = "little"),
            "Count-Min requires a little-endian target"
        );
    }
    // SAFETY: the initialized, uniquely borrowed u64 slice has no padding and
    // accepts every bit pattern. The byte loan covers exactly its allocation;
    // no typed access overlaps it. LE object bytes are the fixed matrix bytes.
    unsafe {
        core::slice::from_raw_parts_mut(values.as_mut_ptr().cast(), core::mem::size_of_val(values))
    }
}

#[inline]
fn decode(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("fixed Count-Min counter width"))
}

#[cfg(test)]
#[path = "count_min_tests.rs"]
mod tests;
