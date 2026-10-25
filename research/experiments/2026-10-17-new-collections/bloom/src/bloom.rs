//! Persistent, split-block approximate membership.
//!
//! Each lookup tests eight bits in one 32-byte block. A successful insert has no
//! false negatives until [`BloomFilter::clear`]; a positive lookup is not proof
//! of membership. Keys are neither retained nor recoverable from the filter.
//! The expected capacity sizes the filter; inserting beyond it remains valid
//! but increases false positives. There is no individual deletion or resizing.
use crate::hashing::StableHash;
use cdk_rsx_store::codec::{ContractHash, ContractId, combine_schema};
use cdk_rsx_store::storage::{BlockWrite, PrivateWrite, mutation};
use cdk_rsx_store::{
    Codec, Error, FixedCodec, ResourceId, ResourceMeta, Result, StoreRead, StoreWrite,
};
use core::marker::PhantomData;

const KIND: u32 = 42;
const FORMAT: u64 = 0x424c_4f4f_4d00_0001;
const INDEX_BYTES: u64 = 256;
const BLOCK_BYTES: usize = 40;
const BLOCKS_PER_PAGE: u32 = 16;
const PAGE_BYTES: u64 = BLOCK_BYTES as u64 * BLOCKS_PER_PAGE as u64;
// Split-block multiply/shift constants, specified by Apache Parquet.
const SALT: [u32; 8] = [
    0x47b6137b, 0x44974d91, 0x8824ad5b, 0xa2b7289d, 0x705495c7, 0x2df1424b, 0x9efc4947, 0x5c6bfb31,
];

/// Fixed sizing and seed. A capacity is an expected item count, not a limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BloomConfig {
    capacity: u64,
    blocks: u32,
    seed: u64,
}
impl BloomConfig {
    /// Round the requested bit budget upward to whole 256-bit blocks.
    /// `bits_per_item` controls space, not a promised false-positive probability.
    pub fn new(capacity: u64, bits_per_item: u32, seed: u64) -> Result<Self> {
        if capacity == 0 || bits_per_item == 0 {
            return Err(Error::InvalidInput("Bloom sizing must be positive"));
        }
        let bits = capacity
            .checked_mul(u64::from(bits_per_item))
            .ok_or(Error::Capacity)?;
        let blocks = u32::try_from(bits.div_ceil(256)).map_err(|_| Error::Capacity)?;
        Ok(Self {
            capacity,
            blocks,
            seed,
        })
    }
}

/// Exact space/occupancy information. `set_bits` is not an item count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BloomInfo {
    pub capacity: u64,
    pub bit_capacity: u64,
    pub set_bits: u64,
    pub blocks: u32,
    pub seed: u64,
}

/// A durable filter identity, stored inside the owning module's memory.
pub struct BloomFilter<K: StableHash> {
    id: ResourceId,
    marker: PhantomData<fn() -> K>,
}
impl<K: StableHash> Copy for BloomFilter<K> {}
impl<K: StableHash> Clone for BloomFilter<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K: StableHash> PartialEq for BloomFilter<K> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl<K: StableHash> Eq for BloomFilter<K> {}
impl<K: StableHash> core::fmt::Debug for BloomFilter<K> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("BloomFilter").field(&self.id).finish()
    }
}

impl<K: StableHash> BloomFilter<K> {
    const STORAGE_SCHEMA: u64 = combine_schema(combine_schema(FORMAT, K::SCHEMA), K::HASH_SCHEMA);

