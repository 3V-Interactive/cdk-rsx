// Derived from ver1/crates/cdk-rsx-platform/src/transient.rs at cbd5bc27.
// Same segregated free-block algorithm; capacity is limited to the ordinary
// System-backed 32 KiB codec pool. No fixed addresses or retained memory.
//! The runtime heap: segregated free blocks with constant-work neighbor merging.
//!
//! All links are offsets in one transient arena. Small requests use exact
//! eight-byte size classes; larger requests round to eight classes per power of
//! two (less than 12.5% class rounding). Allocation never scans a free list.
//! The free extent at the arena end stays outside bins, so temporary allocation
//! and release can move that frontier without reclassifying a large free block.

use core::alloc::Layout;
use core::ptr;

const ALIGN: usize = 8;
const HEADER: usize = 8;
const BACKREF: usize = 4;
const MIN_BLOCK: usize = 24;
const SMALL_LIMIT: usize = 1024;
const SMALL_BINS: usize = SMALL_LIMIT / ALIGN - 1;
const MAX_CAPACITY: usize = super::CAPACITY;
const BIN_COUNT: usize = class(MAX_CAPACITY) + 1;
const WORDS: usize = BIN_COUNT.div_ceil(64);
const NONE: u32 = u32::MAX;
const ALLOCATED: u32 = 1;

const _: () = {
    assert!(MAX_CAPACITY >= SMALL_LIMIT);
    assert!(MAX_CAPACITY <= (u32::MAX as usize & !(ALIGN - 1)));
    // available() also shifts by word + 1 when skipping the current word.
    assert!(WORDS < u8::BITS as usize);
};

pub(crate) struct Arena {
    base: *mut u8,
    capacity: usize,
    top: u32,
    heads: [u32; BIN_COUNT],
    nonempty: [u64; WORDS],
    words: u8,
}

impl Arena {
    pub(crate) const fn empty() -> Self {
        Self {
            base: ptr::null_mut(),
            capacity: 0,
            top: NONE,
            heads: [NONE; BIN_COUNT],
            nonempty: [0; WORDS],
            words: 0,
        }
    }

    pub(crate) fn initialized(&self) -> bool {
        !self.base.is_null()
    }

    /// # Safety
    /// `base..base+capacity` is uniquely owned, writable and eight-byte aligned.
    /// The arena must outlive this allocator and every allocation it returns.
    pub(crate) unsafe fn initialize(&mut self, base: *mut u8, capacity: usize) {
        assert!(!self.initialized());
        assert!(base.addr().is_multiple_of(ALIGN));
        assert!((MIN_BLOCK..=MAX_CAPACITY).contains(&capacity));
        self.base = base;
        self.capacity = capacity & !(ALIGN - 1);
        // SAFETY: the caller supplies the complete exclusive arena.
        unsafe {
            self.header(0, self.capacity, 0, false);
            self.top = 0;
        }
    }

    /// # Safety
    /// This arena remains exclusively owned for the operation.
    pub(crate) unsafe fn allocate(&mut self, layout: Layout) -> *mut u8 {
        let Some(needed) = layout
            .size()
            .max(1)
            .checked_add(HEADER + layout.align().max(ALIGN))
            .and_then(round_block)
            .filter(|n| *n <= self.capacity)
        else {
            return ptr::null_mut();
        };
        // Interior holes retain bounded bitmap selection. With no interior
        // holes, skip class calculation and split the end extent directly.
        let bin = (self.words != 0)
            .then(|| self.available(class(needed)))
            .flatten();
        // SAFETY: the selected free block is in this arena and fits the rounded
        // request. The end extent is disjoint from all free-bin membership.
        unsafe {
            let block = if let Some(bin) = bin {
                let block = self.heads[bin];
                let size = self.size(block);
                self.remove(block);
                self.occupy(block, size, needed);
                block
            } else {
                let block = self.top;
                if block == NONE || needed > self.capacity - block as usize {
                    return ptr::null_mut();
                }
                self.occupy_top(block, needed);
                block
            };
            let address = self.base.add(block as usize).addr() + HEADER + BACKREF;
            let user = align_up(address, layout.align().max(ALIGN)).unwrap();
            let user = self.base.with_addr(user);
            user.sub(BACKREF).cast::<u32>().write(block);
            user
        }
    }

