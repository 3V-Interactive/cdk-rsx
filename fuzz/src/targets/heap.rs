//! Actual ordinary/hinted Heap sequences over a pinned, bounded PageSource.
//!
//! Byte 0 selects 8..=16 provider pages. Each subsequent six-byte record is
//! [operation, live_handle, size_code, alignment_code, fill, priority_or_count].
//! Handles select modulo the current live list; incomplete operands become zero.
//! Operations: 0 allocate, 1 rewrite, 2 resize, 3 release, 4 range write,
//! 5 toggle provider refusal, 6 release all, 7 resize alignment only.
//! Both heap policies execute every input with independent fresh state.
//!
//! Heap has no public native zeroed-allocation/grow-zeroed facade. Zero fills
//! below are harness initialization, not a test of a nonexistent SDK entrypoint.
//! Resize checks the initialized prefix before initializing any new tail.

use crate::{MAX_STEPS, input::Input};
use cdk_rsx_platform::{
    allocation::WritePriority,
    transient::{AllocatorHeap, Heap, HintedHeap, PAGE, PageSource},
};
use core::{alloc::Layout, ptr::NonNull};

const MIN_PAGES: usize = 8;
const MAX_PAGES: usize = 16;
const MAX_LIVE: usize = 16;
const BACKING_ALIGNMENT: usize = 16 * PAGE;

// Requested sizes, independent of the implementation's class/stride mapping.
const SIZES: &[usize] = &[
    1,
    7,
    8,
    9,
    15,
    16,
    17,
    23,
    24,
    25,
    31,
    32,
    33,
    47,
    48,
    49,
    63,
    64,
    65,
    95,
    96,
    97,
    127,
    128,
    129,
    191,
    192,
    193,
    255,
    256,
    257,
    383,
    384,
    385,
    511,
    512,
    513,
    767,
    768,
    769,
    1023,
    1024,
    1025,
    1535,
    1536,
    1537,
    2047,
    2048,
    2049,
    3071,
    3072,
    3073,
    4095,
    4096,
    4097,
    8191,
    8192,
    8193,
    16_383,
    16_384,
    16_385,
    32_767,
    32_768,
    32_769,
    PAGE - 1,
    PAGE,
    PAGE + 1,
    2 * PAGE - 1,
    2 * PAGE,
    2 * PAGE + 1,
];
const ALIGNMENTS: &[usize] = &[
    1,
    2,
    4,
    8,
    16,
    32,
    64,
    128,
    256,
    512,
    4096,
    PAGE,
    2 * PAGE,
    4 * PAGE,
];

struct Source {
    base: NonNull<u8>,
    backing: Layout,
    pages: usize,
    occupied: [bool; MAX_PAGES],
    // Only an issued run's first page holds its exact count.
    runs: [usize; MAX_PAGES],
    refuse: bool,
    issued: usize,
    returned: usize,
    issued_pages: usize,
    returned_pages: usize,
}

impl Source {
    fn new(pages: usize) -> Self {
        assert!((MIN_PAGES..=MAX_PAGES).contains(&pages));
        let backing = Layout::from_size_align(pages * PAGE, BACKING_ALIGNMENT).unwrap();
        let pointer = unsafe { std::alloc::alloc(backing) };
        let base = NonNull::new(pointer).unwrap_or_else(|| std::alloc::handle_alloc_error(backing));
        // This happens before any run is issued. Released runs are left dirty.
        unsafe { base.as_ptr().write_bytes(0xa5, backing.size()) };
        Self {
            base,
            backing,
            pages,
            occupied: [false; MAX_PAGES],
            runs: [0; MAX_PAGES],
            refuse: false,
            issued: 0,
            returned: 0,
            issued_pages: 0,
            returned_pages: 0,
        }
    }

    fn consistent(&self) {
        let mut expected = [false; MAX_PAGES];
        for (start, &count) in self.runs.iter().enumerate() {
            if count == 0 {
                continue;
            }
            let end = start.checked_add(count).unwrap();
            assert!(end <= self.pages, "provider run exceeds its backing");
            for page in &mut expected[start..end] {
                assert!(!*page, "provider issued overlapping runs");
                *page = true;
            }
        }
        assert_eq!(
            self.occupied, expected,
            "provider ownership ledgers disagree"
        );
    }

    fn contains_live(&self, pointer: NonNull<u8>, size: usize) -> bool {
        let Some(start) = pointer
            .as_ptr()
            .addr()
            .checked_sub(self.base.as_ptr().addr())
        else {
            return false;
        };
        let Some(end) = start.checked_add(size) else {
            return false;
        };
        if size == 0 || end > self.backing.size() {
            return false;
        }
        self.runs.iter().enumerate().any(|(page, &count)| {
            count != 0 && page * PAGE <= start && end <= (page + count) * PAGE
        })
    }

    fn empty(&self) {
        self.consistent();
        assert!(
            self.runs.iter().all(|&count| count == 0),
            "Heap leaked an issued run"
        );
        assert!(self.occupied.iter().all(|&used| !used));
        assert_eq!(
            self.issued, self.returned,
            "provider run was not returned exactly once"
        );
        assert_eq!(self.issued_pages, self.returned_pages);
    }
}