    /// Create an empty filter with twelve bits per expected item and seed zero.
    /// Construction is constant work; pages are allocated on first insertion.
    pub fn new(store: &mut (impl StoreWrite + ?Sized), capacity: u64) -> Result<Self> {
        Self::with_config(store, BloomConfig::new(capacity, 12, 0)?)
    }
    pub fn with_config(
        store: &mut (impl StoreWrite + ?Sized),
        config: BloomConfig,
    ) -> Result<Self> {
        mutation(store, |store| {
            let id = store.create_ranked(KIND, Self::STORAGE_SCHEMA, 1)?;
            let mut meta = store.meta(id)?;
            // blocks, seed, generation, expected capacity. len is set bits.
            meta.aux = [u64::from(config.blocks), config.seed, 1, config.capacity];
            store.set_meta(id, meta)?;
            Ok(Self::from_id(id))
        })
    }
    pub const fn from_id(id: ResourceId) -> Self {
        Self {
            id,
            marker: PhantomData,
        }
    }
    pub const fn id(self) -> ResourceId {
        self.id
    }
    pub fn open(store: &(impl StoreRead + ?Sized), id: ResourceId) -> Result<Self> {
        let filter = Self::from_id(id);
        filter.meta(store)?;
        Ok(filter)
    }
    fn meta(&self, store: &(impl StoreRead + ?Sized)) -> Result<ResourceMeta> {
        let meta = store.meta(self.id)?;
        if meta.kind != KIND {
            return Err(Error::WrongKind);
        }
        if meta.schema != Self::STORAGE_SCHEMA {
            return Err(Error::SchemaMismatch);
        }
        Ok(meta)
    }
    pub fn info(&self, store: &(impl StoreRead + ?Sized)) -> Result<BloomInfo> {
        let meta = self.meta(store)?;
        let blocks = block_count(&meta)?;
        Ok(BloomInfo {
            capacity: meta.aux[3],
            bit_capacity: u64::from(blocks) * 256,
            set_bits: meta.len,
            blocks,
            seed: meta.aux[1],
        })
    }
    pub fn capacity(&self, store: &(impl StoreRead + ?Sized)) -> Result<u64> {
        Ok(self.meta(store)?.aux[3])
    }
    pub fn is_empty(&self, store: &(impl StoreRead + ?Sized)) -> Result<bool> {
        Ok(self.meta(store)?.len == 0)
    }
    /// `false` means definitely absent. `true` means possibly present.
    pub fn contains(&self, store: &(impl StoreRead + ?Sized), key: &K) -> Result<bool> {
        let meta = self.meta(store)?;
        if meta.len == 0 {
            return Ok(false);
        }
        let blocks = block_count(&meta)?;
        let (block, masks) = probe(key.stable_hash()?, meta.aux[1], blocks);
        let Some(page) = self.page(
            store,
            &meta,
            block / BLOCKS_PER_PAGE,
            directory_depth(blocks),
        )?
        else {
            return Ok(false);
        };
        let bytes = self.read_bits(store, page, block)?;
        if get_u64(&bytes, 0) != meta.aux[2] {
            return Ok(false);
        }
        Ok(masks
            .iter()
            .enumerate()
            .all(|(lane, mask)| get_u32(&bytes, 8 + lane * 4) & mask != 0))
    }
    /// Set this key's bits. Returns whether any bit changed, **not** whether the
    /// key is new: a never-inserted key can already match all eight bits.
    pub fn insert(&self, store: &mut (impl StoreWrite + ?Sized), key: &K) -> Result<bool> {
        mutation(store, |store| {
            let mut meta = self.meta(store)?;
            let blocks = block_count(&meta)?;
            let (block, masks) = probe(key.stable_hash()?, meta.aux[1], blocks);
            let page = self.ensure_page(
                store,
                &mut meta,
                block / BLOCKS_PER_PAGE,
                directory_depth(blocks),
            )?;
            let mut bytes = self.read_bits(store, page, block)?;
            if get_u64(&bytes, 0) != meta.aux[2] {
                bytes.fill(0);
                bytes[..8].copy_from_slice(&meta.aux[2].to_le_bytes());
            }
            let mut added = 0;
            for (lane, mask) in masks.into_iter().enumerate() {
                let offset = 8 + lane * 4;
                let old = get_u32(&bytes, offset);
                added += u64::from((old & mask) == 0);
                bytes[offset..offset + 4].copy_from_slice(&(old | mask).to_le_bytes());
            }
            if added == 0 {
                return Ok(false);
            }
            meta.len += added; // At most 256 set bits per configured block.
            // SAFETY: ensure_page follows or constructs this resource's private
            // directory; every leaf is PAGE_BYTES and the selected block fits.
            unsafe {
                store.write_private_blocks(
                    self.id,
                    &[PrivateWrite {
                        address: page,
                        offset: block_offset(block),
                        data: &bytes,
                    }],
                    Some(meta),
                )?;
            }
            Ok(true)
        })
    }
    /// Insert an input stream and count operations that changed bits.
    pub fn extend(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        keys: impl IntoIterator<Item = K>,
    ) -> Result<u64> {
        mutation(store, |store| {
            let mut changed = 0;
            for key in keys {
                changed += u64::from(self.insert(store, &key)?);
            }
            Ok(changed)
        })
    }
    /// Logically clear every membership in constant work. Allocated pages stay
    /// attached and are reused; retire/dispose the filter to release storage.
    /// A generation never wraps and therefore cannot revive old bits.
    pub fn clear(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        mutation(store, |store| {
            let mut meta = self.meta(store)?;
            if meta.len == 0 {
                return Ok(());
            }
            meta.aux[2] = meta.aux[2].checked_add(1).ok_or(Error::Overflow)?;
            meta.len = 0;
            store.set_meta(self.id, meta)
        })
    }
    pub fn retire(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        mutation(store, |store| {
            self.meta(store)?;
            store.retire(self.id)
        })
    }
    pub fn dispose(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        mutation(store, |store| {
            self.meta(store)?;
            store.dispose(self.id)
        })
    }

