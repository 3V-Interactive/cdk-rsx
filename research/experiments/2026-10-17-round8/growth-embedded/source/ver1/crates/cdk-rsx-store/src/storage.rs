//! Shared persistent allocation, durable identities and scoped writes.
//!
//! Layout is explicitly little-endian; no Rust object layout is stored.
//! Mutation failures abort the host execution. The IC supplies rollback for the
//! whole execution; the Store has no journal, savepoints or local rollback.
pub use crate::identity::ResourceId;
use crate::memory::{Memory, Storage};
use crate::{Error, Result, StoreId};
mod directory;
mod graph;
mod placement;
mod pool;
use directory::{OWNER_KINDS, OWNER_RETIRED};
pub use placement::{AllocationGroup, AllocationRole};
use placement::{GROUP_CONTROL, H_GROUP_RESERVED, H_GROUPS};
use pool::{H_POOL_RESERVED, H_PRIVATE_BYTES, H_PRIVATE_SLOTS, POOL_CONTROL, POOL_SLAB};
pub use pool::{MAX_PRIVATE_SLOT, PRIVATE_SLOT_ALIGNMENT, PrivatePoolRefill};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OwnerId(pub u64);

/// Alignment of allocation offsets returned by [`StoreWrite::alloc`],
/// [`StoreWrite::alloc_initialized`] and [`StoreWrite::alloc_in`]. This describes
/// [`BlockId::offset`], not host pointers or collection-private slot addresses.
pub const ALLOCATION_ALIGNMENT: u64 = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockId {
    pub offset: u64,
    pub incarnation: u64,
}
impl BlockId {
    /// Payload address for trusted collection infrastructure. This arithmetic
    /// does not admit the block or grant authority to dereference the result.
    pub fn payload_address(self) -> Result<u64> {
        let address = self.offset.checked_add(BLOCK_HEADER).ok_or(Error::Bounds)?;
        if Storage::of_address(address) != Storage::of_address(self.offset) {
            return Err(Error::Bounds);
        }
        Ok(address)
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResourceMeta {
    pub kind: u32,
    pub schema: u64,
    pub root: Option<BlockId>,
    pub len: u64,
    pub aux: [u64; 4],
    pub revision: u64,
}

/// Compiled layout required when admitting a fixed persistent object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectType {
    pub kind: u32,
    pub schema: u64,
    pub size: usize,
}

#[derive(Clone, Copy)]
struct ObjectAccess {
    layout: ObjectType,
    root: Option<BlockId>,
}

fn check_object(meta: &ResourceMeta, layout: ObjectType) -> Result<()> {
    if meta.kind != layout.kind {
        return Err(Error::WrongKind);
    }
    if meta.schema != layout.schema {
        return Err(Error::SchemaMismatch);
    }
    if meta.len != layout.size as u64 {
        return Err(Error::Corrupt("object layout size"));
    }
    if meta.root.is_none() && layout.size != 0 {
        return Err(Error::Corrupt("object root missing"));
    }
    Ok(())
}

fn check_object_range(layout: ObjectType, offset: usize, len: usize) -> Result<()> {
    if offset.checked_add(len).ok_or(Error::Bounds)? > layout.size {
        return Err(Error::Bounds);
    }
    Ok(())
}

pub trait StoreRead {
    fn store_id(&self) -> StoreId;
    fn owner(&self) -> OwnerId;
    /// Persisted placement of this resource, independent of the construction scope.
    fn storage(&self, resource: ResourceId) -> Result<Storage>;
    fn inbound_refs(&self, resource: ResourceId) -> Result<u64>;
    /// Compile-time reference rank recorded at resource construction.
    fn reference_depth(&self, resource: ResourceId) -> Result<Option<u32>>;
    fn meta(&self, id: ResourceId) -> Result<ResourceMeta>;
    fn read_block(
        &self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()>;
    fn block_len(&self, resource: ResourceId, block: BlockId) -> Result<u64>;
    /// Read a compiled field after admitting its containing object. Real scopes
    /// cache authority, never payload bytes or pointers; writes invalidate it.
    fn with_object_bytes(
        &self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        check_object_range(layout, offset, len)?;
        let meta = self.meta(resource)?;
        check_object(&meta, layout)?;
        match meta.root {
            Some(block) => {
                if self.block_len(resource, block)? < layout.size as u64 {
                    return Err(Error::Bounds);
                }
                self.with_read_bytes(resource, block, Some((offset as u64, len)), f)
            }
            None => f(&[]),
        }
    }
    /// Read a collection-private link without repeating public block admission.
    ///
    /// # Safety
    /// The caller must have admitted the live owning resource in this scope and
    /// prove `address` starts a live, non-control payload owned by it (a complete
    /// allocation or a collection-private pool slot). The complete requested
    /// range must fit its initialized, accessible payload. Private links cannot
    /// be supplied by application code or survive free/reuse or relocation.
    unsafe fn read_private_block(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()>;
    /// Lend a private allocation range. See [`StoreRead::read_private_block`].
    /// The callback cannot retain bytes or mutate the backing.
    ///
    /// # Safety
    /// The same admitted-resource, liveness, ownership and range obligations as
    /// `read_private_block` apply for the whole callback.
    unsafe fn with_private_bytes(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let mut scratch = vec![0; len];
        // SAFETY: this method forwards the caller's private-link obligations.
        unsafe {
            self.read_private_block(resource, address, offset, &mut scratch)?;
        }
        f(&scratch)
    }
    /// Lend one checked byte window. `None` selects the full allocation.
    /// Real Store scopes reuse scratch for copying backends; no cache borrow is
    /// held while calling `f`, so nested immutable reads remain supported.
    fn with_read_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        range: Option<(u64, usize)>,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let (offset, len) = match range {
            Some(range) => range,
            None => (
                0,
                usize::try_from(self.block_len(resource, block)?).map_err(|_| Error::Capacity)?,
            ),
        };
        let mut scratch = vec![0; len];
        self.read_block(resource, block, offset, &mut scratch)?;
        f(&scratch)
    }

    /// Check an allocation's format size before lending bytes. A bounded cold
    /// stable read may copy its header and the requested maximum into private scratch
    /// together; only the validated allocation payload reaches the callback.
    fn with_bounded_block_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        minimum: u64,
        maximum: u64,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let len = self.block_len(resource, block)?;
        if len < minimum || len > maximum {
            return Err(Error::Corrupt("block allocation length"));
        }
        self.with_read_bytes(resource, block, None, f)
    }
}
/// Decode checked bytes into an owned result. Direct memory backends lend the
/// slice for this call; copying Store scopes reuse their bounded scratch buffer.
/// No pointer or decoded snapshot is cached across operations.
///
/// Borrowed payload bytes cannot escape:
/// ```compile_fail
/// use cdk_rsx_store::{StoreRead, ResourceId, BlockId, Result};
/// fn escape<S: StoreRead>(read: &S, id: ResourceId, block: BlockId) -> Result<&[u8]> {
///     cdk_rsx_store::storage::read_block_with(read, id, block, 0, 8, |bytes| Ok(bytes))
/// }
/// ```
pub fn read_block_with<T>(
    store: &(impl StoreRead + ?Sized),
    resource: ResourceId,
    block: BlockId,
    offset: u64,
    len: usize,
    decode: impl FnOnce(&[u8]) -> Result<T>,
) -> Result<T> {
    decode_block_with(store, resource, block, Some((offset, len)), decode)
}

/// Decode private payload bytes into an owned result, reusing the backing's
/// borrowed-read or scratch path without repeating public block admission.
///
/// # Safety
/// The admitted-resource, live ownership and initialized-range obligations of
/// [`StoreRead::read_private_block`] apply for the whole callback. The callback
/// must not mutate the backing.
///
/// Borrowed payload bytes cannot escape:
/// ```compile_fail
/// use cdk_rsx_store::{StoreRead, ResourceId, Result};
/// unsafe fn escape<S: StoreRead>(read: &S, id: ResourceId, address: u64) -> Result<&[u8]> {
///     unsafe {
///         cdk_rsx_store::storage::read_private_block_with(read, id, address, 0, 8, |bytes| Ok(bytes))
///     }
/// }
/// ```
pub unsafe fn read_private_block_with<T>(
    store: &(impl StoreRead + ?Sized),
    resource: ResourceId,
    address: u64,
    offset: u64,
    len: usize,
    decode: impl FnOnce(&[u8]) -> Result<T>,
) -> Result<T> {
    let mut decode = Some(decode);
    let mut output = None;
    // SAFETY: this helper forwards the caller's private-link obligations.
    unsafe {
        store.with_private_bytes(resource, address, offset, len, &mut |bytes| {
            let decode = decode
                .take()
                .ok_or(Error::Corrupt("repeated block read callback"))?;
            output = Some(decode(bytes)?);
            Ok(())
        })?;
    }
    output.ok_or(Error::Corrupt("missing block read callback"))
}

/// Fetch one checked, byte-budgeted window into collection-owned transient bytes.
///
/// A cursor returning one owned value per step can retain this bounded window
/// without holding a Store borrow or a backing pointer. Both direct and copying
/// backends copy straight into `output`; stable memory needs no second scratch
/// copy. Admission still checks the block identity, ownership, and requested
/// range. Reuse across released access requires the collection to revalidate its
/// revision, or a sealed immutable-scope capability that excludes mutations.
///
/// The byte budget is checked before growing output or touching the backing.
/// On a backing/admission error, output is cleared so partially copied bytes
/// cannot accidentally become a usable cached window.
/// For borrowed decoding within one read, use [`read_block_with`] instead.
pub fn read_window_into(
    store: &(impl StoreRead + ?Sized),
    resource: ResourceId,
    block: BlockId,
    offset: u64,
    len: usize,
    byte_budget: usize,
    output: &mut Vec<u8>,
) -> Result<()> {
    if len > byte_budget {
        return Err(Error::Capacity);
    }
    output.clear();
    // Reserve exactly this window, avoiding geometric growth beyond its budget.
    output.try_reserve_exact(len).map_err(|_| Error::Capacity)?;
    output.resize(len, 0);
    if let Err(error) = store.read_block(resource, block, offset, output) {
        output.clear();
        return Err(error);
    }
    Ok(())
}

/// Decode a complete checked allocation without a separate capacity lookup.
pub fn read_entire_block_with<T>(
    store: &(impl StoreRead + ?Sized),
    resource: ResourceId,
    block: BlockId,
    decode: impl FnOnce(&[u8]) -> Result<T>,
) -> Result<T> {
    decode_block_with(store, resource, block, None, decode)
}

/// Decode only the admitted payload of a bounded allocation. A cold stable read may
/// prefetch its header and bounded payload together before checking the header.
pub fn read_bounded_block_with<T>(
    store: &(impl StoreRead + ?Sized),
    resource: ResourceId,
    block: BlockId,
    minimum: u64,
    maximum: u64,
    decode: impl FnOnce(&[u8]) -> Result<T>,
) -> Result<T> {
    let mut decode = Some(decode);
    let mut output = None;
    store.with_bounded_block_bytes(resource, block, minimum, maximum, &mut |bytes| {
        let decode = decode
            .take()
            .ok_or(Error::Corrupt("repeated block read callback"))?;
        output = Some(decode(bytes)?);
        Ok(())
    })?;
    output.ok_or(Error::Corrupt("missing block read callback"))
}

fn decode_block_with<T>(
    store: &(impl StoreRead + ?Sized),
    resource: ResourceId,
    block: BlockId,
    range: Option<(u64, usize)>,
    decode: impl FnOnce(&[u8]) -> Result<T>,
) -> Result<T> {
    let mut decode = Some(decode);
    let mut output = None;
    store.with_read_bytes(resource, block, range, &mut |bytes| {
        let decode = decode
            .take()
            .ok_or(Error::Corrupt("repeated block read callback"))?;
        output = Some(decode(bytes)?);
        Ok(())
    })?;
    output.ok_or(Error::Corrupt("missing block read callback"))
}

/// One payload range in an explicitly published collection mutation.
#[derive(Clone, Copy, Debug)]
pub struct BlockWrite<'a> {
    pub block: BlockId,
    pub offset: u64,
    pub data: &'a [u8],
}

/// A collection-private payload range. Unlike `BlockWrite`, this is an actual
/// payload address, not a checked allocation identity; only unsafe APIs consume it.
pub struct PrivateWrite<'a> {
    pub address: u64,
    pub offset: u64,
    pub data: &'a [u8],
}

trait PayloadWrite {
    fn checked_block(&self) -> Option<BlockId>;
    fn address(&self) -> Result<u64>;
    fn offset(&self) -> u64;
    fn data(&self) -> &[u8];
}
impl PayloadWrite for BlockWrite<'_> {
    fn checked_block(&self) -> Option<BlockId> {
        Some(self.block)
    }
    fn address(&self) -> Result<u64> {
        self.block.payload_address()
    }
    fn offset(&self) -> u64 {
        self.offset
    }
    fn data(&self) -> &[u8] {
        self.data
    }
}
impl PayloadWrite for PrivateWrite<'_> {
    fn checked_block(&self) -> Option<BlockId> {
        None
    }
    fn address(&self) -> Result<u64> {
        Ok(self.address)
    }
    fn offset(&self) -> u64 {
        self.offset
    }
    fn data(&self) -> &[u8] {
        self.data
    }
}