// One Global allocation owns the entire aligned address-space object. The
// exact ledger excludes all live runs, and neither allocation nor release
// reenters Heap or modifies issued payload/header bytes.
unsafe impl PageSource for Source {
    unsafe fn allocate_pages(
        &mut self,
        count: usize,
        alignment_pages: usize,
    ) -> Option<NonNull<u8>> {
        self.consistent();
        assert!(count != 0 && alignment_pages.is_power_of_two());
        if self.refuse || count > self.pages {
            return None;
        }
        let alignment = alignment_pages.checked_mul(PAGE)?;
        let start = (0..=self.pages - count).find(|&start| {
            let address = self.base.as_ptr().addr() + start * PAGE;
            address.is_multiple_of(alignment)
                && self.occupied[start..start + count]
                    .iter()
                    .all(|&used| !used)
        })?;
        assert_eq!(self.runs[start], 0);
        self.runs[start] = count;
        self.occupied[start..start + count].fill(true);
        self.issued += 1;
        self.issued_pages += count;
        self.consistent();
        Some(unsafe { NonNull::new_unchecked(self.base.as_ptr().add(start * PAGE)) })
    }

    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
        self.consistent();
        let offset = base
            .as_ptr()
            .addr()
            .checked_sub(self.base.as_ptr().addr())
            .expect("returned run precedes provider backing");
        assert!(offset < self.backing.size() && offset.is_multiple_of(PAGE));
        let start = offset / PAGE;
        let end = start
            .checked_add(count)
            .expect("returned run count overflow");
        assert!(count != 0 && end <= self.pages);
        assert_eq!(
            self.runs[start], count,
            "release must name an exact issued base/count"
        );
        assert!(self.occupied[start..end].iter().all(|&used| used));
        self.runs[start] = 0;
        self.occupied[start..end].fill(false);
        self.returned += 1;
        self.returned_pages += count;
        // No poisoning: stale bytes remain, but the ledger revokes their run.
        self.consistent();
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        // Failure unwinds discard this entire input. Normal completion checks
        // empty() explicitly; Drop must not add a second panic on a bad input.
        unsafe { std::alloc::dealloc(self.base.as_ptr(), self.backing) };
    }
}

struct Live {
    pointer: NonNull<u8>,
    layout: Layout,
    bytes: Vec<u8>,
}

fn layout(size: u8, alignment: u8) -> Layout {
    Layout::from_size_align(
        SIZES[size as usize % SIZES.len()],
        ALIGNMENTS[alignment as usize % ALIGNMENTS.len()],
    )
    .unwrap()
}

fn pattern(index: usize, fill: u8) -> u8 {
    if fill == 0 {
        0
    } else {
        fill.wrapping_add((index as u8).wrapping_mul(37))
            .rotate_left(((index >> 3) & 7) as u32)
    }
}

fn selected(handle: u8, live: &[Live]) -> Option<usize> {
    if live.is_empty() {
        None
    } else {
        Some(handle as usize % live.len())
    }
}

fn candidate(
    source: &Source,
    live: &[Live],
    skip: Option<usize>,
    pointer: NonNull<u8>,
    layout: Layout,
) {
    assert_eq!(
        pointer.as_ptr().addr() % layout.align(),
        0,
        "Heap returned a misaligned pointer"
    );
    assert!(
        source.contains_live(pointer, layout.size()),
        "payload is outside a currently issued provider run"
    );
    let start = pointer.as_ptr().addr();
    let end = start.checked_add(layout.size()).unwrap();
    for (index, other) in live.iter().enumerate() {
        if Some(index) == skip {
            continue;
        }
        let other_start = other.pointer.as_ptr().addr();
        let other_end = other_start.checked_add(other.layout.size()).unwrap();
        assert!(
            end <= other_start || other_end <= start,
            "live requested payloads overlap"
        );
    }
}

fn survivors(source: &Source, live: &[Live]) {
    source.consistent();
    for (index, item) in live.iter().enumerate() {
        assert_eq!(item.layout.size(), item.bytes.len());
        // Check current ownership before touching a byte: freed pages remain
        // physically allocated, so addressability or ASan alone is insufficient.
        candidate(source, live, Some(index), item.pointer, item.layout);
        let actual =
            unsafe { core::slice::from_raw_parts(item.pointer.as_ptr(), item.bytes.len()) };
        assert!(
            actual == item.bytes.as_slice(),
            "Heap changed an initialized live payload"
        );
    }
}

fn drain<const B: usize, const P: usize>(
    heap: &mut AllocatorHeap<B, P>,
    source: &mut Source,
    live: &mut Vec<Live>,
) {
    while let Some(item) = live.pop() {
        unsafe { heap.release(source, item.pointer.as_ptr(), item.layout) };
        survivors(source, live);
    }
    source.empty();
}

