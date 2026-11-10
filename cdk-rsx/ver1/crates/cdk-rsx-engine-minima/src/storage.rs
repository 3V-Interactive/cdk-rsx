use crate::{
    BLOCK_BYTES, Error, Fixed, NODE_BYTES, NODES_PER_BLOCK, Result, Workspace, width_contract,
};
use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};
use cdk_rsx_platform::memory::Memory;
use core::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

type RetainedVec<T> = std::vec::Vec<T, Nyxus>;
const FORMAT: [u8; 8] = *b"MINIMA01";
const HEADER_BYTES: usize = 16;
const LIVE: u64 = u64::MAX;
static NEXT_DOMAIN: AtomicU64 = AtomicU64::new(1);

/// Nonowning collection identity. Fields are private; copying an identity never
/// creates a descriptor or grants byte access. Generation changes on owner reuse.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CollectionId {
    domain: u64,
    owner: u64,
    generation: u64,
}
// SAFETY: inline identity, no owned backing or mutable capability.
unsafe impl NyxusData for CollectionId {
    const __NYXUS_POLICY: [u8; 32] = <Self as Fixed>::CONTRACT;
}
impl Fixed for CollectionId {
    const WIDTH: usize = 24;
    const CONTRACT: [u8; 32] = width_contract("minima-collection-identity-le-v1", 24, &[]);
    fn encode(&self, out: &mut [u8]) {
        assert_eq!(out.len(), Self::WIDTH);
        self.domain.encode(&mut out[..8]);
        self.owner.encode(&mut out[8..16]);
        self.generation.encode(&mut out[16..]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::WIDTH {
            return Err(Error::Bounds);
        }
        Ok(Self {
            domain: u64::decode(&bytes[..8])?,
            owner: u64::decode(&bytes[8..16])?,
            generation: u64::decode(&bytes[16..])?,
        })
    }
}
// SAFETY: the three integer fields have canonical identity and lexicographic Ord.
unsafe impl crate::FixedKey for CollectionId {}

#[repr(C)]
#[derive(Clone, Copy)]
struct Owner {
    generation: u64,
    // Live entries use LIVE. Retired entries link to the next free owner, with
    // one-based indices and zero terminating the list. The generation remains
    // intact for the next incarnation; exhausted entries are never linked.
    next_free: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Slot {
    generation: u64,
    // Physical addresses are already one-based; zero terminates the free list.
    next_free: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Page {
    physical: u64,
    generation: u64,
}
impl Page {
    const EMPTY: Self = Self {
        physical: 0,
        generation: 0,
    };
}

/// All allocator metadata is retained heap data, physically separate from every
/// collection payload block. The linear mapping belongs to the Hylix adapter.
struct Authority {
    slots: RetainedVec<Slot>,
    free: u64,
    owners: RetainedVec<Owner>,
    free_owners: u64,
    linear: RetainedVec<Page>,
}
struct RootInner {
    domain: u64,
    provider_live: Cell<bool>,
    authority: RefCell<Authority>,
}

/// Retained root for one physical stable address space. Keep this in private
/// root-attached Nyxus Data; cloning it shares the same allocator authority.
/// It contains no physical provider, code pointer, transient buffer or vtable.
#[repr(transparent)]
#[derive(Clone)]
pub struct Root {
    inner: Rc<RootInner, Nyxus>,
}
// SAFETY: Root owns only Nyxus Rc/Vec metadata. Interior mutation is private
// allocator bookkeeping, not application data access. No loans are persisted.
unsafe impl NyxusData for Root {
    const __NYXUS_POLICY: [u8; 32] = crate::MINIMA_POLICY;
}
impl core::fmt::Debug for Root {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Root")
            .field("domain", &self.inner.domain)
            .finish_non_exhaustive()
    }
}
impl Root {
    /// Compare authorities without changing a retained reference count.
    pub fn same_authority(&self, other: &Self) -> bool {
        self.same(other)
    }
    fn same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.inner, &other.inner)
    }
    fn owner(&self) -> Result<CollectionId> {
        let mut authority = self.inner.authority.borrow_mut();
        let index = if authority.free_owners != 0 {
            let index = authority.free_owners - 1;
            let owner = &mut authority.owners[index as usize];
            owner.generation = owner.generation.checked_add(1).ok_or(Error::Overflow)?;
            let next = owner.next_free;
            owner.next_free = LIVE;
            authority.free_owners = next;
            index
        } else {
            let index = u64::try_from(authority.owners.len()).map_err(|_| Error::Capacity)?;
            if index >= LIVE - 1 {
                return Err(Error::Capacity);
            }
            authority.owners.push(Owner {
                generation: 1,
                next_free: LIVE,
            });
            index
        };
        Ok(CollectionId {
            domain: self.inner.domain,
            owner: index,
            generation: authority.owners[index as usize].generation,
        })
    }
    fn validate(&self, id: CollectionId) -> Result<()> {
        if id.domain != self.inner.domain {
            return Err(Error::InvalidInput("foreign Minima owner"));
        }
        let authority = self.inner.authority.borrow();
        if id.owner >= authority.owners.len() as u64 {
            return Err(Error::InvalidInput("retired Minima owner"));
        }
        let owner = &authority.owners[id.owner as usize];
        if owner.next_free == LIVE && owner.generation == id.generation {
            Ok(())
        } else {
            Err(Error::InvalidInput("retired Minima owner"))
        }
    }
    fn validate_block(&self, block: BlockRef<'_>) -> Result<()> {
        // Only a raw owning Block can produce this header/Page borrow. Its
        // physical slot stays owned, but its Collection may already be retired.
        let owner = block.authority.owner;
        if !self.same(&block.authority.root) || owner.domain != self.inner.domain {
            return Err(Error::InvalidInput("foreign Minima block"));
        }
        let authority = self.inner.authority.borrow();
        if !authority
            .owners
            .get(owner.owner as usize)
            .is_some_and(|entry| entry.next_free == LIVE && entry.generation == owner.generation)
        {
            return Err(Error::InvalidInput("retired Minima owner"));
        }
        // BlockRef borrows a private Page inside an owning Block. Its lifetime
        // excludes Drop, and only that Block releases its Page. This proves
        // physical ownership and generation without a
        // duplicate slot lookup. No constructor accepts externally supplied Page
        // fields or an unowned physical address.
        // The owner check above is different: a separately allocated Block can
        // outlive its Collection, whose Drop retires the owner's generation.
        Ok(())
    }
    fn release(&self, page: Page) {
        let mut authority = self.inner.authority.borrow_mut();
        let next_free = authority.free;
        let slot = authority
            .slots
            .get_mut(page.physical as usize - 1)
            .expect("Minima block slot");
        assert!(
            slot.next_free == LIVE && slot.generation == page.generation,
            "Minima block retirement"
        );
        // The owning Block or Collection directory supplies physical ownership.
        // Slot metadata needs no duplicate owner identity, only reuse generation.
        slot.next_free = next_free;
        if page.generation != u64::MAX {
            authority.free = page.physical;
        }
    }
    fn retire_owner(&self, id: CollectionId) {
        let mut authority = self.inner.authority.borrow_mut();
        let next_free = authority.free_owners;
        let owner = &mut authority.owners[id.owner as usize];
        assert!(
            owner.next_free == LIVE && owner.generation == id.generation,
            "Minima owner retirement"
        );
        owner.next_free = next_free;
        if id.generation != u64::MAX {
            authority.free_owners = id.owner + 1;
        }
    }
    /// Number of live physical payload blocks, including Hylix's virtual pages.
    /// This is a diagnostic traversal, never part of collection node access.
    pub fn allocated_blocks(&self) -> u64 {
        self.inner
            .authority
            .borrow()
            .slots
            .iter()
            .filter(|slot| slot.next_free == LIVE)
            .count() as u64
    }
}