pub trait StoreWrite: StoreRead {
    /// Default placement used only when constructing a new resource.
    fn current_storage(&self) -> Storage;
    /// Enter a placement scope, returning the previous scope. Existing resources never move.
    fn set_storage(&mut self, storage: Storage) -> Result<Storage>;
    fn with_storage<T>(
        &mut self,
        storage: Storage,
        f: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<T>
    where
        Self: Sized,
    {
        with_storage(self, storage, f)
    }
    /// Abort the host execution. This never returns a catchable storage error.
    fn abort(&mut self, error: Error) -> !;
    /// Issue a store-scoped monotonic identity token. The host restores counters
    /// with the rest of memory when an execution traps.
    fn fresh_token(&mut self) -> Result<u64>;
    fn create(&mut self, kind: u32, schema: u64) -> Result<ResourceId>;
    /// Construct a resource whose outgoing references must have a strictly
    /// smaller known rank. This proof removes dynamic ancestor traversal.
    fn create_ranked(&mut self, kind: u32, schema: u64, depth: u32) -> Result<ResourceId>;
    fn set_meta(&mut self, id: ResourceId, meta: ResourceMeta) -> Result<()>;
    /// Allocate exactly `len` accessible payload bytes, all initialized to zero.
    /// Reused storage never exposes bytes from its previous allocation.
    /// The returned [`BlockId::offset`] is a multiple of [`ALLOCATION_ALIGNMENT`].
    fn alloc(&mut self, resource: ResourceId, len: u64) -> Result<BlockId>;
    /// Allocate a prefix-initialized payload; the remaining capacity is zero.
    /// The returned [`BlockId::offset`] has the same alignment as [`Self::alloc`].
    fn alloc_initialized(
        &mut self,
        resource: ResourceId,
        len: u64,
        data: &[u8],
    ) -> Result<BlockId> {
        mutation(self, |store| {
            if data.len() as u64 > len {
                return Err(Error::Bounds);
            }
            let block = store.alloc(resource, len)?;
            if !data.is_empty() {
                store.write_block(resource, block, 0, data)?;
            }
            Ok(block)
        })
    }
    /// Publish checked payload ranges and optional metadata with one revision.
    /// Collections finish publication explicitly; no destructor commits work.
    /// Adapters must forward this method to preserve batching performance.
    fn write_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[BlockWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()>;
    /// Publish private payload ranges while retaining checked resource metadata
    /// and revision publication.
    ///
    /// # Safety
    /// Every range must satisfy `StoreRead::read_private_block`'s private-link
    /// invariant, and no borrowed payload view may coexist with these writes.
    unsafe fn write_private_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[PrivateWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()>;
    /// Allocate a reusable fixed-size collection-private slot. Returns its
    /// actual payload address, a multiple of [`PRIVATE_SLOT_ALIGNMENT`].
    /// The complete aligned slot is zeroed before the
    /// supplied prefix is installed. Slots have no public generational identity.
    /// Sizes up to `storage::MAX_PRIVATE_SLOT` are supported; larger variable
    /// payloads use checked ordinary allocations.
    fn alloc_private(&mut self, resource: ResourceId, len: u64, prefix: &[u8]) -> Result<u64>;
    /// Allocate a private slot using a bounded refill preference. The collection
    /// derives this preference from actual demand and its growth estimate; this
    /// call never reserves the estimate. Existing slots and reusable slabs are
    /// consumed before a fresh extent is acquired. Adapters must forward it.
    fn alloc_private_with_refill(
        &mut self,
        resource: ResourceId,
        len: u64,
        prefix: &[u8],
        refill: PrivatePoolRefill,
    ) -> Result<u64>;
    /// Release an internal slot; retain at most one empty slab per size class.
    ///
    /// # Safety
    /// `address` must be a current live slot of this admitted resource. The
    /// collection must remove all obsolete structural links before publication
    /// or return, and no borrowed payload may remain. Slot addresses can be
    /// reused immediately and must never escape as application handles.
    unsafe fn free_private_slot(&mut self, resource: ResourceId, address: u64) -> Result<()>;
    /// Release a caller-bounded batch of internal slots. Each slot loses
    /// liveness immediately; shared counters and cursor revision publish before
    /// return. Empty batches do nothing. Adapters must forward this method to
    /// preserve batching performance.
    ///
    /// # Safety
    /// Every address must satisfy [`Self::free_private_slot`]'s live-slot and
    /// link-removal invariant. Release each slot's owned references before this
    /// call. Addresses must be distinct; no borrowed payload may remain.
    unsafe fn free_private_slots(&mut self, resource: ResourceId, addresses: &[u64]) -> Result<()>;
    /// Replace non-reference bytes in one admitted fixed object. Trusted typed
    /// callers remain responsible for reference accounting and field validity.
    fn write_object_bytes(
        &mut self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        data: &[u8],
    ) -> Result<()> {
        mutation(self, |store| {
            check_object_range(layout, offset, data.len())?;
            let meta = store.meta(resource)?;
            check_object(&meta, layout)?;
            match meta.root {
                Some(block) => {
                    if store.block_len(resource, block)? < layout.size as u64 {
                        return Err(Error::Bounds);
                    }
                    store.write_blocks(
                        resource,
                        &[BlockWrite {
                            block,
                            offset: offset as u64,
                            data,
                        }],
                        None,
                    )
                }
                None => store.set_meta(resource, meta),
            }
        })
    }
    /// Create a collision-free locality group owned and reclaimed by `resource`.
    fn new_group(&mut self, resource: ResourceId, role: AllocationRole) -> Result<AllocationGroup>;
    /// Allocate from one group's exclusive free fragments.
    /// The returned [`BlockId::offset`] has the same alignment as [`Self::alloc`].
    fn alloc_in(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        len: u64,
    ) -> Result<BlockId>;
    /// Return at most `budget` free fragments to the shared allocator.
    fn trim_group(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        budget: usize,
    ) -> Result<usize>;
    fn write_block(
        &mut self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        data: &[u8],
    ) -> Result<()>;
    fn free(&mut self, resource: ResourceId, block: BlockId) -> Result<()>;
    fn retire(&mut self, resource: ResourceId) -> Result<()>;
    /// Request disposal of a graph. Pinned resources remain usable until their
    /// final retaining edge is released and the command commits. Reattaching a
    /// resource within that command preserves it. Bounded reclamation propagates this
    /// explicit intent to descendants; ordinary unreferenced resources are not collected.
    fn dispose(&mut self, resource: ResourceId) -> Result<()>;
    fn reclaim_step(&mut self, budget: usize) -> Result<usize>;
    /// Register one retaining occurrence. Independent retention cycles are rejected.
    fn retain(&mut self, from: ResourceId, to: ResourceId) -> Result<()>;
    fn release(&mut self, from: ResourceId, to: ResourceId) -> Result<()>;
}

/// Statistics describe committed allocation and current backing capacity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub physical_bytes: u64,
    pub logical_bytes: u64,
    pub live_resources: u64,
    pub retired_resources: u64,
    pub allocated_blocks: u64,
    pub allocated_bytes: u64,
    pub descriptor_pages: u64,
    pub arena_count: u64,
    pub allocation_groups: u64,
    /// All extents assigned to groups, including their live and free blocks.
    /// Overlaps `allocated_bytes`; do not add the two statistics together.
    pub group_reserved_bytes: u64,
    /// Live collection-private slots, independent of backing allocation count.
    pub private_slots: u64,
    /// Aligned slot capacity currently in use; overlaps backing allocated bytes.
    pub private_slot_bytes: u64,
    /// Private-pool backing, including reusable slots and spare refill fragments.
    /// Materialized slabs overlap allocated bytes; spare fragments do not.
    pub pool_reserved_bytes: u64,
}

/// Physical and logical geometry of one placement arena. Resource counters in
/// [`Stats`] span both arenas; a stable payload still depends on shared metadata.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StorageStats {
    pub physical_bytes: u64,
    pub logical_bytes: u64,
    pub arena_count: u64,
}

const MAGIC: &[u8; 8] = b"ICRMEM10";
const FORMAT: u64 = 10;
const HEADER: u64 = 512;
const SLOTS_PER_PAGE: u64 = 64;
const DESC_SIZE: u64 = 240;
const EDGE_BYTES: u64 = 64;
const FREE_HEADS: u64 = 256;
const MAX_ORDER: u64 = 12;
const MIN_BLOCK: u64 = ALLOCATION_ALIGNMENT;
const ARENA_DATA: u64 = MIN_BLOCK << MAX_ORDER; // 1 MiB
// Independent live-start authority is packed across 32 arenas. Ordinary block
// reads touch this compact band, not each arena's separate buddy state table.
const ARENAS_PER_BAND: u64 = 32;
const LIVE_START_BYTES: u64 = (1 << MAX_ORDER) / 8;
const BUDDY_BYTES: u64 = 1 << (MAX_ORDER + 1);
const BAND_LIVE_BYTES: u64 = ARENAS_PER_BAND * LIVE_START_BYTES;
const BAND_BUDDY_BYTES: u64 = ARENAS_PER_BAND * BUDDY_BYTES;
const BAND_META: u64 = BAND_LIVE_BYTES + BAND_BUDDY_BYTES;
// The first arena's authority, buddy state and small allocations share the hot
// bootstrap region. Remaining buddy tables follow that arena's data, outside
// every payload. Ordinary reads still use only the packed live-start bits.
const BAND_FIRST_DATA: u64 = BAND_LIVE_BYTES + BUDDY_BYTES;
const BAND_BUDDY: u64 = BAND_FIRST_DATA + ARENA_DATA;
const BAND_DATA_TAIL: u64 = BAND_META + ARENA_DATA;
const BAND_STRIDE: u64 = BAND_META + ARENAS_PER_BAND * ARENA_DATA;
const _: () = {
    assert!(ALLOCATION_ALIGNMENT.is_power_of_two());
    assert!(HEADER.is_multiple_of(ALLOCATION_ALIGNMENT));
    assert!(BAND_FIRST_DATA.is_multiple_of(ALLOCATION_ALIGNMENT));
    assert!(BAND_META.is_multiple_of(ALLOCATION_ALIGNMENT));
    assert!(BAND_STRIDE.is_multiple_of(ALLOCATION_ALIGNMENT));
    assert!((Storage::Stable as u64).is_multiple_of(ALLOCATION_ALIGNMENT));
};
const BLOCK_HEADER: u64 = 64;
const B_INC: u64 = 0;
const B_SLOT: u64 = 8;
const B_SERIAL: u64 = 16;
const B_LEN: u64 = 24;
const B_ORDER: u64 = 28;
const B_FLAGS: u64 = 29;
const B_PREV: u64 = 32;
const B_NEXT: u64 = 40;
const B_GROUP: u64 = 48;
const _: () = assert!(ARENA_DATA <= u32::MAX as u64 && MAX_ORDER <= u8::MAX as u64);

#[derive(Clone, Copy)]
struct Arena {
    data: u64,
    buddy: u64,
    live: u64,
    relative: u64,
}

fn storage_index(storage: Storage) -> usize {
    (storage as u64 >> 63) as usize
}

fn arena_band_base(index: u64) -> Option<u64> {
    HEADER.checked_add((index / ARENAS_PER_BAND).checked_mul(BAND_STRIDE)?)
}

fn arena_data_offset(index: u64) -> Option<u64> {
    let slot = index % ARENAS_PER_BAND;
    arena_band_base(index)?.checked_add(if slot == 0 {
        BAND_FIRST_DATA
    } else {
        BAND_META + slot * ARENA_DATA
    })
}

fn arena_end(count: u64) -> Option<u64> {
    if count == 0 {
        Some(HEADER)
    } else {
        let index = count - 1;
        // Growing arena zero also reserves the band's buddy tables, which are
        // outside its payload and remain zero until their own arena is used.
        arena_band_base(index)?
            .checked_add(BAND_META)?
            .checked_add((index % ARENAS_PER_BAND + 1) * ARENA_DATA)
    }
}
const NONE: u64 = u64::MAX;
const ACTIVE: u64 = 1;
const RETIRED: u64 = 2;
const FREE: u64 = 1;
const SPLIT: u64 = 2;
const ALLOCATED: u64 = 3;
const MAX_GRAPH_NODES: usize = 1024;
const MAX_GRAPH_EDGES: usize = 4096;
/// Largest single allocation; larger byte objects must use chunks.
pub const MAX_ALLOCATION: u64 = ARENA_DATA - BLOCK_HEADER;
// Superblock fields: format, logical end, serial, incarnation, descriptor pages,
// free descriptor slot, live count, retired count, allocated blocks/bytes, arenas.
const H_END: u64 = 16;
const H_SERIAL: u64 = 24;
const H_INC: u64 = 32;
const H_PAGES: u64 = 40;
const H_FREE_SLOT: u64 = 48;
const H_LIVE: u64 = 56;
const H_RETIRED: u64 = 64;
const H_BLOCKS: u64 = 72;
const H_BYTES: u64 = 80;
const _: () = assert!(H_BYTES == H_BLOCKS + 8);
const H_ARENAS: u64 = 88;
const H_STORE_ID: u64 = 128;
// Shared metadata lives in retained storage. The stable header is only a paired
// identity anchor; its allocator heads and logical geometry live here too.
const H_STABLE_END: u64 = 144;
const H_STABLE_ARENAS: u64 = 152;
const H_BACKINGS: u64 = 160;
const H_ACTOR_OWNER: u64 = 192;
const H_ACTOR_MODE: u64 = 200;
const STABLE_FREE_HEADS: u64 = 384;
const _: () = assert!(STABLE_FREE_HEADS + (MAX_ORDER + 1) * 8 <= HEADER);
const STABLE_MAGIC: &[u8; 8] = b"ICRSTB01";

fn end_field(storage: Storage) -> u64 {
    match storage {
        Storage::Retained => H_END,
        Storage::Stable => H_STABLE_END,
    }
}
fn arena_field(storage: Storage) -> u64 {
    match storage {
        Storage::Retained => H_ARENAS,
        Storage::Stable => H_STABLE_ARENAS,
    }
}

#[derive(Clone, Debug, Default)]
struct Descriptor {
    serial: u64,
    owner: u64,
    state: u64,
    meta: ResourceMeta,
    head: Option<BlockId>,
    edges: Option<BlockId>,
    inbound: u64,
    next_free: u64,
    edge_count: u64,
    owner_next: u64,
    incoming: Option<BlockId>,
    storage: Storage,
    disposal: bool,
    kind_next: u64,
    kind_prev: u64,
    reference_depth: Option<u32>,
    pools: Option<BlockId>,
}
#[derive(Clone, Copy, Debug)]
struct Block {
    order: u64,
    incarnation: u64,
    resource: ResourceId,
    len: u64,
    prev: u64,
    next: u64,
    flags: u64,
    group: Option<AllocationGroup>,
}
#[derive(Clone, Debug)]
struct Edge {
    target: ResourceId,
    count: u64,
    reverse_prev: Option<BlockId>,
    reverse_next: Option<BlockId>,
}

/// Largest payload that fits the same allocation class as `minimum`.
/// Collection authors can reserve this much without crossing a buddy boundary;
/// allocator headers are included in the calculation.
pub fn allocation_capacity(minimum: u64) -> Result<u64> {
    Ok((MIN_BLOCK << allocation_order(minimum)?) - BLOCK_HEADER)
}

fn allocation_order(len: u64) -> Result<u64> {
    let required = len.checked_add(BLOCK_HEADER).ok_or(Error::Capacity)?;
    if required > ARENA_DATA {
        return Err(Error::Capacity);
    }
    let mut order = 0;
    while (MIN_BLOCK << order) < required {
        order += 1;
    }
    Ok(order)
}

#[inline(always)]
fn get64(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn put64(bytes: &mut [u8], at: usize, n: u64) {
    bytes[at..at + 8].copy_from_slice(&n.to_le_bytes());
}
fn id_at(bytes: &[u8], at: usize) -> Option<BlockId> {
    let offset = get64(bytes, at);
    (offset != 0).then(|| BlockId {
        offset,
        incarnation: get64(bytes, at + 8),
    })
}
fn put_id(bytes: &mut [u8], at: usize, id: Option<BlockId>) {
    put64(bytes, at, id.map_or(0, |v| v.offset));
    put64(bytes, at + 8, id.map_or(0, |v| v.incarnation));
}
impl Descriptor {
    fn encode(&self) -> [u8; DESC_SIZE as usize] {
        let mut b = [0; DESC_SIZE as usize];
        put64(&mut b, 0, self.serial);
        put64(&mut b, 8, self.owner);
        put64(&mut b, 16, self.state);
        put64(&mut b, 24, u64::from(self.meta.kind));
        put64(&mut b, 32, self.meta.schema);
        put_id(&mut b, 40, self.meta.root);
        put64(&mut b, 56, self.meta.len);
        for (i, value) in self.meta.aux.iter().enumerate() {
            put64(&mut b, 64 + i * 8, *value);
        }
        put64(&mut b, 96, self.meta.revision);
        put_id(&mut b, 104, self.head);
        put_id(&mut b, 120, self.edges);
        put64(&mut b, 136, self.inbound);
        put64(&mut b, 144, self.next_free);
        put64(&mut b, 152, self.edge_count);
        put64(&mut b, 160, self.owner_next);
        put_id(&mut b, 168, self.incoming);
        put64(&mut b, 184, self.storage as u64);
        put64(&mut b, 192, u64::from(self.disposal));
        put64(&mut b, 200, self.kind_next);
        put64(&mut b, 208, self.kind_prev);
        put64(&mut b, 216, self.reference_depth.map_or(NONE, u64::from));
        put_id(&mut b, 224, self.pools);
        b
    }
    fn decode(b: &[u8]) -> Result<Self> {
        let state = get64(b, 16);
        if state > RETIRED || get64(b, 24) > u32::MAX as u64 {
            return Err(Error::Corrupt("descriptor"));
        }
        Ok(Self {
            serial: get64(b, 0),
            owner: get64(b, 8),
            state,
            meta: ResourceMeta {
                kind: get64(b, 24) as u32,
                schema: get64(b, 32),
                root: id_at(b, 40),
                len: get64(b, 56),
                aux: [get64(b, 64), get64(b, 72), get64(b, 80), get64(b, 88)],
                revision: get64(b, 96),
            },
            head: id_at(b, 104),
            edges: id_at(b, 120),
            inbound: get64(b, 136),
            next_free: get64(b, 144),
            edge_count: get64(b, 152),
            owner_next: get64(b, 160),
            incoming: id_at(b, 168),
            disposal: match get64(b, 192) {
                0 => false,
                1 => true,
                _ => return Err(Error::Corrupt("disposal flag")),
            },
            kind_next: get64(b, 200),
            kind_prev: get64(b, 208),
            pools: id_at(b, 224),
            reference_depth: match get64(b, 216) {
                NONE => None,
                value if value <= u64::from(u32::MAX) => Some(value as u32),
                _ => return Err(Error::Corrupt("reference depth")),
            },
            storage: match get64(b, 184) {
                0 => Storage::Retained,
                value if value == Storage::Stable as u64 => Storage::Stable,
                _ => return Err(Error::Corrupt("resource storage")),
            },
        })
    }
}

/// A tiny scope needs no allocator traffic; larger working sets retain ordered
/// logarithmic lookup. The first entry stays hot until explicitly invalidated.
struct InlineCache<K, V> {
    first: Option<(K, V)>,
    rest: BTreeMap<K, V>,
}
impl<K, V> Default for InlineCache<K, V> {
    fn default() -> Self {
        Self {
            first: None,
            rest: BTreeMap::new(),
        }
    }
}
impl<K: Ord, V> InlineCache<K, V> {
    fn get(&self, key: &K) -> Option<&V> {
        if let Some((first, value)) = &self.first {
            if first == key {
                return Some(value);
            }
        }
        self.rest.get(key)
    }
    fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        if let Some((first, value)) = &mut self.first {
            if first == key {
                return Some(value);
            }
        }
        self.rest.get_mut(key)
    }
    fn len(&self) -> usize {
        usize::from(self.first.is_some()) + self.rest.len()
    }
    fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        match &mut self.first {
            None => {
                self.first = Some((key, value));
                None
            }
            Some((first, current)) if *first == key => Some(std::mem::replace(current, value)),
            Some(_) => self.rest.insert(key, value),
        }
    }
    fn remove(&mut self, key: &K) -> Option<V> {
        if self.first.as_ref().is_some_and(|(first, _)| first == key) {
            let (_, value) = self.first.take().unwrap();
            self.first = self.rest.pop_first();
            Some(value)
        } else {
            self.rest.remove(key)
        }
    }
    fn pop_first(&mut self) -> Option<(K, V)> {
        self.rest.pop_first().or_else(|| self.first.take())
    }
    fn clear(&mut self) {
        self.first = None;
        self.rest.clear();
    }
}

