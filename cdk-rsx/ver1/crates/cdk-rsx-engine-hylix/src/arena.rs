use crate::{Codec, Error, HylixValue, Result};
use cdk_rsx_platform::memory::Memory;
use core::cell::{Cell, RefCell};

/// A nonowning stable allocation identity. Copying or dropping it does not
/// transfer or end ownership. The compiled owner decides when to deallocate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Block {
    offset: u64,
    generation: u64,
}
impl Block {
    pub const NULL: Self = Self {
        offset: 0,
        generation: 0,
    };
    pub const fn is_null(self) -> bool {
        self.offset == 0
    }
    pub const fn offset(self) -> u64 {
        self.offset
    }
    pub const fn generation(self) -> u64 {
        self.generation
    }
}
impl Codec for Block {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("arena.rs");
    const SIZE: usize = 16;
    fn encode(&self, out: &mut [u8]) {
        self.offset.encode(&mut out[..8]);
        self.generation.encode(&mut out[8..]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(Error::Bounds);
        }
        let value = Self {
            offset: u64::decode(&bytes[..8])?,
            generation: u64::decode(&bytes[8..])?,
        };
        if (value.offset == 0) != (value.generation == 0) {
            return Err(Error::Corrupt("Hylix block identity"));
        }
        Ok(value)
    }
}
// SAFETY: a Block is a nonowning identity, never a persisted ownership edge.
unsafe impl HylixValue for Block {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}

/// Object-safe byte access lent by Store's Hylix frame. All offsets within a
/// block are checked against its logical length and live generation. Newly
/// allocated or newly exposed bytes have unspecified contents; initialize them
/// before publishing an owning record. Unused capacity is never eagerly zeroed.
pub trait Storage {
    /// One synchronous Store frame. Publication follows module-record finalization.
    fn frame_begin(&self, writable: bool) -> Result<()>;
    fn frame_finish(&mut self) -> Result<()>;
    fn frame_discard(&self);
    fn allocate(&mut self, len: u64) -> Result<Block>;
    fn deallocate(&mut self, block: Block) -> Result<()>;
    fn resize(&mut self, block: Block, len: u64) -> Result<Block>;
    fn len(&self, block: Block) -> Result<u64>;
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()>;
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()>;
    /// Transfer initialized encoded bytes, preserving memmove overlap semantics.
    /// Both complete live-generation ranges are checked before the first write.
    /// This does not decode values or add/remove owning edges. Callers publish
    /// the destination and stop interpreting the displaced source as an owner.
    /// The default uses the provider's checked read/write methods, preserving
    /// wrapper observation; arenas can avoid repeated header checks per chunk.
    fn copy_bytes(
        &mut self,
        source: Block,
        source_at: u64,
        target: Block,
        target_at: u64,
        len: u64,
    ) -> Result<()> {
        let source_len = self.len(source)?;
        let target_len = if source == target {
            source_len
        } else {
            self.len(target)?
        };
        if source_at
            .checked_add(len)
            .is_none_or(|end| end > source_len)
            || target_at
                .checked_add(len)
                .is_none_or(|end| end > target_len)
        {
            return Err(Error::Bounds);
        }
        let mut changed = false;
        crate::working_set::copy_chunks(
            source_at,
            target_at,
            len,
            source == target && target_at > source_at,
            |from, to, bytes| {
                if let Err(error) = self.read(source, from, bytes) {
                    if changed {
                        std::panic::panic_any(error);
                    }
                    return Err(error);
                }
                // A provider can fail after changing part of its first write.
                // Such failures must not return into a frame that could commit.
                if let Err(error) = self.write(target, to, bytes) {
                    std::panic::panic_any(error);
                }
                changed = true;
                Ok(())
            },
        )
    }
    /// Read initialized bytes and synchronously visit them exactly once after
    /// validation. The slice belongs to this call and cannot escape it.
    /// Providers may override this to lend their read workspace without copying.
    ///
    /// ```compile_fail
    /// use cdk_rsx_engine_hylix::{Block,Storage};
    /// fn escape(storage:&dyn Storage,block:Block)->Option<&[u8]> {
    ///     let mut saved=None;
    ///     storage.read_with(block,0,8,&mut |bytes| {saved=Some(bytes);Ok(())}).unwrap();
    ///     saved
    /// }
    /// ```
    fn read_with(
        &self,
        block: Block,
        at: u64,
        len: usize,
        visit: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let mut bytes = vec![0; len];
        self.read(block, at, &mut bytes)?;
        visit(&bytes)
    }
}

/// One stable offset space with reusable slabs and bounded working segments.
/// Protected descriptors are authoritative; headers and payloads use coherent bytes.
pub struct Arena<M: Memory> {
    working: crate::working_set::WorkingSet<M>,
    // Decoded caches are disposable, including after a query or unwind.
    allocator: RefCell<Option<Allocator>>,
    slab_cache: RefCell<[Option<(u64, Slab)>; DESCRIPTOR_CACHE_ENTRIES]>,
    dirty_slabs: Cell<u16>,
    // Only canonical admission or a successful live-header write installs an
    // entry. Every deallocate invalidates the exact token before any release.
    header_cache: RefCell<[Option<(Block, Header)>; HEADER_CACHE_ENTRIES]>,
}
const MAGIC: [u8; 8] = crate::HYLIX_FORMAT;
const ANCHOR_BYTES: u64 = 4096;
const HEADER_BYTES: u64 = 16;
const END_AT: u64 = 40;
const ROOT_AT: u64 = 88;
const SEGMENT_AT: usize = 104;
const BINS_AT: u64 = 112;
const BINS: usize = 53;
const FREE_BINS: usize = 64;
const FREES_AT: u64 = BINS_AT + BINS as u64 * 8;
const ANCHOR_USED: usize = FREES_AT as usize + FREE_BINS * 8;
const PAGE_BYTES: u64 = 65_536;
const LIVE: u64 = 1 << 63;
const LENGTH_MASK: u64 = (1 << 56) - 1;
const DESCRIPTOR_BYTES: u64 = 64;
// Direct mapping keeps decoded authority bounded without a heap allocation or
// list walk. Every descriptor has exactly one possible cache slot.
const DESCRIPTOR_CACHE_ENTRIES: usize = 16;
const HEADER_CACHE_ENTRIES: usize = 16;
const _: () = assert!(HEADER_CACHE_ENTRIES.is_power_of_two());
const _: () = assert!(
    DESCRIPTOR_CACHE_ENTRIES.is_power_of_two() && DESCRIPTOR_CACHE_ENTRIES <= u16::BITS as usize
);
// The high forty bits identify a permanently protected descriptor in 16-byte
// units. Low bits never wrap: an exhausted descriptor is permanently retired.
const COUNTER_BITS: u32 = 24;
const COUNTER_MAX: u32 = (1 << COUNTER_BITS) - 1;
const DESCRIPTOR_MAX: u64 = ((1u64 << (64 - COUNTER_BITS)) - 1) << 4;
#[derive(Clone, Copy)]
struct Header {
    generation: u64,
    len: u64,
    class: usize,
}
#[derive(Clone, Copy, Default)]
struct Slab {
    base: u64,
    span: u64,
    before: u64,
    after: u64,
    prev: u64,
    next: u64,
    first: u32,
    counter: u32,
    class: u8,
    live: u16,
    cursor: u16,
    free: u16,
}
impl Slab {
    fn decode(bytes: &[u8]) -> Self {
        let word = |at| u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
        let counters = word(48);
        let packed = word(56);
        Self {
            base: word(0),
            span: word(8),
            before: word(16),
            after: word(24),
            prev: word(32),
            next: word(40),
            first: counters as u32,
            counter: (counters >> 32) as u32,
            class: packed as u8,
            live: (packed >> 8) as u16,
            cursor: (packed >> 24) as u16,
            free: (packed >> 40) as u16,
        }
    }
    fn encode(self) -> [u8; DESCRIPTOR_BYTES as usize] {
        let mut bytes = [0; DESCRIPTOR_BYTES as usize];
        for (at, word) in [
            self.base,
            self.span,
            self.before,
            self.after,
            self.prev,
            self.next,
            self.first as u64 | (self.counter as u64) << 32,
            self.class as u64
                | (self.live as u64) << 8
                | (self.cursor as u64) << 24
                | (self.free as u64) << 40,
        ]
        .into_iter()
        .enumerate()
        {
            bytes[at * 8..at * 8 + 8].copy_from_slice(&word.to_le_bytes());
        }
        bytes
    }
    fn available(self) -> bool {
        self.counter < COUNTER_MAX && (self.free != 0 || (self.cursor as u64) < self.slots())
    }
    fn slots(self) -> u64 {
        self.span >> (u32::from(self.class) + 5)
    }
}
// The decoded cache is transient; saved descriptors still use their explicit
// positional encoder. These bounds execute on every supported target build.
const _: () = assert!(core::mem::size_of::<Slab>() == DESCRIPTOR_BYTES as usize);
const _: () =
    assert!(core::mem::size_of::<[Option<(u64, Slab)>; DESCRIPTOR_CACHE_ENTRIES]>() <= 1280);
