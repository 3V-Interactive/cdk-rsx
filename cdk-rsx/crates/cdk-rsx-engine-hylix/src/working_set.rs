//! Bounded Hylix segments. Stable-memory offsets remain authoritative; dirty data is
//! published each frame, and optional clean buffers can outlive a frame only as
//! a disposable cache. Native pointers never enter stable bytes.
use crate::{Error, Result};
use cdk_rsx_platform::memory::Memory;
use core::{
    cell::{Cell, RefCell, UnsafeCell},
    hash::{BuildHasherDefault, Hasher},
    mem::MaybeUninit,
};
use std::{
    collections::{HashMap, VecDeque},
    rc::Rc,
};

macro_rules! traffic {
    ($state:expr, $stats:ident, $body:block) => {
        #[cfg(feature = "working-set-profile")]
        {
            let $stats = &mut $state.stats;
            $body
        }
    };
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkingSetStats {
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub reads: u64,
    pub read_bytes: u64,
    pub writes: u64,
    pub written_bytes: u64,
    pub crossing_reads: u64,
    pub peak_segments: usize,
    pub uncached_reads: u64,
    pub dirty_bytes: u64,
    pub dirty_flush_visits: u64,
    pub peak_dirty_segments: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct WorkingSetConfig {
    pub segment_bytes: usize,
    pub max_segments: usize,
    /// Experimental clean cache only; every frame still publishes all writes.
    pub retain_clean: bool,
}
impl Default for WorkingSetConfig {
    fn default() -> Self {
        Self {
            segment_bytes: 4096,
            max_segments: 256,
            retain_clean: true,
        }
    }
}
impl WorkingSetConfig {
    fn check(self) -> Result<Self> {
        if !self.segment_bytes.is_power_of_two()
            || self.segment_bytes < 512
            || self.segment_bytes > 65_536
            || self.max_segments == 0
            || self.max_segments > 16_384
        {
            return Err(Error::InvalidInput("working set geometry"));
        }
        Ok(self)
    }
}

#[derive(Default)]
struct OffsetHash(u64);
impl Hasher for OffsetHash {
    fn write(&mut self, _: &[u8]) {
        unreachable!("offset-only hash")
    }
    fn write_u64(&mut self, word: u64) {
        // Keys are stable segment byte offsets. Avalanche their varying bits
        // into both bucket and fingerprint bits instead of preserving zeros.
        let mut mixed = word >> 9;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d049bb133111eb);
        self.0 = mixed ^ (mixed >> 31);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}
const POOL_BYTES: usize = 65_536;
const POOL_WORDS: usize = POOL_BYTES / core::mem::size_of::<u64>();

/// Rc/control metadata stays outside this exact 64 KiB payload allocation.
/// IC Global's direct-run path places the payload in one native page; ordinary
/// native allocators promise only its u64 alignment, which is all Plain needs.
struct Pool {
    backing: Box<UnsafeCell<MaybeUninit<[u64; POOL_WORDS]>>>,
    free: Cell<u128>,
    initialized: Cell<u128>,
    segment_bytes: usize,
}
impl Pool {
    fn new(segment_bytes: usize) -> Self {
        let count = POOL_BYTES / segment_bytes;
        let free = if count == 128 {
            u128::MAX
        } else {
            (1u128 << count) - 1
        };
        let allocation = Box::<UnsafeCell<MaybeUninit<[u64; POOL_WORDS]>>>::new_uninit();
        // SAFETY: UnsafeCell is transparent over MaybeUninit, whose value may
        // remain wholly uninitialized. This forms no initialized array/u64
        // reference and does not construct or copy a 64 KiB stack temporary.
        let backing = unsafe { allocation.assume_init() };
        Self {
            backing,
            free: Cell::new(free),
            initialized: Cell::new(0),
            segment_bytes,
        }
    }
    fn pointer(&self, slot: usize) -> *mut u8 {
        debug_assert!(slot < POOL_BYTES / self.segment_bytes);
        // SAFETY: callers use an allocated slot in this fixed backing. Raw
        // UnsafeCell pointers permit disjoint slot mutations without creating
        // a reference over another live slot or the entire pool.
        unsafe {
            self.backing
                .get()
                .cast::<u8>()
                .add(slot * self.segment_bytes)
        }
    }
    fn acquire(self: &Rc<Self>) -> Option<Buffer> {
        let free = self.free.get();
        if free == 0 {
            return None;
        }
        let slot = free.trailing_zeros() as usize;
        let bit = 1u128 << slot;
        self.free.set(free & !bit);
        if self.initialized.get() & bit == 0 {
            // SAFETY: the newly reserved slot is disjoint from all live
            // Buffers. Initialize only this complete slot before any slice
            // reaches Memory::read, including a read that later fails.
            unsafe {
                self.pointer(slot).write_bytes(0, self.segment_bytes);
            }
            self.initialized.set(self.initialized.get() | bit);
        }
        Some(Buffer::Pooled {
            pool: Rc::clone(self),
            slot,
        })
    }
}

enum Buffer {
    Pooled { pool: Rc<Pool>, slot: usize },
    // All cache entries may be pinned by nested immutable reads. Scratch
    // remains callback-local rather than increasing the retained pool budget.
    Scoped(Vec<u64>),
}
impl Buffer {
    fn len(&self) -> usize {
        match self {
            Self::Pooled { pool, .. } => pool.segment_bytes,
            Self::Scoped(words) => words.len() * 8,
        }
    }
    fn pointer(&self) -> *const u8 {
        match self {
            Self::Pooled { pool, slot } => pool.pointer(*slot).cast_const(),
            Self::Scoped(words) => words.as_ptr().cast(),
        }
    }
    fn bytes(&self) -> &[u8] {
        // SAFETY: acquire initialized this entire unique slot; scoped words
        // start initialized. Buffer owns/pins its backing. Its enclosing
        // Segment Rc prevents exclusive access during a live byte callback.
        unsafe { core::slice::from_raw_parts(self.pointer(), self.len()) }
    }
    fn bytes_mut(&mut self) -> &mut [u8] {
        let len = self.len();
        let pointer = match self {
            Self::Pooled { pool, slot } => pool.pointer(*slot),
            Self::Scoped(words) => words.as_mut_ptr().cast(),
        };
        // SAFETY: Buffer exclusively owns one slot. Other pooled Buffers use
        // disjoint slots, and no whole-pool mutable reference is formed. Scoped
        // Vec writes derive from as_mut_ptr under this exclusive borrow.
        unsafe { core::slice::from_raw_parts_mut(pointer, len) }
    }
}
impl Drop for Buffer {
    fn drop(&mut self) {
        if let Self::Pooled { pool, slot } = self {
            let bit = 1u128 << *slot;
            debug_assert_eq!(pool.free.get() & bit, 0, "release one reserved pool slot");
            // A Buffer drops only after its last Segment Rc pin is gone.
            // Only now may a future fill reserve and overwrite this slot.
            pool.free.set(pool.free.get() | bit);
        }
    }
}
struct Segment {
    buffer: Buffer,
    dirty_start: Cell<usize>,
    dirty_end: Cell<usize>,
    dirty_position: Cell<usize>,
}
impl Segment {
    fn bytes(&self) -> &[u8] {
        self.buffer.bytes()
    }
    fn bytes_mut(&mut self) -> &mut [u8] {
        self.buffer.bytes_mut()
    }
    fn range(&self) -> Option<(usize, usize)> {
        let start = self.dirty_start.get();
        (start != usize::MAX).then(|| (start, self.dirty_end.get()))
    }
    fn mark(&self, start: usize, end: usize) {
        if start == end {
            return;
        }
        self.dirty_start.set(start.min(self.dirty_start.get()));
        self.dirty_end.set(end.max(self.dirty_end.get()));
    }
    fn clear_dirty(&self) {
        self.dirty_start.set(usize::MAX);
        self.dirty_end.set(0);
    }
}
#[derive(Default)]
struct State {
    segments: HashMap<u64, Rc<Segment>, BuildHasherDefault<OffsetHash>>,
    fifo: VecDeque<u64>,
    dirty: Vec<u64>,
    pools: Vec<Rc<Pool>>,
    stats: WorkingSetStats,
}

impl State {
    fn buffer(&mut self, segment_bytes: usize) -> Buffer {
        for pool in &self.pools {
            if let Some(buffer) = pool.acquire() {
                return buffer;
            }
        }
        let pool = Rc::new(Pool::new(segment_bytes));
        let buffer = pool.acquire().expect("new pool has a free slot");
        self.pools.push(pool);
        buffer
    }
    fn mark_dirty(&mut self, offset: u64, start: usize, end: usize) -> &mut Segment {
        let segment = Rc::get_mut(
            self.segments
                .get_mut(&offset)
                .expect("resident writable segment"),
        )
        .expect("exclusive writable segment");
        if segment.range().is_none() && start != end {
            segment.dirty_position.set(self.dirty.len());
            self.dirty.push(offset);
            #[cfg(feature = "working-set-profile")]
            {
                self.stats.peak_dirty_segments =
                    self.stats.peak_dirty_segments.max(self.dirty.len());
            }
        }
        segment.mark(start, end);
        segment
    }
    fn remove_dirty(&mut self, offset: u64, segment: &Segment) {
        let position = segment.dirty_position.get();
        debug_assert_eq!(self.dirty[position], offset);
        self.dirty.swap_remove(position);
        if position < self.dirty.len() {
            // The moved entry may have a live immutable byte view. Only this
            // independent Cell changes; neither its payload nor pin moves.
            self.segments
                .get(&self.dirty[position])
                .expect("moved dirty segment")
                .dirty_position
                .set(position);
        }
        segment.clear_dirty();
    }
}

pub(crate) struct WorkingSet<M: Memory> {
    memory: RefCell<M>,
    state: RefCell<State>,
    config: WorkingSetConfig,
    active: Cell<bool>,
    writable: Cell<bool>,
    views: Cell<usize>,
}
struct View<'a>(&'a Cell<usize>);
impl Drop for View<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}
impl<M: Memory> WorkingSet<M> {
    pub fn new(memory: M, config: WorkingSetConfig) -> Result<Self> {
        Ok(Self {
            memory: RefCell::new(memory),
            state: RefCell::new(State::default()),
            config: config.check()?,
            active: Cell::new(false),
            writable: Cell::new(false),
            views: Cell::new(0),
        })
    }
    pub fn len(&self) -> u64 {
        self.memory.borrow().len()
    }
    pub fn segment_bytes(&self) -> usize {
        self.config.segment_bytes
    }
    pub fn active(&self) -> bool {
        self.active.get()
    }
    pub fn writable(&self) -> bool {
        self.writable.get()
    }
    pub fn stats(&self) -> WorkingSetStats {
        self.state.borrow().stats
    }
    pub fn reset_stats(&self) {
        self.state.borrow_mut().stats = WorkingSetStats::default();
    }
    pub fn abort(&self, error: Error) -> ! {
        self.memory.borrow().abort(error)
    }
    pub fn grow(&mut self, bytes: u64) {
        if !self.active.get() {
            self.discard();
        }
        if let Err(error) = self.memory.get_mut().grow_to(bytes) {
            self.abort(error);
        }
    }
    pub fn into_memory(self) -> M {
        assert!(!self.active.get(), "active Hylix working set");
        // Clean buffers carry no authority and never cross reopen/restore.
        self.discard();
        self.memory.into_inner()
    }
    pub fn begin(&self, writable: bool) -> Result<()> {
        if self.active.replace(true) {
            return Err(Error::InvalidInput("working set already active"));
        }
        if (!self.config.retain_clean && !self.state.borrow().segments.is_empty())
            || self.views.get() != 0
        {
            self.active.set(false);
            return Err(Error::InvalidInput("uncleared Hylix working set"));
        }
        self.writable.set(writable);
        Ok(())
    }
    pub fn discard(&self) {
        assert_eq!(self.views.get(), 0, "live Hylix segment view");
        let mut state = self.state.borrow_mut();
        // Release Global table/FIFO allocations as well as segment payloads;
        // an inert provider may remain attached while transient heaps drain.
        let stats = state.stats;
        *state = State {
            stats,
            ..State::default()
        };
        self.active.set(false);
        self.writable.set(false);
    }
    pub fn finish(&mut self) -> Result<()> {
        if !self.active.get() || !self.writable.get() {
            return Err(Error::InvalidInput("no writable working set"));
        }
        assert_eq!(self.views.get(), 0, "live Hylix segment view");
        {
            let mut state = self.state.borrow_mut();
            // Visit only dirty resident identities. Clean cached payloads and
            // Rc metadata are not scanned or written on unrelated admissions.
            while let Some(offset) = state.dirty.pop() {
                let segment = state.segments.get(&offset).expect("dirty resident segment");
                let (start, end) = segment.range().expect("tracked dirty span");
                let outcome = self
                    .memory
                    .borrow_mut()
                    .write(offset + start as u64, &segment.bytes()[start..end]);
                if let Err(error) = outcome {
                    self.abort(error);
                }
                segment.clear_dirty();
                traffic!(state, stats, {
                    stats.dirty_flush_visits += 1;
                    stats.writes += 1;
                    stats.written_bytes += (end - start) as u64;
                });
            }
        }
        if self.config.retain_clean {
            self.active.set(false);
            self.writable.set(false);
        } else {
            self.discard();
        }
        Ok(())
    }
    fn bounds(&self, offset: u64, len: usize) -> Result<()> {
        if offset
            .checked_add(len as u64)
            .is_none_or(|end| end > self.len())
        {
            Err(Error::Bounds)
        } else {
            Ok(())
        }
    }
    fn load(&self, offset: u64) -> Result<Rc<Segment>> {
        let mut state = self.state.borrow_mut();
        if let Some(segment) = state.segments.get(&offset).cloned() {
            traffic!(state, stats, {
                stats.hits += 1;
            });
            return Ok(segment);
        }
        let mut cacheable = true;
        let mut recycled = None;
        if state.segments.len() == self.config.max_segments {
            // Never remove a lent buffer. Rotate pinned entries, and use an
            // operation-local uncached buffer when every cache slot is pinned.
            // This adds no arbitrary limit to nested immutable comparisons.
            let mut victim = None;
            for _ in 0..state.fifo.len() {
                let candidate = state.fifo.pop_front().expect("segment FIFO");
                if Rc::strong_count(state.segments.get(&candidate).unwrap()) == 1 {
                    victim = Some(candidate);
                    break;
                }
                state.fifo.push_back(candidate);
            }
            if let Some(victim) = victim {
                let segment = state.segments.remove(&victim).expect("segment cache entry");
                if let Some((start, end)) = segment.range() {
                    if !self.writable.get() {
                        self.abort(Error::InvalidInput("dirty read-only working set"));
                    }
                    let outcome = self
                        .memory
                        .borrow_mut()
                        .write(victim + start as u64, &segment.bytes()[start..end]);
                    if let Err(error) = outcome {
                        self.abort(error);
                    }
                    state.remove_dirty(victim, &segment);
                    traffic!(state, stats, {
                        stats.writes += 1;
                    });
                    traffic!(state, stats, {
                        stats.written_bytes += (end - start) as u64;
                    });
                }
                traffic!(state, stats, {
                    stats.evictions += 1;
                });
                // This victim had no live byte/native view. Reuse its control
                // allocation and initialized slot without a pool search or zeroing.
                recycled = Some(segment);
            } else {
                cacheable = false;
                traffic!(state, stats, {
                    stats.uncached_reads += 1;
                });
            }
        }
        let mut segment = recycled.unwrap_or_else(|| {
            let buffer = if cacheable {
                state.buffer(self.config.segment_bytes)
            } else {
                Buffer::Scoped(vec![0; self.config.segment_bytes / 8])
            };
            Rc::new(Segment {
                buffer,
                dirty_start: Cell::new(usize::MAX),
                dirty_end: Cell::new(0),
                dirty_position: Cell::new(0),
            })
        });
        let refill = Rc::get_mut(&mut segment).expect("unpinned refill");
        refill.clear_dirty();
        refill.dirty_position.set(0);
        self.memory.borrow().read(offset, refill.bytes_mut())?;
        traffic!(state, stats, {
            stats.misses += 1;
        });
        traffic!(state, stats, {
            stats.reads += 1;
        });
        traffic!(state, stats, {
            stats.read_bytes += self.config.segment_bytes as u64;
        });
        if cacheable {
            state.segments.insert(offset, Rc::clone(&segment));
            state.fifo.push_back(offset);
        }
        #[cfg(feature = "working-set-profile")]
        {
            let count = state.segments.len();
            state.stats.peak_segments = state.stats.peak_segments.max(count);
        }
        Ok(segment)
    }
    fn view(&self) -> Result<View<'_>> {
        self.views
            .set(self.views.get().checked_add(1).ok_or(Error::Overflow)?);
        Ok(View(&self.views))
    }
    pub fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.bounds(offset, out.len())?;
        if out.is_empty() {
            return Ok(());
        }
        if !self.active.get() {
            return self.memory.borrow().read(offset, out);
        }
        let mask = self.config.segment_bytes as u64 - 1;
        let mut at = offset;
        let mut done = 0;
        while done < out.len() {
            let base = at & !mask;
            let start = (at - base) as usize;
            let count = (out.len() - done).min(self.config.segment_bytes - start);
            let segment = self.load(base)?;
            out[done..done + count].copy_from_slice(&segment.bytes()[start..start + count]);
            done += count;
            at += count as u64;
        }
        Ok(())
    }
    pub fn visit<R>(
        &self,
        offset: u64,
        len: usize,
        f: impl FnOnce(&[u8]) -> Result<R>,
    ) -> Result<R> {
        self.bounds(offset, len)?;
        if len == 0 {
            return f(&[]);
        }
        let mask = self.config.segment_bytes as u64 - 1;
        let base = offset & !mask;
        let start = (offset - base) as usize;
        if self.active.get() && len <= self.config.segment_bytes - start {
            let _view = self.view()?;
            let segment = self.load(base)?;
            // Rc pins this buffer while nested immutable reads may evict it.
            // Only an exclusive WorkingSet borrow can change buffer bytes.
            return f(&segment.bytes()[start..start + len]);
        }
        if self.active.get() {
            traffic!(self.state.borrow_mut(), stats, {
                stats.crossing_reads += 1;
            });
        }
        let mut bytes = vec![0; len];
        self.read(offset, &mut bytes)?;
        f(&bytes)
    }
    pub fn copy(&mut self, source: u64, target: u64, len: usize) -> Result<()> {
        self.bounds(source, len)?;
        self.bounds(target, len)?;
        if self.active.get() && !self.writable.get() {
            return Err(Error::InvalidInput("read-only Hylix working set"));
        }
        if len == 0 || source == target {
            return Ok(());
        }
        let mask = self.config.segment_bytes as u64 - 1;
        let base = source & !mask;
        let from = (source - base) as usize;
        let to = (target & mask) as usize;
        if self.active.get()
            && base == target & !mask
            && len <= self.config.segment_bytes - from
            && len <= self.config.segment_bytes - to
        {
            // One exclusive resident segment supports overlap without scratch.
            // Mark exactly the target bytes, not the surrounding source span.
            drop(self.load(base)?);
            let state = self.state.get_mut();
            traffic!(state, stats, {
                stats.dirty_bytes += len as u64;
            });
            let segment = state.mark_dirty(base, to, to + len);
            segment.bytes_mut().copy_within(from..from + len, to);
            return Ok(());
        }
        let mut changed = false;
        let segment_bytes = self.config.segment_bytes;
        copy_chunks(
            source,
            target,
            len as u64,
            target > source && target - source < len as u64,
            |from, to, bytes| {
                if let Err(error) = self.read(from, bytes) {
                    if changed {
                        self.abort(error);
                    }
                    return Err(error);
                }
                // Each destination write stays within one segment. There is
                // no extra crossing-write workspace or source pin to retain.
                let mut done = 0;
                while done < bytes.len() {
                    let at = to + done as u64;
                    let count = (bytes.len() - done).min(segment_bytes - (at & mask) as usize);
                    if let Err(error) = self.write(at, &bytes[done..done + count]) {
                        self.abort(error);
                    }
                    changed = true;
                    done += count;
                }
                Ok(())
            },
        )
    }
    pub fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        if !self.active.get() {
            self.bounds(offset, bytes.len())?;
            // Trusted infrastructure may use the public Arena between frames.
            // Invalidate clean aliases before bypassing the buffered path.
            self.discard();
            return self.memory.get_mut().write(offset, bytes);
        }
        self.edit(offset, bytes.len(), |target| {
            target.copy_from_slice(bytes);
            Ok(())
        })
    }
    pub fn edit<R>(
        &mut self,
        offset: u64,
        len: usize,
        f: impl FnOnce(&mut [u8]) -> Result<R>,
    ) -> Result<R> {
        self.bounds(offset, len)?;
        if !self.active.get() {
            self.discard();
            let mut bytes = vec![0; len];
            self.memory.get_mut().read(offset, &mut bytes)?;
            let result = f(&mut bytes);
            if let Err(error) = self.memory.get_mut().write(offset, &bytes) {
                self.abort(error);
            }
            return result;
        }
        if !self.writable.get() {
            return Err(Error::InvalidInput("read-only Hylix working set"));
        }
        if len == 0 {
            return f(&mut []);
        }
        let mask = self.config.segment_bytes as u64 - 1;
        let base = offset & !mask;
        let start = (offset - base) as usize;
        if len <= self.config.segment_bytes - start {
            drop(self.load(base)?);
            let state = self.state.get_mut();
            traffic!(state, stats, {
                stats.dirty_bytes += len as u64;
            });
            let segment = state.mark_dirty(base, start, start + len);
            return f(&mut segment.bytes_mut()[start..start + len]);
        }
        // Multi-segment writes use one transient initialized value. Such a view
        // never exposes a native typed reference across segment boundaries.
        let mut bytes = vec![0; len];
        self.read(offset, &mut bytes)?;
        let result = f(&mut bytes);
        let mut at = offset;
        let mut done = 0;
        while done < len {
            let base = at & !mask;
            let start = (at - base) as usize;
            let count = (len - done).min(self.config.segment_bytes - start);
            drop(self.load(base)?);
            traffic!(self.state.get_mut(), stats, {
                stats.dirty_bytes += count as u64;
            });
            let segment = self.state.get_mut().mark_dirty(base, start, start + count);
            segment.bytes_mut()[start..start + count].copy_from_slice(&bytes[done..done + count]);
            at += count as u64;
            done += count;
        }
        result
    }
}