pub struct Store<M: Memory> {
    memory: M,
    id: StoreId,
    actor_owner: Option<OwnerId>,
    // Derived, bounded caches of immutable metadata locations. No startup scan.
    descriptor_pages: RefCell<InlineCache<u64, u64>>,
    owner_records: RefCell<InlineCache<OwnerId, u64>>,
    // Append-only geometry admitted once at open and updated by arena growth.
    // Allocation liveness is mutable and remains independently checked.
    arena_counts: [u64; 2],
}
/// An immutable command-local view. Header caches cannot outlive this borrow.
pub struct Read<'a, M: Memory> {
    store: &'a Store<M>,
    owner: OwnerId,
    cache: RefCell<ReadCache>,
    scratch: RefCell<Vec<u8>>,
}
// Immutable scopes retain only facts used after full descriptor admission.
// Owner, liveness and incarnation cannot change while the Store is borrowed.
struct ReadDescriptor {
    meta: ResourceMeta,
    storage: Storage,
    inbound: u64,
    reference_depth: Option<u32>,
}
#[derive(Default)]
struct ReadCache {
    descriptors: InlineCache<ResourceId, ReadDescriptor>,
    blocks: InlineCache<(ResourceId, BlockId), (u64, u64)>,
    objects: InlineCache<ResourceId, ObjectAccess>,
}
impl<'a, M: Memory> Read<'a, M> {
    fn new(store: &'a Store<M>, owner: OwnerId) -> Self {
        Self {
            store,
            owner,
            cache: RefCell::new(ReadCache::default()),
            scratch: RefCell::new(Vec::new()),
        }
    }
    fn descriptor_field<T>(
        &self,
        id: ResourceId,
        select: impl FnOnce(&ReadDescriptor) -> T,
    ) -> Result<T> {
        // The complete key includes Store identity and resource incarnation.
        // Misses still perform every descriptor decode and admission check.
        if let Some(d) = self.cache.borrow().descriptors.get(&id) {
            return Ok(select(d));
        }
        let descriptor = self.store.descriptor(id, self.owner, false)?;
        let d = ReadDescriptor {
            meta: descriptor.meta,
            storage: descriptor.storage,
            inbound: descriptor.inbound,
            reference_depth: descriptor.reference_depth,
        };
        let result = select(&d);
        let mut cache = self.cache.borrow_mut();
        if cache.descriptors.len() == 64 {
            cache.descriptors.pop_first();
        }
        cache.descriptors.insert(id, d);
        Ok(result)
    }
    fn block_access(&self, resource: ResourceId, id: BlockId) -> Result<(u64, u64)> {
        let key = (resource, id);
        if let Some(block) = self.cache.borrow().blocks.get(&key) {
            // This immutable scope cannot retire or change a checked identity.
            return Ok(*block);
        }
        let (storage, live_root) =
            self.descriptor_field(resource, |d| (d.storage, d.meta.root == Some(id)))?;
        let block = self
            .store
            .block_in_storage(resource, id, storage, live_root)?;
        // Pool backing is allocator metadata, not a public payload. Its free
        // slots need not be initialized until claimed through the private API.
        if block.flags >= POOL_CONTROL {
            return Err(Error::WrongKind);
        }
        let mut cache = self.cache.borrow_mut();
        if cache.blocks.len() == 128 {
            cache.blocks.pop_first();
        }
        let access = (block.len, block.flags);
        cache.blocks.insert(key, access);
        Ok(access)
    }
    fn read_object(
        &self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let cached = self.cache.borrow().objects.get(&resource).copied();
        if let Some(access) = cached.filter(|access| access.layout == layout) {
            return with_object(&self.store.memory, &self.scratch, access, offset, len, f);
        }
        let (meta, storage) = self.descriptor_field(resource, |d| (d.meta.clone(), d.storage))?;
        check_object(&meta, layout)?;
        let access = ObjectAccess {
            layout,
            root: meta.root,
        };
        let mut read = false;
        if let Some(root) = meta.root {
            if storage == Storage::Stable
                && !self.cache.borrow().blocks.contains_key(&(resource, root))
            {
                if let Some(block) = self.store.with_cold_object(
                    resource,
                    root,
                    layout,
                    offset,
                    len,
                    &self.scratch,
                    f,
                )? {
                    let mut cache = self.cache.borrow_mut();
                    if cache.blocks.len() == 128 {
                        cache.blocks.pop_first();
                    }
                    cache
                        .blocks
                        .insert((resource, root), (block.len, block.flags));
                    read = true;
                }
            }
            if !read {
                let (capacity, flags) = self.block_access(resource, root)?;
                if flags != 0 {
                    return Err(Error::WrongKind);
                }
                if capacity < layout.size as u64 {
                    return Err(Error::Bounds);
                }
            }
        }
        {
            let mut cache = self.cache.borrow_mut();
            if cache.objects.len() == 64 {
                cache.objects.pop_first();
            }
            cache.objects.insert(resource, access);
        }
        if read {
            Ok(())
        } else {
            with_object(&self.store.memory, &self.scratch, access, offset, len, f)
        }
    }
}
pub struct Write<'a, M: Memory> {
    store: &'a mut Store<M>,
    owner: OwnerId,
    descriptors: RefCell<InlineCache<u64, Descriptor>>,
    block_reads: RefCell<InlineCache<(ResourceId, BlockId), (u64, u64)>>,
    object_reads: RefCell<InlineCache<ResourceId, ObjectAccess>>,
    scratch: RefCell<Vec<u8>>,
    pending_disposals: BTreeSet<ResourceId>,
    storage: Storage,
    private_pools: InlineCache<(ResourceId, u64), BlockId>,
}

impl<M: Memory> Store<M> {
    /// Initialize only a genuinely empty backing. Never treats corrupt bytes as empty.
    pub fn format(mut memory: M) -> Result<Self> {
        if !memory.is_empty() {
            return Err(Error::AlreadyExists);
        }
        let id = memory.fresh_store_id()?;
        if id.is_nil() {
            return Err(Error::InvalidInput("nil store identity"));
        }
        memory.validate_store_id(id)?;
        let formatted = (|| -> Result<()> {
            memory.grow_to(HEADER)?;
            let mut h = vec![0; HEADER as usize];
            h[..8].copy_from_slice(MAGIC);
            h[H_STORE_ID as usize..H_STORE_ID as usize + 16].copy_from_slice(&id.to_bytes());
            put64(&mut h, 8, FORMAT);
            put64(&mut h, H_END as usize, HEADER);
            put64(&mut h, H_SERIAL as usize, 1);
            put64(&mut h, H_INC as usize, 1);
            put64(&mut h, H_FREE_SLOT as usize, NONE);
            if memory.supports_storage(Storage::Stable) {
                put64(&mut h, H_BACKINGS as usize, 1);
                put64(&mut h, H_STABLE_END as usize, HEADER);
                memory.grow_storage(Storage::Stable, HEADER)?;
                let mut anchor = vec![0; HEADER as usize];
                anchor[..8].copy_from_slice(STABLE_MAGIC);
                put64(&mut anchor, 8, FORMAT);
                anchor[H_STORE_ID as usize..H_STORE_ID as usize + 16]
                    .copy_from_slice(&id.to_bytes());
                memory.write(Storage::Stable.address(0)?, &anchor)?;
            }
            memory.write(0, &h)?;
            Ok(())
        })();
        if let Err(error) = formatted {
            memory.abort(error);
        }
        Ok(Self {
            memory,
            id,
            actor_owner: None,
            descriptor_pages: RefCell::new(InlineCache::default()),
            owner_records: RefCell::new(InlineCache::default()),
            arena_counts: [0; 2],
        })
    }
    pub fn open(memory: M) -> Result<Self> {
        if memory.len() < HEADER {
            return Err(Error::UnsupportedFormat);
        }
        let mut store = Self {
            memory,
            id: StoreId::default(),
            actor_owner: None,
            descriptor_pages: RefCell::new(InlineCache::default()),
            owner_records: RefCell::new(InlineCache::default()),
            arena_counts: [0; 2],
        };
        let mut magic = [0; 8];
        store.memory.read(0, &mut magic)?;
        if &magic != MAGIC || store.u64(8)? != FORMAT {
            return Err(Error::UnsupportedFormat);
        }
        let mut identity_bytes = [0; 16];
        store.memory.read(H_STORE_ID, &mut identity_bytes)?;
        store.id = StoreId::from_bytes(identity_bytes);
        if store.id.is_nil() {
            return Err(Error::Corrupt("nil store identity"));
        }
        store.memory.validate_store_id(store.id)?;
        let hybrid = store.memory.supports_storage(Storage::Stable);
        if store.u64(H_BACKINGS)? != u64::from(hybrid) {
            return Err(Error::UnsupportedFormat);
        }
        if hybrid {
            if store.memory.storage_len(Storage::Stable)? < HEADER {
                return Err(Error::UnsupportedFormat);
            }
            let mut anchor = [0; 144];
            store
                .memory
                .read(Storage::Stable.address(0)?, &mut anchor)?;
            if &anchor[..8] != STABLE_MAGIC || get64(&anchor, 8) != FORMAT {
                return Err(Error::UnsupportedFormat);
            }
            if anchor[H_STORE_ID as usize..H_STORE_ID as usize + 16] != store.id.to_bytes() {
                return Err(Error::WrongStore);
            }
        }
        for storage in [Storage::Retained, Storage::Stable] {
            if !store.memory.supports_storage(storage) {
                continue;
            }
            let end = store.u64(end_field(storage))?;
            let arenas = store.u64(arena_field(storage))?;
            if Some(end) != arena_end(arenas)
                || end >= (1u64 << 63)
                || end > store.memory.storage_len(storage)?
            {
                return Err(Error::Corrupt("superblock"));
            }
            store.arena_counts[storage_index(storage)] = arenas;
        }
        if store.u64(H_SERIAL)? == 0 || store.u64(H_INC)? == 0 {
            return Err(Error::Corrupt("superblock"));
        }
        store.actor_owner = match store.u64(H_ACTOR_MODE)? {
            0 => None,
            1 => Some(OwnerId(store.u64(H_ACTOR_OWNER)?)),
            _ => return Err(Error::Corrupt("actor ownership mode")),
        };
        // Persistent directory/queue anchors are resolved and validated lazily.
        // Opening never walks resources, descriptor pages, or retirement work.
        Ok(store)
    }
    /// Enforce the host abort boundary for compound lifecycle operations.
    /// This does not buffer writes or introduce a commit/savepoint.
    pub(crate) fn operation<T>(&mut self, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        match f(self) {
            Ok(value) => Ok(value),
            Err(error) => self.memory.abort(error),
        }
    }
    pub fn store_id(&self) -> StoreId {
        self.id
    }
    pub fn into_memory(self) -> M {
        self.memory
    }
    pub fn memory(&self) -> &M {
        &self.memory
    }
    /// Mark a fresh store as an actor with exactly one persistent owner.
    /// Raw store users may manage independent owners; an actor cannot create
    /// hidden independent roots outside its declared root graph.
    pub(crate) fn check_actor(&self, owner: OwnerId) -> Result<()> {
        if self.actor_owner == Some(owner) {
            Ok(())
        } else {
            Err(Error::WrongOwner)
        }
    }