const _: () = assert!(
    core::mem::size_of::<[Option<(u64, Slab)>; DESCRIPTOR_CACHE_ENTRIES]>()
        + core::mem::size_of::<[Option<(Block, Header)>; HEADER_CACHE_ENTRIES]>()
        <= 2048
);
struct Allocator {
    end: u64,
    tail: u64,
    descriptor_cursor: u64,
    descriptor_limit: u64,
    descriptor_free: u64,
    free_mask: u64,
    bins: [u64; BINS],
    frees: [u64; FREE_BINS],
    dirty_bins: u64,
    dirty_frees: u64,
    dirty_common: bool,
}
impl Allocator {
    fn decode(anchor: &[u8]) -> Self {
        let word = |at: usize| u64::from_le_bytes(anchor[at..at + 8].try_into().unwrap());
        Self {
            end: word(40),
            tail: word(48),
            descriptor_cursor: word(56),
            descriptor_limit: word(64),
            descriptor_free: word(72),
            free_mask: word(80),
            bins: core::array::from_fn(|class| word(BINS_AT as usize + class * 8)),
            frees: core::array::from_fn(|bin| word(FREES_AT as usize + bin * 8)),
            dirty_bins: 0,
            dirty_frees: 0,
            dirty_common: false,
        }
    }
}
impl<M: Memory> Arena<M> {
    pub fn format(memory: M, contract: [u8; 32]) -> Result<Self> {
        Self::format_with_config(memory, contract, crate::WorkingSetConfig::default())
    }
    pub fn format_with_config(
        memory: M,
        contract: [u8; 32],
        config: crate::WorkingSetConfig,
    ) -> Result<Self> {
        if memory.len() != 0 {
            return Err(Error::AlreadyExists);
        }
        let mut arena = Self {
            working: crate::working_set::WorkingSet::new(memory, config)?,
            allocator: RefCell::new(None),
            slab_cache: RefCell::new([None; DESCRIPTOR_CACHE_ENTRIES]),
            dirty_slabs: Cell::new(0),
            header_cache: RefCell::new([None; HEADER_CACHE_ENTRIES]),
        };
        arena.working.grow(PAGE_BYTES);
        let mut anchor = [0; ANCHOR_USED];
        anchor[..8].copy_from_slice(&MAGIC);
        anchor[8..40].copy_from_slice(&contract);
        // The first data slab starts after the anchor segment, for every
        // supported segment size. No payload ever aliases anchor metadata.
        let frontier = ANCHOR_BYTES.max(arena.working.segment_bytes() as u64);
        anchor[40..48].copy_from_slice(&frontier.to_le_bytes());
        anchor[SEGMENT_AT..SEGMENT_AT + 8]
            .copy_from_slice(&(arena.working.segment_bytes() as u64).to_le_bytes());
        arena.persist(0, &anchor);
        *arena.allocator.get_mut() = Some(Allocator::decode(&anchor));
        Ok(arena)
    }
    pub fn open(memory: M, contract: [u8; 32]) -> Result<Self> {
        Self::open_with_config(memory, contract, crate::WorkingSetConfig::default())
    }
    pub fn open_with_config(
        memory: M,
        contract: [u8; 32],
        config: crate::WorkingSetConfig,
    ) -> Result<Self> {
        if memory.len() < ANCHOR_BYTES || !memory.len().is_multiple_of(PAGE_BYTES) {
            return Err(Error::UnsupportedFormat);
        }
        let arena = Self {
            working: crate::working_set::WorkingSet::new(memory, config)?,
            allocator: RefCell::new(None),
            slab_cache: RefCell::new([None; DESCRIPTOR_CACHE_ENTRIES]),
            dirty_slabs: Cell::new(0),
            header_cache: RefCell::new([None; HEADER_CACHE_ENTRIES]),
        };
        let mut anchor = [0; ANCHOR_USED];
        arena.working.read(0, &mut anchor)?;
        if anchor[..8] != MAGIC || anchor[8..40] != contract {
            return Err(Error::UnsupportedFormat);
        }
        let end = u64::from_le_bytes(anchor[40..48].try_into().unwrap());
        let segment = arena.working.segment_bytes() as u64;
        if u64::from_le_bytes(anchor[SEGMENT_AT..SEGMENT_AT + 8].try_into().unwrap()) != segment {
            return Err(Error::UnsupportedFormat);
        }
        if end < ANCHOR_BYTES.max(segment)
            || end > arena.working.len()
            || !end.is_multiple_of(segment)
        {
            return Err(Error::Corrupt("Hylix arena end"));
        }
        let root = Block::decode(&anchor[ROOT_AT as usize..ROOT_AT as usize + Block::SIZE])?;
        if !root.is_null() {
            arena.header(root)?;
        }
        *arena.allocator.borrow_mut() = Some(Allocator::decode(&anchor));
        Ok(arena)
    }
    pub fn into_memory(self) -> M {
        self.working.into_memory()
    }
    pub fn root(&self) -> Result<Block> {
        let mut bytes = [0; Block::SIZE];
        self.working.read(ROOT_AT, &mut bytes)?;
        Block::decode(&bytes)
    }
    pub fn set_root(&mut self, root: Block) -> Result<()> {
        if !root.is_null() {
            self.header(root)?;
        }
        let mut bytes = [0; Block::SIZE];
        root.encode(&mut bytes);
        self.persist(ROOT_AT, &bytes);
        Ok(())
    }
    pub fn high_water(&self) -> Result<u64> {
        self.load_allocator()?;
        Ok(self.allocator.borrow().as_ref().unwrap().end)
    }
    pub fn capacity_bytes(&self) -> u64 {
        self.working.len()
    }
    pub fn working_set_stats(&self) -> crate::WorkingSetStats {
        self.working.stats()
    }
    pub fn reset_working_set_stats(&self) {
        self.working.reset_stats();
    }
    pub(crate) fn working_active(&self) -> bool {
        self.working.active()
    }
    pub(crate) fn segment_bytes(&self) -> usize {
        self.working.segment_bytes()
    }
    fn load_allocator(&self) -> Result<()> {
        if self.allocator.borrow().is_none() {
            let mut anchor = [0; ANCHOR_USED];
            self.working.read(0, &mut anchor)?;
            *self.allocator.borrow_mut() = Some(Allocator::decode(&anchor));
        }
        Ok(())
    }
    fn allocator_mutation(&self) -> Result<()> {
        if self.working.active() && !self.working.writable() {
            return Err(Error::InvalidInput("read-only Hylix working set"));
        }
        self.load_allocator()
    }
    fn publish_allocator(&mut self) {
        let Some(allocator) = self.allocator.get_mut().as_mut() else {
            return;
        };
        if allocator.dirty_common {
            let mut common = [0; 48];
            for (at, word) in [
                allocator.end,
                allocator.tail,
                allocator.descriptor_cursor,
                allocator.descriptor_limit,
                allocator.descriptor_free,
                allocator.free_mask,
            ]
            .into_iter()
            .enumerate()
            {
                common[at * 8..at * 8 + 8].copy_from_slice(&word.to_le_bytes());
            }
            if let Err(error) = self.working.write(END_AT, &common) {
                self.working.abort(error);
            }
            allocator.dirty_common = false;
        }
        for (dirty, heads, at) in [
            (
                &mut allocator.dirty_bins,
                allocator.bins.as_slice(),
                BINS_AT,
            ),
            (
                &mut allocator.dirty_frees,
                allocator.frees.as_slice(),
                FREES_AT,
            ),
        ] {
            while *dirty != 0 {
                let bin = dirty.trailing_zeros() as usize;
                if let Err(error) = self
                    .working
                    .write(at + bin as u64 * 8, &heads[bin].to_le_bytes())
                {
                    self.working.abort(error);
                }
                *dirty &= !(1 << bin);
            }
        }
    }
    fn persist(&mut self, at: u64, bytes: &[u8]) {
        if let Err(error) = self.working.write(at, bytes) {
            self.working.abort(error);
        }
    }
    fn grow(&mut self, end: u64) {
        if end > self.working.len() {
            let Some(rounded) = end
                .checked_add(PAGE_BYTES - 1)
                .map(|n| n / PAGE_BYTES * PAGE_BYTES)
            else {
                self.working.abort(Error::Capacity);
            };
            self.working.grow(rounded);
        }
    }
    fn must<T>(&self, result: Result<T>) -> T {
        result.unwrap_or_else(|error| self.working.abort(error))
    }
    fn descriptor(block: Block) -> u64 {
        (block.generation >> COUNTER_BITS) << 4
    }
    fn cache_slot(at: u64) -> usize {
        ((at / DESCRIPTOR_BYTES) as usize) & (DESCRIPTOR_CACHE_ENTRIES - 1)
    }
    fn slab(&self, at: u64) -> Result<Slab> {
        let slot = Self::cache_slot(at);
        if let Some((cached, slab)) = self.slab_cache.borrow()[slot] {
            if cached == at {
                return Ok(slab);
            }
        }
        if at < ANCHOR_BYTES.max(self.working.segment_bytes() as u64)
            || !at.is_multiple_of(DESCRIPTOR_BYTES)
            || at
                .checked_add(DESCRIPTOR_BYTES)
                .is_none_or(|end| end > self.working.len())
        {
            return Err(Error::Corrupt("Hylix slab descriptor"));
        }
        let mut bytes = [0; DESCRIPTOR_BYTES as usize];
        self.working.read(at, &mut bytes)?;
        let slab = Slab::decode(&bytes);
        // An immutable read cannot flush dirty metadata. A colliding miss
        // therefore reads through without replacing pending canonical state.
        if self.dirty_slabs.get() & (1 << slot) == 0 {
            self.slab_cache.borrow_mut()[slot] = Some((at, slab));
        }
        Ok(slab)
    }
    fn flush_slab(&mut self, slot: usize) {
        let bit = 1 << slot;
        if self.dirty_slabs.get() & bit != 0 {
            let (at, slab) = self.slab_cache.get_mut()[slot].unwrap();
            self.persist(at, &slab.encode());
            self.dirty_slabs.set(self.dirty_slabs.get() & !bit);
        }
    }
    fn publish_slabs(&mut self) {
        while self.dirty_slabs.get() != 0 {
            self.flush_slab(self.dirty_slabs.get().trailing_zeros() as usize);
        }
    }
    fn save_slab(&mut self, at: u64, slab: Slab) {
        let slot = Self::cache_slot(at);
        if !self.working.active() {
            // Raw mutation remains synchronous and leaves only clean cache.
            self.persist(at, &slab.encode());
            self.dirty_slabs.set(self.dirty_slabs.get() & !(1 << slot));
        } else {
            if !self.working.writable() {
                self.working
                    .abort(Error::InvalidInput("read-only Hylix working set"));
            }
            if self.slab_cache.get_mut()[slot].is_some_and(|(cached, _)| cached != at) {
                self.flush_slab(slot);
            }
            self.dirty_slabs.set(self.dirty_slabs.get() | (1 << slot));
        }
        self.slab_cache.get_mut()[slot] = Some((at, slab));
    }
    fn validate_slab(block: Block, slab: &Slab, segment: u64, length: u64) -> Result<u8> {
        // Both callers check the Block address before resolving its descriptor.
        let counter = (block.generation & COUNTER_MAX as u64) as u32;
        if slab.base == 0
            || slab.first == 0
            || slab.live == 0
            || slab.class as usize >= BINS
            || counter < slab.first
            || counter > slab.counter
            || slab.counter > COUNTER_MAX
        {
            return Err(Error::Corrupt("stale Hylix block"));
        }
        let order = u32::from(slab.class) + 5;
        let span = 1u64 << order;
        let base = block.offset - HEADER_BYTES;
        if slab.span != span.max(segment)
            || base < slab.base
            || (base - slab.base) & (span - 1) != 0
            || (base - slab.base) >> order >= slab.cursor as u64
            || slab
                .base
                .checked_add(slab.span)
                .is_none_or(|end| end > length)
        {
            return Err(Error::Corrupt("Hylix block capacity"));
        }
        Ok(slab.class)
    }
    fn admitted_slab(&self, block: Block) -> Result<Slab> {
        Self::address(block)?;
        let slab = self.slab(Self::descriptor(block))?;
        Self::validate_slab(
            block,
            &slab,
            self.working.segment_bytes() as u64,
            self.working.len(),
        )?;
        Ok(slab)
    }
    fn admitted_class(&self, block: Block) -> Result<u8> {
        Self::address(block)?;
        let at = Self::descriptor(block);
        // Provider access finishes before the cache loan. Only pure internal
        // validation runs under this loan; no payload visitor can retain it.
        let segment = self.working.segment_bytes() as u64;
        let length = self.working.len();
        {
            let cache = self.slab_cache.borrow();
            if let Some((cached, slab)) = cache[Self::cache_slot(at)].as_ref() {
                if *cached == at {
                    return Self::validate_slab(block, slab, segment, length);
                }
            }
        }
        let slab = self.slab(at)?;
        Self::validate_slab(block, &slab, segment, length)
    }
    // Descriptor pages are permanent islands. Starting a new island breaks
    // the physical extent chain: no coalesce can turn metadata into payload.
    fn take_descriptor(&mut self) -> (u64, Slab) {
        let free = self.allocator.get_mut().as_ref().unwrap().descriptor_free;
        if free != 0 {
            let slab = self.must(self.slab(free));
            let allocator = self.allocator.get_mut().as_mut().unwrap();
            allocator.descriptor_free = slab.next;
            allocator.dirty_common = true;
            return (
                free,
                Slab {
                    counter: slab.counter,
                    ..Slab::default()
                },
            );
        }
        let allocator = self.allocator.get_mut().as_ref().unwrap();
        if allocator.descriptor_cursor == allocator.descriptor_limit {
            let base = allocator.end;
            if base > DESCRIPTOR_MAX {
                self.working.abort(Error::Capacity);
            }
            let end = self.must(
                base.checked_add(self.working.segment_bytes() as u64)
                    .ok_or(Error::Capacity),
            );
            self.grow(end);
            let allocator = self.allocator.get_mut().as_mut().unwrap();
            allocator.end = end;
            allocator.tail = 0;
            allocator.descriptor_cursor = base;
            allocator.descriptor_limit = end;
        }
        let allocator = self.allocator.get_mut().as_mut().unwrap();
        let at = allocator.descriptor_cursor;
        if at > DESCRIPTOR_MAX {
            self.working.abort(Error::Capacity);
        }
        allocator.descriptor_cursor += DESCRIPTOR_BYTES;
        allocator.dirty_common = true;
        (at, Slab::default())
    }
    fn retire_descriptor(&mut self, at: u64, slab: Slab) {
        let mut inactive = Slab {
            counter: slab.counter,
            ..Slab::default()
        };
        if slab.counter < COUNTER_MAX {
            let allocator = self.allocator.get_mut().as_mut().unwrap();
            inactive.next = allocator.descriptor_free;
            allocator.descriptor_free = at;
            allocator.dirty_common = true;
        }
        self.save_slab(at, inactive);
    }
    fn remove_list(&mut self, mut slab: Slab, free: bool) -> Slab {
        if slab.prev != 0 {
            let mut prev = self.must(self.slab(slab.prev));
            prev.next = slab.next;
            self.save_slab(slab.prev, prev);
        } else {
            let allocator = self.allocator.get_mut().as_mut().unwrap();
            if free {
                let bin = Self::free_bin(slab.span);
                allocator.frees[bin] = slab.next;
                allocator.dirty_frees |= 1 << bin;
                if slab.next == 0 {
                    allocator.free_mask &= !(1 << bin);
                }
                allocator.dirty_common = true;
            } else {
                allocator.bins[slab.class as usize] = slab.next;
                allocator.dirty_bins |= 1 << slab.class;
            }
        }
        if slab.next != 0 {
            let mut next = self.must(self.slab(slab.next));
            next.prev = slab.prev;
            self.save_slab(slab.next, next);
        }
        slab.prev = 0;
        slab.next = 0;
        slab
    }
    fn insert_list(&mut self, at: u64, mut slab: Slab, free: bool) {
        let allocator = self.allocator.get_mut().as_mut().unwrap();
        slab.prev = 0;
        if free {
            let bin = Self::free_bin(slab.span);
            slab.next = allocator.frees[bin];
            allocator.frees[bin] = at;
            allocator.free_mask |= 1 << bin;
            allocator.dirty_frees |= 1 << bin;
            allocator.dirty_common = true;
        } else {
            slab.next = allocator.bins[slab.class as usize];
            allocator.bins[slab.class as usize] = at;
            allocator.dirty_bins |= 1 << slab.class;
        }
        if slab.next != 0 {
            let mut next = self.must(self.slab(slab.next));
            next.prev = at;
            self.save_slab(slab.next, next);
        }
        self.save_slab(at, slab);
    }
    fn free_bin(span: u64) -> usize {
        (63 - span.leading_zeros()) as usize
    }
    fn link_extent(&mut self, at: u64, slab: Slab) {
        if slab.before != 0 {
            let mut before = self.must(self.slab(slab.before));
            before.after = at;
            self.save_slab(slab.before, before);
        }
        if slab.after != 0 {
            let mut after = self.must(self.slab(slab.after));
            after.before = at;
            self.save_slab(slab.after, after);
        }
    }
    fn claim_slab(&mut self, class: usize, span: u64) -> (u64, Slab) {
        let needed = span.max(self.working.segment_bytes() as u64);
        let allocator = self.allocator.get_mut().as_ref().unwrap();
        let available = allocator.free_mask & (u64::MAX << Self::free_bin(needed));
        if available != 0 {
            let bin = available.trailing_zeros() as usize;
            let old_at = allocator.frees[bin];
            let old = self.must(self.slab(old_at));
            let (at, mut slab) = if old.counter == COUNTER_MAX {
                let (at, fresh) = self.take_descriptor();
                (
                    at,
                    Slab {
                        counter: fresh.counter,
                        ..old
                    },
                )
            } else {
                (old_at, old)
            };
            // Obtain split metadata before publishing any part of the split.
            let remainder = if old.span > needed {
                Some(self.take_descriptor())
            } else {
                None
            };
            slab = self.remove_list(slab, true);
            if at != old_at {
                self.link_extent(at, slab);
                let allocator = self.allocator.get_mut().as_mut().unwrap();
                if allocator.tail == old_at {
                    allocator.tail = at;
                    allocator.dirty_common = true;
                }
                self.retire_descriptor(old_at, old);
            }
            if let Some((rest_at, rest)) = remainder {
                let rest = Slab {
                    base: slab.base + needed,
                    span: slab.span - needed,
                    before: at,
                    after: slab.after,
                    counter: rest.counter,
                    ..Slab::default()
                };
                slab.span = needed;
                slab.after = rest_at;
                if rest.after != 0 {
                    let mut after = self.must(self.slab(rest.after));
                    after.before = rest_at;
                    self.save_slab(rest.after, after);
                }
                let allocator = self.allocator.get_mut().as_mut().unwrap();
                if allocator.tail == at {
                    allocator.tail = rest_at;
                    allocator.dirty_common = true;
                }
                self.insert_list(rest_at, rest, true);
            }
            slab.class = class as u8;
            slab.first = slab.counter + 1;
            slab.live = 0;
            slab.cursor = 0;
            slab.free = 0;
            (at, slab)
        } else {
            let (at, fresh) = self.take_descriptor();
            let allocator = self.allocator.get_mut().as_ref().unwrap();
            let base = allocator.end;
            let before = allocator.tail;
            let end = self.must(base.checked_add(needed).ok_or(Error::Capacity));
            self.grow(end);
            let slab = Slab {
                base,
                span: needed,
                before,
                class: class as u8,
                first: fresh.counter + 1,
                counter: fresh.counter,
                ..Slab::default()
            };
            self.link_extent(at, slab);
            let allocator = self.allocator.get_mut().as_mut().unwrap();
            allocator.end = end;
            allocator.tail = at;
            allocator.dirty_common = true;
            (at, slab)
        }
    }
    fn release_slab(&mut self, at: u64, mut slab: Slab) {
        // Invalidate the canonical descriptor before any former payload can be
        // admitted to another class. Old interior headers are never authority.
        slab.first = 0;
        slab.live = 0;
        slab.cursor = 0;
        slab.free = 0;
        self.save_slab(at, slab);
        if slab.before != 0 {
            let before = self.must(self.slab(slab.before));
            if before.first == 0 {
                self.remove_list(before, true);
                let old_at = slab.before;
                slab.base = before.base;
                slab.span = self.must(slab.span.checked_add(before.span).ok_or(Error::Capacity));
                slab.before = before.before;
                self.retire_descriptor(old_at, before);
            }
        }
        if slab.after != 0 {
            let after = self.must(self.slab(slab.after));
            if after.first == 0 {
                self.remove_list(after, true);
                let old_at = slab.after;
                slab.span = self.must(slab.span.checked_add(after.span).ok_or(Error::Capacity));
                slab.after = after.after;
                self.retire_descriptor(old_at, after);
            }
        }
        let allocator = self.allocator.get_mut().as_mut().unwrap();
        if slab.base + slab.span == allocator.end {
            allocator.end = slab.base;
            allocator.tail = slab.before;
            allocator.dirty_common = true;
            if slab.before != 0 {
                let mut before = self.must(self.slab(slab.before));
                before.after = 0;
                self.save_slab(slab.before, before);
            }
            self.retire_descriptor(at, slab);
        } else {
            self.link_extent(at, slab);
            self.insert_list(at, slab, true);
        }
    }
    fn layout(len: u64) -> Result<(usize, u64)> {
        if len > LENGTH_MASK {
            return Err(Error::Capacity);
        }
        let span = len
            .checked_add(HEADER_BYTES)
            .and_then(|n| n.max(32).checked_next_power_of_two())
            .ok_or(Error::Capacity)?;
        let class = span.trailing_zeros() as usize - 5;
        if class >= BINS {
            return Err(Error::Capacity);
        }
        Ok((class, span))
    }
    fn address(block: Block) -> Result<()> {
        if block.is_null()
            || block.generation == 0
            || block.offset < ANCHOR_BYTES + HEADER_BYTES
            || !(block.offset - HEADER_BYTES).is_multiple_of(32)
        {
            return Err(Error::Corrupt("Hylix block address"));
        }
        Ok(())
    }
    fn decode_header(&self, block: Block, admitted_class: u8, bytes: &[u8]) -> Result<Header> {
        // The caller checks the handle's address before reading these bytes.
        let generation = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let packed = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
        let class = ((packed >> 56) & 0x7f) as usize;
        let len = packed & LENGTH_MASK;
        if generation != block.generation || packed & LIVE == 0 || class >= BINS || len == 0 {
            return Err(Error::Corrupt("stale Hylix block"));
        }
        let capacity = (32u64 << class) - HEADER_BYTES;
        if class != admitted_class as usize
            || len > capacity
            || block
                .offset
                .checked_add(capacity)
                .is_none_or(|end| end > self.working.len())
        {
            return Err(Error::Corrupt("Hylix block capacity"));
        }
        Ok(Header {
            generation,
            len,
            class,
        })
    }
    fn header_cache_slot(block: Block) -> usize {
        // A token contains both its nonwrapping local counter and protected
        // descriptor identity. Fold descriptor groups and counter high bits so
        // fixed-size nodes and descriptors sixteen apart do not share one set.
        let descriptor = block.generation >> (COUNTER_BITS + 2);
        let mixed = block.generation ^ (block.generation >> 4) ^ descriptor ^ (descriptor >> 4);
        mixed as usize & (HEADER_CACHE_ENTRIES - 1)
    }
    fn cached_header(&self, block: Block) -> Option<Header> {
        let cache = self.header_cache.borrow();
        if let Some((cached, header)) = cache[Self::header_cache_slot(block)].as_ref() {
            if *cached == block {
                return Some(*header);
            }
        }
        None
    }
    fn cache_header(&self, block: Block, header: Header) {
        self.header_cache.borrow_mut()[Self::header_cache_slot(block)] = Some((block, header));
    }
    fn invalidate_header(&mut self, block: Block) {
        let entry = &mut self.header_cache.get_mut()[Self::header_cache_slot(block)];
        if entry.as_ref().is_some_and(|(cached, _)| *cached == block) {
            *entry = None;
        }
    }
    fn admitted_header(&self, block: Block, class: u8) -> Result<Header> {
        let mut bytes = [0; 16];
        self.working.read(block.offset - HEADER_BYTES, &mut bytes)?;
        self.decode_header(block, class, &bytes)
    }
    fn allocation(&self, block: Block) -> Result<(Header, Slab)> {
        let slab = self.admitted_slab(block)?;
        Ok((self.admitted_header(block, slab.class)?, slab))
    }
    fn header(&self, block: Block) -> Result<Header> {
        if let Some(header) = self.cached_header(block) {
            return Ok(header);
        }
        let class = self.admitted_class(block)?;
        let header = self.admitted_header(block, class)?;
        self.cache_header(block, header);
        Ok(header)
    }
    fn save_header(&mut self, block: Block, header: Header) {
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(&header.generation.to_le_bytes());
        bytes[8..]
            .copy_from_slice(&(LIVE | (header.class as u64) << 56 | header.len).to_le_bytes());
        self.persist(block.offset - HEADER_BYTES, &bytes);
        // Only Arena mutates live headers. Publish the known value after its
        // coherent write; a failed write traps before this cache can change.
        self.header_cache.get_mut()[Self::header_cache_slot(block)] = Some((block, header));
    }
    pub(crate) fn checked_address(&self, block: Block, at: u64, len: usize) -> Result<u64> {
        if block.is_null() && at == 0 && len == 0 {
            return Ok(0);
        }
        let header = self.header(block)?;
        Self::payload_address(block, header, at, len)
    }
    fn payload_address(block: Block, header: Header, at: u64, len: usize) -> Result<u64> {
        if at
            .checked_add(len as u64)
            .is_none_or(|end| end > header.len)
        {
            return Err(Error::Bounds);
        }
        block.offset.checked_add(at).ok_or(Error::Bounds)
    }
    pub(crate) fn visit_plain<R>(
        &self,
        block: Block,
        len: usize,
        f: impl FnOnce(&[u8]) -> Result<R>,
    ) -> Result<R> {
        let offset = self.checked_address(block, 0, len)?;
        self.working.visit(offset, len, f)
    }
    pub(crate) fn edit_plain<R>(
        &mut self,
        block: Block,
        len: usize,
        f: impl FnOnce(&mut [u8]) -> Result<R>,
    ) -> Result<R> {
        let offset = self.checked_address(block, 0, len)?;
        self.working.edit(offset, len, f)
    }
}
impl<M: Memory> Storage for Arena<M> {
    fn frame_begin(&self, writable: bool) -> Result<()> {
        self.working.begin(writable)
    }
    fn frame_finish(&mut self) -> Result<()> {
        if !self.working.active() || !self.working.writable() {
            return Err(Error::InvalidInput("no writable working set"));
        }
        self.publish_slabs();
        self.publish_allocator();
        self.working.finish()
    }
    fn frame_discard(&self) {
        self.working.discard();
        *self.allocator.borrow_mut() = None;
        self.slab_cache.borrow_mut().fill(None);
        self.dirty_slabs.set(0);
        self.header_cache.borrow_mut().fill(None);
    }
    fn allocate(&mut self, len: u64) -> Result<Block> {
        if len == 0 {
            return Ok(Block::NULL);
        }
        let (class, span) = Self::layout(len)?;
        self.allocator_mutation()?;
        let head = self.allocator.get_mut().as_ref().unwrap().bins[class];
        let (at, mut slab, listed) = if head == 0 {
            let (at, slab) = self.claim_slab(class, span);
            (at, slab, false)
        } else {
            let slab = self.slab(head)?;
            if slab.first == 0 || slab.class as usize != class || !slab.available() {
                return Err(Error::Corrupt("Hylix partial slab"));
            }
            (head, slab, true)
        };
        let index = if slab.free != 0 {
            let index = slab.free - 1;
            let mut bytes = [0; 8];
            self.must(
                self.working
                    .read(slab.base + index as u64 * span, &mut bytes),
            );
            let free = u64::from_le_bytes(bytes);
            if free > slab.slots() {
                self.working.abort(Error::Corrupt("Hylix free slot"));
            }
            slab.free = free as u16;
            index
        } else {
            let index = slab.cursor;
            slab.cursor += 1;
            index
        };
        slab.counter += 1;
        slab.live += 1;
        let block = Block {
            offset: slab.base + index as u64 * span + HEADER_BYTES,
            generation: (at >> 4) << COUNTER_BITS | slab.counter as u64,
        };
        if listed && !slab.available() {
            slab = self.remove_list(slab, false);
        }
        self.save_header(
            block,
            Header {
                generation: block.generation,
                len,
                class,
            },
        );
        if !listed && slab.available() {
            self.insert_list(at, slab, false);
        } else {
            self.save_slab(at, slab);
        }
        if !self.working.active() {
            self.publish_allocator();
        }
        Ok(block)
    }
    fn deallocate(&mut self, block: Block) -> Result<()> {
        if block.is_null() {
            return Ok(());
        }
        let (_, mut slab) = self.allocation(block)?;
        self.allocator_mutation()?;
        // Every retired token loses its only possible cached entry before any
        // header, slab or extent can be released or reused by another owner.
        self.invalidate_header(block);
        let at = Self::descriptor(block);
        let listed = slab.available();
        slab.live -= 1;
        if slab.live == 0 {
            if listed {
                slab = self.remove_list(slab, false);
            }
            self.release_slab(at, slab);
        } else {
            let base = block.offset - HEADER_BYTES;
            let mut free = [0; 16];
            free[..8].copy_from_slice(&(slab.free as u64).to_le_bytes());
            self.persist(base, &free);
            slab.free = (((base - slab.base) >> (u32::from(slab.class) + 5)) + 1) as u16;
            if !listed && slab.available() {
                self.insert_list(at, slab, false);
            } else {
                self.save_slab(at, slab);
            }
        }
        if !self.working.active() {
            self.publish_allocator();
        }
        Ok(())
    }
    fn resize(&mut self, block: Block, len: u64) -> Result<Block> {
        if block.is_null() {
            return self.allocate(len);
        }
        let mut header = self.header(block)?;
        if len == 0 {
            self.deallocate(block)?;
            return Ok(Block::NULL);
        }
        Self::layout(len)?;
        if len <= (32u64 << header.class) - HEADER_BYTES {
            header.len = len;
            self.save_header(block, header);
            return Ok(block);
        }
        let target = self.allocate(len)?;
        let mut scratch = [0; 4096];
        let mut at = 0;
        while at < header.len {
            let count = (header.len - at).min(scratch.len() as u64) as usize;
            if let Err(error) = self.working.read(block.offset + at, &mut scratch[..count]) {
                self.working.abort(error);
            }
            self.persist(target.offset + at, &scratch[..count]);
            at += count as u64;
        }
        if let Err(error) = self.deallocate(block) {
            self.working.abort(error);
        }
        Ok(target)
    }
    fn len(&self, block: Block) -> Result<u64> {
        if block.is_null() {
            Ok(0)
        } else {
            Ok(self.header(block)?.len)
        }
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()> {
        let offset = self.checked_address(block, at, out.len())?;
        self.working.read(offset, out)
    }
    fn copy_bytes(
        &mut self,
        source: Block,
        source_at: u64,
        target: Block,
        target_at: u64,
        len: u64,
    ) -> Result<()> {
        let len = usize::try_from(len).map_err(|_| Error::Bounds)?;
        // Do not authorize any target mutation until both entire ranges have
        // passed their actual generation and logical-length checks.
        let (from, to) = if source == target && !source.is_null() {
            let header = self.header(source)?;
            (
                Self::payload_address(source, header, source_at, len)?,
                Self::payload_address(target, header, target_at, len)?,
            )
        } else {
            (
                self.checked_address(source, source_at, len)?,
                self.checked_address(target, target_at, len)?,
            )
        };
        self.working.copy(from, to, len)
    }
    fn read_with(
        &self,
        block: Block,
        at: u64,
        len: usize,
        visit: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        if let Some(header) = self.cached_header(block) {
            let offset = Self::payload_address(block, header, at, len)?;
            return self.working.visit(offset, len, visit);
        }
        if self.working.active() && !block.is_null() {
            let class = self.admitted_class(block)?;
            let header_at = block.offset - HEADER_BYTES;
            let segment = self.working.segment_bytes() as u64;
            let remaining = segment - (header_at & (segment - 1));
            if let Some(span) = at
                .checked_add(len as u64)
                .and_then(|n| n.checked_add(HEADER_BYTES))
                .filter(|n| *n <= remaining)
            {
                // One initialized segment loan validates the live allocation
                // and lends its payload without a second cache lookup/pin.
                return self.working.visit(header_at, span as usize, |bytes| {
                    let header = self.decode_header(block, class, bytes)?;
                    self.cache_header(block, header);
                    let offset = Self::payload_address(block, header, at, len)?;
                    visit(&bytes[(offset - header_at) as usize..])
                });
            }
            // Crossing ranges retain the same protected admission instead of
            // re-entering checked_address and repeating descriptor validation.
            let header = self.admitted_header(block, class)?;
            self.cache_header(block, header);
            let offset = Self::payload_address(block, header, at, len)?;
            return self.working.visit(offset, len, visit);
        }
        let offset = self.checked_address(block, at, len)?;
        self.working.visit(offset, len, visit)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        let offset = self.checked_address(block, at, bytes.len())?;
        self.persist(offset, bytes);
        Ok(())
    }
}

#[cfg(test)]
mod allocator_tests {
    use super::*;
    use cdk_rsx_platform::memory::VecMemory;

