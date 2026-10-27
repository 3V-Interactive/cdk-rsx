//! A 32-byte split-block Bloom filter over canonical Minima fixed keys.
//!
//! This uses the [Parquet split-block algorithm](https://parquet.apache.org/docs/file-format/bloomfilter/):
//! XXH64 with seed zero selects one 256-bit block; eight wrapping multiply/shift
//! masks each set one bit in one little-endian `u32` lane. This is the algorithm
//! over `FixedKey` bytes, not a Parquet file reader/writer or column encoding.
//! There are no false negatives for inserted keys. A positive answer requires
//! checking the exact index; false positives, hashing and exact lookups all
//! belong in an end-to-end cost comparison. Keys cannot be deleted.
//!
//! Scalar probes fetch one aligned 32-byte span. Several such reads from one
//! logical 4 KiB source page need not retain first-read eligibility. Explicit
//! page grouping fetches the minimum span covering that page's probes.
//! Preparation and sorting are caller-visible work, with no hidden cache.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("bloom_filter.rs");

use crate::hash::{XXH64_POLICY, hash_key};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

const SPLIT_BYTES: usize = 32;
const SPLITS_PER_NODE: u32 = (NODE_BYTES / SPLIT_BYTES) as u32;
const BUILD_BATCH_KEYS: usize = 4096;
const DENSE_BUILD_BYTES: u64 = 32 * 1024;
const DENSE_BUILD_KEYS: usize = 128;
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
const _: () = assert!(NODE_BYTES.is_multiple_of(SPLIT_BYTES));

/// Complete algorithm, hash and block interpretation input.
pub const BLOOM_FILTER_POLICY: [u8; 32] = crate::contract(
    "MinimaParquetSplitBlockXxh64Seed0/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY, XXH64_POLICY],
);

/// A move-only additive filter. A positive result is only a candidate match.
/// The fixed key must fit the shared node workspace; this rule is compiled.
///
/// ```compile_fail
/// use cdk_rsx_collections_minima::{Arena, FixedBytes};
/// use cdk_rsx_collections_minima::bloom_filter::BlockedBloomFilter;
/// use cdk_rsx_platform::memory::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let _ = BlockedBloomFilter::<FixedBytes<4097>>::new(&mut arena, 1);
/// ```
#[repr(C)]
pub struct BlockedBloomFilter<K: FixedKey> {
    nodes: Collection,
    split_blocks: u32,
    insertions: u64,
    key: PhantomData<K>,
}

// SAFETY: only the admitted retained Collection and scalar descriptor fields
// are owned. PhantomData owns no decoded K or allocation. CONTRACT pins K's
// canonical fixed bytes and the complete block/hash algorithm.
unsafe impl<K: FixedKey> NyxusData for BlockedBloomFilter<K> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

/// A transient prepared key probe, bound to its filter and its static key/hash
/// contract. Private fields and the K parameter prevent rebinding or supplying
/// a different key encoding. There is deliberately no Fixed/NyxusData impl.
pub struct BloomProbe<K: FixedKey> {
    owner: CollectionId,
    block: u32,
    low_hash: u32,
    key: PhantomData<K>,
}

impl<K: FixedKey> Copy for BloomProbe<K> {}
impl<K: FixedKey> Clone for BloomProbe<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: FixedKey> BloomProbe<K> {
    /// Sort probes by this value before `may_contain_grouped`.
    pub fn page(&self) -> u64 {
        u64::from(self.block / SPLITS_PER_NODE)
    }
}