    pub(crate) fn designate_actor(&mut self, owner: OwnerId) -> Result<()> {
        if let Some(current) = self.actor_owner {
            return if current == owner {
                Ok(())
            } else {
                Err(Error::WrongOwner)
            };
        }
        if self.u64(H_LIVE)? != 0 || self.u64(H_RETIRED)? != 0 {
            return Err(Error::InvalidInput("actor root requires a fresh store"));
        }
        self.write(owner, |write| {
            write.u64(H_ACTOR_OWNER, owner.0)?;
            write.u64(H_ACTOR_MODE, 1)
        })?;
        self.actor_owner = Some(owner);
        Ok(())
    }
    pub fn stats(&self) -> Result<Stats> {
        Ok(Stats {
            physical_bytes: self.memory.storage_len(Storage::Retained)?
                + if self.memory.supports_storage(Storage::Stable) {
                    self.memory.storage_len(Storage::Stable)?
                } else {
                    0
                },
            logical_bytes: self.u64(H_END)? + self.u64(H_STABLE_END)?,
            live_resources: self.u64(H_LIVE)?,
            retired_resources: self.u64(H_RETIRED)?,
            allocated_blocks: self.u64(H_BLOCKS)?,
            allocated_bytes: self.u64(H_BYTES)?,
            descriptor_pages: self.u64(H_PAGES)?,
            arena_count: self.u64(H_ARENAS)? + self.u64(H_STABLE_ARENAS)?,
            allocation_groups: self.u64(H_GROUPS)?,
            group_reserved_bytes: self.u64(H_GROUP_RESERVED)?,
            private_slots: self.u64(H_PRIVATE_SLOTS)?,
            private_slot_bytes: self.u64(H_PRIVATE_BYTES)?,
            pool_reserved_bytes: self.u64(H_POOL_RESERVED)?,
        })
    }
    pub fn storage_stats(&self, storage: Storage) -> Result<StorageStats> {
        Ok(StorageStats {
            physical_bytes: self.memory.storage_len(storage)?,
            logical_bytes: self.u64(end_field(storage))?,
            arena_count: self.u64(arena_field(storage))?,
        })
    }
    pub fn read<R>(&self, owner: OwnerId, f: impl FnOnce(&Read<'_, M>) -> Result<R>) -> Result<R> {
        f(&Read::new(self, owner))
    }
    /// Borrow the store for synchronous mutations. This is an ownership scope,
    /// not a transaction: failures abort the entire host execution, including
    /// earlier successful scopes. Validate ordinary business rejections before
    /// entering this scope. The IC supplies rollback; native hosts must supply
    /// their own execution boundary when recovering from a panic.
    pub fn write<R>(
        &mut self,
        owner: OwnerId,
        f: impl FnOnce(&mut Write<'_, M>) -> Result<R>,
    ) -> Result<R> {
        if self.actor_owner.is_some_and(|actor| actor != owner) {
            self.memory.abort(Error::WrongOwner);
        }
        let mut write = Write {
            store: self,
            owner,
            descriptors: RefCell::new(InlineCache::default()),
            block_reads: RefCell::new(InlineCache::default()),
            object_reads: RefCell::new(InlineCache::default()),
            scratch: RefCell::new(Vec::new()),
            pending_disposals: BTreeSet::new(),
            storage: Storage::Retained,
            private_pools: InlineCache::default(),
        };
        let value = match f(&mut write) {
            Ok(value) => value,
            Err(error) => write.abort(error),
        };
        if let Err(error) = write.finalize_disposals() {
            write.abort(error);
        }
        Ok(value)
    }

    /// Resolve the first active resource of this owner's kind through persisted
    /// metadata. Cost depends on the owner/kind index depth, never resource count.
    pub fn find_resource(
        &self,
        owner: OwnerId,
        kind: u32,
        schema: u64,
    ) -> Result<Option<ResourceId>> {
        let Some(metadata) = self.owner_metadata(owner)? else {
            return Ok(None);
        };
        let Some(slot) = self.index_get(metadata + OWNER_KINDS, u64::from(kind))? else {
            return Ok(None);
        };
        if slot == NONE {
            return Ok(None);
        }
        let d = self.descriptor_slot(slot)?;
        if d.state != ACTIVE || d.owner != owner.0 || d.meta.kind != kind || d.kind_prev != NONE {
            return Err(Error::Corrupt("resource kind index"));
        }
        if d.meta.schema != schema {
            return Err(Error::SchemaMismatch);
        }
        Ok(Some(ResourceId {
            store: self.id,
            slot,
            serial: d.serial,
        }))
    }
    fn check_identity(&self, id: ResourceId) -> Result<()> {
        if id.store_id() != self.id {
            Err(Error::WrongStore)
        } else {
            Ok(())
        }
    }
    fn u64(&self, offset: u64) -> Result<u64> {
        let mut b = [0; 8];
        self.memory.read(offset, &mut b)?;
        Ok(u64::from_le_bytes(b))
    }
    fn desc_offset(&self, slot: u64) -> Result<u64> {
        // A slot is an opaque persisted location, not a native pointer: the high
        // bits encode an immutable retained descriptor-page block in 256-byte
        // units and the low six bits select one of its 64 descriptors. Resolution
        // never depends on the number of other pages or retired resources.
        let page = slot / SLOTS_PER_PAGE;
        let cached = self.descriptor_pages.borrow().get(&page).copied();
        let offset = if let Some(offset) = cached {
            offset
        } else {
            let offset = page.checked_mul(MIN_BLOCK).ok_or(Error::StaleHandle)?;
            if Storage::of_address(offset) != Storage::Retained {
                return Err(Error::StaleHandle);
            }
            let b = self.raw_block(offset)?;
            if b.resource != ResourceId::default()
                || b.len != SLOTS_PER_PAGE * DESC_SIZE
                || b.flags != 0
                || b.group.is_some()
                || b.prev != 0
                || b.next != 0
            {
                return Err(Error::Corrupt("descriptor page"));
            }
            let mut cache = self.descriptor_pages.borrow_mut();
            if cache.len() >= 64 {
                cache.clear();
            }
            cache.insert(page, offset);
            offset
        };
        Ok(offset + BLOCK_HEADER + (slot % SLOTS_PER_PAGE) * DESC_SIZE)
    }
    fn descriptor_slot(&self, slot: u64) -> Result<Descriptor> {
        let mut b = [0; DESC_SIZE as usize];
        self.memory.read(self.desc_offset(slot)?, &mut b)?;
        Descriptor::decode(&b)
    }
    fn descriptor(
        &self,
        id: ResourceId,
        owner: OwnerId,
        allow_retired: bool,
    ) -> Result<Descriptor> {
        self.check_identity(id)?;
        let d = self.descriptor_slot(id.slot)?;
        if id.serial == 0 || d.serial != id.serial || d.state == 0 {
            return Err(Error::StaleHandle);
        }
        if d.owner != owner.0 {
            return Err(Error::WrongOwner);
        }
        if !allow_retired && d.state == RETIRED {
            return Err(Error::Retired);
        }
        if !self.memory.supports_storage(d.storage) {
            return Err(Error::Corrupt("resource storage"));
        }
        Ok(d)
    }
    fn arena(&self, offset: u64) -> Result<Arena> {
        let storage = Storage::of_address(offset);
        let local = Storage::local_offset(offset)
            .checked_sub(HEADER)
            .ok_or(Error::StaleHandle)?;
        let band = local / BAND_STRIDE;
        let within_band = local % BAND_STRIDE;
        let within_data = if within_band >= BAND_DATA_TAIL {
            within_band - BAND_META
        } else {
            let first = within_band
                .checked_sub(BAND_FIRST_DATA)
                .ok_or(Error::StaleHandle)?;
            if first >= ARENA_DATA {
                return Err(Error::StaleHandle);
            }
            first
        };
        let slot = within_data / ARENA_DATA;
        let index = band * ARENAS_PER_BAND + slot;
        if index >= self.arena_counts[storage_index(storage)] {
            return Err(Error::StaleHandle);
        }
        let base = (storage as u64) | (HEADER + band * BAND_STRIDE);
        Ok(Arena {
            data: base
                + if slot == 0 {
                    BAND_FIRST_DATA
                } else {
                    BAND_META + slot * ARENA_DATA
                },
            buddy: base
                + if slot == 0 {
                    BAND_LIVE_BYTES
                } else {
                    BAND_BUDDY + (slot - 1) * BUDDY_BYTES
                },
            live: base + slot * LIVE_START_BYTES,
            relative: within_data % ARENA_DATA,
        })
    }
    fn node_location(&self, offset: u64, order: u64) -> Result<u64> {
        if order > MAX_ORDER {
            return Err(Error::Corrupt("allocation order"));
        }
        let arena = self.arena(offset)?;
        let size = MIN_BLOCK << order;
        if arena.relative % size != 0 {
            return Err(Error::StaleHandle);
        }
        let level = MAX_ORDER - order;
        Ok(arena.buddy + ((1u64 << level) - 1) + arena.relative / size)
    }
    fn node_state(&self, offset: u64, order: u64) -> Result<u64> {
        let mut b = [0];
        self.memory
            .read(self.node_location(offset, order)?, &mut b)?;
        Ok(b[0] as u64)
    }
    #[inline(always)]
    fn live_arena(&self, offset: u64) -> Result<Arena> {
        let arena = self.arena(offset)?;
        if arena.relative % MIN_BLOCK != 0 {
            return Err(Error::StaleHandle);
        }
        // This independent bit is authority to interpret the header. Payload
        // bytes cannot forge it, including old headers inside a reused extent.
        let granule = arena.relative / MIN_BLOCK;
        let mut live = [0];
        self.memory.read(arena.live + granule / 8, &mut live)?;
        if live[0] & (1 << (granule % 8)) == 0 {
            return Err(Error::StaleHandle);
        }
        Ok(arena)
    }
    fn raw_block(&self, offset: u64) -> Result<Block> {
        let arena = self.live_arena(offset)?;
        let mut bytes = [0; BLOCK_HEADER as usize];
        self.memory.read(offset, &mut bytes)?;
        self.decode_block(offset, arena, &bytes)
    }
    #[inline(always)]
    fn decode_block(&self, offset: u64, arena: Arena, b: &[u8]) -> Result<Block> {
        let order = u64::from(b[B_ORDER as usize]);
        if order > MAX_ORDER || arena.relative % (MIN_BLOCK << order) != 0 {
            return Err(Error::StaleHandle);
        }
        let resource = ResourceId {
            store: if get64(&b, B_SERIAL as usize) == 0 {
                StoreId::default()
            } else {
                self.id
            },
            slot: get64(&b, B_SLOT as usize),
            serial: get64(&b, B_SERIAL as usize),
        };
        let block = Block {
            order,
            incarnation: get64(&b, B_INC as usize),
            resource,
            len: u64::from(u32::from_le_bytes(
                b[B_LEN as usize..B_LEN as usize + 4].try_into().unwrap(),
            )),
            prev: get64(&b, B_PREV as usize),
            next: get64(&b, B_NEXT as usize),
            flags: u64::from(b[B_FLAGS as usize]),
            group: id_at(&b, B_GROUP as usize).map(|block| AllocationGroup { resource, block }),
        };
        if [block.prev, block.next].into_iter().any(|address| {
            address != 0 && Storage::of_address(address) != Storage::of_address(offset)
        }) || block.group.is_some_and(|group| {
            Storage::of_address(group.block.offset) != Storage::of_address(offset)
        }) {
            return Err(Error::Corrupt("allocation list storage"));
        }
        if block.len > (MIN_BLOCK << order) - BLOCK_HEADER
            || block.incarnation == 0
            || block.flags > POOL_SLAB
        {
            return Err(Error::Corrupt("allocation header"));
        }
        Ok(block)
    }
    // A fresh stable read can copy directly; a separate overlapping header and
    // payload read can force an entire IC tracking region to be mapped. For a
    // bounded small block, admit and copy both in one backing operation. The
    // extra bytes remain private and the callback sees only the checked payload.
    fn with_cold_bounded_block(
        &self,
        resource: ResourceId,
        id: BlockId,
        storage: Storage,
        live_root: bool,
        minimum: u64,
        maximum: u64,
        scratch: &RefCell<Vec<u8>>,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<Option<Block>> {
        const MAX_PREFLIGHT_PAYLOAD: u64 = 3968;
        if maximum > MAX_PREFLIGHT_PAYLOAD {
            return Ok(None);
        }
        if storage != Storage::of_address(id.offset) {
            return Err(Error::StaleHandle);
        }
        let arena = if live_root {
            self.arena(id.offset)?
        } else {
            self.live_arena(id.offset)?
        };
        let total = BLOCK_HEADER + maximum;
        if total > ARENA_DATA - arena.relative {
            return Ok(None);
        }
        // Memory guarantees initialized backing bytes throughout grown arenas.
        // Read-ahead may include neighboring allocations but never exposes them.
        let mut bytes = std::mem::take(&mut *scratch.borrow_mut());
        let result = self
            .memory
            .with_bytes(id.offset, total as usize, &mut bytes, |bytes| {
                let block = self.decode_block(id.offset, arena, &bytes[..BLOCK_HEADER as usize])?;
                if block.incarnation != id.incarnation {
                    return Err(Error::StaleHandle);
                }
                if block.resource != resource {
                    return Err(Error::WrongOwner);
                }
                if block.flags >= POOL_CONTROL {
                    return Err(Error::WrongKind);
                }
                if block.len < minimum || block.len > maximum {
                    return Err(Error::Corrupt("block allocation length"));
                }
                f(&bytes[BLOCK_HEADER as usize..(BLOCK_HEADER + block.len) as usize])?;
                Ok(Some(block))
            });
        let mut cached = scratch.borrow_mut();
        if bytes.capacity() > cached.capacity() {
            *cached = bytes;
        }
        result
    }
    // Fixed-field projection admits the same public allocation as an ordinary
    // object read. Only a cold stable read benefits from copying its header and
    // requested prefix together; retained and already admitted blocks stay narrow.
    fn with_cold_object(
        &self,
        resource: ResourceId,
        id: BlockId,
        layout: ObjectType,
        offset: usize,
        len: usize,
        scratch: &RefCell<Vec<u8>>,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<Option<Block>> {
        check_object_range(layout, offset, len)?;
        let end = offset + len;
        if end > 3968 {
            return Ok(None);
        }
        if Storage::of_address(id.offset) != Storage::Stable {
            return Err(Error::StaleHandle);
        }
        // Both callers pass the root of a freshly admitted object descriptor.
        // Publication admits it; freeing it clears that root before reuse.
        // Header identity, kind and initialized extent remain checked below.
        let arena = self.arena(id.offset)?;
        let total = BLOCK_HEADER + end as u64;
        if total > ARENA_DATA - arena.relative {
            return Ok(None);
        }
        // Grown backing bytes are initialized, even if this bounded prefix
        // includes another allocation. Only the admitted field reaches f.
        let mut bytes = std::mem::take(&mut *scratch.borrow_mut());
        let result = self
            .memory
            .with_bytes(id.offset, total as usize, &mut bytes, |bytes| {
                let block = self.decode_block(id.offset, arena, &bytes[..BLOCK_HEADER as usize])?;
                if block.incarnation != id.incarnation {
                    return Err(Error::StaleHandle);
                }
                if block.resource != resource {
                    return Err(Error::WrongOwner);
                }
                if block.flags != 0 {
                    return Err(Error::WrongKind);
                }
                if block.len < layout.size as u64 {
                    return Err(Error::Bounds);
                }
                f(&bytes[BLOCK_HEADER as usize + offset..total as usize])?;
                Ok(Some(block))
            });
        let mut cached = scratch.borrow_mut();
        if bytes.capacity() > cached.capacity() {
            *cached = bytes;
        }
        result
    }
    fn block(&self, resource: ResourceId, id: BlockId) -> Result<Block> {
        self.check_identity(resource)?;
        let descriptor = self.descriptor_slot(resource.slot)?;
        self.block_in_storage(resource, id, descriptor.storage, false)
    }
    fn block_in_storage(
        &self,
        resource: ResourceId,
        id: BlockId,
        storage: Storage,
        live_root: bool,
    ) -> Result<Block> {
        if storage != Storage::of_address(id.offset) {
            return Err(Error::StaleHandle);
        }
        // A freshly admitted descriptor's exact root already proves the live
        // allocation start. It does not prove the current header's contents.
        let b = if live_root {
            let arena = self.arena(id.offset)?;
            let mut bytes = [0; BLOCK_HEADER as usize];
            self.memory.read(id.offset, &mut bytes)?;
            self.decode_block(id.offset, arena, &bytes)?
        } else {
            self.raw_block(id.offset)?
        };
        if b.incarnation != id.incarnation {
            return Err(Error::StaleHandle);
        }
        if b.resource != resource {
            return Err(Error::WrongOwner);
        }
        Ok(b)
    }
    fn read_edge(&self, resource: ResourceId, id: BlockId) -> Result<Edge> {
        let b = self.block(resource, id)?;
        if b.len != EDGE_BYTES {
            return Err(Error::Corrupt("edge allocation"));
        }
        self.read_edge_payload(id)
    }
    fn read_edge_payload(&self, id: BlockId) -> Result<Edge> {
        let mut bytes = [0; EDGE_BYTES as usize];
        self.memory.read(id.offset + BLOCK_HEADER, &mut bytes)?;
        let count = get64(&bytes, 16);
        if count == 0 {
            return Err(Error::Corrupt("empty retention edge"));
        }
        Ok(Edge {
            target: ResourceId {
                store: self.id,
                slot: get64(&bytes, 0),
                serial: get64(&bytes, 8),
            },
            count,
            reverse_prev: id_at(&bytes, 24),
            reverse_next: id_at(&bytes, 40),
        })
    }
}

fn with_scratch<M: Memory>(
    memory: &M,
    scratch: &RefCell<Vec<u8>>,
    block: BlockId,
    capacity: u64,
    range: Option<(u64, usize)>,
    f: &mut dyn FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    let (offset, len) = match range {
        Some(range) => range,
        None => (0, usize::try_from(capacity).map_err(|_| Error::Capacity)?),
    };
    if offset.checked_add(len as u64).ok_or(Error::Bounds)? > capacity {
        return Err(Error::Bounds);
    }
    // Own scratch locally while lending: nested callbacks may read other blocks.
    let mut bytes = std::mem::take(&mut *scratch.borrow_mut());
    let result = memory.with_bytes(block.offset + BLOCK_HEADER + offset, len, &mut bytes, f);
    let mut cached = scratch.borrow_mut();
    if bytes.capacity() > cached.capacity() {
        *cached = bytes;
    }
    result
}

fn with_object<M: Memory>(
    memory: &M,
    scratch: &RefCell<Vec<u8>>,
    access: ObjectAccess,
    offset: usize,
    len: usize,
    f: &mut dyn FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    check_object_range(access.layout, offset, len)?;
    match access.root {
        Some(root) => with_scratch(
            memory,
            scratch,
            root,
            access.layout.size as u64,
            Some((offset as u64, len)),
            f,
        ),
        None => f(&[]),
    }
}

fn private_address(payload: u64, offset: u64, len: usize) -> Result<u64> {
    let address = payload.checked_add(offset).ok_or(Error::Bounds)?;
    let end = address.checked_add(len as u64).ok_or(Error::Bounds)?;
    if Storage::of_address(address) != Storage::of_address(payload)
        || (len != 0 && Storage::of_address(end - 1) != Storage::of_address(payload))
    {
        return Err(Error::Bounds);
    }
    Ok(address)
}

fn with_private<M: Memory>(
    memory: &M,
    scratch: &RefCell<Vec<u8>>,
    payload: u64,
    offset: u64,
    len: usize,
    f: &mut dyn FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    let address = private_address(payload, offset, len)?;
    let mut bytes = std::mem::take(&mut *scratch.borrow_mut());
    let result = memory.with_bytes(address, len, &mut bytes, f);
    let mut cached = scratch.borrow_mut();
    if bytes.capacity() > cached.capacity() {
        *cached = bytes;
    }
    result
}

impl<M: Memory> StoreRead for Read<'_, M> {
    fn with_object_bytes(
        &self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.read_object(resource, layout, offset, len, f)
    }
    unsafe fn read_private_block(
        &self,
        _resource: ResourceId,
        address: u64,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.store
            .memory
            .read(private_address(address, offset, out.len())?, out)
    }
    unsafe fn with_private_bytes(
        &self,
        _resource: ResourceId,
        address: u64,
        offset: u64,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        with_private(&self.store.memory, &self.scratch, address, offset, len, f)
    }
    fn store_id(&self) -> StoreId {
        self.store.id
    }
    fn owner(&self) -> OwnerId {
        self.owner
    }
    fn storage(&self, resource: ResourceId) -> Result<Storage> {
        self.descriptor_field(resource, |d| d.storage)
    }
    fn inbound_refs(&self, resource: ResourceId) -> Result<u64> {
        self.descriptor_field(resource, |d| d.inbound)
    }
    fn reference_depth(&self, resource: ResourceId) -> Result<Option<u32>> {
        self.descriptor_field(resource, |d| d.reference_depth)
    }
    fn meta(&self, id: ResourceId) -> Result<ResourceMeta> {
        self.descriptor_field(id, |d| d.meta.clone())
    }
    fn read_block(
        &self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        let (len, _) = self.block_access(resource, block)?;
        if offset.checked_add(out.len() as u64).ok_or(Error::Bounds)? > len {
            return Err(Error::Bounds);
        }
        self.store
            .memory
            .read(block.offset + BLOCK_HEADER + offset, out)
    }
    fn with_bounded_block_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        minimum: u64,
        maximum: u64,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        if Storage::of_address(block.offset) == Storage::Retained {
            let capacity = self.block_access(resource, block)?.0;
            if capacity < minimum || capacity > maximum {
                return Err(Error::Corrupt("block allocation length"));
            }
            return with_scratch(&self.store.memory, &self.scratch, block, capacity, None, f);
        }
        let cached = self.cache.borrow().blocks.get(&(resource, block)).copied();
        let capacity = if let Some((len, _)) = cached {
            len
        } else {
            let (storage, live_root) =
                self.descriptor_field(resource, |d| (d.storage, d.meta.root == Some(block)))?;
            if let Some(admitted) = self.store.with_cold_bounded_block(
                resource,
                block,
                storage,
                live_root,
                minimum,
                maximum,
                &self.scratch,
                f,
            )? {
                let mut cache = self.cache.borrow_mut();
                if cache.blocks.len() == 128 {
                    cache.blocks.pop_first();
                }
                cache
                    .blocks
                    .insert((resource, block), (admitted.len, admitted.flags));
                return Ok(());
            }
            self.block_access(resource, block)?.0
        };
        if capacity < minimum || capacity > maximum {
            return Err(Error::Corrupt("block allocation length"));
        }
        with_scratch(&self.store.memory, &self.scratch, block, capacity, None, f)
    }
    fn with_read_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        range: Option<(u64, usize)>,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let capacity = self.block_access(resource, block)?.0;
        with_scratch(&self.store.memory, &self.scratch, block, capacity, range, f)
    }

    fn block_len(&self, resource: ResourceId, block: BlockId) -> Result<u64> {
        Ok(self.block_access(resource, block)?.0)
    }
}
// Command-local caches retain checked allocation facts, never allocator list links.
impl<M: Memory> StoreRead for Write<'_, M> {
    fn with_object_bytes(
        &self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.read_object(resource, layout, offset, len, f)
    }
    unsafe fn read_private_block(
        &self,
        _resource: ResourceId,
        address: u64,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.store
            .memory
            .read(private_address(address, offset, out.len())?, out)
    }
    unsafe fn with_private_bytes(
        &self,
        _resource: ResourceId,
        address: u64,
        offset: u64,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        with_private(&self.store.memory, &self.scratch, address, offset, len, f)
    }
    fn store_id(&self) -> StoreId {
        self.store.id
    }
    fn owner(&self) -> OwnerId {
        self.owner
    }
    fn storage(&self, resource: ResourceId) -> Result<Storage> {
        self.descriptor_field(resource, false, |d| d.storage)
    }
    fn inbound_refs(&self, resource: ResourceId) -> Result<u64> {
        self.descriptor_field(resource, false, |d| d.inbound)
    }
    fn reference_depth(&self, resource: ResourceId) -> Result<Option<u32>> {
        self.descriptor_field(resource, false, |d| d.reference_depth)
    }
    fn meta(&self, id: ResourceId) -> Result<ResourceMeta> {
        self.descriptor_field(id, false, |d| d.meta.clone())
    }
    fn read_block(
        &self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        let (len, _) = self.block_access(resource, block)?;
        if offset.checked_add(out.len() as u64).ok_or(Error::Bounds)? > len {
            return Err(Error::Bounds);
        }
        self.store
            .memory
            .read(block.offset + BLOCK_HEADER + offset, out)
    }
    fn with_bounded_block_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        minimum: u64,
        maximum: u64,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        if Storage::of_address(block.offset) == Storage::Retained {
            let capacity = self.block_access(resource, block)?.0;
            if capacity < minimum || capacity > maximum {
                return Err(Error::Corrupt("block allocation length"));
            }
            return with_scratch(&self.store.memory, &self.scratch, block, capacity, None, f);
        }
        // A write scope must still validate current resource liveness before
        // reusing its allocation admission, just as block_access does.
        let (storage, live_root) =
            self.descriptor_field(resource, false, |d| (d.storage, d.meta.root == Some(block)))?;
        let cached = self.block_reads.borrow().get(&(resource, block)).copied();
        let capacity = if let Some((len, _)) = cached {
            len
        } else {
            if let Some(admitted) = self.store.with_cold_bounded_block(
                resource,
                block,
                storage,
                live_root,
                minimum,
                maximum,
                &self.scratch,
                f,
            )? {
                let mut cache = self.block_reads.borrow_mut();
                if cache.len() >= 128 {
                    cache.pop_first();
                }
                cache.insert((resource, block), (admitted.len, admitted.flags));
                return Ok(());
            }
            self.block_access_in_storage(resource, block, storage, live_root)?
                .0
        };
        if capacity < minimum || capacity > maximum {
            return Err(Error::Corrupt("block allocation length"));
        }
        with_scratch(&self.store.memory, &self.scratch, block, capacity, None, f)
    }
    fn with_read_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        range: Option<(u64, usize)>,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let capacity = self.block_access(resource, block)?.0;
        with_scratch(&self.store.memory, &self.scratch, block, capacity, range, f)
    }

    fn block_len(&self, resource: ResourceId, block: BlockId) -> Result<u64> {
        Ok(self.block_access(resource, block)?.0)
    }
}