    #[derive(Clone, Default)]
    struct CountedDescriptors {
        memory: VecMemory,
        reads: std::rc::Rc<core::cell::Cell<usize>>,
        headers: std::rc::Rc<core::cell::Cell<usize>>,
        writes: std::rc::Rc<core::cell::Cell<usize>>,
    }
    // SAFETY: each provider owns its image, and clones copy bytes independently.
    // The shared counter cannot inspect or change the image outside Memory.
    unsafe impl Memory for CountedDescriptors {
        fn len(&self) -> u64 {
            self.memory.len()
        }
        fn grow_to(&mut self, len: u64) -> cdk_rsx_platform::memory::MemoryResult<()> {
            self.memory.grow_to(len)
        }
        fn read(&self, at: u64, out: &mut [u8]) -> cdk_rsx_platform::memory::MemoryResult<()> {
            // These tests use unscoped len() calls: object headers are 16-byte
            // reads and protected descriptor fills are exactly 64 bytes.
            if out.len() == DESCRIPTOR_BYTES as usize {
                self.reads.set(self.reads.get() + 1);
            }
            if out.len() == HEADER_BYTES as usize {
                self.headers.set(self.headers.get() + 1);
            }
            self.memory.read(at, out)
        }
        fn write(&mut self, at: u64, bytes: &[u8]) -> cdk_rsx_platform::memory::MemoryResult<()> {
            self.writes.set(self.writes.get() + 1);
            self.memory.write(at, bytes)
        }
    }