    /// # Safety
    /// `user` is a live allocation from this arena, released exactly once.
    pub(crate) unsafe fn release(&mut self, user: *mut u8) {
        // SAFETY: the live allocation owns a valid backreference and header.
        unsafe {
            let mut block = user.sub(BACKREF).cast::<u32>().read();
            let mut size = self.size(block);
            let previous = self.previous_size(block);
            let next = block as usize + size;
            let terminal = next == self.capacity || next as u32 == self.top;
            if terminal {
                size = self.capacity - block as usize;
            } else if next < self.capacity && !self.allocated(next as u32) {
                let next = next as u32;
                size += self.size(next);
                self.remove(next);
            }
            if previous != 0 {
                let before = block - previous as u32;
                if !self.allocated(before) {
                    self.remove(before);
                    block = before;
                    size += previous;
                }
            }
            // The surviving block keeps its original predecessor; its prev
            // tag is already correct, including after merging into that block.
            self.set_word(block, 0, size as u32);
            if terminal {
                self.top = block;
            } else {
                self.update_successor(block, size);
                self.insert(block);
            }
        }
    }

    /// # Safety
    /// `user` is live, allocated with `layout`; new size satisfies GlobalAlloc's
    /// realloc contract. Failure leaves the original allocation unchanged.
    pub(crate) unsafe fn resize(
        &mut self,
        user: *mut u8,
        layout: Layout,
        new_size: usize,
    ) -> *mut u8 {
        // SAFETY: the caller supplies a live allocation with the original layout.
        unsafe {
            let block = user.sub(BACKREF).cast::<u32>().read();
            // Use allocate's same conservative alignment allowance. Shrinking
            // to the actual prefix would strand some over-aligned blocks in a
            // class too small to serve that identical layout after release.
            let Some(needed) = new_size
                .max(1)
                .checked_add(HEADER + layout.align().max(ALIGN))
                .and_then(round_block)
                .filter(|n| *n <= self.capacity)
            else {
                return ptr::null_mut();
            };
            let size = self.size(block);
            let next = block as usize + size;
            if needed <= size {
                if size - needed >= MIN_BLOCK {
                    let mut total = size;
                    if next < self.capacity && !self.allocated(next as u32) {
                        total += self.size(next as u32);
                        if next as u32 != self.top {
                            self.remove(next as u32);
                        }
                    }
                    if block as usize + total == self.capacity {
                        self.occupy_top(block, needed);
                    } else {
                        self.occupy(block, total, needed);
                    }
                }
                return user;
            }
            if next < self.capacity && !self.allocated(next as u32) {
                let total = size + self.size(next as u32);
                if total >= needed {
                    if next as u32 != self.top {
                        self.remove(next as u32);
                    }
                    if block as usize + total == self.capacity {
                        self.occupy_top(block, needed);
                    } else {
                        self.occupy(block, total, needed);
                    }
                    return user;
                }
            }
            let Ok(new_layout) = Layout::from_size_align(new_size, layout.align()) else {
                return ptr::null_mut();
            };
            let replacement = self.allocate(new_layout);
            if !replacement.is_null() {
                ptr::copy_nonoverlapping(user, replacement, layout.size().min(new_size));
                self.release(user);
            }
            replacement
        }
    }

    fn available(&self, start: usize) -> Option<usize> {
        let word = start / 64;
        let bits = self.nonempty[word] & (u64::MAX << (start % 64));
        if bits != 0 {
            return Some(word * 64 + bits.trailing_zeros() as usize);
        }
        let later = self.words & (u8::MAX << (word + 1));
        if later == 0 {
            return None;
        }
        let word = later.trailing_zeros() as usize;
        Some(word * 64 + self.nonempty[word].trailing_zeros() as usize)
    }

