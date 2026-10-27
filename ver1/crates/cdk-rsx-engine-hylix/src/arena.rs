use crate::{Codec, Error, HylixValue, Result};
use cdk_rsx_platform::memory::Memory;
use core::cell::RefCell;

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

/// One stable offset space with class-local slabs and bounded working segments.
/// Headers and application bytes share the same coherent segment buffers.
pub struct Arena<M: Memory> {
    working: crate::working_set::WorkingSet<M>,
    // This decoded anchor is disposable, including after a query or unwind.
    // Every changed field is published before a writable frame completes.
    allocator: RefCell<Option<Allocator>>,
}
const MAGIC: [u8; 8] = crate::HYLIX_FORMAT;
const ANCHOR_BYTES: u64 = 4096;
const HEADER_BYTES: u64 = 16;
const END_AT: u64 = 40;
const GENERATION_AT: u64 = 48;
const ROOT_AT: u64 = 56;
const BINS_AT: u64 = 80;
const BIN_BYTES: u64 = 24;
const BINS: usize = 53;
const ANCHOR_USED: usize = BINS_AT as usize + BINS * BIN_BYTES as usize;
const PAGE_BYTES: u64 = 65_536;
const LIVE: u64 = 1 << 63;
const LENGTH_MASK: u64 = (1 << 56) - 1;
#[derive(Clone, Copy)]
struct Header {
    generation: u64,
    len: u64,
    class: usize,
}
#[derive(Clone, Copy)]
struct Bin {
    head: u64,
    cursor: u64,
    limit: u64,
}
struct Allocator {
    end: u64,
    generation: u64,
    bins: [Bin; BINS],
    dirty_bins: u64,
    dirty_common: bool,
}
impl Allocator {
    fn decode(anchor: &[u8]) -> Self {
        let word = |at: usize| u64::from_le_bytes(anchor[at..at + 8].try_into().unwrap());
        Self {
            end: word(END_AT as usize),
            generation: word(GENERATION_AT as usize),
            bins: core::array::from_fn(|class| {
                let at = BINS_AT as usize + class * BIN_BYTES as usize;
                Bin {
                    head: word(at),
                    cursor: word(at + 8),
                    limit: word(at + 16),
                }
            }),
            dirty_bins: 0,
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
        };
        arena.working.grow(PAGE_BYTES);
        let mut anchor = [0; ANCHOR_USED];
        anchor[..8].copy_from_slice(&MAGIC);
        anchor[8..40].copy_from_slice(&contract);
        // The first data slab starts after the anchor segment, for every
        // supported segment size. No payload ever aliases anchor metadata.
        let frontier = ANCHOR_BYTES.max(arena.working.segment_bytes() as u64);
        anchor[40..48].copy_from_slice(&frontier.to_le_bytes());
        anchor[72..80].copy_from_slice(&(arena.working.segment_bytes() as u64).to_le_bytes());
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
        };
        let mut anchor = [0; ANCHOR_USED];
        arena.working.read(0, &mut anchor)?;
        if anchor[..8] != MAGIC || anchor[8..40] != contract {
            return Err(Error::UnsupportedFormat);
        }
        let end = u64::from_le_bytes(anchor[40..48].try_into().unwrap());
        let segment = arena.working.segment_bytes() as u64;
        if u64::from_le_bytes(anchor[72..80].try_into().unwrap()) != segment {
            return Err(Error::UnsupportedFormat);
        }
        if end < ANCHOR_BYTES.max(segment)
            || end > arena.working.len()
            || !end.is_multiple_of(segment)
        {
            return Err(Error::Corrupt("Hylix arena end"));
        }
        let root = Block::decode(&anchor[56..72])?;
        if !root.is_null() {
            if root.generation > u64::from_le_bytes(anchor[48..56].try_into().unwrap()) {
                return Err(Error::Corrupt("Hylix root generation"));
            }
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
            let mut common = [0; 16];
            common[..8].copy_from_slice(&allocator.end.to_le_bytes());
            common[8..].copy_from_slice(&allocator.generation.to_le_bytes());
            if let Err(error) = self.working.write(END_AT, &common) {
                self.working.abort(error);
            }
            allocator.dirty_common = false;
        }
        // Only changed classes are visited, once each, regardless of the
        // number of allocations or frees performed by the frame.
        while allocator.dirty_bins != 0 {
            let class = allocator.dirty_bins.trailing_zeros() as usize;
            let bin = allocator.bins[class];
            let mut bytes = [0; BIN_BYTES as usize];
            bytes[..8].copy_from_slice(&bin.head.to_le_bytes());
            bytes[8..16].copy_from_slice(&bin.cursor.to_le_bytes());
            bytes[16..].copy_from_slice(&bin.limit.to_le_bytes());
            if let Err(error) = self
                .working
                .write(BINS_AT + class as u64 * BIN_BYTES, &bytes)
            {
                self.working.abort(error);
            }
            allocator.dirty_bins &= !(1 << class);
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
    fn decode_header(&self, block: Block, bytes: &[u8]) -> Result<Header> {
        // The caller checks the handle's address before reading these bytes.
        let generation = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let packed = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
        let class = ((packed >> 56) & 0x7f) as usize;
        let len = packed & LENGTH_MASK;
        if generation != block.generation || packed & LIVE == 0 || class >= BINS || len == 0 {
            return Err(Error::Corrupt("stale Hylix block"));
        }
        let capacity = (32u64 << class) - HEADER_BYTES;
        if len > capacity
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
    fn header(&self, block: Block) -> Result<Header> {
        Self::address(block)?;
        let mut bytes = [0; 16];
        self.working.read(block.offset - HEADER_BYTES, &mut bytes)?;
        self.decode_header(block, &bytes)
    }
    fn save_header(&mut self, block: Block, header: Header) {
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(&header.generation.to_le_bytes());
        bytes[8..]
            .copy_from_slice(&(LIVE | (header.class as u64) << 56 | header.len).to_le_bytes());
        self.persist(block.offset - HEADER_BYTES, &bytes);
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
        self.publish_allocator();
        self.working.finish()
    }
    fn frame_discard(&self) {
        self.working.discard();
        *self.allocator.borrow_mut() = None;
    }
    fn allocate(&mut self, len: u64) -> Result<Block> {
        if len == 0 {
            return Ok(Block::NULL);
        }
        let (class, span) = Self::layout(len)?;
        self.allocator_mutation()?;
        let allocator = self.allocator.get_mut().as_ref().unwrap();
        // Establish the fallible generation boundary before changing a bin.
        let generation = allocator.generation.checked_add(1).ok_or(Error::Overflow)?;
        let mut bin = allocator.bins[class];
        let mut end = allocator.end;
        let base;
        if bin.head != 0 {
            let head = bin.head;
            if head < ANCHOR_BYTES || !head.is_multiple_of(32) {
                return Err(Error::Corrupt("Hylix free head"));
            }
            let mut free = [0; 16];
            self.working.read(head, &mut free)?;
            let next = u64::from_le_bytes(free[..8].try_into().unwrap());
            if u64::from_le_bytes(free[8..].try_into().unwrap()) != (class as u64) << 56 {
                return Err(Error::Corrupt("Hylix free class"));
            }
            bin.head = next;
            base = head;
        } else {
            let mut cursor = bin.cursor;
            if cursor == bin.limit {
                cursor = end;
                let slab = span.max(self.working.segment_bytes() as u64);
                let next = cursor.checked_add(slab).ok_or(Error::Capacity)?;
                self.grow(next);
                end = next;
                bin.limit = next;
            } else if cursor > bin.limit
                || bin.limit > self.working.len()
                || !cursor.is_multiple_of(32)
            {
                return Err(Error::Corrupt("Hylix slab cursor"));
            }
            bin.cursor = cursor + span;
            base = cursor;
        }
        let allocator = self.allocator.get_mut().as_mut().unwrap();
        allocator.end = end;
        allocator.generation = generation;
        allocator.bins[class] = bin;
        allocator.dirty_common = true;
        allocator.dirty_bins |= 1 << class;
        let block = Block {
            offset: base + HEADER_BYTES,
            generation,
        };
        self.save_header(
            block,
            Header {
                generation,
                len,
                class,
            },
        );
        if !self.working.active() {
            self.publish_allocator();
        }
        Ok(block)
    }
    fn deallocate(&mut self, block: Block) -> Result<()> {
        if block.is_null() {
            return Ok(());
        }
        let header = self.header(block)?;
        self.allocator_mutation()?;
        let head = self.allocator.get_mut().as_ref().unwrap().bins[header.class].head;
        let mut free = [0; 16];
        free[..8].copy_from_slice(&head.to_le_bytes());
        free[8..].copy_from_slice(&((header.class as u64) << 56).to_le_bytes());
        self.persist(block.offset - HEADER_BYTES, &free);
        let allocator = self.allocator.get_mut().as_mut().unwrap();
        allocator.bins[header.class].head = block.offset - HEADER_BYTES;
        allocator.dirty_bins |= 1 << header.class;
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
        if self.working.active() && !block.is_null() {
            Self::address(block)?;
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
                    let header = self.decode_header(block, bytes)?;
                    let offset = Self::payload_address(block, header, at, len)?;
                    visit(&bytes[(offset - header_at) as usize..])
                });
            }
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