/// Root and owner are one contiguous header, shared by each directory entry.
/// Borrowed capabilities pass this header and their Page as two pointers.
#[repr(C)]
struct BlockAuthority {
    root: Root,
    owner: CollectionId,
}

/// One move-only owned physical block. Only Storage allocation can construct it;
/// Drop returns the whole block to its retained authority. It never writes stable
/// bytes or depends on a thread-local active provider.
pub struct Block {
    authority: BlockAuthority,
    page: Page,
}
impl Block {
    pub const fn offset(&self) -> u64 {
        self.page.physical * BLOCK_BYTES
    }
    pub const fn generation(&self) -> u64 {
        self.page.generation
    }

    /// Borrow this owning capability for a synchronous provider operation.
    /// The owner cannot be dropped while the borrowed capability is still used.
    ///
    /// ```compile_fail
    /// use cdk_rsx_engine_minima::{Arena, Collection, Storage};
    /// use cdk_rsx_platform::memory::VecMemory;
    /// let mut arena = Arena::format(VecMemory::new()).unwrap();
    /// let collection = Collection::new(&mut arena).unwrap();
    /// let id = collection.identity();
    /// let block = arena.allocate(id).unwrap();
    /// let borrowed = block.borrow();
    /// drop(block);
    /// arena.read(borrowed, 0, &mut [0]).unwrap();
    /// ```
    pub fn borrow(&self) -> BlockRef<'_> {
        BlockRef {
            authority: &self.authority,
            page: &self.page,
        }
    }

    fn into_page(mut self, root: &Root, owner: CollectionId) -> Result<Page> {
        if !root.same(&self.authority.root) || owner != self.authority.owner {
            return Err(Error::InvalidInput("foreign Minima allocation"));
        }
        // The caller secured directory capacity before acquiring this Block.
        // Move its physical ownership once; ordinary Drop still releases the
        // real Root reference. A consumed, disarmed Block never escapes.
        Ok(core::mem::replace(&mut self.page, Page::EMPTY))
    }
}
impl Drop for Block {
    fn drop(&mut self) {
        if self.page.physical != 0 {
            self.authority.root.release(self.page);
        }
    }
}

/// A synchronous, nonowning borrow of an actually owned physical block.
/// Private fields prevent construction from offsets or decoded identities.
/// Copying the borrow neither retains nor releases stable storage.
///
/// ```compile_fail
/// use cdk_rsx_engine_minima::BlockRef;
/// let forged = BlockRef { authority: (), page: () };
/// ```
#[derive(Clone, Copy)]
pub struct BlockRef<'a> {
    authority: &'a BlockAuthority,
    page: &'a Page,
}
impl BlockRef<'_> {
    pub const fn offset(self) -> u64 {
        self.page.physical * BLOCK_BYTES
    }
    pub const fn generation(self) -> u64 {
        self.page.generation
    }
}

/// A synchronous byte capability borrowed from a live Collection.
/// Only Collection's private directory lookup constructs it. Borrowing the
/// whole descriptor excludes retirement, truncation and page reuse; unlike a
/// raw Block borrow, it proves the canonical owner is still live.
///
/// ```compile_fail
/// use cdk_rsx_engine_minima::CollectionBlockRef;
/// let forged = CollectionBlockRef { collection: (), offset: 65_536 };
/// ```
/// A raw block cannot be promoted to this stronger capability:
/// ```compile_fail
/// use cdk_rsx_engine_minima::{Arena, Collection, Storage};
/// use cdk_rsx_platform::memory::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let collection = Collection::new(&mut arena).unwrap();
/// let block = arena.allocate(collection.identity()).unwrap();
/// arena.read_collection(block.borrow(), 0, &mut [0]).unwrap();
/// ```
#[derive(Clone, Copy)]
pub struct CollectionBlockRef<'a> {
    collection: &'a Collection,
    offset: u64,
}
impl CollectionBlockRef<'_> {
    pub const fn offset(self) -> u64 {
        self.offset
    }
}

/// One newly acquired whole block, temporarily owned through a live Collection
/// borrow. The collection cannot retire before this ticket is consumed or
/// dropped. Keeping its Root borrowed avoids changing a retained reference count
/// for each page added to the directory.
///
/// The ticket is not persistent data or a byte-access capability. Only the same
/// Collection can consume it into its private directory; dropping it releases
/// the page, including after a wrapper rejects an acquisition.
///
/// ```compile_fail
/// use cdk_rsx_engine_minima::{Arena, Collection, Storage};
/// use cdk_rsx_platform::memory::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let collection = Collection::new(&mut arena).unwrap();
/// let allocation = arena.allocate_collection(&collection).unwrap();
/// drop(collection);
/// drop(allocation);
/// ```
#[must_use]
pub struct CollectionAllocation<'a> {
    collection: &'a Collection,
    page: Page,
}
impl CollectionAllocation<'_> {
    fn into_page(mut self, collection: &Collection) -> Result<Page> {
        if !core::ptr::eq(self.collection, collection) {
            return Err(Error::InvalidInput("foreign Minima allocation"));
        }
        Ok(core::mem::replace(&mut self.page, Page::EMPTY))
    }
}
impl Drop for CollectionAllocation<'_> {
    fn drop(&mut self) {
        if self.page.physical != 0 {
            self.collection.authority.root.release(self.page);
        }
    }
}