impl<M: Memory> Write<'_, M> {
    fn read_object(
        &self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let cached = self.object_reads.borrow().get(&resource).copied();
        if let Some(access) = cached.filter(|access| access.layout == layout) {
            return with_object(&self.store.memory, &self.scratch, access, offset, len, f);
        }
        let (meta, storage) =
            self.descriptor_field(resource, false, |d| (d.meta.clone(), d.storage))?;
        check_object(&meta, layout)?;
        let access = ObjectAccess {
            layout,
            root: meta.root,
        };
        let mut read = false;
        if let Some(root) = meta.root {
            if storage == Storage::Stable
                && !self.block_reads.borrow().contains_key(&(resource, root))
            {
                if let Some(block) = self.store.with_cold_object(
                    resource,
                    root,
                    layout,
                    offset,
                    len,
                    &self.scratch,
                    f,
                )? {
                    let mut cache = self.block_reads.borrow_mut();
                    if cache.len() == 128 {
                        cache.pop_first();
                    }
                    cache.insert((resource, root), (block.len, block.flags));
                    read = true;
                }
            }
            if !read {
                let (capacity, flags) = self.block_access(resource, root)?;
                if flags != 0 {
                    return Err(Error::WrongKind);
                }
                if capacity < layout.size as u64 {
                    return Err(Error::Bounds);
                }
            }
        }
        {
            let mut cache = self.object_reads.borrow_mut();
            if cache.len() == 64 {
                cache.pop_first();
            }
            cache.insert(resource, access);
        }
        if read {
            Ok(())
        } else {
            with_object(&self.store.memory, &self.scratch, access, offset, len, f)
        }
    }
    fn object(&self, resource: ResourceId, layout: ObjectType) -> Result<ObjectAccess> {
        if let Some(access) = self.object_reads.borrow().get(&resource) {
            if access.layout == layout {
                return Ok(*access);
            }
        }
        let meta = self.meta(resource)?;
        check_object(&meta, layout)?;
        if let Some(root) = meta.root {
            let (len, flags) = self.block_access(resource, root)?;
            if flags != 0 {
                return Err(Error::WrongKind);
            }
            if len < layout.size as u64 {
                return Err(Error::Bounds);
            }
        }
        let access = ObjectAccess {
            layout,
            root: meta.root,
        };
        let mut cache = self.object_reads.borrow_mut();
        if cache.len() == 64 {
            cache.pop_first();
        }
        cache.insert(resource, access);
        Ok(access)
    }
    fn validate_descriptor(
        &self,
        id: ResourceId,
        d: &Descriptor,
        allow_retired: bool,
    ) -> Result<()> {
        if id.serial == 0 || d.serial != id.serial || d.state == 0 {
            return Err(Error::StaleHandle);
        }
        if d.owner != self.owner.0 {
            return Err(Error::WrongOwner);
        }
        if !allow_retired && d.state == RETIRED {
            return Err(Error::Retired);
        }
        if !self.store.memory.supports_storage(d.storage) {
            return Err(Error::Corrupt("resource storage"));
        }
        Ok(())
    }
    // Private pure projections only. Never decode, mutate or call application
    // code inside select: the descriptor cache has a short immutable borrow.
    fn descriptor_field<T>(
        &self,
        id: ResourceId,
        allow_retired: bool,
        select: impl FnOnce(&Descriptor) -> T,
    ) -> Result<T> {
        self.store.check_identity(id)?;
        {
            let cache = self.descriptors.borrow();
            if let Some(d) = cache.get(&id.slot) {
                self.validate_descriptor(id, d, allow_retired)?;
                return Ok(select(d));
            }
        }
        let d = self.store.descriptor_slot(id.slot)?;
        self.validate_descriptor(id, &d, allow_retired)?;
        let value = select(&d);
        let mut cache = self.descriptors.borrow_mut();
        if cache.len() >= 64 {
            cache.pop_first();
        }
        cache.insert(id.slot, d);
        Ok(value)
    }
    fn descriptor(&self, id: ResourceId, allow_retired: bool) -> Result<Descriptor> {
        self.descriptor_field(id, allow_retired, Clone::clone)
    }
    fn block_access(&self, resource: ResourceId, id: BlockId) -> Result<(u64, u64)> {
        // Changing liveness/ownership is checked even for a cached allocation.
        let (storage, live_root) =
            self.descriptor_field(resource, false, |d| (d.storage, d.meta.root == Some(id)))?;
        self.block_access_in_storage(resource, id, storage, live_root)
    }
    // Only callers with a freshly validated active descriptor may enter here.
    // No mutation or application callback may intervene after that validation.
    // live_root additionally requires its exact current root to equal id.
    fn block_access_in_storage(
        &self,
        resource: ResourceId,
        id: BlockId,
        storage: Storage,
        live_root: bool,
    ) -> Result<(u64, u64)> {
        let key = (resource, id);
        if let Some(access) = self.block_reads.borrow().get(&key) {
            return Ok(*access);
        }
        let b = self
            .store
            .block_in_storage(resource, id, storage, live_root)?;
        if b.flags >= POOL_CONTROL {
            return Err(Error::WrongKind);
        }
        let access = (b.len, b.flags);
        let mut cache = self.block_reads.borrow_mut();
        if cache.len() >= 128 {
            cache.pop_first();
        }
        cache.insert(key, access);
        Ok(access)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.store.memory.write(offset, bytes)
    }
    fn u64(&mut self, offset: u64, value: u64) -> Result<()> {
        self.write(offset, &value.to_le_bytes())
    }
    fn add(&mut self, offset: u64, n: u64) -> Result<()> {
        self.u64(
            offset,
            self.store
                .u64(offset)?
                .checked_add(n)
                .ok_or(Error::Overflow)?,
        )
    }
    fn sub(&mut self, offset: u64, n: u64) -> Result<()> {
        self.u64(
            offset,
            self.store
                .u64(offset)?
                .checked_sub(n)
                .ok_or(Error::Corrupt("counter underflow"))?,
        )
    }
    // These counters are adjacent in the compiled metadata layout. Updating
    // them together avoids a second backing read and write per allocation.
    fn add_counters(&mut self, offset: u64, first: u64, second: u64) -> Result<()> {
        let mut bytes = [0; 16];
        self.store.memory.read(offset, &mut bytes)?;
        let first = get64(&bytes, 0).checked_add(first).ok_or(Error::Overflow)?;
        let second = get64(&bytes, 8)
            .checked_add(second)
            .ok_or(Error::Overflow)?;
        put64(&mut bytes, 0, first);
        put64(&mut bytes, 8, second);
        self.write(offset, &bytes)
    }
    fn sub_counters(&mut self, offset: u64, first: u64, second: u64) -> Result<()> {
        let mut bytes = [0; 16];
        self.store.memory.read(offset, &mut bytes)?;
        let first = get64(&bytes, 0)
            .checked_sub(first)
            .ok_or(Error::Corrupt("counter underflow"))?;
        let second = get64(&bytes, 8)
            .checked_sub(second)
            .ok_or(Error::Corrupt("counter underflow"))?;
        put64(&mut bytes, 0, first);
        put64(&mut bytes, 8, second);
        self.write(offset, &bytes)
    }
    fn counter(&mut self, offset: u64) -> Result<u64> {
        let n = self.store.u64(offset)?;
        let next = n.checked_add(1).ok_or(Error::Overflow)?;
        self.store.memory.write(offset, &next.to_le_bytes())?;
        Ok(n)
    }
    fn change_retired_head(&mut self, owner: OwnerId, head: Option<ResourceId>) -> Result<()> {
        let metadata = self.ensure_owner_metadata(owner)?;
        self.u64(metadata + OWNER_RETIRED, head.map_or(NONE, |id| id.slot))
    }
    fn save_descriptor(&mut self, id: ResourceId, d: &Descriptor) -> Result<()> {
        self.object_reads.get_mut().remove(&id);
        // Lifecycle/graph updates may touch arbitrary descriptor fields. Encode
        // once instead of discovering byte differences at runtime. Hot paths
        // publish their statically known metadata ranges directly.
        self.write(self.store.desc_offset(id.slot)?, &d.encode())?;
        let cache = self.descriptors.get_mut();
        if cache.len() >= 64 && !cache.contains_key(&id.slot) {
            cache.pop_first();
        }
        cache.insert(id.slot, d.clone());
        Ok(())
    }
    fn save_allocation_head(&mut self, resource: ResourceId, d: &Descriptor) -> Result<()> {
        // Linking or unlinking changes the revision and allocation-list head.
        // No byte-image diff, unrelated graph fields or cache-node replacement.
        let mut bytes = [0; 24];
        put64(&mut bytes, 0, d.meta.revision);
        put_id(&mut bytes, 8, d.head);
        self.write(self.store.desc_offset(resource.slot)? + 96, &bytes)?;
        let cached = self
            .descriptors
            .get_mut()
            .get_mut(&resource.slot)
            .ok_or(Error::Corrupt("missing checked descriptor"))?;
        cached.meta.revision = d.meta.revision;
        cached.head = d.head;
        Ok(())
    }
    fn state(&mut self, offset: u64, order: u64, state: u64) -> Result<()> {
        // Splitting or claiming free space cannot invalidate a live block.
        // Actual release invalidates access facts in free_member; list links are uncached.
        self.write(self.store.node_location(offset, order)?, &[state as u8])
    }
    fn free_push(&mut self, offset: u64, order: u64) -> Result<()> {
        self.free_push_in(offset, order, None)
    }
    fn free_push_in(
        &mut self,
        offset: u64,
        order: u64,
        group: Option<AllocationGroup>,
    ) -> Result<()> {
        if group.is_some_and(|group| {
            Storage::of_address(group.block.offset) != Storage::of_address(offset)
        }) {
            return Err(Error::Corrupt("allocation group storage"));
        }
        let head_address = Store::<M>::group_head(Storage::of_address(offset), group, order);
        let head = self.store.u64(head_address)?;
        if head != 0 && Storage::of_address(head) != Storage::of_address(offset) {
            return Err(Error::Corrupt("free-list storage"));
        }
        let mut b = [0; BLOCK_HEADER as usize];
        b[B_ORDER as usize] = order as u8;
        put64(&mut b, B_NEXT as usize, head);
        put_id(&mut b, B_GROUP as usize, group.map(|g| g.block));
        self.write(offset, &b)?;
        if head != 0 {
            self.u64(head + B_PREV, offset)?;
        }
        self.u64(head_address, offset)
    }
    fn free_remove_in(
        &mut self,
        offset: u64,
        order: u64,
        group: Option<AllocationGroup>,
    ) -> Result<()> {
        if group.is_some_and(|group| {
            Storage::of_address(group.block.offset) != Storage::of_address(offset)
        }) {
            return Err(Error::Corrupt("allocation group storage"));
        }
        if self.store.node_state(offset, order)? != FREE
            || self.store.free_group(offset)? != group.map(|g| g.block)
        {
            return Err(Error::Corrupt("free-list state or group"));
        }
        let next = self.store.u64(offset + B_NEXT)?;
        let prev = self.store.u64(offset + B_PREV)?;
        if [next, prev].into_iter().any(|address| {
            address != 0 && Storage::of_address(address) != Storage::of_address(offset)
        }) {
            return Err(Error::Corrupt("free-list storage"));
        }
        let head_address = Store::<M>::group_head(Storage::of_address(offset), group, order);
        if prev == 0 {
            if self.store.u64(head_address)? != offset {
                return Err(Error::Corrupt("free-list head"));
            }
            self.u64(head_address, next)?;
        } else {
            self.u64(prev + B_NEXT, next)?;
        }
        if next != 0 {
            self.u64(next + B_PREV, prev)?;
        }
        Ok(())
    }
    fn grow_arena(&mut self, storage: Storage) -> Result<()> {
        let index = self.store.arena_counts[storage_index(storage)];
        let count = index.checked_add(1).ok_or(Error::Capacity)?;
        let end = arena_end(count).ok_or(Error::Capacity)?;
        storage.address(end)?;
        self.store.memory.grow_storage(storage, end)?;
        self.u64(end_field(storage), end)?;
        self.u64(arena_field(storage), count)?;
        self.store.arena_counts[storage_index(storage)] = count;
        let data = storage.address(arena_data_offset(index).ok_or(Error::Capacity)?)?;
        // The band grew zero-filled and no payload can cover its metadata.
        // Only this arena's root buddy state becomes free; the future arenas'
        // reserved metadata remains untouched until those arenas are grown.
        self.state(data, MAX_ORDER, FREE)?;
        self.free_push(data, MAX_ORDER)
    }
    /// Detach and split a free fragment, leaving its selected root FREE but
    /// temporarily unlinked. Callers initialize it or attach it to another pool.
    fn take_free_chunk(
        &mut self,
        storage: Storage,
        order: u64,
        group: Option<AllocationGroup>,
    ) -> Result<u64> {
        let mut available = order;
        while available <= MAX_ORDER
            && self
                .store
                .u64(Store::<M>::group_head(storage, group, available))?
                == 0
        {
            available += 1;
        }
        if available > MAX_ORDER {
            if group.is_some() {
                return Err(Error::Corrupt("empty allocation group"));
            }
            self.grow_arena(storage)?;
            available = MAX_ORDER;
        }
        self.take_free_chunk_at(storage, order, available, group)
    }
    // Reuse an order already selected from this free list. No intervening
    // operation may change that selection before detaching its head.
    fn take_free_chunk_at(
        &mut self,
        storage: Storage,
        order: u64,
        available: u64,
        group: Option<AllocationGroup>,
    ) -> Result<u64> {
        let offset = self
            .store
            .u64(Store::<M>::group_head(storage, group, available))?;
        if Storage::of_address(offset) != storage {
            return Err(Error::Corrupt("free-list storage"));
        }
        self.free_remove_in(offset, available, group)?;
        self.split_free_chunk(offset, order, available, group)
    }
    // The selected extent is already detached. Attach only its unused siblings
    // to the destination free list; the selected root remains unlinked.
    fn split_free_chunk(
        &mut self,
        offset: u64,
        order: u64,
        mut available: u64,
        group: Option<AllocationGroup>,
    ) -> Result<u64> {
        while available > order {
            self.state(offset, available, SPLIT)?;
            available -= 1;
            self.state(offset, available, FREE)?;
            let right = offset + (MIN_BLOCK << available);
            self.state(right, available, FREE)?;
            self.free_push_in(right, available, group)?;
        }
        Ok(offset)
    }
    fn live_start(&mut self, offset: u64, live: bool) -> Result<()> {
        let arena = self.store.arena(offset)?;
        if arena.relative % MIN_BLOCK != 0 {
            return Err(Error::StaleHandle);
        }
        let granule = arena.relative / MIN_BLOCK;
        let address = arena.live + granule / 8;
        let mut byte = [0];
        self.store.memory.read(address, &mut byte)?;
        let mask = 1 << (granule % 8);
        if (byte[0] & mask != 0) == live {
            return Err(Error::Corrupt("allocation live start"));
        }
        byte[0] = if live {
            byte[0] | mask
        } else {
            byte[0] & !mask
        };
        self.write(address, &byte)
    }
    fn initialize_payload(&mut self, offset: u64, len: u64, prefix: &[u8]) -> Result<()> {
        if prefix.len() as u64 > len {
            return Err(Error::Bounds);
        }
        if !prefix.is_empty() {
            self.write(offset, prefix)?;
        }
        let mut at = prefix.len() as u64;
        const ZERO: [u8; 1024] = [0; 1024];
        while at < len {
            let amount = (len - at).min(ZERO.len() as u64) as usize;
            self.write(offset + at, &ZERO[..amount])?;
            at += amount as u64;
        }
        Ok(())
    }
    fn initialize_allocation(
        &mut self,
        resource: ResourceId,
        len: u64,
        offset: u64,
        order: u64,
        group: Option<AllocationGroup>,
        prefix: &[u8],
    ) -> Result<BlockId> {
        self.initialize_backing(resource, len, offset, order, group, prefix, len)
    }
    // Pool slabs expose only their initialized metadata until individual slots
    // are claimed and cleared. Public allocations always initialize all `len`.
    fn initialize_backing(
        &mut self,
        resource: ResourceId,
        len: u64,
        offset: u64,
        order: u64,
        group: Option<AllocationGroup>,
        prefix: &[u8],
        initialized_len: u64,
    ) -> Result<BlockId> {
        if prefix.len() as u64 > initialized_len || initialized_len > len {
            return Err(Error::Bounds);
        }
        self.state(offset, order, ALLOCATED)?;
        let incarnation = self.counter(H_INC)?;
        let mut b = [0; BLOCK_HEADER as usize];
        put64(&mut b, B_INC as usize, incarnation);
        put64(&mut b, B_SLOT as usize, resource.slot);
        put64(&mut b, B_SERIAL as usize, resource.serial);
        b[B_LEN as usize..B_LEN as usize + 4].copy_from_slice(&(len as u32).to_le_bytes());
        b[B_ORDER as usize] = order as u8;
        put_id(&mut b, B_GROUP as usize, group.map(|g| g.block));
        self.write(offset, &b)?;
        self.initialize_payload(offset + BLOCK_HEADER, initialized_len, prefix)?;
        self.live_start(offset, true)?;
        self.add_counters(H_BLOCKS, 1, MIN_BLOCK << order)?;
        Ok(BlockId {
            offset,
            incarnation,
        })
    }
    fn alloc_raw(&mut self, resource: ResourceId, storage: Storage, len: u64) -> Result<BlockId> {
        let order = allocation_order(len)?;
        let offset = self.take_free_chunk(storage, order, None)?;
        self.initialize_allocation(resource, len, offset, order, None, &[])
    }
    fn release_chunk(
        &mut self,
        offset: u64,
        order: u64,
        group: Option<AllocationGroup>,
    ) -> Result<()> {
        let (offset, order) = self.coalesce_chunk(offset, order, group)?;
        self.free_push_in(offset, order, group)
    }
    // Return a FREE extent that is not on any list. Its caller publishes it
    // directly to the final allocator domain before returning or calling out.
    fn coalesce_chunk(
        &mut self,
        mut offset: u64,
        mut order: u64,
        group: Option<AllocationGroup>,
    ) -> Result<(u64, u64)> {
        self.state(offset, order, FREE)?;
        let arena = self.store.arena(offset)?;
        while order < MAX_ORDER {
            let relative = offset - arena.data;
            let buddy = arena.data + (relative ^ (MIN_BLOCK << order));
            if self.store.node_state(buddy, order)? != FREE
                || self.store.free_group(buddy)? != group.map(|g| g.block)
            {
                break;
            }
            self.free_remove_in(buddy, order, group)?;
            self.state(offset, order, 0)?;
            self.state(buddy, order, 0)?;
            offset = offset.min(buddy);
            order += 1;
            self.state(offset, order, FREE)?;
        }
        Ok((offset, order))
    }
    fn link_allocation(
        &mut self,
        resource: ResourceId,
        id: BlockId,
        d: &mut Descriptor,
    ) -> Result<()> {
        let revision = d.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
        if let Some(head) = d.head {
            if Storage::of_address(head.offset) != d.storage {
                return Err(Error::Corrupt("allocation list storage"));
            }
            self.u64(head.offset + B_PREV, id.offset)?;
            self.u64(id.offset + B_NEXT, head.offset)?;
        }
        d.head = Some(id);
        d.meta.revision = revision;
        self.save_allocation_head(resource, d)
    }
    fn allocate(&mut self, resource: ResourceId, len: u64) -> Result<BlockId> {
        self.allocate_initialized(resource, len, &[])
    }
    fn allocate_initialized(
        &mut self,
        resource: ResourceId,
        len: u64,
        prefix: &[u8],
    ) -> Result<BlockId> {
        if prefix.len() as u64 > len {
            return Err(Error::Bounds);
        }
        let mut d = self.descriptor(resource, false)?;
        let order = allocation_order(len)?;
        let offset = self.take_free_chunk(d.storage, order, None)?;
        let id = self.initialize_allocation(resource, len, offset, order, None, prefix)?;
        self.link_allocation(resource, id, &mut d)?;
        Ok(id)
    }
    fn free_member(
        &mut self,
        resource: ResourceId,
        id: BlockId,
        allow_retired: bool,
    ) -> Result<()> {
        let mut d = self.descriptor(resource, allow_retired)?;
        let b = self
            .store
            .block_in_storage(resource, id, d.storage, false)?;
        if b.flags == GROUP_CONTROL {
            // Controls are allocator metadata; releasing one while its free
            // fragments or live members remain would orphan those allocations.
            self.store.group_in_storage(
                resource,
                AllocationGroup {
                    resource,
                    block: id,
                },
                d.storage,
            )?;
            if self.store.u64(id.offset + BLOCK_HEADER + 16)? != 0
                || self.store.u64(id.offset + BLOCK_HEADER + 32)? != 0
            {
                return Err(Error::Busy);
            }
            self.sub(H_GROUPS, 1)?;
        }
        if b.flags == POOL_CONTROL || b.flags == POOL_SLAB {
            if !allow_retired {
                return Err(Error::WrongKind);
            }
            self.account_pool_backing_free(id, &b)?;
        }
        if b.prev == 0 {
            if d.head != Some(id) {
                return Err(Error::Corrupt("allocation membership"));
            }
            d.head = if b.next == 0 {
                None
            } else {
                Some(BlockId {
                    offset: b.next,
                    incarnation: self.store.raw_block(b.next)?.incarnation,
                })
            };
        } else {
            self.u64(b.prev + B_NEXT, b.next)?;
        }
        if b.next != 0 {
            self.u64(b.next + B_PREV, b.prev)?;
        }
        let removed_root = d.meta.root == Some(id);
        d.meta.revision = d.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
        self.save_allocation_head(resource, &d)?;
        if removed_root {
            self.write(self.store.desc_offset(resource.slot)? + 40, &[0; 16])?;
            self.descriptors
                .get_mut()
                .get_mut(&resource.slot)
                .ok_or(Error::Corrupt("missing checked descriptor"))?
                .meta
                .root = None;
        }
        // Unlinking touched only neighbors and descriptor metadata, so `b`
        // remains admitted. Only this allocation loses authority; disjoint live
        // allocations remain valid across release, coalescing and reuse.
        self.block_reads.get_mut().remove(&(b.resource, id));
        self.object_reads.get_mut().remove(&b.resource);
        self.live_start(id.offset, false)?;
        self.sub_counters(H_BLOCKS, 1, MIN_BLOCK << b.order)?;
        if b.flags == POOL_SLAB && b.group.is_some() {
            self.release_pool_allocation(id, &b, d.state == RETIRED)
        } else if b.group.is_some() {
            self.release_group_allocation(id, &b)
        } else {
            self.release_chunk(id.offset, b.order, None)
        }
    }
    fn descriptor_page(&mut self) -> Result<()> {
        let id = self.alloc_raw(
            ResourceId::default(),
            Storage::Retained,
            SLOTS_PER_PAGE * DESC_SIZE,
        )?;
        let page = id.offset / MIN_BLOCK;
        let first_slot = page.checked_mul(SLOTS_PER_PAGE).ok_or(Error::Capacity)?;
        self.add(H_PAGES, 1)?;
        {
            let mut cache = self.store.descriptor_pages.borrow_mut();
            if cache.len() >= 64 {
                cache.clear();
            }
            cache.insert(page, id.offset);
        }
        let previous = self.store.u64(H_FREE_SLOT)?;
        for i in 0..SLOTS_PER_PAGE {
            let slot = first_slot + i;
            let d = Descriptor {
                next_free: if i + 1 == SLOTS_PER_PAGE {
                    previous
                } else {
                    slot + 1
                },
                ..Default::default()
            };
            self.save_descriptor(
                ResourceId {
                    store: self.store.id,
                    slot,
                    serial: 0,
                },
                &d,
            )?;
        }
        self.u64(H_FREE_SLOT, first_slot)
    }
    fn create_resource(
        &mut self,
        kind: u32,
        schema: u64,
        reference_depth: Option<u32>,
    ) -> Result<ResourceId> {
        if self.store.u64(H_FREE_SLOT)? == NONE {
            self.descriptor_page()?;
        }
        let slot = self.store.u64(H_FREE_SLOT)?;
        let old = self.store.descriptor_slot(slot)?;
        if old.state != 0 {
            return Err(Error::Corrupt("descriptor free-list"));
        }
        let serial = self.counter(H_SERIAL)?;
        self.u64(H_FREE_SLOT, old.next_free)?;
        let id = ResourceId {
            store: self.store.id,
            slot,
            serial,
        };
        let owner_metadata = self.ensure_owner_metadata(self.owner)?;
        let kind_root = owner_metadata + OWNER_KINDS;
        let kind_head = self
            .store
            .index_get(kind_root, u64::from(kind))?
            .unwrap_or(NONE);
        let d = Descriptor {
            kind_next: kind_head,
            kind_prev: NONE,
            reference_depth,
            disposal: self.store.owner_root(self.owner)?.is_some(),
            serial,
            owner: self.owner.0,
            state: ACTIVE,
            storage: self.storage,
            meta: ResourceMeta {
                kind,
                schema,
                ..Default::default()
            },
            ..Default::default()
        };
        self.save_descriptor(id, &d)?;
        if kind_head != NONE {
            let mut head = self.store.descriptor_slot(kind_head)?;
            if head.state != ACTIVE
                || head.owner != self.owner.0
                || head.meta.kind != kind
                || head.kind_prev != NONE
            {
                return Err(Error::Corrupt("resource kind index"));
            }
            head.kind_prev = slot;
            self.save_descriptor(
                ResourceId {
                    store: self.store.id,
                    slot: kind_head,
                    serial: head.serial,
                },
                &head,
            )?;
        }
        self.index_set(kind_root, u64::from(kind), slot)?;
        self.add(H_LIVE, 1)?;
        if d.disposal {
            self.defer_disposal(id)?;
        }
        Ok(id)
    }
    fn update_meta(&mut self, resource: ResourceId, meta: ResourceMeta) -> Result<()> {
        self.publish_blocks(resource, &[], Some(meta))
    }
    fn block_write(
        &mut self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        data: &[u8],
    ) -> Result<()> {
        self.publish_blocks(
            resource,
            &[BlockWrite {
                block,
                offset,
                data,
            }],
            None,
        )
    }
    fn publish_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[BlockWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()> {
        self.publish_blocks_checked(resource, writes, meta)
    }
    fn publish_blocks_checked<P: PayloadWrite>(
        &mut self,
        resource: ResourceId,
        writes: &[P],
        mut meta: Option<ResourceMeta>,
    ) -> Result<()> {
        // Select only scalar facts for revision-only writes. Metadata replacement
        // compares typed fields while the descriptor is borrowed, without cloning
        // or serializing its previous contents.
        let (storage, next_revision, first, changed_root) =
            self.descriptor_field(resource, false, |d| {
                let revision = d.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
                let Some(next) = &meta else {
                    return Ok((d.storage, revision, 56, None));
                };
                if next.kind != d.meta.kind {
                    return Err(Error::WrongKind);
                }
                if next.schema != d.meta.schema {
                    return Err(Error::SchemaMismatch);
                }
                let root_changed = next.root != d.meta.root;
                let first = if root_changed {
                    0
                } else if next.len != d.meta.len {
                    16
                } else if next.aux[0] != d.meta.aux[0] {
                    24
                } else if next.aux[1] != d.meta.aux[1] {
                    32
                } else if next.aux[2] != d.meta.aux[2] {
                    40
                } else if next.aux[3] != d.meta.aux[3] {
                    48
                } else {
                    56
                };
                Ok((
                    d.storage,
                    revision,
                    first,
                    root_changed.then_some(next.root).flatten(),
                ))
            })??;
        if let Some(root) = changed_root {
            if self
                .block_access_in_storage(resource, root, storage, false)?
                .1
                != 0
            {
                return Err(Error::WrongKind);
            }
        }
        // Validate the entire batch before writing any payload. Full block identity
        // cache entries remain valid while this exclusive operation owns the scope.
        for write in writes {
            if let Some(block) = write.checked_block() {
                let (capacity, flags) =
                    self.block_access_in_storage(resource, block, storage, false)?;
                if flags != 0 {
                    return Err(Error::WrongKind);
                }
                if write
                    .offset()
                    .checked_add(write.data().len() as u64)
                    .ok_or(Error::Bounds)?
                    > capacity
                {
                    return Err(Error::Bounds);
                }
            } else if Storage::of_address(write.address()?) != storage {
                return Err(Error::WrongOwner);
            }
            private_address(write.address()?, write.offset(), write.data().len())?;
        }
        if first <= 16 {
            self.object_reads.get_mut().remove(&resource);
        }
        for write in writes {
            self.write(
                private_address(write.address()?, write.offset(), write.data().len())?,
                write.data(),
            )?;
        }
        if first == 56 {
            // Includes explicitly supplied metadata whose fields are unchanged.
            self.u64(self.store.desc_offset(resource.slot)? + 96, next_revision)?;
            self.descriptors
                .get_mut()
                .get_mut(&resource.slot)
                .ok_or(Error::Corrupt("missing checked descriptor"))?
                .meta
                .revision = next_revision;
        } else {
            let next = meta
                .as_mut()
                .ok_or(Error::Corrupt("missing replacement metadata"))?;
            next.revision = next_revision;
            let mut bytes = [0; 64];
            put_id(&mut bytes, 0, next.root);
            put64(&mut bytes, 16, next.len);
            for (i, value) in next.aux.iter().enumerate() {
                put64(&mut bytes, 24 + i * 8, *value);
            }
            put64(&mut bytes, 56, next_revision);
            self.write(
                self.store.desc_offset(resource.slot)? + 40 + first as u64,
                &bytes[first..],
            )?;
            self.descriptors
                .get_mut()
                .get_mut(&resource.slot)
                .ok_or(Error::Corrupt("missing checked descriptor"))?
                .meta = meta.unwrap();
        }
        Ok(())
    }
    fn defer_disposal(&mut self, resource: ResourceId) -> Result<()> {
        self.pending_disposals.insert(resource);
        Ok(())
    }
    fn finalize_disposals(&mut self) -> Result<()> {
        // No descendants are traversed here. Only resources touched by this
        // command are checked, once each; outgoing work stays in bounded reclaim.
        while let Some(resource) = self.pending_disposals.pop_first() {
            // Resolve storage errors separately from expected identity reuse.
            let descriptor = self.store.descriptor_slot(resource.slot)?;
            if descriptor.serial != resource.serial || descriptor.state == 0 {
                continue;
            }
            if descriptor.owner != self.owner.0 {
                return Err(Error::WrongOwner);
            }
            if !self.store.memory.supports_storage(descriptor.storage) {
                return Err(Error::Corrupt("resource storage"));
            }
            if descriptor.state == ACTIVE && descriptor.disposal && descriptor.inbound == 0 {
                self.retire_with_policy(resource, true)?;
            }
        }
        Ok(())
    }
    fn request_disposal(&mut self, resource: ResourceId) -> Result<()> {
        if self.store.owner_root(self.owner)? == Some(resource) {
            return Err(Error::InvalidInput("cannot dispose actor root anchor"));
        }
        let mut d = self.store.descriptor(resource, self.owner, true)?;
        if d.state == RETIRED {
            // A plain retirement may already have released some descendants;
            // its original graph cannot become recursively disposed afterward.
            return if d.disposal {
                Ok(())
            } else {
                Err(Error::Retired)
            };
        }
        if !d.disposal {
            d.disposal = true;
            d.meta.revision = d.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
            self.save_descriptor(resource, &d)?;
        }
        if d.inbound == 0 {
            self.defer_disposal(resource)?;
        }
        Ok(())
    }
    fn retire_resource(&mut self, resource: ResourceId) -> Result<()> {
        self.retire_with_policy(resource, false)
    }
    fn retire_with_policy(&mut self, resource: ResourceId, disposal: bool) -> Result<()> {
        if self.store.owner_root(self.owner)? == Some(resource) {
            return Err(Error::InvalidInput("cannot retire actor root anchor"));
        }
        let mut d = self.descriptor(resource, false)?;
        if d.inbound != 0 {
            return Err(Error::Busy);
        }
        if d.incoming.is_some() {
            return Err(Error::Corrupt("incoming retention head"));
        }
        let metadata = self.ensure_owner_metadata(self.owner)?;
        let kind_root = metadata + OWNER_KINDS;
        if d.kind_prev == NONE {
            if self.store.index_get(kind_root, u64::from(d.meta.kind))? != Some(resource.slot) {
                return Err(Error::Corrupt("resource kind head"));
            }
            self.index_set(kind_root, u64::from(d.meta.kind), d.kind_next)?;
        } else {
            let mut previous = self.store.descriptor_slot(d.kind_prev)?;
            if previous.state != ACTIVE
                || previous.owner != self.owner.0
                || previous.meta.kind != d.meta.kind
                || previous.kind_next != resource.slot
            {
                return Err(Error::Corrupt("resource kind previous"));
            }
            previous.kind_next = d.kind_next;
            self.save_descriptor(
                ResourceId {
                    store: self.store.id,
                    slot: d.kind_prev,
                    serial: previous.serial,
                },
                &previous,
            )?;
        }
        if d.kind_next != NONE {
            let mut next = self.store.descriptor_slot(d.kind_next)?;
            if next.state != ACTIVE
                || next.owner != self.owner.0
                || next.meta.kind != d.meta.kind
                || next.kind_prev != resource.slot
            {
                return Err(Error::Corrupt("resource kind next"));
            }
            next.kind_prev = d.kind_prev;
            self.save_descriptor(
                ResourceId {
                    store: self.store.id,
                    slot: d.kind_next,
                    serial: next.serial,
                },
                &next,
            )?;
        }
        d.state = RETIRED;
        d.disposal |= disposal;
        d.meta.revision = d.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
        d.owner_next = self.store.u64(metadata + OWNER_RETIRED)?;
        d.kind_next = NONE;
        d.kind_prev = NONE;
        self.save_descriptor(resource, &d)?;
        self.change_retired_head(self.owner, Some(resource))?;
        self.sub(H_LIVE, 1)?;
        self.add(H_RETIRED, 1)
    }
    fn reclaim(&mut self, budget: usize) -> Result<usize> {
        let mut done = 0;
        for _ in 0..budget {
            let Some(metadata) = self.store.owner_metadata(self.owner)? else {
                break;
            };
            let slot = self.store.u64(metadata + OWNER_RETIRED)?;
            if slot == NONE {
                break;
            }
            let serial = self.store.descriptor_slot(slot)?.serial;
            let id = ResourceId {
                store: self.store.id,
                slot,
                serial,
            };
            let d = self.store.descriptor(id, self.owner, true)?;
            if d.state != RETIRED || d.inbound != 0 {
                return Err(Error::Corrupt("retirement queue head"));
            }
            if d.edges.is_some() {
                let path = self.edge_path(id, 0)?;
                let edge = self
                    .store
                    .read_edge(id, path.last().ok_or(Error::Corrupt("edge root"))?.0)?;
                self.remove_edge(id, edge.target, true, true)?;
                if d.disposal {
                    self.request_disposal(edge.target)?;
                }
            } else if let Some(head) = d.head {
                let block = self.store.block_in_storage(id, head, d.storage, false)?;
                let ready = match block.flags {
                    GROUP_CONTROL => self.group_control_ready(id, head)?,
                    POOL_CONTROL => self.pool_control_ready(id, head)?,
                    _ => true,
                };
                if ready {
                    self.free_member(id, head, true)?;
                }
            } else {
                let next = if d.owner_next == NONE {
                    None
                } else {
                    let next = self.store.descriptor_slot(d.owner_next)?;
                    if next.state != RETIRED || next.owner != self.owner.0 {
                        return Err(Error::Corrupt("owner retirement queue"));
                    }
                    Some(ResourceId {
                        store: self.store.id,
                        slot: d.owner_next,
                        serial: next.serial,
                    })
                };
                self.change_retired_head(self.owner, next)?;
                let free = self.store.u64(H_FREE_SLOT)?;
                self.save_descriptor(
                    id,
                    &Descriptor {
                        next_free: free,
                        ..Default::default()
                    },
                )?;
                self.u64(H_FREE_SLOT, id.slot)?;
                self.sub(H_RETIRED, 1)?;
            }
            done += 1;
        }
        Ok(done)
    }
}