    #[test]
    fn bounded_descriptor_cache_hits_and_collisions_preserve_exact_keys_and_reassignment() {
        let memory = CountedDescriptors::default();
        let reads = memory.reads.clone();
        let mut arena = Arena::format(memory, [61; 32]).unwrap();
        let rows: Vec<_> = (0..=DESCRIPTOR_CACHE_ENTRIES)
            .map(|_| arena.allocate(3_000).unwrap())
            .collect();
        arena.write(rows[0], 0, &[47; 8]).unwrap();
        arena.frame_discard();
        let before = reads.get();
        for row in &rows[..DESCRIPTOR_CACHE_ENTRIES] {
            assert_eq!(arena.admitted_class(*row).unwrap(), 7);
        }
        assert_eq!(reads.get() - before, DESCRIPTOR_CACHE_ENTRIES);
        for row in rows[..DESCRIPTOR_CACHE_ENTRIES].iter().rev() {
            assert_eq!(arena.admitted_class(*row).unwrap(), 7);
        }
        assert_eq!(
            reads.get() - before,
            DESCRIPTOR_CACHE_ENTRIES,
            "different resident descriptors avoid repeated byte reads and decoding"
        );
        assert!(arena.slab_cache.borrow().iter().all(Option::is_some));
        let first_at = Arena::<CountedDescriptors>::descriptor(rows[0]);
        let last = rows[DESCRIPTOR_CACHE_ENTRIES];
        let last_at = Arena::<CountedDescriptors>::descriptor(last);
        assert_eq!(
            Arena::<CountedDescriptors>::cache_slot(first_at),
            Arena::<CountedDescriptors>::cache_slot(last_at)
        );
        for (n, row) in [last, rows[0], last].into_iter().enumerate() {
            assert_eq!(arena.admitted_class(row).unwrap(), 7);
            assert_eq!(
                reads.get() - before,
                DESCRIPTOR_CACHE_ENTRIES + n + 1,
                "a collision refills instead of accepting another descriptor's authority"
            );
        }
        arena.deallocate(last).unwrap();
        assert!(arena.len(last).is_err());
        let replacement = arena.allocate(3_000).unwrap();
        assert_eq!(replacement.offset, last.offset);
        assert_ne!(replacement.generation, last.generation);
        assert!(arena.len(last).is_err());
        assert_eq!(arena.len(rows[0]).unwrap(), 3_000);
        arena.frame_begin(false).unwrap();
        arena
            .read_with(rows[0], 0, 8, &mut |outer| {
                assert_eq!(outer, &[47; 8]);
                arena.read_with(replacement, 0, 0, &mut |inner| {
                    assert!(inner.is_empty());
                    Ok(())
                })?;
                assert_eq!(outer, &[47; 8]);
                Ok(())
            })
            .unwrap();
        arena.frame_discard();
        assert!(arena.slab_cache.borrow().iter().all(Option::is_none));
        let arena = Arena::open(arena.into_memory(), [61; 32]).unwrap();
        assert!(arena.len(last).is_err());
        assert_eq!(arena.len(replacement).unwrap(), 3_000);
    }