    // SAFETY for the helpers below: only validated, exclusively owned physical
    // blocks and their in-arena neighbor links reach them. Offsets are aligned;
    // the compile-time capacity bound makes every offset/size narrowing exact.
    unsafe fn word(&self, block: u32, field: usize) -> u32 {
        unsafe { self.base.add(block as usize + field).cast::<u32>().read() }
    }
    unsafe fn set_word(&mut self, block: u32, field: usize, value: u32) {
        unsafe {
            self.base
                .add(block as usize + field)
                .cast::<u32>()
                .write(value)
        }
    }
    unsafe fn size(&self, block: u32) -> usize {
        unsafe { (self.word(block, 0) & !7) as usize }
    }
    unsafe fn allocated(&self, block: u32) -> bool {
        unsafe { self.word(block, 0) & ALLOCATED != 0 }
    }
    unsafe fn previous_size(&self, block: u32) -> usize {
        unsafe { self.word(block, 4) as usize }
    }
    unsafe fn header(&mut self, block: u32, size: usize, previous: usize, allocated: bool) {
        unsafe {
            self.set_word(block, 0, size as u32 | u32::from(allocated));
            self.set_word(block, 4, previous as u32);
        }
    }
    unsafe fn update_successor(&mut self, block: u32, size: usize) {
        let next = block as usize + size;
        if next < self.capacity {
            unsafe { self.set_word(next as u32, 4, size as u32) }
        }
    }
    unsafe fn insert(&mut self, block: u32) {
        unsafe {
            let bin = class(self.size(block));
            let next = self.heads[bin];
            self.set_word(block, 8, NONE);
            self.set_word(block, 12, next);
            if next != NONE {
                self.set_word(next, 8, block);
            }
            self.heads[bin] = block;
            self.nonempty[bin / 64] |= 1 << (bin % 64);
            self.words |= 1 << (bin / 64);
        }
    }
    unsafe fn remove(&mut self, block: u32) {
        unsafe {
            let bin = class(self.size(block));
            let before = self.word(block, 8);
            let after = self.word(block, 12);
            if before == NONE {
                self.heads[bin] = after;
            } else {
                self.set_word(before, 12, after);
            }
            if after != NONE {
                self.set_word(after, 8, before);
            }
            if self.heads[bin] == NONE {
                self.nonempty[bin / 64] &= !(1 << (bin % 64));
                if self.nonempty[bin / 64] == 0 {
                    self.words &= !(1 << (bin / 64));
                }
            }
        }
    }
    unsafe fn occupy_top(&mut self, block: u32, needed: usize) {
        // SAFETY: this entire extent reaches the arena end and belongs to the
        // caller. Its remainder never participates in the interior free bins.
        unsafe {
            let size = self.capacity - block as usize;
            if size - needed >= MIN_BLOCK {
                self.set_word(block, 0, needed as u32 | ALLOCATED);
                let tail = block + needed as u32;
                self.header(tail, size - needed, needed, false);
                self.top = tail;
            } else {
                self.set_word(block, 0, size as u32 | ALLOCATED);
                self.top = NONE;
            }
        }
    }

    unsafe fn occupy(&mut self, block: u32, size: usize, needed: usize) {
        unsafe {
            if size - needed >= MIN_BLOCK {
                self.set_word(block, 0, needed as u32 | ALLOCATED);
                let tail = block + needed as u32;
                self.header(tail, size - needed, needed, false);
                self.update_successor(tail, size - needed);
                self.insert(tail);
            } else {
                self.set_word(block, 0, size as u32 | ALLOCATED);
                self.update_successor(block, size);
            }
        }
    }
}

fn align_up(value: usize, alignment: usize) -> Option<usize> {
    value
        .checked_add(alignment - 1)
        .map(|n| n & !(alignment - 1))
}

fn round_block(size: usize) -> Option<usize> {
    debug_assert!(size > 16);
    if size < SMALL_LIMIT {
        return align_up(size, ALIGN);
    }
    let exponent = size.ilog2();
    align_up(size, 1usize << (exponent - 3))
}