fn resize<const B: usize, const P: usize>(
    heap: &mut AllocatorHeap<B, P>,
    source: &mut Source,
    live: &mut [Live],
    index: usize,
    next: Layout,
    fill: u8,
) {
    let old_pointer = live[index].pointer;
    let old_layout = live[index].layout;
    let result = unsafe { heap.resize_layout(source, old_pointer.as_ptr(), old_layout, next) };
    let Some(pointer) = NonNull::new(result) else {
        // Keep the exact old pointer/layout/shadow. The following survivor
        // pass verifies failure preserves its ownership and complete payload.
        return;
    };
    candidate(source, live, Some(index), pointer, next);
    let item = &mut live[index];
    let preserved = old_layout.size().min(next.size());
    let prefix = unsafe { core::slice::from_raw_parts(pointer.as_ptr(), preserved) };
    assert!(
        prefix == &item.bytes[..preserved],
        "resize lost its initialized prefix"
    );
    item.bytes.resize(next.size(), 0);
    for offset in preserved..next.size() {
        item.bytes[offset] = pattern(offset, fill);
    }
    if next.size() > preserved {
        // The SDK does not promise a zeroed growth tail. Initialize it before
        // any full-payload read, without touching bytes outside the new Layout.
        unsafe {
            core::ptr::copy_nonoverlapping(
                item.bytes.as_ptr().add(preserved),
                pointer.as_ptr().add(preserved),
                next.size() - preserved,
            )
        };
    }
    item.pointer = pointer;
    item.layout = next;
}

fn exercise<const B: usize, const P: usize>(
    heap: &mut AllocatorHeap<B, P>,
    source: &mut Source,
    data: &[u8],
) {
    let mut input = Input::new(data);
    input.byte(); // Provider budget was already selected from this byte.
    let mut live = Vec::<Live>::with_capacity(MAX_LIVE);
    for _ in 0..MAX_STEPS {
        let Some(operation) = input.next() else {
            break;
        };
        let handle = input.byte();
        let size = input.byte();
        let alignment = input.byte();
        let fill = input.byte();
        let extra = input.byte();
        survivors(source, &live);
        match operation & 7 {
            0 if live.len() < MAX_LIVE => {
                let requested = layout(size, alignment);
                let pointer = unsafe { heap.allocate(source, requested, WritePriority(extra)) };
                if let Some(pointer) = NonNull::new(pointer) {
                    candidate(source, &live, None, pointer, requested);
                    let bytes: Vec<u8> = (0..requested.size()).map(|i| pattern(i, fill)).collect();
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            bytes.as_ptr(),
                            pointer.as_ptr(),
                            bytes.len(),
                        )
                    };
                    live.push(Live {
                        pointer,
                        layout: requested,
                        bytes,
                    });
                }
            }
            1 => {
                if let Some(index) = selected(handle, &live) {
                    let item = &mut live[index];
                    for (offset, byte) in item.bytes.iter_mut().enumerate() {
                        *byte = pattern(offset, fill);
                    }
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            item.bytes.as_ptr(),
                            item.pointer.as_ptr(),
                            item.bytes.len(),
                        )
                    };
                }
            }
            2 | 7 => {
                if let Some(index) = selected(handle, &live) {
                    let next = if operation & 7 == 7 {
                        Layout::from_size_align(
                            live[index].layout.size(),
                            ALIGNMENTS[alignment as usize % ALIGNMENTS.len()],
                        )
                        .unwrap()
                    } else {
                        layout(size, alignment)
                    };
                    resize(heap, source, &mut live, index, next, fill);
                }
            }
            3 => {
                if let Some(index) = selected(handle, &live) {
                    let item = live.swap_remove(index);
                    unsafe { heap.release(source, item.pointer.as_ptr(), item.layout) };
                }
            }
            4 => {
                if let Some(index) = selected(handle, &live) {
                    let item = &mut live[index];
                    let start = u16::from_le_bytes([size, alignment]) as usize % item.bytes.len();
                    let remaining = item.bytes.len() - start;
                    let count = if extra == 0 {
                        remaining
                    } else {
                        1 + extra as usize % remaining
                    };
                    for offset in start..start + count {
                        item.bytes[offset] = pattern(offset, fill);
                    }
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            item.bytes.as_ptr().add(start),
                            item.pointer.as_ptr().add(start),
                            count,
                        )
                    };
                }
            }
            5 => source.refuse = handle & 1 != 0,
            6 => drain(heap, source, &mut live),
            _ => {}
        }
        survivors(source, &live);
    }
    drain(heap, source, &mut live);
}

pub fn run(data: &[u8]) {
    let mut header = Input::new(data);
    let pages = MIN_PAGES + header.byte() as usize % (MAX_PAGES - MIN_PAGES + 1);
    {
        let mut source = Source::new(pages);
        let mut heap = Heap::empty();
        exercise(&mut heap, &mut source, data);
        source.empty();
    }
    {
        let mut source = Source::new(pages);
        let mut heap = HintedHeap::empty();
        exercise(&mut heap, &mut source, data);
        source.empty();
    }
}