/// Instrumentable collection byte provider. Custom wrappers forward these
/// methods; no instrumentation or automatic cache is in the default hot path.
pub trait Storage {
    fn root(&self) -> Root;
    /// Read-only identity check. Wrappers may forward this to avoid cloning a
    /// retained Rc on no-fetch validation paths.
    fn same_root(&self, root: &Root) -> bool {
        self.root().same(root)
    }
    /// Acquire an exclusive, all-byte-zero whole block for this live owner.
    /// Custom wrappers must preserve this initialization and ownership promise.
    /// Arena growth supplies zero bytes; reused physical blocks are cleared
    /// before this owning capability is returned. No other owner may alias it.
    fn allocate(&mut self, owner: CollectionId) -> Result<Block>;
    /// Acquire the same initialized block through a live Collection borrow.
    /// Providers can avoid the raw Block's retained Root and live-owner lookup:
    /// this borrow excludes retirement. Exact provider Root identity still must
    /// be checked. Wrappers should forward this method to preserve that path;
    /// the default retains their raw-allocation instrumentation and semantics.
    fn allocate_collection<'a>(
        &mut self,
        collection: &'a Collection,
    ) -> Result<CollectionAllocation<'a>> {
        let block = self.allocate(collection.authority.owner)?;
        let page = block.into_page(&collection.authority.root, collection.authority.owner)?;
        Ok(CollectionAllocation { collection, page })
    }
    /// Grow a live collection to at least this many total owned blocks.
    /// Providers may acquire the exact fresh physical extent once, preserving
    /// the same initialized bytes and per-page generations. This method never
    /// shrinks a directory. Wrappers forward it to preserve bulk acquisition;
    /// the default keeps their individual allocation/fault hooks in the path.
    fn grow_collection(&mut self, collection: &mut Collection, blocks: usize) -> Result<()> {
        if !self.same_root(&collection.authority.root) {
            return Err(Error::InvalidInput("foreign Minima storage"));
        }
        if blocks <= collection.blocks.len() {
            return Ok(());
        }
        collection.blocks.reserve(blocks);
        while collection.blocks.len() < blocks {
            let allocation = self.allocate_collection(collection)?;
            let page = allocation.into_page(collection)?;
            collection.blocks.push(page);
        }
        Ok(())
    }
    fn validate(&self, owner: CollectionId) -> Result<()>;
    /// Read through the borrowed owning capability's canonical root and owner.
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()>;
    /// Backend mutation failures abort the physical execution rather than return
    /// into a frame that could commit a partially changed collection.
    fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()>;
    /// Read through a genuine live Collection borrow. The capability proves
    /// live ownership; providers still check exact Root identity and bounds.
    /// Wrappers must forward this capability, not reconstruct a raw Block.
    fn read_collection(&self, block: CollectionBlockRef<'_>, at: u64, out: &mut [u8])
    -> Result<()>;
    /// Write under the same live borrow and execution-abort contract as write.
    fn write_collection(
        &mut self,
        block: CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> Result<()>;
}

const INLINE_PAGES: usize = 16;

/// The first MiB of payload needs no separately allocated directory backing.
/// len is the occupancy authority; unused inline entries are plain zero Pages,
/// and rest owns exactly len.saturating_sub(INLINE_PAGES) initialized entries.
#[repr(C)]
struct PageDirectory {
    inline: [Page; INLINE_PAGES],
    rest: RetainedVec<Page>,
    len: usize,
}
impl PageDirectory {
    fn new() -> Self {
        Self {
            inline: [Page::EMPTY; INLINE_PAGES],
            rest: RetainedVec::new_in(Nyxus),
            len: 0,
        }
    }
    fn len(&self) -> usize {
        self.len
    }
    fn get(&self, index: usize) -> Option<&Page> {
        if index >= self.len {
            None
        } else if index < INLINE_PAGES {
            Some(&self.inline[index])
        } else {
            self.rest.get(index - INLINE_PAGES)
        }
    }
    fn reserve(&mut self, len: usize) {
        self.rest.reserve(
            len.saturating_sub(INLINE_PAGES)
                .saturating_sub(self.rest.len()),
        );
    }
    fn push(&mut self, page: Page) {
        if self.len < INLINE_PAGES {
            self.inline[self.len] = page;
        } else {
            self.rest.push(page);
        }
        self.len += 1;
    }
    fn truncate(&mut self, len: usize) {
        if len < self.len {
            self.inline[len.min(INLINE_PAGES)..self.len.min(INLINE_PAGES)].fill(Page::EMPTY);
            self.rest.truncate(len.saturating_sub(INLINE_PAGES));
            self.len = len;
        }
    }
}
impl core::ops::Index<usize> for PageDirectory {
    type Output = Page;
    fn index(&self, index: usize) -> &Page {
        self.get(index).expect("Minima block directory bounds")
    }
}

/// The two private destinations that take ownership of bulk-claimed pages.
/// Reserve before physical mutation so publication cannot allocate mid-batch.
trait PageSink {
    fn reserve_pages(&mut self, additional: usize);
    fn push_page(&mut self, page: Page);
}
impl PageSink for PageDirectory {
    fn reserve_pages(&mut self, additional: usize) {
        self.reserve(self.len() + additional);
    }
    fn push_page(&mut self, page: Page) {
        self.push(page);
    }
}
impl PageSink for RetainedVec<Page> {
    fn reserve_pages(&mut self, additional: usize) {
        self.reserve(additional);
    }
    fn push_page(&mut self, page: Page) {
        self.push(page);
    }
}

/// A collection's private, move-only block directory and owning identity.
/// Empty descriptors claim no stable blocks. Collection Drop retires only its
/// own blocks; unrelated collections and Hylix pages remain untouched.
pub struct Collection {
    authority: BlockAuthority,
    blocks: PageDirectory,
}
// SAFETY: complete reachability is one retained Root and a private PageDirectory.
// Collection uniquely owns each private physical Page until explicit release;
// root/owner identity is shared by this complete directory. No payload T.
unsafe impl NyxusData for Collection {
    const __NYXUS_POLICY: [u8; 32] = crate::MINIMA_POLICY;
}
impl Collection {
    pub fn new(storage: &mut dyn Storage) -> Result<Self> {
        let root = storage.root();
        let id = root.owner()?;
        Ok(Self {
            authority: BlockAuthority { root, owner: id },
            blocks: PageDirectory::new(),
        })
    }
    pub const fn identity(&self) -> CollectionId {
        self.authority.owner
    }
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }
    pub fn node_capacity(&self) -> u64 {
        self.blocks.len() as u64 * NODES_PER_BLOCK
    }
    pub fn validate(&self, storage: &dyn Storage) -> Result<()> {
        if !storage.same_root(&self.authority.root) {
            return Err(Error::InvalidInput("foreign Minima storage"));
        }
        // Only this move-only Collection can retire its unique owner. A real
        // borrow excludes its Drop, so the owner table cannot add information.
        Ok(())
    }
    pub fn ensure_nodes(&mut self, storage: &mut dyn Storage, nodes: u64) -> Result<()> {
        let blocks = nodes.div_ceil(NODES_PER_BLOCK);
        let blocks = usize::try_from(blocks).map_err(|_| Error::Capacity)?;
        if blocks <= self.blocks.len() {
            return self.validate(storage);
        }
        storage.grow_collection(self, blocks)
    }
    pub fn truncate_nodes(&mut self, storage: &mut dyn Storage, nodes: u64) -> Result<()> {
        self.validate(storage)?;
        let blocks =
            usize::try_from(nodes.div_ceil(NODES_PER_BLOCK)).map_err(|_| Error::Capacity)?;
        if blocks > self.blocks.len() {
            return Err(Error::Bounds);
        }
        for index in blocks..self.blocks.len() {
            self.authority.root.release(self.blocks[index]);
        }
        self.blocks.truncate(blocks);
        Ok(())
    }
    pub fn read_node<'a>(
        &self,
        storage: &dyn Storage,
        node: u64,
        workspace: &'a mut Workspace<'_>,
    ) -> Result<&'a [u8; NODE_BYTES]> {
        let block = self
            .blocks
            .get(usize::try_from(node / NODES_PER_BLOCK).map_err(|_| Error::Bounds)?)
            .ok_or(Error::Bounds)?;
        storage.read_collection(
            CollectionBlockRef {
                collection: self,
                offset: block.physical * BLOCK_BYTES,
            },
            node % NODES_PER_BLOCK * NODE_BYTES as u64,
            workspace.bytes_mut(),
        )?;
        Ok(workspace.bytes())
    }
    pub fn write_node(
        &self,
        storage: &mut dyn Storage,
        node: u64,
        bytes: &[u8; NODE_BYTES],
    ) -> Result<()> {
        let block = self
            .blocks
            .get(usize::try_from(node / NODES_PER_BLOCK).map_err(|_| Error::Bounds)?)
            .ok_or(Error::Bounds)?;
        storage.write_collection(
            CollectionBlockRef {
                collection: self,
                offset: block.physical * BLOCK_BYTES,
            },
            node % NODES_PER_BLOCK * NODE_BYTES as u64,
            bytes,
        )
    }
    fn check_range(&self, at: u64, len: usize) -> Result<()> {
        if at
            .checked_add(len as u64)
            .is_none_or(|end| end > self.blocks.len() as u64 * BLOCK_BYTES)
        {
            Err(Error::Bounds)
        } else {
            Ok(())
        }
    }
    pub fn read_at(&self, storage: &dyn Storage, at: u64, out: &mut [u8]) -> Result<()> {
        if out.is_empty() {
            self.check_range(at, 0)?;
            return self.validate(storage);
        }
        let offset = at % BLOCK_BYTES;
        if out.len() <= (BLOCK_BYTES - offset) as usize {
            let block = self
                .blocks
                .get(usize::try_from(at / BLOCK_BYTES).map_err(|_| Error::Bounds)?)
                .ok_or(Error::Bounds)?;
            // The complete nonempty request fits this admitted logical block.
            // Its directory bound proves the whole range without a second
            // length/checked-end calculation or the cross-block loop's state.
            return storage.read_collection(
                CollectionBlockRef {
                    collection: self,
                    offset: block.physical * BLOCK_BYTES,
                },
                offset,
                out,
            );
        }
        self.read_across_blocks(storage, at, out)
    }
    #[inline(never)]
    fn read_across_blocks(
        &self,
        storage: &dyn Storage,
        mut at: u64,
        mut out: &mut [u8],
    ) -> Result<()> {
        // Reject the entire request before the first partial read.
        self.check_range(at, out.len())?;
        while !out.is_empty() {
            let block = &self.blocks[(at / BLOCK_BYTES) as usize];
            let offset = at % BLOCK_BYTES;
            let len = out.len().min((BLOCK_BYTES - offset) as usize);
            storage.read_collection(
                CollectionBlockRef {
                    collection: self,
                    offset: block.physical * BLOCK_BYTES,
                },
                offset,
                &mut out[..len],
            )?;
            out = &mut out[len..];
            at += len as u64;
        }
        Ok(())
    }
    pub fn write_at(&self, storage: &mut dyn Storage, at: u64, bytes: &[u8]) -> Result<()> {
        if bytes.is_empty() {
            self.check_range(at, 0)?;
            return self.validate(storage);
        }
        let offset = at % BLOCK_BYTES;
        if bytes.len() <= (BLOCK_BYTES - offset) as usize {
            let block = self
                .blocks
                .get(usize::try_from(at / BLOCK_BYTES).map_err(|_| Error::Bounds)?)
                .ok_or(Error::Bounds)?;
            return storage.write_collection(
                CollectionBlockRef {
                    collection: self,
                    offset: block.physical * BLOCK_BYTES,
                },
                offset,
                bytes,
            );
        }
        self.write_across_blocks(storage, at, bytes)
    }
    #[inline(never)]
    fn write_across_blocks(
        &self,
        storage: &mut dyn Storage,
        mut at: u64,
        mut bytes: &[u8],
    ) -> Result<()> {
        // Reject the entire request before the first partial write.
        self.check_range(at, bytes.len())?;
        while !bytes.is_empty() {
            let block = &self.blocks[(at / BLOCK_BYTES) as usize];
            let offset = at % BLOCK_BYTES;
            let len = bytes.len().min((BLOCK_BYTES - offset) as usize);
            storage.write_collection(
                CollectionBlockRef {
                    collection: self,
                    offset: block.physical * BLOCK_BYTES,
                },
                offset,
                &bytes[..len],
            )?;
            bytes = &bytes[len..];
            at += len as u64;
        }
        Ok(())
    }
    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.validate(storage)?;
        drop(self);
        Ok(())
    }
}
impl Drop for Collection {
    fn drop(&mut self) {
        for index in 0..self.blocks.len() {
            self.authority.root.release(self.blocks[index]);
        }
        self.blocks.truncate(0);
        self.authority.root.retire_owner(self.authority.owner);
    }
}