impl<K: FixedKey> BlockedBloomFilter<K> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaBlockedBloomFilterKey/v1",
        &[],
        &[BLOOM_FILTER_POLICY, K::CONTRACT],
    );

    /// Create an empty filter with an explicit number of 32-byte split blocks.
    /// Parquet's block count is in `1..2^31`. No stable block is allocated
    /// until the first insertion; allocation then rounds the full chosen
    /// bitset up to exclusive 64 KiB blocks. Sizing controls false positives,
    /// not correctness, and this API makes no promised false-positive rate.
    pub fn new(storage: &mut dyn Storage, split_blocks: u32) -> Result<Self> {
        const {
            assert!(K::WIDTH <= NODE_BYTES, "Bloom key exceeds shared workspace");
        }
        if split_blocks == 0 || split_blocks >= 1 << 31 {
            return Err(Error::InvalidInput("Bloom split block count"));
        }
        Ok(Self {
            nodes: Collection::new(storage)?,
            split_blocks,
            insertions: 0,
            key: PhantomData,
        })
    }

    /// Build the complete filter from exact keys using one borrowed workspace
    /// and at most 32 KiB of transient preparation. Dense bounded bitsets are
    /// built directly in proposed bytes; other builds sort bounded hash chunks
    /// and fetch each touched logical source page once per chunk.
    pub fn from_keys(
        storage: &mut dyn Storage,
        keys: &[K],
        split_blocks: u32,
        workspace: &mut Workspace,
    ) -> Result<Self> {
        let mut filter = Self::new(storage, split_blocks)?;
        if keys.is_empty() {
            return Ok(filter);
        }
        if keys.len() >= DENSE_BUILD_KEYS && filter.bitset_bytes() <= DENSE_BUILD_BYTES {
            // Dense, bounded filters can be built directly in their exact
            // proposed bytes: hashing visits no stable page and needs no sort
            // or per-key probe vector. Large/small sparse builds keep grouping.
            let len = filter.bitset_bytes() as usize;
            let mut image = Vec::new();
            image.try_reserve_exact(len).map_err(|_| Error::Capacity)?;
            image.resize(len, 0u8);
            for key in keys {
                let probe = filter.prepare(key, workspace);
                let at = probe.block as usize * SPLIT_BYTES;
                update_block(&mut image[at..at + SPLIT_BYTES], probe.low_hash);
            }
            filter
                .nodes
                .ensure_nodes(storage, filter.bitset_bytes().div_ceil(NODE_BYTES as u64))?;
            filter
                .nodes
                .write_at(storage, 0, &image)
                .expect("Bloom dense construction write");
            filter.insertions = keys.len() as u64;
            return Ok(filter);
        }
        let mut probes = Vec::<(u32, u32)>::new();
        probes
            .try_reserve_exact(keys.len().min(BUILD_BATCH_KEYS))
            .map_err(|_| Error::Capacity)?;
        filter
            .nodes
            .ensure_nodes(storage, filter.bitset_bytes().div_ceil(NODE_BYTES as u64))?;
        for (batch, keys) in keys.chunks(BUILD_BATCH_KEYS).enumerate() {
            probes.clear();
            for key in keys {
                let probe = filter.prepare(key, workspace);
                probes.push((probe.block, probe.low_hash));
            }
            probes.sort_unstable_by_key(|probe| probe.0);
            let mut first = 0;
            while first < probes.len() {
                let low = probes[first].0;
                let page_end = (low / SPLITS_PER_NODE + 1) * SPLITS_PER_NODE;
                let end = first + probes[first..].partition_point(|probe| probe.0 < page_end);
                let span = (probes[end - 1].0 - low + 1) as usize * SPLIT_BYTES;
                let at = u64::from(low) * SPLIT_BYTES as u64;
                let bytes = &mut workspace.bytes_mut()[..span];
                if batch == 0 {
                    // These blocks were just claimed and initialized to zero;
                    // no earlier chunk has written any of their source pages.
                    bytes.fill(0);
                } else {
                    filter.nodes.read_at(storage, at, bytes)?;
                }
                let mut changed_first = span;
                let mut changed_end = 0;
                for &(block, low_hash) in &probes[first..end] {
                    let offset = (block - low) as usize * SPLIT_BYTES;
                    if update_block(&mut bytes[offset..offset + SPLIT_BYTES], low_hash) {
                        changed_first = changed_first.min(offset);
                        changed_end = offset + SPLIT_BYTES;
                    }
                }
                if changed_end != 0 {
                    filter
                        .nodes
                        .write_at(
                            storage,
                            at + changed_first as u64,
                            &bytes[changed_first..changed_end],
                        )
                        .expect("Bloom construction span write");
                }
                first = end;
            }
        }
        filter.insertions = keys.len() as u64;
        Ok(filter)
    }

    /// Number of insertion calls, including duplicates; this is not a set's
    /// exact cardinality. The filter cannot determine distinct cardinality.
    pub fn insertions(&self) -> u64 {
        self.insertions
    }
    pub fn is_empty(&self) -> bool {
        self.insertions == 0
    }
    pub fn split_block_count(&self) -> u32 {
        self.split_blocks
    }
    pub fn bitset_bytes(&self) -> u64 {
        u64::from(self.split_blocks) * SPLIT_BYTES as u64
    }
    /// Number of exclusive 64 KiB collection blocks, including final padding.
    pub fn block_count(&self) -> usize {
        self.nodes.block_count()
    }

    /// Add a key without removing any existing bit. The whole exact index must
    /// be represented before this filter may skip lookups in that index.
    pub fn insert(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<()> {
        let insertions = self.insertions.checked_add(1).ok_or(Error::Overflow)?;
        if self.insertions == 0 {
            self.nodes
                .ensure_nodes(storage, self.bitset_bytes().div_ceil(NODE_BYTES as u64))?;
        }
        let probe = self.prepare(key, workspace);
        let at = u64::from(probe.block) * SPLIT_BYTES as u64;
        let bytes = &mut workspace.bytes_mut()[..SPLIT_BYTES];
        self.nodes.read_at(storage, at, bytes)?;
        if update_block(bytes, probe.low_hash) {
            self.nodes.write_at(storage, at, bytes)?;
        }
        self.insertions = insertions;
        Ok(())
    }

    /// Hash a key and fetch exactly one 32-byte split block for a nonempty
    /// filter. `false` means definitely absent; `true` requires exact lookup.
    pub fn may_contain(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        if self.is_empty() {
            self.nodes.validate(storage)?;
            return Ok(false);
        }
        let probe = self.prepare(key, workspace);
        let bytes = &mut workspace.bytes_mut()[..SPLIT_BYTES];
        self.nodes
            .read_at(storage, u64::from(probe.block) * SPLIT_BYTES as u64, bytes)?;
        Ok(check_block(bytes, probe.low_hash))
    }

    /// Encode and hash a key without stable access or allocation. Include this
    /// work, and any grouping sort, when measuring a grouped filter lookup.
    pub fn prepare(&self, key: &K, workspace: &mut Workspace) -> BloomProbe<K> {
        const {
            assert!(K::WIDTH <= NODE_BYTES, "Bloom key exceeds shared workspace");
        }
        let hash = hash_key(key, 0, workspace);
        BloomProbe {
            owner: self.nodes.identity(),
            block: (((hash >> 32) * u64::from(self.split_blocks)) >> 32) as u32,
            low_hash: hash as u32,
            key: PhantomData,
        }
    }

    /// Check prepared probes in nondecreasing page order, fetching each
    /// distinct 4 KiB node once. Each fetch spans only the first through last
    /// needed split block (32 bytes for one block). Probes within a page need
    /// not have block order. Output order equals the supplied probe order.
    /// Length, filter identity and ordering reject before output/payload reads.
    /// Hash preparation is explicit so it cannot be mistaken for free work.
    pub fn may_contain_grouped(
        &self,
        storage: &dyn Storage,
        probes: &[BloomProbe<K>],
        out: &mut [bool],
        workspace: &mut Workspace,
    ) -> Result<()> {
        if probes.len() != out.len() {
            return Err(Error::InvalidInput("Bloom batch output length"));
        }
        if probes
            .iter()
            .any(|probe| probe.owner != self.nodes.identity() || probe.block >= self.split_blocks)
        {
            return Err(Error::InvalidInput("foreign Bloom probe"));
        }
        if probes
            .windows(2)
            .any(|pair| pair[0].page() > pair[1].page())
        {
            return Err(Error::InvalidInput("Bloom probes must be page sorted"));
        }
        self.nodes.validate(storage)?;
        if self.is_empty() {
            out.fill(false);
            return Ok(());
        }
        let mut at = 0;
        while at < probes.len() {
            let page = probes[at].page();
            let first = at;
            let mut low = probes[at].block;
            let mut high = low;
            at += 1;
            while at < probes.len() && probes[at].page() == page {
                low = low.min(probes[at].block);
                high = high.max(probes[at].block);
                at += 1;
            }
            let span = (high - low + 1) as usize * SPLIT_BYTES;
            let bytes = &mut workspace.bytes_mut()[..span];
            self.nodes
                .read_at(storage, u64::from(low) * SPLIT_BYTES as u64, bytes)?;
            for index in first..at {
                let offset = (probes[index].block - low) as usize * SPLIT_BYTES;
                out[index] =
                    check_block(&bytes[offset..offset + SPLIT_BYTES], probes[index].low_hash);
            }
        }
        Ok(())
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.nodes.retire(storage)
    }
}

#[inline]
fn update_block(bytes: &mut [u8], hash: u32) -> bool {
    let mut changed = false;
    for (lane, salt) in SALTS.iter().enumerate() {
        let offset = lane * 4;
        let word = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
        let updated = word | (1u32 << (hash.wrapping_mul(*salt) >> 27));
        changed |= updated != word;
        bytes[offset..offset + 4].copy_from_slice(&updated.to_le_bytes());
    }
    changed
}

fn check_block(bytes: &[u8], hash: u32) -> bool {
    for (lane, salt) in SALTS.iter().enumerate() {
        let offset = lane * 4;
        let word = u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap());
        let mask = 1u32 << (hash.wrapping_mul(*salt) >> 27);
        if word & mask == 0 {
            return false;
        }
    }
    true
}

#[cfg(test)]
#[path = "bloom_filter_tests.rs"]
mod tests;