    fn read_bits(
        &self,
        store: &(impl StoreRead + ?Sized),
        page: u64,
        block: u32,
    ) -> Result<[u8; BLOCK_BYTES]> {
        let mut bytes = [0; BLOCK_BYTES];
        // SAFETY: callers obtain page only from the live admitted resource's
        // private directory or ensure_page, and block_offset is in [0,600].
        unsafe {
            store.read_private_block(self.id, page, block_offset(block), &mut bytes)?;
        }
        Ok(bytes)
    }
    fn page(
        &self,
        store: &(impl StoreRead + ?Sized),
        meta: &ResourceMeta,
        page: u32,
        depth: u32,
    ) -> Result<Option<u64>> {
        let Some(root) = meta.root else {
            return Ok(None);
        };
        let mut link = [0; 8];
        store.read_block(self.id, root, digit_offset(page, depth), &mut link)?;
        let mut address = u64::from_le_bytes(link);
        for level in (1..depth).rev() {
            if address == 0 {
                return Ok(None);
            }
            // SAFETY: directory links are private, constructed by ensure_page;
            // all intermediate slots are INDEX_BYTES, with 32 initialized links.
            unsafe {
                store.read_private_block(self.id, address, digit_offset(page, level), &mut link)?;
            }
            address = u64::from_le_bytes(link);
        }
        Ok((address != 0).then_some(address))
    }
    fn ensure_page(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        meta: &mut ResourceMeta,
        page: u32,
        depth: u32,
    ) -> Result<u64> {
        let root = match meta.root {
            Some(root) => root,
            None => {
                let root = store.alloc(self.id, INDEX_BYTES)?;
                meta.root = Some(root);
                root
            }
        };
        let mut parent = None;
        for level in (1..=depth).rev() {
            let offset = digit_offset(page, level);
            let mut bytes = [0; 8];
            if let Some(address) = parent {
                // SAFETY: only initialized index slots from this private path
                // become parents; no link can escape as an application handle.
                unsafe {
                    store.read_private_block(self.id, address, offset, &mut bytes)?;
                }
            } else {
                store.read_block(self.id, root, offset, &mut bytes)?;
            }
            let mut child = u64::from_le_bytes(bytes);
            if child == 0 {
                child = store.alloc_private(
                    self.id,
                    if level == 1 { PAGE_BYTES } else { INDEX_BYTES },
                    &[],
                )?;
                let bytes = child.to_le_bytes();
                if let Some(address) = parent {
                    // SAFETY: this parent was admitted above; the eight-byte
                    // link fits its initialized index slot.
                    unsafe {
                        store.write_private_blocks(
                            self.id,
                            &[PrivateWrite {
                                address,
                                offset,
                                data: &bytes,
                            }],
                            None,
                        )?;
                    }
                } else {
                    store.write_blocks(
                        self.id,
                        &[BlockWrite {
                            block: root,
                            offset,
                            data: &bytes,
                        }],
                        None,
                    )?;
                }
            }
            parent = Some(child);
        }
        Ok(parent.expect("positive directory depth"))
    }
}

fn block_count(meta: &ResourceMeta) -> Result<u32> {
    let blocks = u32::try_from(meta.aux[0]).map_err(|_| Error::Corrupt("Bloom block count"))?;
    if blocks == 0 {
        return Err(Error::Corrupt("Bloom block count"));
    }
    Ok(blocks)
}
fn directory_depth(blocks: u32) -> u32 {
    let pages = blocks.div_ceil(BLOCKS_PER_PAGE);
    (32 - (pages - 1).leading_zeros()).div_ceil(5).max(1)
}
fn digit_offset(page: u32, level: u32) -> u64 {
    u64::from((page >> ((level - 1) * 5)) & 31) * 8
}
fn block_offset(block: u32) -> u64 {
    u64::from(block % BLOCKS_PER_PAGE) * BLOCK_BYTES as u64
}
fn get_u64(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}
fn get_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}
fn probe(hash: u64, seed: u64, blocks: u32) -> (u32, [u32; 8]) {
    // A fixed invertible avalanche (SplitMix64 finalizer) separates configured
    // seeds. This is deterministic, not a cryptographic or HashDoS guarantee.
    let mut hash = hash ^ seed;
    hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d049bb133111eb);
    hash ^= hash >> 31;
    let block = (((hash >> 32) * u64::from(blocks)) >> 32) as u32;
    let low = hash as u32;
    (
        block,
        SALT.map(|salt| 1u32 << (low.wrapping_mul(salt) >> 27)),
    )
}