/// Scope placement for new resources. Existing resources retain their saved
/// placement. Successful scopes restore the previous placement; failed scopes
/// abort execution, so there is no continuation to restore.
pub fn with_storage<S: StoreWrite + ?Sized, T>(
    store: &mut S,
    storage: Storage,
    f: impl FnOnce(&mut S) -> Result<T>,
) -> Result<T> {
    mutation(store, |store| {
        let previous = store.set_storage(storage)?;
        let value = f(store)?;
        store.set_storage(previous)?;
        Ok(value)
    })
}

/// Collection authors wrap public mutations so a failure aborts execution
/// immediately. The IC rolls back all memory changed by that execution.
pub fn mutation<S: StoreWrite + ?Sized, R>(
    store: &mut S,
    f: impl FnOnce(&mut S) -> Result<R>,
) -> Result<R> {
    match f(store) {
        Ok(value) => Ok(value),
        Err(error) => store.abort(error),
    }
}

impl<M: Memory> StoreWrite for Write<'_, M> {
    fn alloc_private(&mut self, resource: ResourceId, len: u64, prefix: &[u8]) -> Result<u64> {
        mutation(self, |store| store.allocate_private(resource, len, prefix))
    }
    fn alloc_private_with_refill(
        &mut self,
        resource: ResourceId,
        len: u64,
        prefix: &[u8],
        refill: PrivatePoolRefill,
    ) -> Result<u64> {
        mutation(self, |store| {
            store.allocate_private_refill(resource, len, prefix, Some(refill))
        })
    }
    unsafe fn free_private_slot(&mut self, resource: ResourceId, address: u64) -> Result<()> {
        mutation(self, |store| store.release_private(resource, address))
    }
    unsafe fn free_private_slots(&mut self, resource: ResourceId, addresses: &[u64]) -> Result<()> {
        mutation(self, |store| {
            store.release_private_batch(resource, addresses)
        })
    }
    unsafe fn write_private_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[PrivateWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()> {
        mutation(self, |store| {
            store.publish_blocks_checked(resource, writes, meta)
        })
    }
    fn write_object_bytes(
        &mut self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        data: &[u8],
    ) -> Result<()> {
        mutation(self, |store| {
            check_object_range(layout, offset, data.len())?;
            let access = store.object(resource, layout)?;
            let revision = store.descriptor_field(resource, false, |d| {
                d.meta.revision.checked_add(1).ok_or(Error::Overflow)
            })??;
            if let Some(root) = access.root {
                store.write(
                    private_address(root.payload_address()?, offset as u64, data.len())?,
                    data,
                )?;
            }
            store.u64(store.store.desc_offset(resource.slot)? + 96, revision)?;
            store
                .descriptors
                .get_mut()
                .get_mut(&resource.slot)
                .ok_or(Error::Corrupt("missing object descriptor"))?
                .meta
                .revision = revision;
            Ok(())
        })
    }
    fn current_storage(&self) -> Storage {
        self.storage
    }
    fn set_storage(&mut self, storage: Storage) -> Result<Storage> {
        mutation(self, |s| {
            if !s.store.memory.supports_storage(storage) {
                return Err(Error::InvalidInput("unsupported storage"));
            }
            Ok(std::mem::replace(&mut s.storage, storage))
        })
    }
    fn abort(&mut self, error: Error) -> ! {
        self.store.memory.abort(error)
    }
    fn fresh_token(&mut self) -> Result<u64> {
        mutation(self, |s| s.counter(H_SERIAL))
    }
    fn create(&mut self, kind: u32, schema: u64) -> Result<ResourceId> {
        mutation(self, |s| s.create_resource(kind, schema, None))
    }
    fn create_ranked(&mut self, kind: u32, schema: u64, depth: u32) -> Result<ResourceId> {
        mutation(self, |s| s.create_resource(kind, schema, Some(depth)))
    }
    fn set_meta(&mut self, id: ResourceId, meta: ResourceMeta) -> Result<()> {
        mutation(self, |s| s.update_meta(id, meta))
    }
    fn alloc(&mut self, resource: ResourceId, len: u64) -> Result<BlockId> {
        mutation(self, |s| s.allocate(resource, len))
    }
    fn alloc_initialized(
        &mut self,
        resource: ResourceId,
        len: u64,
        data: &[u8],
    ) -> Result<BlockId> {
        mutation(self, |store| {
            store.allocate_initialized(resource, len, data)
        })
    }
    fn write_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[BlockWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()> {
        mutation(self, |store| store.publish_blocks(resource, writes, meta))
    }
    fn new_group(&mut self, resource: ResourceId, role: AllocationRole) -> Result<AllocationGroup> {
        mutation(self, |s| s.create_group(resource, role))
    }
    fn alloc_in(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        len: u64,
    ) -> Result<BlockId> {
        mutation(self, |s| s.allocate_in(resource, group, len))
    }
    fn trim_group(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        budget: usize,
    ) -> Result<usize> {
        mutation(self, |s| {
            s.trim_allocation_group(resource, group, budget, false)
        })
    }
    fn write_block(
        &mut self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        data: &[u8],
    ) -> Result<()> {
        mutation(self, |s| s.block_write(resource, block, offset, data))
    }
    fn free(&mut self, resource: ResourceId, block: BlockId) -> Result<()> {
        mutation(self, |s| s.free_member(resource, block, false))
    }
    fn retire(&mut self, resource: ResourceId) -> Result<()> {
        mutation(self, |s| s.retire_resource(resource))
    }
    fn dispose(&mut self, resource: ResourceId) -> Result<()> {
        mutation(self, |s| s.request_disposal(resource))
    }
    fn reclaim_step(&mut self, budget: usize) -> Result<usize> {
        mutation(self, |s| s.reclaim(budget))
    }
    fn retain(&mut self, from: ResourceId, to: ResourceId) -> Result<()> {
        mutation(self, |s| s.retain_resource(from, to))
    }
    fn release(&mut self, from: ResourceId, to: ResourceId) -> Result<()> {
        mutation(self, |s| s.remove_edge(from, to, false, false))
    }
}

#[cfg(test)]
mod hybrid_allocator_tests {
    use super::*;
    use crate::{HybridMemory, VecMemory};

    #[test]
    fn immutable_admission_preserves_bounds_and_control_kind() -> Result<()> {
        let owner = OwnerId(17_205);
        let layout = ObjectType {
            kind: 17,
            schema: 205,
            size: 8,
        };
        for storage in [Storage::Retained, Storage::Stable] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (ordinary, short, control) = store.write(owner, |write| {
                write.with_storage(storage, |write| {
                    let mut object = |len| -> Result<_> {
                        let resource = write.create(layout.kind, layout.schema)?;
                        let block = write.alloc_initialized(resource, 8, b"original")?;
                        let mut meta = write.meta(resource)?;
                        meta.root = Some(block);
                        meta.len = len;
                        write.set_meta(resource, meta)?;
                        Ok((resource, block))
                    };
                    let ordinary = object(8)?;
                    let short = object(9)?;
                    let resource = write.create(layout.kind, layout.schema)?;
                    let group = write.new_group(resource, AllocationRole::Index)?;
                    // A malformed persisted object points at a real group control
                    // block. Normal publication rejects this root already.
                    let mut descriptor = write.descriptor(resource, false)?;
                    descriptor.meta.root = Some(group.block);
                    descriptor.meta.len = 8;
                    write.save_descriptor(resource, &descriptor)?;
                    Ok((ordinary, short, (resource, group.block)))
                })
            })?;
            for bounded in [false, true] {
                store.read(owner, |read| {
                    // Cover ordinary header admission and stable fused admission,
                    // then use their cached facts through different read APIs.
                    for (resource, block) in [ordinary, short, control] {
                        if bounded {
                            read_bounded_block_with(read, resource, block, 0, 256, |_| Ok(()))?;
                        } else {
                            read.block_len(resource, block)?;
                        }
                    }
                    read.with_object_bytes(ordinary.0, layout, 0, 8, &mut |bytes| {
                        assert_eq!(bytes, b"original");
                        Ok(())
                    })?;
                    assert_eq!(read.block_len(ordinary.0, ordinary.1)?, 8);
                    assert_eq!(
                        read.read_block(ordinary.0, ordinary.1, 1, &mut [0; 8]),
                        Err(Error::Bounds)
                    );
                    assert_eq!(
                        read.with_object_bytes(
                            short.0,
                            ObjectType { size: 9, ..layout },
                            0,
                            9,
                            &mut |_| panic!("short allocation must not reach object decoder")
                        ),
                        Err(Error::Bounds)
                    );
                    assert_eq!(
                        read.with_object_bytes(control.0, layout, 0, 8, &mut |_| panic!(
                            "control block must not reach object decoder"
                        )),
                        Err(Error::WrongKind)
                    );
                    Ok(())
                })?;
            }
        }
        Ok(())
    }

    #[test]
    fn inline_cache_promotes_and_replaces_without_losing_entries() {
        let mut cache = InlineCache::default();
        for key in 0..100 {
            assert_eq!(cache.insert(key, key * 2), None);
        }
        assert_eq!(cache.len(), 100);
        assert_eq!(cache.insert(0, 9), Some(0));
        assert_eq!(cache.remove(&0), Some(9));
        assert_eq!(cache.get(&1), Some(&2));
        *cache.get_mut(&5).unwrap() = 71;
        assert_eq!(cache.remove(&5), Some(71));
        assert_eq!(cache.pop_first(), Some((2, 4))); // promoted inline entry remains hot
        assert_eq!(cache.get(&1), Some(&2));
        assert_eq!(cache.len(), 97);
    }

    #[test]
    fn publication_preflight_rejects_bounds_and_revision_overflow_before_writing() -> Result<()> {
        let mut store = Store::format(VecMemory::new())?;
        store.write(OwnerId(72), |write| {
            let resource = write.create(1, 1)?;
            let block = write.alloc_initialized(resource, 8, b"original")?;
            let before = write.store.memory.as_bytes().to_vec();
            assert_eq!(
                write.publish_blocks(
                    resource,
                    &[
                        BlockWrite {
                            block,
                            offset: 0,
                            data: b"changed!"
                        },
                        BlockWrite {
                            block,
                            offset: 8,
                            data: b"outside"
                        },
                    ],
                    None
                ),
                Err(Error::Bounds)
            );
            assert_eq!(write.store.memory.as_bytes(), before);
            let mut descriptor = write.descriptor(resource, false)?;
            descriptor.meta.revision = u64::MAX;
            write.save_descriptor(resource, &descriptor)?;
            let before = write.store.memory.as_bytes().to_vec();
            assert_eq!(
                write.publish_blocks(
                    resource,
                    &[BlockWrite {
                        block,
                        offset: 0,
                        data: b"changed!"
                    }],
                    None
                ),
                Err(Error::Overflow)
            );
            assert_eq!(write.store.memory.as_bytes(), before);
            Ok(())
        })
    }

    #[test]
    fn compact_authority_bands_cross_boundaries_and_reject_metadata() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(710);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            assert_eq!(store.storage_stats(storage)?.logical_bytes, HEADER);
            let resource = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(1, 1)?;
                if write.store.arena_counts[storage_index(storage)] == 0 {
                    write.grow_arena(storage)?;
                }
                // A band's metadata is address space reserved once, not 32
                // eagerly grown data arenas or 32 initialized buddy tables.
                assert_eq!(
                    write.store.storage_stats(storage)?.logical_bytes,
                    HEADER + BAND_META + ARENA_DATA
                );
                while write.store.arena_counts[storage_index(storage)] < ARENAS_PER_BAND + 1 {
                    write.grow_arena(storage)?;
                }
                Ok(resource)
            })?;
            let blocks = store.write(owner, |write| {
                Ok([
                    write.alloc(resource, MAX_ALLOCATION)?,
                    write.alloc(resource, MAX_ALLOCATION)?,
                ])
            })?;
            assert_eq!(
                blocks[0].offset,
                storage.address(arena_data_offset(ARENAS_PER_BAND).unwrap())?
            );
            assert_eq!(
                blocks[1].offset,
                storage.address(arena_data_offset(ARENAS_PER_BAND - 1).unwrap())?
            );
            for (block, index) in blocks
                .into_iter()
                .zip([ARENAS_PER_BAND, ARENAS_PER_BAND - 1])
            {
                let first = store.arena(block.offset)?;
                let last = store.arena(block.offset + ARENA_DATA - MIN_BLOCK)?;
                assert_eq!(first.relative, 0);
                assert_eq!(last.relative, ARENA_DATA - MIN_BLOCK);
                assert_eq!(first.live, last.live);
                assert_eq!(first.data, last.data);
                assert_eq!(
                    first.live,
                    storage.address(
                        HEADER
                            + (index / ARENAS_PER_BAND) * BAND_STRIDE
                            + (index % ARENAS_PER_BAND) * LIVE_START_BYTES
                    )?
                );
            }
            for band in 0..=1 {
                for within in [
                    0,
                    BAND_LIVE_BYTES,
                    BAND_FIRST_DATA - 1,
                    BAND_BUDDY,
                    BAND_DATA_TAIL - 1,
                ] {
                    let invalid = BlockId {
                        offset: storage.address(HEADER + band * BAND_STRIDE + within)?,
                        incarnation: 1,
                    };
                    assert_eq!(
                        store.read(owner, |read| read.block_len(resource, invalid)),
                        Err(Error::StaleHandle)
                    );
                }
            }
            store = Store::open(store.into_memory())?;
            store.write(owner, |write| {
                for block in blocks {
                    assert_eq!(write.block_len(resource, block)?, MAX_ALLOCATION);
                    write.free(resource, block)?;
                    let replacement = write.alloc(resource, MAX_ALLOCATION)?;
                    assert_eq!(replacement.offset, block.offset);
                    assert_ne!(replacement.incarnation, block.incarnation);
                    assert_eq!(write.block_len(resource, block), Err(Error::StaleHandle));
                    assert_eq!(write.block_len(resource, replacement)?, MAX_ALLOCATION);
                }
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn freed_interior_headers_do_not_regain_authority_in_reused_extents() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(71);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (resource, blocks) = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(1, 1)?;
                let blocks = (0..16)
                    .map(|_| write.alloc(resource, 8))
                    .collect::<Result<Vec<_>>>()?;
                Ok((resource, blocks))
            })?;
            let (left, right) = blocks
                .windows(2)
                .find_map(|pair| {
                    let arena = store.arena(pair[0].offset).ok()?;
                    (arena.relative % (2 * MIN_BLOCK) == 0
                        && pair[1].offset == pair[0].offset + MIN_BLOCK)
                        .then_some((pair[0], pair[1]))
                })
                .expect("neighboring allocation pair");
            let mut old_header = [0; BLOCK_HEADER as usize];
            store.memory.read(right.offset, &mut old_header)?;
            let parent = store.write(owner, |write| {
                assert_eq!(write.block_len(resource, right)?, 8); // warm the old identity
                write.free(resource, left)?;
                write.free(resource, right)?;
                let parent = write.alloc(resource, 2 * MIN_BLOCK - BLOCK_HEADER)?;
                assert_eq!(parent.offset, left.offset);
                write.write_block(resource, parent, MIN_BLOCK - BLOCK_HEADER, &old_header)?;
                assert_eq!(write.block_len(resource, right), Err(Error::StaleHandle));
                // The live start next to these bits remains usable.
                for block in &blocks {
                    if *block != left && *block != right {
                        assert_eq!(write.block_len(resource, *block)?, 8);
                    }
                }
                Ok(parent)
            })?;
            let store = Store::open(store.into_memory())?;
            store.read(owner, |read| {
                assert_eq!(read.block_len(resource, right), Err(Error::StaleHandle));
                assert_eq!(read.block_len(resource, left), Err(Error::StaleHandle));
                assert_eq!(
                    read.block_len(resource, parent)?,
                    2 * MIN_BLOCK - BLOCK_HEADER
                );
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn corrupt_cross_storage_free_heads_and_links_cannot_write_the_other_arena() -> Result<()> {
        for corrupt_link in [false, true] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let owner = OwnerId(7);
            let retained = store.write(owner, |write| {
                let retained = write.create(1, 1)?;
                write.alloc(retained, 8)?;
                write.with_storage(Storage::Stable, |write| {
                    let stable = write.create(1, 1)?;
                    write.alloc(stable, 8)?;
                    Ok(())
                })?;
                Ok(retained)
            })?;
            let order = (0..=MAX_ORDER)
                .find(|&order| {
                    store.u64(FREE_HEADS + order * 8).unwrap() != 0
                        && store.u64(STABLE_FREE_HEADS + order * 8).unwrap() != 0
                })
                .unwrap();
            let stable_head = store.u64(STABLE_FREE_HEADS + order * 8)?;
            let corrupt_at = if corrupt_link {
                store.u64(FREE_HEADS + order * 8)? + B_NEXT
            } else {
                FREE_HEADS + order * 8
            };
            store.memory.write(corrupt_at, &stable_head.to_le_bytes())?;
            let stable_before = store.memory.stable().as_bytes().to_vec();
            let stats_before = store.stats()?;
            assert_eq!(
                crate::test_host::write(&mut store, owner, |write| write
                    .alloc(retained, (MIN_BLOCK << order) - BLOCK_HEADER)),
                Err(Error::Corrupt("free-list storage"))
            );
            assert_eq!(store.memory.stable().as_bytes(), stable_before);
            assert_eq!(store.stats()?, stats_before);
        }
        Ok(())
    }
}