/// Bounded reusable workspace for a checked byte transfer. The caller proves
/// both full ranges first; each chunk is read completely before it is written.
/// No provider byte pin survives a destination lookup, including a one-slot
/// cache with an uncached all-pinned fallback.
pub(crate) fn copy_chunks(
    source: u64,
    target: u64,
    len: u64,
    backward: bool,
    mut transfer: impl FnMut(u64, u64, &mut [u8]) -> Result<()>,
) -> Result<()> {
    const COPY_BYTES: usize = 4_080;
    if len == 0 {
        return Ok(());
    }
    let count = len.min(COPY_BYTES as u64) as usize;
    let mut workspace = core::mem::MaybeUninit::<[u8; COPY_BYTES]>::uninit();
    // SAFETY: initialize precisely the bounded prefix before forming its byte
    // slice. Every later chunk fits that prefix; the uninitialized tail is
    // never borrowed or read. The workspace cannot escape transfer's callback.
    let bytes = unsafe {
        let pointer = workspace.as_mut_ptr().cast::<u8>();
        pointer.write_bytes(0, count);
        core::slice::from_raw_parts_mut(pointer, count)
    };
    let mut remaining = len;
    while remaining > 0 {
        let count = remaining.min(bytes.len() as u64);
        let at = if backward {
            remaining - count
        } else {
            len - remaining
        };
        transfer(source + at, target + at, &mut bytes[..count as usize])?;
        remaining -= count;
    }
    Ok(())
}