/// Transient shared byte capability. All byte loans are synchronous; the sole
/// backend is released when Arena and its HylixMemory wrappers are dropped.
struct Shared<M: Memory> {
    memory: RefCell<M>,
    root: Root,
    linear_leased: Cell<bool>,
    _lease: ProviderLease,
}
struct ProviderLease(Root);
impl Drop for ProviderLease {
    fn drop(&mut self) {
        self.0.inner.provider_live.set(false);
    }
}
pub struct Arena<M: Memory> {
    shared: Rc<Shared<M>>,
}
impl<M: Memory> Arena<M> {
    /// Format a fresh physical stable domain, reserving block zero for its
    /// isolated authority marker. Never call this on an already owned image.
    pub fn format(mut memory: M) -> Result<Self> {
        if memory.len() != 0 {
            return Err(Error::AlreadyExists);
        }
        let domain = NEXT_DOMAIN
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |next| {
                next.checked_add(1)
            })
            .map_err(|_| Error::Overflow)?;
        let root = Root {
            inner: Rc::new_in(
                RootInner {
                    domain,
                    provider_live: Cell::new(true),
                    authority: RefCell::new(Authority {
                        slots: RetainedVec::new_in(Nyxus),
                        free: 0,
                        owners: RetainedVec::new_in(Nyxus),
                        free_owners: 0,
                        linear: RetainedVec::new_in(Nyxus),
                    }),
                },
                Nyxus,
            ),
        };
        memory
            .grow_to(BLOCK_BYTES)
            .unwrap_or_else(|error| memory.abort(error));
        let mut header = [0; HEADER_BYTES];
        header[..8].copy_from_slice(&FORMAT);
        header[8..].copy_from_slice(&domain.to_le_bytes());
        memory
            .write(0, &header)
            .unwrap_or_else(|error| memory.abort(error));
        Ok(Self {
            shared: Rc::new(Shared {
                memory: RefCell::new(memory),
                _lease: ProviderLease(root.clone()),
                root,
                linear_leased: Cell::new(false),
            }),
        })
    }
    /// Restore the exact rooted descriptor with one newly acquired physical
    /// provider. Header checks occur at startup, never before a node fetch.
    pub fn open(memory: M, root: Root) -> Result<Self> {
        if root.inner.provider_live.get() {
            return Err(Error::InvalidInput("Minima provider already live"));
        }
        let expected = (root.inner.authority.borrow().slots.len() as u64 + 1)
            .checked_mul(BLOCK_BYTES)
            .ok_or(Error::Capacity)?;
        if memory.len() != expected {
            return Err(Error::UnsupportedFormat);
        }
        let mut header = [0; HEADER_BYTES];
        memory.read(0, &mut header)?;
        if header[..8] != FORMAT || header[8..] != root.inner.domain.to_le_bytes() {
            return Err(Error::UnsupportedFormat);
        }
        NEXT_DOMAIN.fetch_max(
            root.inner.domain.checked_add(1).ok_or(Error::Overflow)?,
            Ordering::Relaxed,
        );
        root.inner.provider_live.set(true);
        Ok(Self {
            shared: Rc::new(Shared {
                memory: RefCell::new(memory),
                _lease: ProviderLease(root.clone()),
                root,
                linear_leased: Cell::new(false),
            }),
        })
    }
    pub fn root(&self) -> Root {
        self.shared.root.clone()
    }
    /// Supply this virtual contiguous Memory to Hylix instead of independently
    /// acquiring StableMemory. Its mapping lives in the same retained Root.
    pub fn hylix_memory(&self) -> HylixMemory<M> {
        assert!(
            !self.shared.linear_leased.replace(true),
            "Hylix virtual memory already leased"
        );
        HylixMemory {
            shared: self.shared.clone(),
        }
    }
    /// Inspect the sole physical provider synchronously, e.g. native counters.
    pub fn with_memory<T>(&self, visit: impl FnOnce(&M) -> T) -> T {
        visit(&self.shared.memory.borrow())
    }
    pub fn into_memory(self) -> Result<M> {
        let shared = Rc::try_unwrap(self.shared)
            .map_err(|_| Error::InvalidInput("live shared stable provider"))?;
        Ok(shared.memory.into_inner())
    }
}
impl<M: Memory> Shared<M> {
    fn clear(memory: &mut M, physical: u64) {
        // Reuse erases all previous collection bytes before admission, including
        // unused tails. Borrow a static node instead of allocating scratch.
        static ZERO: [u8; NODE_BYTES] = [0; NODE_BYTES];
        for node in 0..NODES_PER_BLOCK {
            memory
                .write(physical * BLOCK_BYTES + node * NODE_BYTES as u64, &ZERO)
                .unwrap_or_else(|error| memory.abort(error));
        }
    }