    fn buffered_descriptor<M: Memory>(arena: &Arena<M>, at: u64) -> Slab {
        let mut bytes = [0; DESCRIPTOR_BYTES as usize];
        arena.working.read(at, &mut bytes).unwrap();
        Slab::decode(&bytes)
    }

    #[test]
    fn dirty_descriptor_survives_immutable_collision_and_flushes_before_mutable_replacement() {
        let mut arena = Arena::format(VecMemory::new(), [61; 32]).unwrap();
        let first = arena.allocate(8).unwrap();
        let large: Vec<_> = (0..DESCRIPTOR_CACHE_ENTRIES)
            .map(|_| arena.allocate(3_000).unwrap())
            .collect();
        let collision = *large.last().unwrap();
        let first_at = Arena::<VecMemory>::descriptor(first);
        let collision_at = Arena::<VecMemory>::descriptor(collision);
        let slot = Arena::<VecMemory>::cache_slot(first_at);
        assert_eq!(slot, Arena::<VecMemory>::cache_slot(collision_at));
        let before = buffered_descriptor(&arena, first_at).counter;
        arena.frame_begin(true).unwrap();
        let added: Vec<_> = (0..32).map(|_| arena.allocate(8).unwrap()).collect();
        assert!(
            added
                .iter()
                .all(|block| Arena::<VecMemory>::descriptor(*block) == first_at)
        );
        assert_eq!(
            arena.slab(first_at).unwrap().counter,
            before + added.len() as u32
        );
        assert_eq!(
            buffered_descriptor(&arena, first_at).counter,
            before,
            "repeated metadata changes remain decoded until eviction or finish"
        );
        assert_eq!(arena.admitted_class(collision).unwrap(), 7);
        assert_eq!(arena.slab_cache.borrow()[slot].unwrap().0, first_at);
        assert_ne!(
            arena.dirty_slabs.get() & (1 << slot),
            0,
            "an immutable miss must not replace pending canonical metadata"
        );
        for block in &added {
            assert_eq!(arena.len(*block).unwrap(), 8);
        }
        arena.deallocate(collision).unwrap();
        assert_eq!(
            buffered_descriptor(&arena, first_at).counter,
            before + added.len() as u32,
            "mutable replacement first publishes the dirty colliding descriptor"
        );
        assert_eq!(arena.slab_cache.borrow()[slot].unwrap().0, collision_at);
        assert!(arena.len(collision).is_err());
        for block in &added {
            assert_eq!(arena.len(*block).unwrap(), 8);
        }
        arena.frame_finish().unwrap();
        assert_eq!(
            arena.dirty_slabs.get(),
            0,
            "only clean decoded metadata survives commit"
        );
        let arena = Arena::open(arena.into_memory(), [61; 32]).unwrap();
        assert_eq!(arena.len(first).unwrap(), 8);
        for block in &added {
            assert_eq!(arena.len(*block).unwrap(), 8);
        }
        assert!(arena.len(collision).is_err());
    }