#[cfg(test)]
mod pool_tests {
    use super::*;
    use cdk_rsx_platform::memory::VecMemory;
    use std::alloc::{GlobalAlloc, Layout, System};

    struct CountAllocations;
    thread_local! {
        static TRACKING: Cell<bool> = const { Cell::new(false) };
        static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
        static DEALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    }
    // SAFETY: allocation and deallocation delegate unchanged to System.
    unsafe impl GlobalAlloc for CountAllocations {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            if TRACKING.try_with(Cell::get).unwrap_or(false) {
                let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
            }
            unsafe { System.alloc(layout) }
        }
        unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
            if TRACKING.try_with(Cell::get).unwrap_or(false) {
                let _ = DEALLOCATIONS.try_with(|count| count.set(count.get() + 1));
            }
            unsafe { System.dealloc(pointer, layout) }
        }
    }
    #[global_allocator]
    static ALLOCATOR: CountAllocations = CountAllocations;

    fn allocation_traffic(operation: impl FnOnce()) -> (usize, usize) {
        ALLOCATIONS.set(0);
        DEALLOCATIONS.set(0);
        TRACKING.set(true);
        operation();
        TRACKING.set(false);
        (ALLOCATIONS.get(), DEALLOCATIONS.get())
    }

    #[test]
    fn eviction_reuses_control_and_payload_without_allocator_traffic() {
        let mut memory = VecMemory::new();
        memory.grow_to(POOL_BYTES as u64).unwrap();
        for slot in 0..3 {
            memory.write(slot * 4096, &[slot as u8; 8]).unwrap();
        }
        let mut set = WorkingSet::new(
            memory,
            WorkingSetConfig {
                segment_bytes: 4096,
                max_segments: 1,
                retain_clean: true,
            },
        )
        .unwrap();
        set.begin(true).unwrap();
        let first = set.load(0).unwrap();
        let control = Rc::as_ptr(&first);
        let payload = first.bytes().as_ptr();
        drop(first);
        // Warm the dirty list as well as the map, FIFO and pool before refill.
        set.write(8, &[17; 8]).unwrap();
        let counts = allocation_traffic(|| {
            let second = set.load(4096).unwrap();
            assert_eq!(Rc::as_ptr(&second), control);
            assert_eq!(second.bytes().as_ptr(), payload);
            assert_eq!(&second.bytes()[..8], &[1; 8]);
            assert_eq!(second.range(), None);
            assert_eq!(second.dirty_position.get(), 0);
        });
        assert_eq!(
            counts,
            (0, 0),
            "dirty eviction refills the existing Rc and slot"
        );
        assert!(set.state.borrow().dirty.is_empty());
        set.write(4096 + 24, &[29; 8]).unwrap();
        set.finish().unwrap();
        set.begin(false).unwrap();
        let counts = allocation_traffic(|| {
            let third = set.load(8192).unwrap();
            assert_eq!(Rc::as_ptr(&third), control);
            assert_eq!(third.bytes().as_ptr(), payload);
            assert_eq!(&third.bytes()[..8], &[2; 8]);
        });
        assert_eq!(
            counts,
            (0, 0),
            "clean eviction refills the existing Rc and slot"
        );
        set.discard();
        let mut got = [0; 8];
        set.read(8, &mut got).unwrap();
        assert_eq!(got, [17; 8], "dirty victim committed before refill");
        set.read(4096 + 24, &mut got).unwrap();
        assert_eq!(
            got, [29; 8],
            "new dirty identity committed at frame completion"
        );
    }

    #[test]
    fn slots_initialize_individually_and_never_overlap_lent_neighbors() {
        assert_eq!(
            core::mem::size_of::<UnsafeCell<MaybeUninit<[u64; POOL_WORDS]>>>(),
            POOL_BYTES
        );
        for segment_bytes in [512, 4096, 65_536] {
            let pool = Rc::new(Pool::new(segment_bytes));
            assert_eq!(pool.initialized.get(), 0);
            let mut first = pool.acquire().unwrap();
            assert_eq!(pool.initialized.get(), 1);
            assert!(first.bytes().iter().all(|n| *n == 0));
            assert_eq!(
                first
                    .bytes()
                    .as_ptr()
                    .align_offset(core::mem::align_of::<u64>()),
                0
            );
            first.bytes_mut().fill(41);
            {
                let lent = first.bytes();
                if segment_bytes < POOL_BYTES {
                    let mut second = pool.acquire().unwrap();
                    assert_eq!(pool.initialized.get(), 3);
                    assert_eq!(
                        second.bytes().as_ptr() as usize - lent.as_ptr() as usize,
                        segment_bytes
                    );
                    assert!(second.bytes().iter().all(|n| *n == 0));
                    second.bytes_mut().fill(67);
                    assert!(lent.iter().all(|n| *n == 41));
                } else {
                    assert!(pool.acquire().is_none());
                }
            }
            let first_pointer = first.bytes().as_ptr();
            drop(first);
            let reused = pool.acquire().unwrap();
            assert_eq!(reused.bytes().as_ptr(), first_pointer);
            assert!(
                reused.bytes().iter().all(|n| *n == 41),
                "fully initialized slots need no repeated zeroing"
            );
        }
    }

    #[test]
    fn eviction_reuses_only_unpinned_slots_and_discard_releases_every_pool() {
        let mut memory = VecMemory::new();
        memory.grow_to(POOL_BYTES as u64).unwrap();
        for slot in 0..16 {
            memory.write(slot * 4096, &[slot as u8; 8]).unwrap();
        }
        let mut set = WorkingSet::new(
            memory,
            WorkingSetConfig {
                segment_bytes: 4096,
                max_segments: 2,
                retain_clean: true,
            },
        )
        .unwrap();
        set.begin(true).unwrap();
        set.visit(0, 8, |outer| {
            let outer_pointer = outer.as_ptr();
            let second_pointer = set.visit(4096, 8, |middle| {
                assert_eq!(middle, [1; 8]);
                Ok(middle.as_ptr())
            })?;
            set.visit(8192, 8, |third| {
                assert_eq!(third, [2; 8]);
                assert_eq!(
                    third.as_ptr(),
                    second_pointer,
                    "refill the unpinned victim's slot"
                );
                Ok(())
            })?;
            assert_eq!(outer.as_ptr(), outer_pointer);
            assert_eq!(outer, [0; 8]);
            let state = set.state.borrow();
            assert_eq!(state.pools.len(), 1);
            assert_eq!(
                state.pools[0].initialized.get(),
                3,
                "eviction does not initialize a third slot"
            );
            assert_eq!(state.pools[0].free.get().count_ones(), 14);
            Ok(())
        })
        .unwrap();
        set.finish().unwrap();
        let backing = Rc::downgrade(&set.state.borrow().pools[0]);
        assert!(
            backing.upgrade().is_some(),
            "clean cache keeps its pool between updates"
        );
        set.begin(false).unwrap();
        set.discard();
        assert!(
            backing.upgrade().is_none(),
            "query discard drops control and owned payload backing"
        );
        let state = set.state.borrow();
        assert_eq!(
            (
                state.pools.capacity(),
                state.segments.capacity(),
                state.fifo.capacity(),
                state.dirty.capacity()
            ),
            (0, 0, 0, 0)
        );
    }

    struct PartialFailure {
        failed: Cell<bool>,
    }
    unsafe impl Memory for PartialFailure {
        fn len(&self) -> u64 {
            POOL_BYTES as u64
        }
        fn grow_to(&mut self, len: u64) -> Result<()> {
            if len <= self.len() {
                Ok(())
            } else {
                Err(Error::Bounds)
            }
        }
        fn read(&self, _: u64, out: &mut [u8]) -> Result<()> {
            if !self.failed.replace(true) {
                assert!(
                    out.iter().all(|n| *n == 0),
                    "first fill receives an initialized slot"
                );
                out[0] = 91;
                Err(Error::Bounds)
            } else {
                assert_eq!(
                    out[0], 91,
                    "failed fill releases its initialized slot for reuse"
                );
                assert!(out[1..].iter().all(|n| *n == 0));
                out.fill(7);
                Ok(())
            }
        }
        fn write(&mut self, _: u64, _: &[u8]) -> Result<()> {
            unreachable!("read-only fixture")
        }
    }

    #[test]
    fn failed_fill_releases_its_initialized_slot_and_drop_releases_backing() {
        let set = WorkingSet::new(
            PartialFailure {
                failed: Cell::new(false),
            },
            WorkingSetConfig::default(),
        )
        .unwrap();
        set.begin(false).unwrap();
        assert_eq!(set.read(0, &mut [0; 8]), Err(Error::Bounds));
        {
            let state = set.state.borrow();
            assert!(state.segments.is_empty());
            assert_eq!(state.pools.len(), 1);
            assert_eq!(state.pools[0].free.get().count_ones(), 16);
            assert_eq!(state.pools[0].initialized.get(), 1);
        }
        let mut got = [0; 8];
        set.read(0, &mut got).unwrap();
        assert_eq!(got, [7; 8]);
        let backing = Rc::downgrade(&set.state.borrow().pools[0]);
        drop(set);
        assert!(backing.upgrade().is_none());
    }

    struct RefillFailure {
        memory: VecMemory,
        fail_next: Cell<bool>,
    }
    unsafe impl Memory for RefillFailure {
        fn len(&self) -> u64 {
            self.memory.len()
        }
        fn grow_to(&mut self, len: u64) -> Result<()> {
            self.memory.grow_to(len)
        }
        fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
            if self.fail_next.replace(false) {
                self.memory.read(offset, &mut out[..8])?;
                Err(Error::Bounds)
            } else {
                self.memory.read(offset, out)
            }
        }
        fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
            self.memory.write(offset, bytes)
        }
    }

    #[test]
    fn failed_refill_releases_the_victim_and_removes_its_dirty_identity() {
        let mut memory = VecMemory::new();
        memory.grow_to(POOL_BYTES as u64).unwrap();
        memory.write(4096, &[43; 8]).unwrap();
        let memory = RefillFailure {
            memory,
            fail_next: Cell::new(false),
        };
        let mut set = WorkingSet::new(
            memory,
            WorkingSetConfig {
                segment_bytes: 4096,
                max_segments: 1,
                retain_clean: true,
            },
        )
        .unwrap();
        set.begin(true).unwrap();
        set.write(8, &[17; 8]).unwrap();
        set.memory.borrow().fail_next.set(true);
        assert_eq!(set.read(4096, &mut [0; 8]), Err(Error::Bounds));
        {
            let state = set.state.borrow();
            assert!(state.segments.is_empty());
            assert!(state.fifo.is_empty());
            assert!(state.dirty.is_empty());
            assert_eq!(state.pools[0].free.get().count_ones(), 16);
            assert_eq!(state.pools[0].initialized.get(), 1);
        }
        let mut got = [0; 8];
        set.memory.borrow().memory.read(8, &mut got).unwrap();
        assert_eq!(got, [17; 8], "failed refill preserves the committed victim");
        set.read(4096, &mut got).unwrap();
        assert_eq!(
            got, [43; 8],
            "retry fully overwrites the partially filled slot"
        );
        set.write(4096 + 24, &[59; 8]).unwrap();
        set.finish().unwrap();
        set.discard();
        set.read(4096 + 24, &mut got).unwrap();
        assert_eq!(
            got, [59; 8],
            "retry registers and flushes only its new identity"
        );
    }
}