    fn claim_into(&self, directory: &mut PageDirectory, blocks: usize) -> Result<()> {
        let count = blocks - directory.len();
        let mut authority = self.root.inner.authority.borrow_mut();
        let mut memory = self.memory.borrow_mut();
        let Authority { slots, free, .. } = &mut *authority;
        Self::claim_pages(slots, free, &mut *memory, directory, count)
    }

    fn grow_linear(&self, pages: usize) -> Result<()> {
        let mut authority = self.root.inner.authority.borrow_mut();
        let count = pages.saturating_sub(authority.linear.len());
        if count == 0 {
            return Ok(());
        }
        let mut memory = self.memory.borrow_mut();
        let Authority {
            slots,
            free,
            linear,
            ..
        } = &mut *authority;
        Self::claim_pages(slots, free, &mut *memory, linear, count)
    }

    fn claim_pages(
        slots: &mut RetainedVec<Slot>,
        free_head: &mut u64,
        memory: &mut M,
        destination: &mut impl PageSink,
        count: usize,
    ) -> Result<()> {
        // Examine only the free-list prefix this request will consume. Check
        // every changing generation before any byte or ownership mutation.
        let mut free = *free_head;
        let mut reused = 0;
        while free != 0 && reused < count {
            let slot = slots[(free - 1) as usize];
            slot.generation.checked_add(1).ok_or(Error::Overflow)?;
            free = slot.next_free;
            reused += 1;
        }
        let fresh = count - reused;
        let end = u64::try_from(slots.len())
            .ok()
            .and_then(|len| len.checked_add(fresh as u64))
            .and_then(|len| len.checked_add(1))
            .and_then(|len| len.checked_mul(BLOCK_BYTES))
            .ok_or(Error::Capacity)?;
        // Reserve both retained destinations after arithmetic preflight and
        // before physical mutation. No retained buffer grows in the loop.
        destination.reserve_pages(count);
        slots.reserve(fresh);
        if fresh != 0 {
            memory
                .grow_to(end)
                .unwrap_or_else(|error| memory.abort(error));
        }
        for _ in 0..count {
            let page = if *free_head != 0 {
                let physical = *free_head;
                let slot = &mut slots[(physical - 1) as usize];
                // Preflight checked this exact prefix under the same exclusive
                // authority loan. Nothing can change a later free generation.
                let generation = slot.generation + 1;
                let next_free = slot.next_free;
                *slot = Slot {
                    generation,
                    next_free: LIVE,
                };
                *free_head = next_free;
                Self::clear(memory, physical);
                Page {
                    physical,
                    generation,
                }
            } else {
                let physical = slots.len() as u64 + 1;
                slots.push(Slot {
                    generation: 1,
                    next_free: LIVE,
                });
                Page {
                    physical,
                    generation: 1,
                }
            };
            destination.push_page(page);
        }
        Ok(())
    }

    fn claim(&self) -> Result<Page> {
        let mut authority = self.root.inner.authority.borrow_mut();
        let reused = authority.free != 0;
        let physical = if reused {
            authority.free
        } else {
            authority.slots.len() as u64 + 1
        };
        let generation = if reused {
            authority.slots[(physical - 1) as usize]
                .generation
                .checked_add(1)
                .ok_or(Error::Overflow)?
        } else {
            1
        };
        let mut memory = self.memory.borrow_mut();
        if !reused {
            let end = physical
                .checked_add(1)
                .and_then(|blocks| blocks.checked_mul(BLOCK_BYTES))
                .ok_or(Error::Capacity)?;
            memory
                .grow_to(end)
                .unwrap_or_else(|error| memory.abort(error));
            authority.slots.push(Slot {
                generation,
                next_free: LIVE,
            });
        } else {
            authority.free = authority.slots[(physical - 1) as usize].next_free;
            authority.slots[(physical - 1) as usize] = Slot {
                generation,
                next_free: LIVE,
            };
            Self::clear(&mut *memory, physical);
        }
        Ok(Page {
            physical,
            generation,
        })
    }
}
impl<M: Memory> Storage for Arena<M> {
    fn root(&self) -> Root {
        self.root()
    }
    fn same_root(&self, root: &Root) -> bool {
        self.shared.root.same(root)
    }
    fn allocate(&mut self, owner: CollectionId) -> Result<Block> {
        self.validate(owner)?;
        let page = self
            .shared
            .claim()
            .unwrap_or_else(|error| self.shared.memory.borrow().abort(error));
        Ok(Block {
            authority: BlockAuthority {
                root: self.root(),
                owner,
            },
            page,
        })
    }
    fn allocate_collection<'a>(
        &mut self,
        collection: &'a Collection,
    ) -> Result<CollectionAllocation<'a>> {
        collection.validate(self)?;
        // A genuine Collection borrow proves that its owner cannot retire.
        // claim still checks physical reuse generations under the sole Root.
        let page = self
            .shared
            .claim()
            .unwrap_or_else(|error| self.shared.memory.borrow().abort(error));
        Ok(CollectionAllocation { collection, page })
    }
    fn grow_collection(&mut self, collection: &mut Collection, blocks: usize) -> Result<()> {
        collection.validate(self)?;
        if blocks <= collection.blocks.len() {
            return Ok(());
        }
        self.shared
            .claim_into(&mut collection.blocks, blocks)
            .unwrap_or_else(|error| self.shared.memory.borrow().abort(error));
        Ok(())
    }
    fn validate(&self, owner: CollectionId) -> Result<()> {
        self.shared.root.validate(owner)
    }
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        self.shared.root.validate_block(block)?;
        block_range(at, out.len())?;
        self.shared.memory.borrow().read(block.offset() + at, out)
    }
    fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
        self.shared.root.validate_block(block)?;
        block_range(at, bytes.len())?;
        let mut memory = self.shared.memory.borrow_mut();
        memory
            .write(block.offset() + at, bytes)
            .unwrap_or_else(|error| memory.abort(error));
        Ok(())
    }
    fn read_collection(
        &self,
        block: CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        if !self.shared.root.same(&block.collection.authority.root) {
            return Err(Error::InvalidInput("foreign Minima storage"));
        }
        block_range(at, out.len())?;
        // The block base came from an admitted Page whose complete extent was
        // checked during claim. The local range check proves this sum fits.
        self.shared.memory.borrow().read(block.offset() + at, out)
    }
    fn write_collection(
        &mut self,
        block: CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> Result<()> {
        if !self.shared.root.same(&block.collection.authority.root) {
            return Err(Error::InvalidInput("foreign Minima storage"));
        }
        block_range(at, bytes.len())?;
        let mut memory = self.shared.memory.borrow_mut();
        memory
            .write(block.offset() + at, bytes)
            .unwrap_or_else(|error| memory.abort(error));
        Ok(())
    }
}
fn block_range(at: u64, len: usize) -> Result<()> {
    if at
        .checked_add(len as u64)
        .is_none_or(|end| end > BLOCK_BYTES)
    {
        Err(Error::Bounds)
    } else {
        Ok(())
    }
}