    #[test]
    fn read_only_descriptor_save_aborts_before_changing_cached_metadata() {
        let mut arena = Arena::format(VecMemory::new(), [61; 32]).unwrap();
        let block = arena.allocate(8).unwrap();
        let snapshot = arena.into_memory();
        let mut arena = Arena::open(snapshot.clone(), [61; 32]).unwrap();
        let at = Arena::<VecMemory>::descriptor(block);
        let original = arena.slab(at).unwrap();
        arena.frame_begin(false).unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            arena.save_slab(
                at,
                Slab {
                    live: 0,
                    ..original
                },
            );
        }));
        assert!(result.is_err());
        assert_eq!(arena.dirty_slabs.get(), 0);
        assert_eq!(
            arena.slab_cache.borrow()[Arena::<VecMemory>::cache_slot(at)]
                .unwrap()
                .1
                .encode(),
            original.encode(),
            "read-only rejection precedes the RAM metadata mutation"
        );
        // Inspect only the rejection boundary, then dispose the failed image.
        drop(arena);
        let arena = Arena::open(snapshot, [61; 32]).unwrap();
        assert_eq!(arena.len(block).unwrap(), 8);
    }

    #[derive(Clone, Default)]
    struct PartialDescriptorWrite {
        memory: VecMemory,
        fail: std::rc::Rc<Cell<bool>>,
        writes: std::rc::Rc<Cell<usize>>,
    }
    // SAFETY: images are exclusively owned and independently cloned. Shared
    // controls can fail a write but cannot mutate image bytes outside Memory.
    unsafe impl Memory for PartialDescriptorWrite {
        fn len(&self) -> u64 {
            self.memory.len()
        }
        fn grow_to(&mut self, len: u64) -> cdk_rsx_platform::memory::MemoryResult<()> {
            self.memory.grow_to(len)
        }
        fn read(&self, at: u64, out: &mut [u8]) -> cdk_rsx_platform::memory::MemoryResult<()> {
            self.memory.read(at, out)
        }
        fn write(&mut self, at: u64, bytes: &[u8]) -> cdk_rsx_platform::memory::MemoryResult<()> {
            self.writes.set(self.writes.get() + 1);
            if self.fail.replace(false) {
                self.memory.write(at, &bytes[..bytes.len().min(56)])?;
                return Err(Error::Capacity);
            }
            self.memory.write(at, bytes)
        }
    }

    #[test]
    fn partial_descriptor_finish_failure_aborts_and_host_restores_complete_snapshot() {
        let memory = PartialDescriptorWrite::default();
        let fail = memory.fail.clone();
        let writes = memory.writes.clone();
        let mut arena = Arena::format(memory, [61; 32]).unwrap();
        let first = arena.allocate(8).unwrap();
        arena.write(first, 0, &[53; 8]).unwrap();
        let snapshot = arena.into_memory();
        let mut arena = Arena::open(snapshot.clone(), [61; 32]).unwrap();
        let before = writes.get();
        arena.frame_begin(true).unwrap();
        let pending = arena.allocate(8).unwrap();
        assert_eq!(writes.get(), before);
        assert_ne!(arena.dirty_slabs.get(), 0);
        fail.set(true);
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| arena.frame_finish()));
        assert!(
            result.is_err(),
            "a partial metadata flush must not return into a committable frame"
        );
        assert_eq!(writes.get(), before + 1);
        drop(arena);
        fail.set(false);
        let arena = Arena::open(snapshot, [61; 32]).unwrap();
        assert_eq!(arena.len(first).unwrap(), 8);
        assert!(arena.len(pending).is_err());
        let mut bytes = [0; 8];
        arena.read(first, 0, &mut bytes).unwrap();
        assert_eq!(bytes, [53; 8]);
    }

    #[test]
    fn discard_and_drop_never_flush_pending_decoded_descriptors() {
        let memory = CountedDescriptors::default();
        let writes = memory.writes.clone();
        let mut arena = Arena::format(memory, [61; 32]).unwrap();
        let committed = arena.allocate(8).unwrap();
        let snapshot = arena.into_memory();
        for discard in [false, true] {
            let mut arena = Arena::open(snapshot.clone(), [61; 32]).unwrap();
            let before = writes.get();
            arena.frame_begin(true).unwrap();
            let pending = arena.allocate(8).unwrap();
            assert_ne!(arena.dirty_slabs.get(), 0);
            if discard {
                arena.frame_discard();
                assert_eq!(arena.dirty_slabs.get(), 0);
                assert!(arena.slab_cache.borrow().iter().all(Option::is_none));
                assert!(arena.len(pending).is_err());
                assert_eq!(arena.len(committed).unwrap(), 8);
            }
            drop(arena);
            assert_eq!(
                writes.get(),
                before,
                "teardown cannot publish abandoned metadata or payload"
            );
        }
        let arena = Arena::open(snapshot, [61; 32]).unwrap();
        assert_eq!(arena.len(committed).unwrap(), 8);
    }

    #[test]
    fn scalar_admission_releases_cache_loan_before_colliding_nested_visitors() {
        let mut arena = Arena::format(VecMemory::new(), [61; 32]).unwrap();
        let first = arena.allocate(8).unwrap();
        arena.write(first, 0, &[59; 8]).unwrap();
        let rows: Vec<_> = (0..DESCRIPTOR_CACHE_ENTRIES)
            .map(|_| arena.allocate(3_000).unwrap())
            .collect();
        let collision = *rows.last().unwrap();
        arena.write(collision, 0, &[61]).unwrap();
        let first_at = Arena::<VecMemory>::descriptor(first);
        let slot = Arena::<VecMemory>::cache_slot(first_at);
        assert_eq!(
            slot,
            Arena::<VecMemory>::cache_slot(Arena::<VecMemory>::descriptor(collision))
        );
        let snapshot = arena.into_memory();
        for writable in [false, true] {
            let mut arena = Arena::open(snapshot.clone(), [61; 32]).unwrap();
            arena.frame_begin(writable).unwrap();
            let added = if writable {
                Some(arena.allocate(8).unwrap())
            } else {
                None
            };
            assert_eq!(arena.admitted_class(first).unwrap(), 0);
            arena
                .read_with(first, 0, 8, &mut |outer| {
                    assert_eq!(outer, &[59; 8]);
                    assert!(
                        arena.slab_cache.try_borrow_mut().is_ok(),
                        "the application visitor cannot inherit the admission cache loan"
                    );
                    arena.read_with(collision, 0, 1, &mut |inner| {
                        assert_eq!(inner, &[61]);
                        assert!(arena.slab_cache.try_borrow_mut().is_ok());
                        Ok(())
                    })?;
                    assert_eq!(outer, &[59; 8]);
                    Ok(())
                })
                .unwrap();
            if let Some(added) = added {
                assert_eq!(
                    arena.slab_cache.borrow()[slot].unwrap().0,
                    first_at,
                    "the colliding immutable visitor preserves pending descriptor state"
                );
                assert_eq!(arena.len(added).unwrap(), 8);
                arena.frame_finish().unwrap();
                let arena = Arena::open(arena.into_memory(), [61; 32]).unwrap();
                assert_eq!(arena.len(added).unwrap(), 8);
            } else {
                arena.frame_discard();
                assert!(arena.slab_cache.borrow().iter().all(Option::is_none));
            }
        }
    }

    #[test]
    fn cached_headers_track_bounds_reuse_and_read_only_resize_without_backing_reads() {
        let memory = CountedDescriptors::default();
        let reads = memory.reads.clone();
        let headers = memory.headers.clone();
        let writes = memory.writes.clone();
        let mut arena = Arena::format(memory, [61; 32]).unwrap();
        let block = arena.allocate(31).unwrap();
        arena.write(block, 0, &[67; 31]).unwrap();
        let before = (reads.get(), headers.get());
        for _ in 0..3 {
            assert_eq!(arena.len(block).unwrap(), 31);
        }
        assert_eq!(
            (reads.get(), headers.get()),
            before,
            "known live headers need no descriptor or object-header read"
        );
        let wrong_offset = Block {
            offset: block.offset + 32,
            ..block
        };
        assert_eq!(
            Arena::<CountedDescriptors>::header_cache_slot(wrong_offset),
            Arena::<CountedDescriptors>::header_cache_slot(block)
        );
        assert!(
            arena.len(wrong_offset).is_err(),
            "generation alone is not a cache key"
        );
        assert_eq!(arena.cached_header(block).unwrap().len, 31);
        assert_eq!(arena.resize(block, 17).unwrap(), block);
        assert_eq!(arena.len(block).unwrap(), 17);
        let mut untouched = [77; 2];
        assert_eq!(arena.read(block, 16, &mut untouched), Err(Error::Bounds));
        assert_eq!(untouched, [77; 2]);
        assert_eq!(arena.write(block, 17, &[1]), Err(Error::Bounds));
        assert_eq!(arena.resize(block, 48).unwrap(), block);
        arena.write(block, 17, &[71; 31]).unwrap();
        let mut bytes = [0; 48];
        arena.read(block, 0, &mut bytes).unwrap();
        assert_eq!(&bytes[..17], &[67; 17]);
        assert_eq!(&bytes[17..], &[71; 31]);
        arena.deallocate(block).unwrap();
        assert!(arena.cached_header(block).is_none());
        let replacement = arena.allocate(31).unwrap();
        assert_eq!(replacement.offset, block.offset);
        assert_ne!(replacement.generation, block.generation);
        assert!(arena.len(block).is_err());
        arena.frame_discard();
        let before = (reads.get(), headers.get());
        assert_eq!(arena.len(replacement).unwrap(), 31);
        assert_eq!(
            (reads.get() - before.0, headers.get() - before.1),
            (1, 1),
            "a miss still validates protected metadata and the complete object header"
        );
        assert_eq!(arena.len(replacement).unwrap(), 31);
        assert_eq!((reads.get() - before.0, headers.get() - before.1), (1, 1));
        let snapshot = arena.into_memory();
        let mut arena = Arena::open(snapshot.clone(), [61; 32]).unwrap();
        assert_eq!(arena.len(replacement).unwrap(), 31);
        arena.frame_begin(false).unwrap();
        let before = writes.get();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            arena.resize(replacement, 17)
        }));
        assert!(result.is_err());
        assert_eq!(
            arena.cached_header(replacement).unwrap().len,
            31,
            "a rejected header write cannot publish its cached length"
        );
        assert_eq!(writes.get(), before);
        drop(arena);
        let arena = Arena::open(snapshot, [61; 32]).unwrap();
        assert_eq!(arena.len(replacement).unwrap(), 31);
    }

    #[test]
    fn fixed_slab_header_keys_spread_and_exact_invalidation_preserves_a_colliding_live_key() {
        let mut arena = Arena::format(VecMemory::new(), [61; 32]).unwrap();
        let rows: Vec<_> = (0..64).map(|_| arena.allocate(3_000).unwrap()).collect();
        let nearby: std::collections::BTreeSet<_> = rows[..16]
            .iter()
            .map(|block| Arena::<VecMemory>::header_cache_slot(*block))
            .collect();
        let distant: std::collections::BTreeSet<_> = rows
            .iter()
            .step_by(16)
            .map(|block| Arena::<VecMemory>::header_cache_slot(*block))
            .collect();
        assert!(
            nearby.len() >= 12,
            "fixed 4-KiB allocation strides must use multiple cache sets"
        );
        assert!(
            distant.len() >= 3,
            "fold descriptor groups beyond the low four index bits"
        );
        let mut seen = [None; HEADER_CACHE_ENTRIES];
        let mut pair = None;
        for block in &rows {
            let slot = Arena::<VecMemory>::header_cache_slot(*block);
            if let Some(previous) = seen[slot] {
                pair = Some((previous, *block));
                break;
            }
            seen[slot] = Some(*block);
        }
        let (retired, live) = pair.unwrap();
        arena.header(live).unwrap();
        assert!(arena.cached_header(live).is_some());
        arena.deallocate(retired).unwrap();
        assert!(
            arena.cached_header(live).is_some(),
            "invalidating one full Block must not evict a different live token at its index"
        );
        assert!(arena.len(retired).is_err());
        assert_eq!(arena.len(live).unwrap(), 3_000);
    }

    #[test]
    fn cached_tokens_cannot_resurrect_from_imitated_headers_after_empty_slab_coalescing() {
        let mut arena = Arena::format(VecMemory::new(), [61; 32]).unwrap();
        let rows: Vec<_> = (0..8).map(|_| arena.allocate(600).unwrap()).collect();
        let suffix = arena.allocate(7).unwrap();
        let stale = [rows[1], rows[5]];
        for block in stale {
            arena.header(block).unwrap();
        }
        for block in stale {
            assert!(arena.cached_header(block).is_some());
        }
        for block in &rows {
            arena.deallocate(*block).unwrap();
        }
        for block in &rows {
            assert!(arena.cached_header(*block).is_none());
        }
        let large = arena.allocate(8_000).unwrap();
        let mut expected = vec![41; 8_000];
        for block in stale {
            let at = (block.offset - HEADER_BYTES - large.offset) as usize;
            expected[at..at + 8].copy_from_slice(&block.generation.to_le_bytes());
            expected[at + 8..at + 16].copy_from_slice(&(LIVE | (5 << 56) | 600).to_le_bytes());
        }
        arena.write(large, 0, &expected).unwrap();
        for block in stale {
            assert!(arena.len(block).is_err());
            assert!(arena.deallocate(block).is_err());
            assert!(arena.resize(block, 7).is_err());
            let mut output = [77; 1];
            assert!(arena.read(block, 0, &mut output).is_err());
            assert_eq!(output, [77]);
            assert!(arena.write(block, 0, &[1]).is_err());
            assert!(arena.copy_bytes(block, 0, large, 0, 1).is_err());
            assert!(
                arena
                    .read_with(block, 0, 1, &mut |_| panic!(
                        "stale cached token reached callback"
                    ))
                    .is_err()
            );
        }
        let mut actual = vec![0; 8_000];
        arena.read(large, 0, &mut actual).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(arena.len(suffix).unwrap(), 7);
        let arena = Arena::open(arena.into_memory(), [61; 32]).unwrap();
        for block in stale {
            assert!(arena.len(block).is_err());
        }
        assert_eq!(arena.len(large).unwrap(), 8_000);
    }

    #[test]
    fn header_cache_loans_end_before_nested_visitors_and_query_error_or_unwind_discards_them() {
        let memory = CountedDescriptors::default();
        let writes = memory.writes.clone();
        let mut arena = Arena::format(memory, [61; 32]).unwrap();
        let first = arena.allocate(31).unwrap();
        arena.write(first, 0, &[79; 31]).unwrap();
        let mut collision = None;
        for _ in 0..HEADER_CACHE_ENTRIES * 2 {
            let block = arena.allocate(7).unwrap();
            arena.write(block, 0, &[83]).unwrap();
            if Arena::<CountedDescriptors>::header_cache_slot(block)
                == Arena::<CountedDescriptors>::header_cache_slot(first)
            {
                collision = Some(block);
                break;
            }
        }
        let collision = collision.unwrap();
        let snapshot = arena.into_memory();
        let arena = Arena::open(snapshot.clone(), [61; 32]).unwrap();
        arena.header(first).unwrap();
        let before = writes.get();
        let error = Error::InvalidInput("visitor");
        let result = crate::using_read(&arena, || {
            arena.read_with(first, 0, 31, &mut |outer| {
                assert_eq!(outer, &[79; 31]);
                assert!(arena.header_cache.try_borrow_mut().is_ok());
                arena.read_with(collision, 0, 1, &mut |inner| {
                    assert_eq!(inner, &[83]);
                    assert!(arena.header_cache.try_borrow_mut().is_ok());
                    Ok(())
                })?;
                assert_eq!(outer, &[79; 31]);
                Err(error.clone())
            })
        });
        assert_eq!(result, Err(error));
        assert!(arena.header_cache.borrow().iter().all(Option::is_none));
        assert_eq!(writes.get(), before);
        drop(arena);
        let mut arena = Arena::open(snapshot.clone(), [61; 32]).unwrap();
        let mut pending = Block::NULL;
        let before = writes.get();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _: Result<()> = crate::using(&mut arena, || {
                crate::with_storage(|storage| -> Result<()> {
                    pending = storage.allocate(8)?;
                    storage.write(pending, 0, &[89; 8])?;
                    panic!("abort after installing a pending header");
                })
            });
        }));
        assert!(result.is_err());
        assert!(!pending.is_null());
        assert!(arena.header_cache.borrow().iter().all(Option::is_none));
        assert_eq!(arena.dirty_slabs.get(), 0);
        assert_eq!(writes.get(), before);
        drop(arena);
        let arena = Arena::open(snapshot, [61; 32]).unwrap();
        assert!(arena.len(pending).is_err());
        let mut bytes = [0; 31];
        arena.read(first, 0, &mut bytes).unwrap();
        assert_eq!(bytes, [79; 31]);
    }

    #[test]
    fn descriptor_cache_is_disposable_and_tracks_unscoped_reassignment() {
        let mut arena = Arena::format(VecMemory::new(), [61; 32]).unwrap();
        let old = arena.allocate(8).unwrap();
        arena.write(old, 0, &[41; 8]).unwrap();
        arena.frame_begin(false).unwrap();
        assert_eq!(arena.len(old).unwrap(), 8);
        assert!(arena.slab_cache.borrow().iter().any(Option::is_some));
        arena.frame_discard();
        assert!(arena.slab_cache.borrow().iter().all(Option::is_none));
        assert!(arena.allocator.borrow().is_none());
        assert_eq!(arena.len(old).unwrap(), 8);
        arena.deallocate(old).unwrap();
        let new = arena.allocate(3_000).unwrap();
        assert_eq!(new.offset, old.offset);
        assert!(arena.len(old).is_err());
        arena.write(new, 0, &[43; 8]).unwrap();
        arena.set_root(new).unwrap();
        let arena = Arena::open(arena.into_memory(), [61; 32]).unwrap();
        assert_eq!(arena.root().unwrap(), new);
        assert!(arena.len(old).is_err());
        let mut bytes = [0; 8];
        arena.read(new, 0, &mut bytes).unwrap();
        assert_eq!(bytes, [43; 8]);
    }

    #[test]
    fn counter_exhaustion_seals_live_slab_and_replaces_its_identity_on_reuse() {
        let mut arena = Arena::format(VecMemory::new(), [61; 32]).unwrap();
        let old = arena.allocate(8).unwrap();
        arena.write(old, 0, &[7; 8]).unwrap();
        let old_at = Arena::<VecMemory>::descriptor(old);
        let mut slab = arena.slab(old_at).unwrap();
        slab.counter = COUNTER_MAX - 1;
        arena.save_slab(old_at, slab);
        arena.frame_begin(true).unwrap();
        let last = arena.allocate(8).unwrap();
        assert_eq!(last.generation & COUNTER_MAX as u64, COUNTER_MAX as u64);
        assert_eq!(Arena::<VecMemory>::descriptor(last), old_at);
        let pinned = arena.allocate(8).unwrap();
        assert_ne!(Arena::<VecMemory>::descriptor(pinned), old_at);
        let mut bytes = [0; 8];
        arena.read(old, 0, &mut bytes).unwrap();
        assert_eq!(bytes, [7; 8]);
        arena.deallocate(old).unwrap();
        arena.deallocate(last).unwrap();
        let new = arena.allocate(3_000).unwrap();
        assert_eq!(new.offset, old.offset);
        assert_ne!(Arena::<VecMemory>::descriptor(new), old_at);
        let retired = arena.slab(old_at).unwrap();
        assert_eq!(
            (retired.base, retired.first, retired.counter),
            (0, 0, COUNTER_MAX)
        );
        // Even exact old live-header bytes inside a valid new payload cannot
        // restore the permanently retired descriptor's authority.
        let at = last.offset - HEADER_BYTES - new.offset;
        let mut header = [0; 16];
        header[..8].copy_from_slice(&last.generation.to_le_bytes());
        header[8..].copy_from_slice(&(LIVE | 8).to_le_bytes());
        arena.write(new, at, &header).unwrap();
        assert!(arena.len(last).is_err());
        assert!(arena.deallocate(last).is_err());
        assert_eq!(arena.len(pinned).unwrap(), 8);
        arena.frame_finish().unwrap();
        assert_eq!(arena.dirty_slabs.get(), 0);
        let mut arena = Arena::open(arena.into_memory(), [61; 32]).unwrap();
        assert!(arena.read(last, 0, &mut [0; 1]).is_err());
        arena.deallocate(new).unwrap();
        arena.deallocate(pinned).unwrap();
    }
}