const fn class(size: usize) -> usize {
    if size < SMALL_LIMIT {
        return size / ALIGN - 1;
    }
    let exponent = size.ilog2() as usize;
    SMALL_BINS + (exponent - 10) * 8 + (size - (1 << exponent)) / (1 << (exponent - 3))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::mem::MaybeUninit;

    struct Heap {
        _bytes: Box<[MaybeUninit<u64>]>,
        arena: Arena,
    }
    impl Heap {
        fn new(bytes: usize) -> Self {
            // Large-arena tests initialize only headers and explicit payloads;
            // reserving a GiB does not require writing a GiB of fixture zeros.
            let mut storage = Box::<[u64]>::new_uninit_slice(bytes / 8);
            let mut arena = Arena::empty();
            // SAFETY: the boxed backing stays live, aligned and exclusive.
            unsafe { arena.initialize(storage.as_mut_ptr().cast(), storage.len() * 8) };
            Self {
                _bytes: storage,
                arena,
            }
        }
        fn audit(&self) {
            let arena = &self.arena;
            let mut free = BTreeSet::new();
            let mut offset = 0;
            let mut previous = 0;
            let mut was_free = false;
            // Independent physical walk must exactly agree with all bin lists.
            unsafe {
                while offset < arena.capacity {
                    let block = offset as u32;
                    let size = arena.size(block);
                    assert!(size >= MIN_BLOCK && size.is_multiple_of(ALIGN));
                    assert_eq!(arena.previous_size(block), previous);
                    assert!(offset + size <= arena.capacity);
                    let is_free = !arena.allocated(block);
                    assert!(!(was_free && is_free), "unmerged neighbors");
                    if is_free {
                        free.insert(block);
                    }
                    offset += size;
                    previous = size;
                    was_free = is_free;
                }
                assert_eq!(offset, arena.capacity);
                if arena.top != NONE {
                    assert!(free.remove(&arena.top), "end extent must be free");
                    assert_eq!(arena.top as usize + arena.size(arena.top), arena.capacity);
                } else {
                    assert!(!was_free, "free last block must be the end extent");
                }
                let mut expected_bits = [0u64; WORDS];
                let mut expected_words = 0;
                for bin in 0..BIN_COUNT {
                    let mut cursor = arena.heads[bin];
                    let mut before = NONE;
                    if cursor != NONE {
                        expected_bits[bin / 64] |= 1 << (bin % 64);
                        expected_words |= 1 << (bin / 64);
                    }
                    while cursor != NONE {
                        assert!(free.remove(&cursor), "missing or repeated free block");
                        assert_eq!(class(arena.size(cursor)), bin);
                        assert_eq!(arena.word(cursor, 8), before);
                        before = cursor;
                        cursor = arena.word(cursor, 12);
                    }
                }
                assert!(free.is_empty(), "unlisted free block");
                assert_eq!(arena.nonempty, expected_bits);
                assert_eq!(arena.words, expected_words);
            }
        }
        fn fully_recovered(&self) {
            self.audit();
            unsafe {
                assert!(!self.arena.allocated(0));
                assert_eq!(self.arena.size(0), self.arena.capacity);
                assert_eq!(self.arena.top, 0);
                assert_eq!(self.arena.words, 0);
            }
        }
    }

    fn layout(size: usize, alignment: usize) -> Layout {
        Layout::from_size_align(size, alignment).unwrap()
    }

    #[test]
    fn class_rounding_and_bitmap_boundaries() {
        let check = |size| {
            let rounded = round_block(size).unwrap();
            assert!(rounded >= size);
            assert!(rounded.is_multiple_of(ALIGN));
            if size >= SMALL_LIMIT {
                assert!(rounded - size <= size / 8);
            }
            if rounded <= MAX_CAPACITY {
                assert!(class(rounded) < BIN_COUNT);
                // Exact class starts may always serve their rounded requests.
                assert_eq!(round_block(rounded), Some(rounded));
                assert!(class(size & !(ALIGN - 1)) <= class(rounded));
            }
        };
        for size in MIN_BLOCK..=SMALL_LIMIT {
            check(size);
        }
        // Check both sides of every geometric class boundary, including each
        // power of two, without iterating over every byte of a large arena.
        for exponent in SMALL_LIMIT.ilog2()..=MAX_CAPACITY.ilog2() {
            let base = 1usize << exponent;
            let step = base / 8;
            for subdivision in 0..=8 {
                let boundary = base + subdivision * step;
                for size in boundary - ALIGN..=boundary + ALIGN {
                    if size <= MAX_CAPACITY {
                        check(size);
                    }
                }
                if boundary <= MAX_CAPACITY {
                    check(boundary + step / 2);
                }
            }
        }
        let mut sample = 0x127d_1e5a_70b6_09c3u64;
        for _ in 0..10_000 {
            sample ^= sample << 13;
            sample ^= sample >> 7;
            sample ^= sample << 17;
            check(MIN_BLOCK + sample as usize % (MAX_CAPACITY - MIN_BLOCK + 1));
        }
        let mut arena = Arena::empty();
        for index in 0..BIN_COUNT {
            arena.nonempty = [0; WORDS];
            arena.words = 1 << (index / 64);
            arena.nonempty[index / 64] = 1 << (index % 64);
            for start in 0..BIN_COUNT {
                assert_eq!(arena.available(start), (start <= index).then_some(index));
            }
        }
    }

    struct Live {
        ptr: *mut u8,
        layout: Layout,
        stamp: u8,
    }
    impl Live {
        fn fill(&self) {
            unsafe { ptr::write_bytes(self.ptr, self.stamp, self.layout.size()) }
        }
        fn check(&self) {
            assert_eq!(self.ptr.addr() % self.layout.align(), 0);
            assert!(
                unsafe { core::slice::from_raw_parts(self.ptr, self.layout.size()) }
                    .iter()
                    .all(|b| *b == self.stamp)
            );
        }
    }

    #[test]
    fn deterministic_fragmentation_and_realloc_model() {
        let mut heap = Heap::new(MAX_CAPACITY);
        let mut live: Vec<Live> = Vec::new();
        let mut seed = 0x127d_1e5a_70b6_09c3u64;
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as usize
        };
        for step in 0..6000 {
            let action = random() % 4;
            if live.is_empty() || (action < 2 && live.len() < 128) {
                let size = 1 + random() % 6000;
                let alignment = 1 << (random() % 10);
                let layout = layout(size, alignment);
                let ptr = unsafe { heap.arena.allocate(layout) };
                if !ptr.is_null() {
                    let allocation = Live {
                        ptr,
                        layout,
                        stamp: step as u8,
                    };
                    allocation.fill();
                    live.push(allocation);
                }
            } else if action == 2 {
                let i = random() % live.len();
                let allocation = live.swap_remove(i);
                allocation.check();
                unsafe { heap.arena.release(allocation.ptr) };
            } else {
                let i = random() % live.len();
                let allocation = &mut live[i];
                let size = 1 + random() % 10000;
                let ptr = unsafe { heap.arena.resize(allocation.ptr, allocation.layout, size) };
                if ptr.is_null() {
                    allocation.check();
                } else {
                    assert!(
                        unsafe {
                            core::slice::from_raw_parts(ptr, size.min(allocation.layout.size()))
                        }
                        .iter()
                        .all(|b| *b == allocation.stamp)
                    );
                    allocation.ptr = ptr;
                    allocation.layout = layout(size, allocation.layout.align());
                    allocation.fill();
                }
            }
            heap.audit();
            let mut intervals = Vec::new();
            for allocation in &live {
                allocation.check();
                intervals.push((
                    allocation.ptr.addr(),
                    allocation.ptr.addr() + allocation.layout.size(),
                ));
            }
            intervals.sort_unstable();
            assert!(intervals.windows(2).all(|pair| pair[0].1 <= pair[1].0));
        }
        for allocation in live {
            unsafe { heap.arena.release(allocation.ptr) };
        }
        heap.fully_recovered();
    }
}