impl<K: StableHash> Codec for BloomFilter<K> {
    const REFERENCE_DEPTH: Option<u32> = Some(1);
    const SCHEMA: u64 = combine_schema(Self::STORAGE_SCHEMA, ResourceId::SCHEMA);
    const MAX_SIZE: usize = ResourceId::ENCODED_SIZE;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    const CONTRACT: ContractId = ContractHash::codec(
        "bloom-filter-handle",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .u64(FORMAT)
    .u64(K::HASH_SCHEMA)
    .child(K::CONTRACT)
    .child(ResourceId::CONTRACT)
    .finish();
    const OBJECT_CONTRACT: ContractId = cdk_rsx_store::codec::object::hash(
        "bloom-filter-handle",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .child(Self::CONTRACT)
    .child(ResourceId::OBJECT_CONTRACT)
    .finish();
    const VALIDATE: () = K::VALIDATE;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.id.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self::from_id(ResourceId::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.id.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.id.encode_object(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Ok(Self::from_id(ResourceId::decode_object(bytes)?))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        visitor(self.id);
    }
}
impl<K: StableHash> FixedCodec for BloomFilter<K> {
    const SIZE: usize = ResourceId::ENCODED_SIZE;
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_store::{HybridMemory, OwnerId, Storage, Store, VecMemory};

    #[test]
    fn sizing_and_radix_boundaries_are_exact() -> Result<()> {
        for (blocks, depth) in [
            (1, 1),
            (16, 1),
            (512, 1),
            (513, 2),
            (16_384, 2),
            (16_385, 3),
            (524_288, 3),
            (524_289, 4),
            (u32::MAX, 6),
        ] {
            assert_eq!(directory_depth(blocks), depth);
            let last = (blocks - 1) / BLOCKS_PER_PAGE;
            for level in 1..=depth {
                assert!(digit_offset(last, level) + 8 <= INDEX_BYTES);
            }
        }
        assert_eq!(BloomConfig::new(1, 1, 0)?.blocks, 1);
        assert_eq!(BloomConfig::new(100_000, 12, 0)?.blocks, 4_688);
        assert_eq!(
            BloomConfig::new(u64::from(u32::MAX) * 256, 1, 0)?.blocks,
            u32::MAX
        );
        assert!(BloomConfig::new(u64::from(u32::MAX) * 256 + 1, 1, 0).is_err());
        assert!(BloomConfig::new(u64::MAX, u32::MAX, 0).is_err());
        assert!(BloomConfig::new(0, 12, 0).is_err());
        assert!(BloomConfig::new(10, 0, 0).is_err());
        for block in [0, 1, 15, 16, 511, 512, u32::MAX] {
            assert!(block_offset(block) + BLOCK_BYTES as u64 <= PAGE_BYTES);
        }
        Ok(())
    }

    #[test]
    fn maximum_shape_is_sparse_and_generation_exhaustion_cannot_revive_bits() -> Result<()> {
        const OWNER: OwnerId = OwnerId(0xb100_0001);
        for placement in [Storage::Retained, Storage::Stable] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let filter = store.write(OWNER, |write| {
                write.with_storage(placement, |write| {
                    let filter = BloomFilter::<u64>::with_config(
                        write,
                        BloomConfig::new(u64::from(u32::MAX) * 256, 1, 73)?,
                    )?;
                    // Exercise maximum-depth paths without allocating the configured capacity.
                    filter.extend(write, [1, 73, u64::MAX])?;
                    Ok(filter)
                })
            })?;
            assert!(store.stats()?.private_slots <= 18);
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                for key in [1, 73, u64::MAX] {
                    assert!(filter.contains(read, &key)?);
                }
                Ok(())
            })?;
            store.write(OWNER, |write| {
                filter.clear(write)?;
                // Simulate reaching the final representable generation. No old
                // block has this epoch, so the first insert must reset its lanes.
                let mut meta = write.meta(filter.id())?;
                meta.aux[2] = u64::MAX;
                write.set_meta(filter.id(), meta)?;
                assert!(filter.insert(write, &73)?);
                assert_eq!(filter.info(write)?.set_bits, 8);
                Ok(())
            })?;
            let before = store.memory().clone();
            let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                store.write(OWNER, |write| filter.clear(write))
            }))
            .expect_err("generation overflow traps");
            assert_eq!(
                *failure.downcast::<Error>().expect("Store trap"),
                Error::Overflow
            );
            // Clear detects exhaustion before any persistent write, independently
            // of the IC host's whole-execution rollback.
            assert_eq!(
                store.memory().retained().as_bytes(),
                before.retained().as_bytes()
            );
            assert_eq!(
                store.memory().stable().as_bytes(),
                before.stable().as_bytes()
            );
            store = Store::open(before)?;
            store.read(OWNER, |read| {
                assert!(filter.contains(read, &73)?);
                assert_eq!(filter.info(read)?.set_bits, 8);
                Ok(())
            })?;
        }
        Ok(())
    }
}