/// Virtual contiguous byte image for Hylix, backed by disjoint blocks from the
/// same physical authority. No changes to Hylix's allocator or caches are needed.
/// Mapping metadata is retained and never shares a collection payload block.
pub struct HylixMemory<M: Memory> {
    shared: Rc<Shared<M>>,
}
impl<M: Memory> Drop for HylixMemory<M> {
    fn drop(&mut self) {
        self.shared.linear_leased.set(false);
    }
}
// SAFETY: the single Shared<M> owns its Memory. The retained linear map assigns
// whole private physical blocks only to this image; Minima allocation never
// returns their live slots. RefCell excludes physical growth/write while read.
unsafe impl<M: Memory> Memory for HylixMemory<M> {
    fn abort(&self, error: Error) -> ! {
        self.shared.memory.borrow().abort(error)
    }
    fn len(&self) -> u64 {
        self.shared.root.inner.authority.borrow().linear.len() as u64 * BLOCK_BYTES
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        let pages = usize::try_from(bytes.div_ceil(BLOCK_BYTES)).map_err(|_| Error::Capacity)?;
        self.shared
            .grow_linear(pages)
            .unwrap_or_else(|error| self.abort(error));
        Ok(())
    }
    fn read(&self, mut at: u64, mut out: &mut [u8]) -> Result<()> {
        if at
            .checked_add(out.len() as u64)
            .is_none_or(|end| end > self.len())
        {
            return Err(Error::Bounds);
        }
        let authority = self.shared.root.inner.authority.borrow();
        let memory = self.shared.memory.borrow();
        while !out.is_empty() {
            let page = authority.linear[(at / BLOCK_BYTES) as usize];
            let offset = at % BLOCK_BYTES;
            let len = out.len().min((BLOCK_BYTES - offset) as usize);
            memory.read(page.physical * BLOCK_BYTES + offset, &mut out[..len])?;
            out = &mut out[len..];
            at += len as u64;
        }
        Ok(())
    }
    fn write(&mut self, mut at: u64, mut bytes: &[u8]) -> Result<()> {
        if at
            .checked_add(bytes.len() as u64)
            .is_none_or(|end| end > self.len())
        {
            return Err(Error::Bounds);
        }
        let authority = self.shared.root.inner.authority.borrow();
        let mut memory = self.shared.memory.borrow_mut();
        while !bytes.is_empty() {
            let page = authority.linear[(at / BLOCK_BYTES) as usize];
            let offset = at % BLOCK_BYTES;
            let len = bytes.len().min((BLOCK_BYTES - offset) as usize);
            memory
                .write(page.physical * BLOCK_BYTES + offset, &bytes[..len])
                .unwrap_or_else(|error| memory.abort(error));
            bytes = &bytes[len..];
            at += len as u64;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_platform::memory::VecMemory;

    #[test]
    fn linear_no_growth_never_borrows_the_physical_provider() {
        let arena = Arena::format(VecMemory::new()).unwrap();
        let mut linear = arena.hylix_memory();
        linear.grow_to(2 * BLOCK_BYTES).unwrap();
        let _provider = arena.shared.memory.borrow_mut();
        for bytes in [0, 1, BLOCK_BYTES, 2 * BLOCK_BYTES] {
            linear.grow_to(bytes).unwrap();
        }
        assert_eq!(linear.len(), 2 * BLOCK_BYTES);
    }

    #[test]
    fn no_growth_validates_root_without_dispatching_provider_growth() {
        struct Observed<'a> {
            arena: &'a mut Arena<VecMemory>,
            growths: usize,
        }
        impl Storage for Observed<'_> {
            fn root(&self) -> Root {
                self.arena.root()
            }
            fn same_root(&self, root: &Root) -> bool {
                self.arena.same_root(root)
            }
            fn allocate(&mut self, owner: CollectionId) -> Result<Block> {
                self.arena.allocate(owner)
            }
            fn grow_collection(
                &mut self,
                collection: &mut Collection,
                blocks: usize,
            ) -> Result<()> {
                self.growths += 1;
                self.arena.grow_collection(collection, blocks)
            }
            fn validate(&self, owner: CollectionId) -> Result<()> {
                self.arena.validate(owner)
            }
            fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
                self.arena.read(block, at, out)
            }
            fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
                self.arena.write(block, at, bytes)
            }
            fn read_collection(
                &self,
                block: CollectionBlockRef<'_>,
                at: u64,
                out: &mut [u8],
            ) -> Result<()> {
                self.arena.read_collection(block, at, out)
            }
            fn write_collection(
                &mut self,
                block: CollectionBlockRef<'_>,
                at: u64,
                bytes: &[u8],
            ) -> Result<()> {
                self.arena.write_collection(block, at, bytes)
            }
        }
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut collection = Collection::new(&mut arena).unwrap();
        let mut observed = Observed {
            arena: &mut arena,
            growths: 0,
        };
        collection.ensure_nodes(&mut observed, 0).unwrap();
        assert_eq!(observed.growths, 0);
        collection.ensure_nodes(&mut observed, 1).unwrap();
        assert_eq!(observed.growths, 1);
        for nodes in [0, 1, NODES_PER_BLOCK] {
            collection.ensure_nodes(&mut observed, nodes).unwrap();
        }
        assert_eq!(observed.growths, 1);
        collection
            .ensure_nodes(&mut observed, NODES_PER_BLOCK + 1)
            .unwrap();
        assert_eq!(observed.growths, 2);
        assert_eq!(collection.block_count(), 2);
        let mut foreign = Arena::format(VecMemory::new()).unwrap();
        let mut observed = Observed {
            arena: &mut foreign,
            growths: 0,
        };
        for nodes in [0, 1, 2 * NODES_PER_BLOCK] {
            assert_eq!(
                collection.ensure_nodes(&mut observed, nodes),
                Err(Error::InvalidInput("foreign Minima storage"))
            );
        }
        assert_eq!(observed.growths, 0);
        let mut empty = Collection::new(&mut arena).unwrap();
        assert_eq!(
            empty.ensure_nodes(&mut observed, 0),
            Err(Error::InvalidInput("foreign Minima storage"))
        );
        assert_eq!(observed.growths, 0);
    }

    #[test]
    fn borrowed_allocation_preserves_root_counts_and_returns_abandoned_pages() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let mut collection = Collection::new(&mut arena).unwrap();
        let other = Collection::new(&mut arena).unwrap();
        let references = Rc::strong_count(&root.inner);
        let allocation = arena.allocate_collection(&collection).unwrap();
        assert_eq!(Rc::strong_count(&root.inner), references);
        assert_eq!(root.allocated_blocks(), 1);
        drop(allocation);
        assert_eq!(root.allocated_blocks(), 0);
        let allocation = arena.allocate_collection(&collection).unwrap();
        assert!(matches!(
            allocation.into_page(&other),
            Err(Error::InvalidInput("foreign Minima allocation"))
        ));
        assert_eq!(root.allocated_blocks(), 0);
        collection
            .ensure_nodes(&mut arena, 37 * NODES_PER_BLOCK)
            .unwrap();
        assert_eq!(Rc::strong_count(&root.inner), references);
        assert_eq!(root.allocated_blocks(), 37);
        drop(collection);
        assert_eq!(root.allocated_blocks(), 0);
        assert_eq!(Rc::strong_count(&root.inner), references - 1);
    }

    #[test]
    fn dense_directory_keeps_one_root_reference_and_releases_every_owned_page() {
        assert_eq!(core::mem::size_of::<Page>(), 16);
        assert_eq!(core::mem::size_of::<BlockAuthority>(), 32);
        assert_eq!(core::mem::size_of::<BlockRef<'_>>(), 16);
        assert_eq!(core::mem::size_of::<CollectionBlockRef<'_>>(), 16);
        assert_eq!(core::mem::size_of::<Block>(), 48);
        assert_eq!(core::mem::size_of::<Collection>(), 320);
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let mut collection = Collection::new(&mut arena).unwrap();
        let references = Rc::strong_count(&root.inner);
        collection
            .ensure_nodes(&mut arena, 37 * NODES_PER_BLOCK)
            .unwrap();
        assert_eq!(root.allocated_blocks(), 37);
        assert_eq!(collection.blocks.rest.len(), 21);
        assert_eq!(collection.blocks.rest.capacity(), 21);
        assert_eq!(Rc::strong_count(&root.inner), references);
        let raw = arena.allocate(collection.identity()).unwrap();
        assert_eq!(Rc::strong_count(&root.inner), references + 1);
        let borrowed = raw.borrow();
        assert_eq!(borrowed.offset(), raw.offset());
        assert_eq!(borrowed.generation(), raw.generation());
        assert_eq!(Rc::strong_count(&root.inner), references + 1);
        drop(raw);
        collection
            .truncate_nodes(&mut arena, 13 * NODES_PER_BLOCK)
            .unwrap();
        assert_eq!(root.allocated_blocks(), 13);
        drop(collection);
        assert_eq!(root.allocated_blocks(), 0);
        assert_eq!(Rc::strong_count(&root.inner), references - 1);
    }

    #[test]
    fn collection_borrow_needs_no_authority_lookup_but_raw_block_still_does() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let mut collection = Collection::new(&mut arena).unwrap();
        collection.ensure_nodes(&mut arena, 17).unwrap();
        let raw = arena.allocate(collection.identity()).unwrap();
        let references = Rc::strong_count(&root.inner);

        // A held private metadata borrow detects even an attempted owner-table
        // lookup. Public code cannot take this guard or retire the Collection
        // behind its live borrow. Byte writes do not revoke page ownership.
        let metadata = root.inner.authority.borrow_mut();
        collection.validate(&arena).unwrap();
        collection
            .write_at(&mut arena, BLOCK_BYTES - 2, &[1, 2, 3, 4])
            .unwrap();
        let mut bytes = [0; 4];
        collection
            .read_at(&arena, BLOCK_BYTES - 2, &mut bytes)
            .unwrap();
        assert_eq!(bytes, [1, 2, 3, 4]);
        collection.read_at(&arena, 0, &mut []).unwrap();
        collection.write_at(&mut arena, 0, &[]).unwrap();
        assert_eq!(Rc::strong_count(&root.inner), references);

        let raw_lookup = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            arena.read(raw.borrow(), 0, &mut [0])
        }));
        assert!(raw_lookup.is_err());
        let external_id_lookup = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            arena.validate(collection.identity())
        }));
        assert!(external_id_lookup.is_err());
        drop(metadata);
        arena.read(raw.borrow(), 0, &mut [0]).unwrap();
        drop(raw);
        drop(collection);
        assert_eq!(root.allocated_blocks(), 0);
    }

    #[test]
    fn collection_capability_provider_rechecks_root_and_local_block_bounds() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut collection = Collection::new(&mut arena).unwrap();
        collection.ensure_nodes(&mut arena, 1).unwrap();
        // Test-only access to private fields exercises a genuine capability at
        // the provider boundary, including wrappers that supply a bad local at.
        let block = CollectionBlockRef {
            collection: &collection,
            offset: collection.blocks[0].physical * BLOCK_BYTES,
        };
        for at in [BLOCK_BYTES, u64::MAX] {
            assert_eq!(
                arena.read_collection(block, at, &mut [0]),
                Err(Error::Bounds)
            );
            assert_eq!(arena.write_collection(block, at, &[0]), Err(Error::Bounds));
        }
        arena.read_collection(block, BLOCK_BYTES, &mut []).unwrap();
        arena.write_collection(block, BLOCK_BYTES, &[]).unwrap();
        let mut foreign = Arena::format(VecMemory::new()).unwrap();
        assert_eq!(
            foreign.read_collection(block, 0, &mut [0]),
            Err(Error::InvalidInput("foreign Minima storage"))
        );
        assert_eq!(
            foreign.write_collection(block, 0, &[0]),
            Err(Error::InvalidInput("foreign Minima storage"))
        );
    }

    #[test]
    fn inline_directory_crosses_capacities_moves_and_reuses_only_released_pages() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let mut collection = Collection::new(&mut arena).unwrap();
        for blocks in [0, 1, 13, 16, 17, 20, 21, 32, 33, 37] {
            collection
                .ensure_nodes(&mut arena, blocks * NODES_PER_BLOCK)
                .unwrap();
            assert_eq!(collection.block_count(), blocks as usize);
            assert_eq!(
                collection.blocks.rest.len(),
                (blocks as usize).saturating_sub(INLINE_PAGES)
            );
            assert!(collection.blocks.get(blocks as usize).is_none());
        }
        let old: std::collections::BTreeMap<_, _> = (0..37)
            .map(|i| {
                let page = collection.blocks[i];
                (page.physical, page.generation)
            })
            .collect();
        for index in 0..37u64 {
            collection
                .write_at(&mut arena, index * BLOCK_BYTES + 19, &[index as u8 + 1])
                .unwrap();
        }
        let mut collection = std::boxed::Box::new(collection);
        let start = &*collection as *const Collection as usize;
        let end = start + core::mem::size_of::<Collection>();
        for index in 0..37 {
            let at = collection.blocks.get(index).unwrap() as *const Page as usize;
            assert_eq!((start..end).contains(&at), index < INLINE_PAGES);
        }
        for remaining in [33usize, 20, 17, 16, 13, 1, 0] {
            collection
                .truncate_nodes(&mut arena, remaining as u64 * NODES_PER_BLOCK)
                .unwrap();
            assert_eq!(root.allocated_blocks(), remaining as u64);
            assert_eq!(
                collection.blocks.rest.len(),
                remaining.saturating_sub(INLINE_PAGES)
            );
            assert!(
                collection.blocks.inline[remaining.min(INLINE_PAGES)..]
                    .iter()
                    .all(|p| p.physical == 0 && p.generation == 0)
            );
        }
        collection
            .ensure_nodes(&mut arena, 37 * NODES_PER_BLOCK)
            .unwrap();
        for index in 0..37 {
            let page = collection.blocks[index];
            assert_eq!(page.generation, old[&page.physical] + 1);
            let mut byte = [255];
            collection
                .read_at(&arena, index as u64 * BLOCK_BYTES + 19, &mut byte)
                .unwrap();
            assert_eq!(byte, [0]);
        }
        drop(collection);
        assert_eq!(root.allocated_blocks(), 0);
    }

    #[test]
    fn allocation_from_another_owner_is_released_without_directory_admission() {
        struct Misdirected<'a> {
            arena: &'a mut Arena<VecMemory>,
            other: CollectionId,
        }
        impl Storage for Misdirected<'_> {
            fn root(&self) -> Root {
                self.arena.root()
            }
            fn same_root(&self, root: &Root) -> bool {
                self.arena.same_root(root)
            }
            fn validate(&self, owner: CollectionId) -> Result<()> {
                self.arena.validate(owner)
            }
            fn allocate(&mut self, _: CollectionId) -> Result<Block> {
                self.arena.allocate(self.other)
            }
            fn read(&self, _: BlockRef<'_>, _: u64, _: &mut [u8]) -> Result<()> {
                panic!("no payload access")
            }
            fn write(&mut self, _: BlockRef<'_>, _: u64, _: &[u8]) -> Result<()> {
                panic!("no payload access")
            }
            fn read_collection(
                &self,
                _: CollectionBlockRef<'_>,
                _: u64,
                _: &mut [u8],
            ) -> Result<()> {
                panic!("no payload access")
            }
            fn write_collection(
                &mut self,
                _: CollectionBlockRef<'_>,
                _: u64,
                _: &[u8],
            ) -> Result<()> {
                panic!("no payload access")
            }
        }
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let mut collection = Collection::new(&mut arena).unwrap();
        let other = Collection::new(&mut arena).unwrap();
        assert_eq!(
            collection.ensure_nodes(
                &mut Misdirected {
                    arena: &mut arena,
                    other: other.identity()
                },
                1
            ),
            Err(Error::InvalidInput("foreign Minima allocation"))
        );
        assert_eq!(collection.block_count(), 0);
        assert_eq!(root.allocated_blocks(), 0);
        collection.ensure_nodes(&mut arena, 1).unwrap();
        assert_eq!(root.allocated_blocks(), 1);
        drop(collection);
        assert_eq!(root.allocated_blocks(), 0);
    }

    #[test]
    fn owner_validation_checks_the_complete_identity() {
        let arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let id = root.owner().unwrap();
        assert_eq!(root.validate(id), Ok(()));
        for owner in [id.owner + (1u64 << 32), u64::MAX] {
            assert_eq!(
                root.validate(CollectionId { owner, ..id }),
                Err(Error::InvalidInput("retired Minima owner"))
            );
            assert_eq!(
                root.validate(CollectionId {
                    domain: id.domain + 1,
                    owner,
                    ..id
                }),
                Err(Error::InvalidInput("foreign Minima owner"))
            );
        }
        root.retire_owner(id);
        assert_eq!(
            root.validate(id),
            Err(Error::InvalidInput("retired Minima owner"))
        );
    }

    #[test]
    fn exhausted_owner_generation_is_never_reused() {
        let arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let mut id = root.owner().unwrap();
        // Model the last two incarnations without iterating u64::MAX times.
        id.generation = u64::MAX - 1;
        root.inner.authority.borrow_mut().owners[id.owner as usize].generation = id.generation;
        root.retire_owner(id);
        let last = root.owner().unwrap();
        assert_eq!(last.owner, id.owner);
        assert_eq!(last.generation, u64::MAX);
        assert!(root.validate(id).is_err());
        root.retire_owner(last);
        let next = root.owner().unwrap();
        assert_ne!(next.owner, last.owner);
        assert!(root.validate(last).is_err());
        root.retire_owner(next);
    }

    #[test]
    fn exhausted_physical_generation_is_never_reused() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let owner = root.owner().unwrap();
        let mut block = arena.allocate(owner).unwrap();
        let physical = block.page.physical;
        block.page.generation = u64::MAX - 1;
        root.inner.authority.borrow_mut().slots[physical as usize - 1].generation =
            block.page.generation;
        drop(block);
        let last = arena.allocate(owner).unwrap();
        assert_eq!(last.page.physical, physical);
        assert_eq!(last.generation(), u64::MAX);
        drop(last);
        let next = arena.allocate(owner).unwrap();
        assert_ne!(next.page.physical, physical);
        drop(next);
        assert_eq!(root.allocated_blocks(), 0);
        root.retire_owner(owner);
    }

    #[test]
    fn bulk_acquisition_never_wraps_an_exhausted_physical_generation() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let mut collection = Collection::new(&mut arena).unwrap();
        collection.ensure_nodes(&mut arena, 1).unwrap();
        let physical = collection.blocks[0].physical;
        collection.blocks.inline[0].generation = u64::MAX - 1;
        root.inner.authority.borrow_mut().slots[physical as usize - 1].generation = u64::MAX - 1;
        collection.truncate_nodes(&mut arena, 0).unwrap();
        collection.ensure_nodes(&mut arena, 1).unwrap();
        assert_eq!(collection.blocks[0].physical, physical);
        assert_eq!(collection.blocks[0].generation, u64::MAX);
        collection.truncate_nodes(&mut arena, 0).unwrap();
        collection.ensure_nodes(&mut arena, 1).unwrap();
        assert_ne!(collection.blocks[0].physical, physical);
        assert_eq!(collection.blocks[0].generation, 1);
        drop(collection);
        assert_eq!(root.allocated_blocks(), 0);
    }

    #[test]
    fn linear_bulk_growth_preserves_reuse_generations_and_excludes_exhausted_slots() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        let owner = root.owner().unwrap();
        let mut exhausted = arena.allocate(owner).unwrap();
        exhausted.page.generation = u64::MAX;
        root.inner.authority.borrow_mut().slots[0].generation = u64::MAX;
        drop(exhausted); // physical 1 cannot enter the free list
        let mut last_reuse = arena.allocate(owner).unwrap();
        last_reuse.page.generation = u64::MAX - 1;
        root.inner.authority.borrow_mut().slots[1].generation = u64::MAX - 1;
        drop(last_reuse); // physical 2 has one valid reuse left
        let mut linear = arena.hylix_memory();
        linear.grow_to(2 * BLOCK_BYTES).unwrap();
        {
            let authority = root.inner.authority.borrow();
            assert_eq!(authority.linear[0].physical, 2);
            assert_eq!(authority.linear[0].generation, u64::MAX);
            assert_eq!(authority.linear[1].physical, 3);
            assert_eq!(authority.linear[1].generation, 1);
            assert_eq!(authority.slots[0].generation, u64::MAX);
            assert_ne!(authority.slots[0].next_free, LIVE);
        }
        let unrelated = arena.allocate(owner).unwrap();
        assert_eq!(unrelated.page.physical, 4);
        assert_eq!(root.allocated_blocks(), 3);
        drop(unrelated);
        root.retire_owner(owner);
    }
}
