//! Allocation engine over an explicit provider of pinned 64 KiB pages.
//!
//! Small allocations have no per-object header or external descriptor. Their
//! `Layout` determines a slot class and aligned span; the span header and free
//! slots live in the same page as the payload. Optional numeric priorities
//! select three coarse slab bands for Nyxus. Write-hot spans occupy separate
//! pages; mixed/default and read-mostly spans share pages. Global ignores hints.
//! Layouts up to 16 KiB with alignment at most 32 bytes
//! use these spans. Large or more-aligned allocations own direct page runs.
//! Only wholly empty pages return to the provider; no band reserves capacity.
//! Exact power-of-two payloads may leave padding in their compact spans, and
//! over-aligned tiny allocations use a whole page. These are space tradeoffs,
//! not hidden fixed quotas. Nothing is reset at message or priority-scope boundaries.
//! Buddy availability stays in each page's reserved header. Global free bins
//! contain each nonexhausted page once, by its largest available buddy order.
use crate::allocation::WritePriority;
use core::{
    alloc::Layout,
    ptr::{self, NonNull},
};

pub const PAGE: usize = 65_536;
/// Exact source-qualified Heap algorithms, not retained state.
pub const RECIPE_SOURCE: &str = include_str!("transient.rs");
const MIN_BLOCK: usize = 256;
const PAGE_HEADER: usize = 512;
const ORDERS: usize = 8; // 256 through 32768; the page header occupies the first 512 B.
const CLASSES: usize = 77;
const BANDS: usize = 3;
const PAGE_BANDS: usize = 2;
const fn page_band<const PAGE_BANDS: usize>(band: usize) -> usize {
    if PAGE_BANDS == 1 || band == 0 { 0 } else { 1 }
}
const SMALL_MAX: usize = 16_384;
const NO_SLOT: u16 = u16::MAX;
const CELLS: usize = PAGE / MIN_BLOCK;
const TREE_BITS: usize = 2 * CELLS - 2;
const TREE_WORDS: usize = TREE_BITS.div_ceil(u64::BITS as usize);

/// Exclusive ownership of whole, absolutely aligned pages in one domain.
///
/// # Safety
/// Each successful allocation must return a disjoint, writable run backed by
/// one address-space object, with `count * PAGE` addressable bytes and alignment
/// `alignment_pages * PAGE`. Runs remain pinned and retain their bytes until
/// explicitly released. They must exclude statics, provider metadata, bootstrap
/// and every other live allocation domain. Methods must not reenter this allocator.
/// Release must accept the exact base/count of a currently owned run. The source
/// may reuse released bytes without zeroing them; `alloc_zeroed` must zero the
/// requested allocation itself. All counts and alignments passed here are
/// nonzero, with a power-of-two alignment.
pub unsafe trait PageSource {
    unsafe fn allocate_pages(
        &mut self,
        count: usize,
        alignment_pages: usize,
    ) -> Option<NonNull<u8>>;
    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize);
}

#[repr(C)]
struct PageHeader {
    previous: *mut PageHeader,
    next: *mut PageHeader,
    // One bit per possible free buddy node, grouped from order zero upwards.
    // Reserved nodes stay zero. The eight words hold all 510 possible nodes.
    free: [u64; TREE_WORDS],
    live_spans: u16,
    available: u8,
    nonempty_words: u8,
    band: u8,
}
// Accepted small layouts include 32-byte alignment. Preserve that payload
// origin after intrusive links narrow, without changing class/stride geometry.
const SLAB_RESERVED: usize = 32 - (2 * core::mem::size_of::<*mut ()>() + 7);
#[repr(C, align(16))]
struct Slab {
    previous: *mut Slab,
    next: *mut Slab,
    free: u16,
    bump: u16,
    live: u16,
    domain: u8,
    reserved: [u8; SLAB_RESERVED],
}
const SLAB_HEADER: usize = core::mem::size_of::<Slab>();
const _: () = {
    assert!(core::mem::size_of::<PageHeader>() <= PAGE_HEADER);
    assert!(SLAB_HEADER == 32);
    assert!(core::mem::offset_of!(Slab, reserved) + SLAB_RESERVED == SLAB_HEADER);
    assert!(SLAB_HEADER.is_multiple_of(32));
    assert!(MIN_BLOCK.is_multiple_of(core::mem::align_of::<Slab>()));
    assert!(PAGE_HEADER.is_multiple_of(core::mem::align_of::<PageHeader>()));
    assert!(PAGE.is_power_of_two() && MIN_BLOCK.is_power_of_two());
    assert!(PAGE_HEADER == 2 * MIN_BLOCK);
    assert!(ORDERS == CELLS.trailing_zeros() as usize);
    assert!(ORDERS <= u8::BITS as usize && TREE_WORDS <= u8::BITS as usize);
    assert!(TREE_BITS <= 512 && PAGE_HEADER <= MIN_BLOCK << (ORDERS - 1));
    assert!((PAGE - PAGE_HEADER) / MIN_BLOCK <= u16::MAX as usize);
    let mut order = 0;
    while order < ORDERS {
        let start = tree_start(order);
        let nodes = CELLS >> order;
        assert!(start + nodes <= TREE_BITS);
        assert!(order_word_mask(order).count_ones() as usize == nodes.div_ceil(64));
        let mut node = 0;
        while node < nodes {
            let bit = tree_index(node * block_bytes(order), order);
            assert!(bit == start + node && bit / 64 < TREE_WORDS);
            assert!(order_word_mask(order) & (1 << (bit / 64)) != 0);
            assert!(order_bit_mask(order) & (1 << (bit % 64)) != 0);
            node += 1;
        }
        order += 1;
    }
};

/// The ordinary Global policy keeps its exact compact control dimensions.
pub type Heap = AllocatorHeap<2, 1>;
/// Write-hot page isolation for explicit retained allocations. Mixed/default
/// and read-mostly allocations share capacity; hints never govern ownership.
pub type HintedHeap = AllocatorHeap<BANDS, PAGE_BANDS>;

pub struct AllocatorHeap<const BANDS: usize, const PAGE_BANDS: usize> {
    partial: [[*mut Slab; CLASSES]; BANDS],
    pages: [[*mut PageHeader; ORDERS]; PAGE_BANDS],
}
/// Complete physical type roots used by the retained allocator's compiled ABI
/// guard, including exhausted pages reached from live slots by address arithmetic
/// while absent from the free-page bins.
#[allow(dead_code)]
pub const fn physical_types() -> [core::any::TypeId; 3] {
    [
        core::any::TypeId::of::<HintedHeap>(),
        core::any::TypeId::of::<Slab>(),
        core::any::TypeId::of::<PageHeader>(),
    ]
}

impl<const BANDS: usize, const PAGE_BANDS: usize> AllocatorHeap<BANDS, PAGE_BANDS> {
    pub const fn empty() -> Self {
        assert!((BANDS == 2 && PAGE_BANDS == 1) || (BANDS == 3 && PAGE_BANDS == 2));
        Self {
            partial: [[ptr::null_mut(); CLASSES]; BANDS],
            pages: [[ptr::null_mut(); ORDERS]; PAGE_BANDS],
        }
    }

    /// `source` must remain the same ownership domain for this heap's lifetime.
    pub unsafe fn allocate(
        &mut self,
        source: &mut impl PageSource,
        layout: Layout,
        priority: WritePriority,
    ) -> *mut u8 {
        if let Some(class) = small_class(layout) {
            let domain = if BANDS == 2 { 0 } else { priority.band() };
            let mut slab = self.partial[domain][class];
            if slab.is_null() {
                let Some(block) = (unsafe { self.acquire_span(source, span_order(class), domain) })
                else {
                    return ptr::null_mut();
                };
                slab = block.cast::<Slab>();
                unsafe {
                    slab.write(Slab {
                        previous: ptr::null_mut(),
                        next: ptr::null_mut(),
                        free: NO_SLOT,
                        bump: 0,
                        live: 0,
                        domain: domain as u8,
                        reserved: [0; SLAB_RESERVED],
                    });
                    self.link_slab(slab, class);
                }
            }
            let stride = stride(class);
            let index;
            unsafe {
                if (*slab).free != NO_SLOT {
                    index = (*slab).free;
                    let cell = slab.cast::<u8>().add(SLAB_HEADER + index as usize * stride);
                    (*slab).free = cell.cast::<u16>().read();
                } else {
                    index = (*slab).bump;
                    (*slab).bump += 1;
                }
                (*slab).live += 1;
                if (*slab).live as usize == slots(class) {
                    self.unlink_slab(slab, class);
                }
                slab.cast::<u8>().add(SLAB_HEADER + index as usize * stride)
            }
        } else {
            let Some((count, alignment)) = run_geometry(layout) else {
                return ptr::null_mut();
            };
            unsafe {
                source
                    .allocate_pages(count, alignment)
                    .map_or(ptr::null_mut(), NonNull::as_ptr)
            }
        }
    }

    /// `pointer` and `layout` must identify a live allocation from this heap.
    pub unsafe fn release(
        &mut self,
        source: &mut impl PageSource,
        pointer: *mut u8,
        layout: Layout,
    ) {
        if let Some(class) = small_class(layout) {
            let slab = span_base(pointer, class).cast::<Slab>();
            unsafe {
                let was_full = (*slab).live as usize == slots(class);
                (*slab).live -= 1;
                if (*slab).live == 0 {
                    if !was_full {
                        self.unlink_slab(slab, class);
                    }
                    self.release_span(source, slab.cast(), span_order(class));
                } else {
                    let index = (pointer.addr() - slab.addr() - SLAB_HEADER) / stride(class);
                    pointer.cast::<u16>().write((*slab).free);
                    (*slab).free = index as u16;
                    if was_full {
                        self.link_slab(slab, class);
                    }
                }
            }
        } else {
            let (count, _) = run_geometry(layout).expect("live allocation has valid geometry");
            unsafe {
                source.release_pages(NonNull::new_unchecked(pointer), count);
            }
        }
    }

    /// Reallocate without changing the old allocation on failure. The caller
    /// supplies its actual layout; only byte capacity within that layout is read.
    pub unsafe fn resize(
        &mut self,
        source: &mut impl PageSource,
        pointer: *mut u8,
        old: Layout,
        new_size: usize,
    ) -> *mut u8 {
        let Ok(new) = Layout::from_size_align(new_size, old.align()) else {
            return ptr::null_mut();
        };
        unsafe { self.resize_layout(source, pointer, old, new) }
    }

    /// Resize including alignment changes, preserving the recorded slab band.
    /// Direct runs have no placement metadata and are deliberately unbanded.
    /// Hints are best effort: a later direct-to-small resize uses the default.
    pub unsafe fn resize_layout(
        &mut self,
        source: &mut impl PageSource,
        pointer: *mut u8,
        old: Layout,
        new: Layout,
    ) -> *mut u8 {
        let previous = small_class(old);
        let next = small_class(new);
        if previous.is_some() && previous == next {
            return pointer;
        }
        if previous.is_none() && next.is_none() && run_geometry(old) == run_geometry(new) {
            return pointer;
        }
        // The unbanded Global/control policy never needs origin conversion.
        // Keep its resize path independent of the optional Nyxus context.
        let priority = if BANDS == 2 {
            WritePriority::MIXED
        } else {
            previous.map_or(WritePriority::MIXED, |class| unsafe {
                WritePriority::from_band(
                    (*span_base(pointer, class).cast::<Slab>()).domain as usize,
                )
            })
        };
        let result = unsafe { self.allocate(source, new, priority) };
        if !result.is_null() {
            unsafe {
                ptr::copy_nonoverlapping(pointer, result, old.size().min(new.size()));
                self.release(source, pointer, old);
            }
        }
        result
    }

    unsafe fn link_slab(&mut self, slab: *mut Slab, class: usize) {
        unsafe {
            let head = &mut self.partial[(*slab).domain as usize][class];
            (*slab).previous = ptr::null_mut();
            (*slab).next = *head;
            if !(*head).is_null() {
                (**head).previous = slab;
            }
            *head = slab;
        }
    }
    unsafe fn unlink_slab(&mut self, slab: *mut Slab, class: usize) {
        unsafe {
            let previous = (*slab).previous;
            let next = (*slab).next;
            if previous.is_null() {
                self.partial[(*slab).domain as usize][class] = next;
            } else {
                (*previous).next = next;
            }
            if !next.is_null() {
                (*next).previous = previous;
            }
        }
    }

    unsafe fn acquire_span(
        &mut self,
        source: &mut impl PageSource,
        order: usize,
        band: usize,
    ) -> Option<*mut u8> {
        let band = page_band::<PAGE_BANDS>(band);
        let mut previous_bin = order;
        while previous_bin < ORDERS && self.pages[band][previous_bin].is_null() {
            previous_bin += 1;
        }
        let page = if previous_bin == ORDERS {
            let page = unsafe { source.allocate_pages(1, 1)? }
                .as_ptr()
                .cast::<PageHeader>();
            unsafe {
                page.write(PageHeader {
                    previous: ptr::null_mut(),
                    next: ptr::null_mut(),
                    free: INITIAL_FREE,
                    live_spans: 0,
                    available: ((1u16 << ORDERS) - 2) as u8,
                    nonempty_words: INITIAL_WORDS,
                    band: band as u8,
                });
            }
            page
        } else {
            self.pages[band][previous_bin]
        };
        unsafe {
            let mut found = ((*page).available & (u8::MAX << order)).trailing_zeros() as usize;
            let word = ((*page).nonempty_words & order_word_mask(found)).trailing_zeros() as usize;
            let bit = ((*page).free[word] & order_bit_mask(found)).trailing_zeros() as usize;
            let offset = (word * 64 + bit - tree_start(found)) * block_bytes(found);
            clear_free(page, offset, found);
            while found > order {
                found -= 1;
                set_free(page, offset + block_bytes(found), found);
            }
            (*page).live_spans += 1;
            self.rebin_page(page, previous_bin);
            Some(page.cast::<u8>().add(offset))
        }
    }

    unsafe fn release_span(
        &mut self,
        source: &mut impl PageSource,
        block: *mut u8,
        mut order: usize,
    ) {
        let page = page_base(block);
        unsafe {
            let previous_bin = largest_order((*page).available);
            (*page).live_spans -= 1;
            if (*page).live_spans == 0 {
                if previous_bin != ORDERS {
                    self.unlink_page(page, previous_bin);
                }
                source.release_pages(NonNull::new_unchecked(page.cast()), 1);
                return;
            }
            let mut offset = block.addr() - page.addr();
            while order + 1 < ORDERS {
                let buddy_offset = offset ^ block_bytes(order);
                let bit = tree_index(buddy_offset, order);
                if (*page).free[bit / 64] & (1 << (bit % 64)) == 0 {
                    break;
                }
                clear_free(page, buddy_offset, order);
                offset = offset.min(buddy_offset);
                order += 1;
            }
            set_free(page, offset, order);
            self.rebin_page(page, previous_bin);
        }
    }

    unsafe fn rebin_page(&mut self, page: *mut PageHeader, previous: usize) {
        unsafe {
            let next = largest_order((*page).available);
            if previous != next {
                if previous != ORDERS {
                    self.unlink_page(page, previous);
                }
                if next != ORDERS {
                    self.link_page(page, next);
                }
            }
        }
    }
    unsafe fn link_page(&mut self, page: *mut PageHeader, order: usize) {
        unsafe {
            let band = (*page).band as usize;
            (*page).previous = ptr::null_mut();
            (*page).next = self.pages[band][order];
            if !self.pages[band][order].is_null() {
                (*self.pages[band][order]).previous = page;
            }
            self.pages[band][order] = page;
        }
    }
    unsafe fn unlink_page(&mut self, page: *mut PageHeader, order: usize) {
        unsafe {
            let previous = (*page).previous;
            let next = (*page).next;
            if previous.is_null() {
                self.pages[(*page).band as usize][order] = next;
            } else {
                (*previous).next = next;
            }
            if !next.is_null() {
                (*next).previous = previous;
            }
        }
    }
}

const fn tree_start(order: usize) -> usize {
    2 * CELLS - ((2 * CELLS) >> order)
}
const fn tree_index(offset: usize, order: usize) -> usize {
    tree_start(order) + offset / block_bytes(order)
}
const fn order_word_mask(order: usize) -> u8 {
    let count = (CELLS >> order).div_ceil(64);
    (((1u16 << count) - 1) << (tree_start(order) / 64)) as u8
}
const fn order_bit_mask(order: usize) -> u64 {
    let nodes = CELLS >> order;
    if nodes >= 64 {
        u64::MAX
    } else {
        ((1u64 << nodes) - 1) << (tree_start(order) % 64)
    }
}
const INITIAL_FREE: [u64; TREE_WORDS] = {
    let mut free = [0; TREE_WORDS];
    let mut order = 1;
    while order < ORDERS {
        let bit = tree_index(block_bytes(order), order);
        free[bit / 64] |= 1 << (bit % 64);
        order += 1;
    }
    free
};
const INITIAL_WORDS: u8 = {
    let mut summary = 0;
    let mut word = 0;
    while word < TREE_WORDS {
        if INITIAL_FREE[word] != 0 {
            summary |= 1 << word;
        }
        word += 1;
    }
    summary
};
fn largest_order(available: u8) -> usize {
    if available == 0 {
        ORDERS
    } else {
        (u8::BITS - 1 - available.leading_zeros()) as usize
    }
}
unsafe fn set_free(page: *mut PageHeader, offset: usize, order: usize) {
    let bit = tree_index(offset, order);
    unsafe {
        (*page).free[bit / 64] |= 1 << (bit % 64);
        (*page).nonempty_words |= 1 << (bit / 64);
        (*page).available |= 1 << order;
    }
}
unsafe fn clear_free(page: *mut PageHeader, offset: usize, order: usize) {
    let bit = tree_index(offset, order);
    unsafe {
        let word = &mut (*page).free[bit / 64];
        *word &= !(1 << (bit % 64));
        if *word == 0 {
            (*page).nonempty_words &= !(1 << (bit / 64));
        }
        let remains = if order <= 2 {
            (*page).nonempty_words & order_word_mask(order) != 0
        } else {
            *word & order_bit_mask(order) != 0
        };
        if !remains {
            (*page).available &= !(1 << order);
        }
    }
}

fn small_class(layout: Layout) -> Option<usize> {
    let size = layout.size().max(1);
    if size > SMALL_MAX || layout.align() > 32 {
        return None;
    }
    let size = size.next_multiple_of(layout.align());
    if size <= 128 {
        return Some(size.div_ceil(8) - 1);
    }
    let exponent = (usize::BITS - 1 - (size - 1).leading_zeros()) as usize;
    let step = 1 << (exponent - 3);
    let position = (size - (1 << exponent)).div_ceil(step) - 1;
    if exponent < 9 {
        return Some(16 + (exponent - 7) * 8 + position);
    }
    // Leave room for the local header before each large power-of-two boundary.
    // Exact power-of-two requests keep their own following class.
    let position = if position == 7 && size > (1 << (exponent + 1)) - SLAB_HEADER {
        8
    } else {
        position
    };
    Some(32 + (exponent - 9) * 9 + position)
}
fn stride(class: usize) -> usize {
    if class < 16 {
        (class + 1) * 8
    } else if class < 32 {
        (9 + (class - 16) % 8) << (4 + (class - 16) / 8)
    } else {
        let group = (class - 32) / 9;
        match (class - 32) % 9 {
            7 => (1024 << group) - SLAB_HEADER,
            8 => 1024 << group,
            position => (9 + position) << (6 + group),
        }
    }
}
fn span_bytes(class: usize) -> usize {
    let stride = stride(class);
    (SLAB_HEADER + stride * if stride <= 4096 { 2 } else { 1 })
        .next_power_of_two()
        .max(MIN_BLOCK)
}
fn span_order(class: usize) -> usize {
    (span_bytes(class) / MIN_BLOCK).trailing_zeros() as usize
}
fn slots(class: usize) -> usize {
    (span_bytes(class) - SLAB_HEADER) / stride(class)
}
const fn block_bytes(order: usize) -> usize {
    MIN_BLOCK << order
}
fn page_base(pointer: *mut u8) -> *mut PageHeader {
    pointer.with_addr(pointer.addr() & !(PAGE - 1)).cast()
}
fn span_base(pointer: *mut u8, class: usize) -> *mut u8 {
    pointer.with_addr(pointer.addr() & !(span_bytes(class) - 1))
}
fn run_geometry(layout: Layout) -> Option<(usize, usize)> {
    let bytes = layout.size().max(1).checked_add(PAGE - 1)?;
    let count = bytes / PAGE;
    // PageSource's owned run is also used as the provenance of the user slice.
    if count.checked_mul(PAGE)? > isize::MAX as usize {
        return None;
    }
    Some((count, layout.align().max(PAGE) / PAGE))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct Source {
        base: NonNull<u8>,
        layout: Layout,
        occupied: Vec<bool>,
        runs: BTreeMap<usize, usize>,
        calls: usize,
        peak: usize,
    }
    impl Source {
        fn new(pages: usize) -> Self {
            let layout = Layout::from_size_align(pages * PAGE, 16 * PAGE).unwrap();
            let base = NonNull::new(unsafe { std::alloc::alloc(layout) }).unwrap();
            unsafe {
                base.as_ptr().write_bytes(0xd7, layout.size());
            }
            Self {
                base,
                layout,
                occupied: vec![false; pages],
                runs: BTreeMap::new(),
                calls: 0,
                peak: 0,
            }
        }
        fn used(&self) -> usize {
            self.occupied.iter().filter(|&&v| v).count()
        }
        fn empty<const B: usize, const P: usize>(&self, heap: &AllocatorHeap<B, P>) {
            assert!(self.runs.is_empty());
            assert_eq!(self.used(), 0);
            assert!(heap.pages.iter().flatten().all(|p| p.is_null()));
            assert!(heap.partial.iter().flatten().all(|p| p.is_null()));
        }
        fn offset(&self, p: *mut u8) -> usize {
            p.addr() - self.base.as_ptr().addr()
        }
    }
    unsafe impl PageSource for Source {
        unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
            self.calls += 1;
            assert!(count > 0 && alignment.is_power_of_two());
            if count > self.occupied.len() {
                return None;
            }
            let start = (0..=self.occupied.len() - count).find(|&i| {
                let address = self.base.as_ptr().addr() + i * PAGE;
                address.is_multiple_of(alignment * PAGE)
                    && self.occupied[i..i + count].iter().all(|v| !v)
            })?;
            self.occupied[start..start + count].fill(true);
            assert_eq!(self.runs.insert(start, count), None);
            self.peak = self.peak.max(self.used());
            Some(unsafe { NonNull::new_unchecked(self.base.as_ptr().add(start * PAGE)) })
        }
        unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
            let offset = self.offset(base.as_ptr());
            assert_eq!(offset % PAGE, 0);
            let start = offset / PAGE;
            assert_eq!(self.runs.remove(&start), Some(count));
            assert!(self.occupied[start..start + count].iter().all(|&v| v));
            self.occupied[start..start + count].fill(false);
            // Released headers/payload are deliberately dirty on the next reuse.
            unsafe {
                base.as_ptr().write_bytes(0xd7, count * PAGE);
            }
        }
    }
    impl Drop for Source {
        fn drop(&mut self) {
            unsafe {
                std::alloc::dealloc(self.base.as_ptr(), self.layout);
            }
        }
    }
    fn layout(size: usize) -> Layout {
        Layout::from_size_align(size, 8).unwrap()
    }
    unsafe fn fill(p: *mut u8, n: usize, value: u8) {
        unsafe {
            p.write_bytes(value, n);
        }
    }
    unsafe fn check(p: *mut u8, n: usize, value: u8) {
        assert!(
            unsafe { core::slice::from_raw_parts(p, n) }
                .iter()
                .all(|&b| b == value)
        );
    }

    #[test]
    fn global_geometry_and_origin_ignore_optional_nyxus_context() {
        let mut source = Source::new(8);
        let mut heap = Heap::empty();
        assert_eq!(core::mem::size_of::<Heap>(), 1296);
        let l = layout(73);
        let mut live = Vec::new();
        for priority in [WritePriority(0), WritePriority(128), WritePriority(255)] {
            let pointer = crate::with_allocation_priority(priority, || unsafe {
                heap.allocate(&mut source, l, priority)
            });
            assert!(!pointer.is_null());
            unsafe {
                assert_eq!(
                    (*span_base(pointer, small_class(l).unwrap()).cast::<Slab>()).domain,
                    0
                );
                assert_eq!((*page_base(pointer)).band, 0);
                fill(pointer, l.size(), 0x73);
            }
            live.push(pointer);
        }
        assert_eq!(source.used(), 1);
        for pointer in live {
            let next = Layout::from_size_align(1536, 32).unwrap();
            let grown = crate::with_allocation_priority(WritePriority(255), || unsafe {
                heap.resize_layout(&mut source, pointer, l, next)
            });
            assert!(!grown.is_null());
            unsafe {
                check(grown, l.size(), 0x73);
                assert_eq!(
                    (*span_base(grown, small_class(next).unwrap()).cast::<Slab>()).domain,
                    0
                );
                heap.release(&mut source, grown, next);
            }
        }
        source.empty(&heap);
    }

    #[test]
    fn default_control_and_cold_payload_share_pages_separate_from_hot_allocations() {
        fn populate() -> usize {
            let mut source = Source::new(32);
            let mut heap = HintedHeap::empty();
            let mut live = Vec::new();
            let control = layout(512);
            let root = unsafe { heap.allocate(&mut source, control, WritePriority::MIXED) };
            assert!(!root.is_null());
            unsafe { fill(root, control.size(), 0x91) };
            live.push((root, control));
            let mut hot_pages = std::collections::BTreeSet::new();
            let mut cold_pages = std::collections::BTreeSet::new();
            // Representative current vector/node classes and lifetimes, not
            // a claim that this models every private std BTreeMap allocation.
            for index in 0..512 {
                for priority in [WritePriority::WRITE_HOT, WritePriority::READ_MOSTLY] {
                    for size in [
                        Some(192),
                        (index % 6 == 0).then_some(368),
                        (index % 36 == 0).then_some(464),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        let l = layout(size);
                        let pointer = unsafe { heap.allocate(&mut source, l, priority) };
                        assert!(!pointer.is_null());
                        unsafe { fill(pointer, l.size(), 0x91) };
                        if priority == WritePriority::WRITE_HOT {
                            hot_pages.insert(source.offset(pointer) / PAGE);
                        } else {
                            cold_pages.insert(source.offset(pointer) / PAGE);
                        }
                        live.push((pointer, l));
                    }
                }
            }
            assert!(hot_pages.is_disjoint(&cold_pages));
            assert_eq!(hot_pages.len(), 3);
            assert_eq!(cold_pages.len(), 3);
            assert!(cold_pages.contains(&(source.offset(root) / PAGE)));
            let used = source.used();
            for (pointer, l) in live.into_iter().rev() {
                unsafe {
                    check(pointer, l.size(), 0x91);
                    heap.release(&mut source, pointer, l);
                }
            }
            source.empty(&heap);
            used
        }
        assert_eq!(populate(), 6);
    }

    #[test]
    fn allocation_bands_survive_scope_exit_and_alignment_changing_resize() {
        let mut source = Source::new(64);
        let mut heap = HintedHeap::empty();
        for priority in [0, 84, 85, 128, 170, 171, 255].map(WritePriority) {
            let old = Layout::from_size_align(73, 8).unwrap();
            let pointer = unsafe { heap.allocate(&mut source, old, priority) };
            assert!(!pointer.is_null());
            unsafe { fill(pointer, old.size(), 0x69) };
            let next = Layout::from_size_align(800, 32).unwrap();
            let moved =
                crate::with_allocation_priority(WritePriority(255 - priority.0), || unsafe {
                    heap.resize_layout(&mut source, pointer, old, next)
                });
            assert!(!moved.is_null());
            assert_eq!(moved.addr() % next.align(), 0);
            unsafe {
                check(moved, old.size(), 0x69);
                assert_eq!(
                    (*span_base(moved, small_class(next).unwrap()).cast::<Slab>()).domain as usize,
                    priority.band()
                );
                fill(moved, next.size(), 0x41);
            }
            // Exact direct runs have no prefix/header and deliberately forget
            // placement intent. A later small allocation starts in Mixed.
            let direct = Layout::from_size_align(PAGE, PAGE * 2).unwrap();
            let large = unsafe { heap.resize_layout(&mut source, moved, next, direct) };
            assert!(!large.is_null());
            assert_eq!(large.addr() % direct.align(), 0);
            assert_eq!(source.used(), 1, "no extra run-header page");
            unsafe { check(large, next.size(), 0x41) };
            let small = unsafe { heap.resize_layout(&mut source, large, direct, old) };
            assert!(!small.is_null());
            unsafe {
                check(small, old.size(), 0x41);
                assert_eq!(
                    (*span_base(small, small_class(old).unwrap()).cast::<Slab>()).domain as usize,
                    WritePriority::MIXED.band()
                );
                crate::with_allocation_priority(WritePriority::WRITE_HOT, || {
                    heap.release(&mut source, small, old)
                });
            }
            source.empty(&heap);
        }
    }

    #[test]
    fn three_bands_keep_dense_geometry_and_reclaim_independently() {
        let mut source = Source::new(8);
        let mut heap = HintedHeap::empty();
        let l = layout(128);
        let priorities = [
            WritePriority::WRITE_HOT,
            WritePriority::MIXED,
            WritePriority::READ_MOSTLY,
        ];
        let pointers =
            priorities.map(|priority| unsafe { heap.allocate(&mut source, l, priority) });
        assert!(pointers.iter().all(|p| !p.is_null()));
        assert_eq!(source.used(), PAGE_BANDS);
        for (pointer, priority) in pointers.into_iter().zip(priorities) {
            let slab = span_base(pointer, small_class(l).unwrap()).cast::<Slab>();
            unsafe {
                assert_eq!((*slab).domain as usize, priority.band());
                assert_eq!(
                    (*page_base(pointer)).band as usize,
                    page_band::<PAGE_BANDS>(priority.band())
                );
                heap.release(&mut source, pointer, l);
            }
        }
        source.empty(&heap);
        // Every released cohort page is available to a different band and to
        // direct runs; there is no reserved capacity or empty-page cache.
        let l = Layout::from_size_align(PAGE * 8, PAGE).unwrap();
        let run = unsafe { heap.allocate(&mut source, l, WritePriority::READ_MOSTLY) };
        assert!(!run.is_null());
        unsafe { heap.release(&mut source, run, l) };
        source.empty(&heap);
    }

    #[test]
    fn every_layout_derives_the_same_header_for_every_slot() {
        for size in 1..=SMALL_MAX {
            let class = small_class(layout(size)).unwrap();
            assert!(class < CLASSES);
            assert!(stride(class) >= size);
            assert!(span_bytes(class).is_power_of_two());
            assert!(span_bytes(class) <= PAGE / 2);
            assert!(slots(class) >= if stride(class) <= 4096 { 2 } else { 1 });
            let base = 0x20_0000usize;
            for slot in 0..slots(class) {
                let address = base + SLAB_HEADER + slot * stride(class);
                assert_eq!(address & !(span_bytes(class) - 1), base);
                assert!(address + size <= base + span_bytes(class));
            }
        }
        assert_eq!(small_class(layout(SMALL_MAX + 1)), None);
        assert_eq!(small_class(Layout::from_size_align(8, 64).unwrap()), None);
    }

    #[test]
    fn compact_alignment_is_derived_from_layout_without_object_tags() {
        for alignment in [1, 2, 4, 8, 16, 32] {
            for size in 1..=SMALL_MAX {
                let l = Layout::from_size_align(size, alignment).unwrap();
                let class = small_class(l).unwrap();
                assert_eq!(SLAB_HEADER % alignment, 0);
                assert_eq!(stride(class) % alignment, 0);
                assert!(stride(class) >= size);
            }
        }
        let mut source = Source::new(2);
        let mut heap = HintedHeap::empty();
        let mut live = Vec::new();
        for alignment in [1, 2, 4, 8, 16, 32] {
            let l = Layout::from_size_align(17, alignment).unwrap();
            let p = unsafe { heap.allocate(&mut source, l, WritePriority::WRITE_HOT) };
            assert_eq!(p.addr() % alignment, 0);
            assert_eq!(source.offset(p) / PAGE, 0);
            live.push((p, l));
        }
        assert_eq!(source.calls, 1);
        for (p, l) in live {
            unsafe {
                heap.release(&mut source, p, l);
            }
        }
        source.empty(&heap);
    }

    #[test]
    fn sparse_classes_share_pages_within_their_hot_or_mixed_cold_group() {
        let mut source = Source::new(4);
        let mut heap = HintedHeap::empty();
        let mut live = Vec::new();
        for priority in [WritePriority::WRITE_HOT, WritePriority::READ_MOSTLY] {
            for size in [8, 24, 64, 128, 160, 320, 768, 1600, 4096] {
                let l = layout(size);
                let p = unsafe { heap.allocate(&mut source, l, priority) };
                assert!(!p.is_null());
                assert_eq!(source.offset(p) / PAGE, priority.band() / 2);
                unsafe {
                    fill(p, size, 0x51);
                }
                live.push((p, l));
            }
        }
        assert_eq!(source.calls, 2);
        for (p, l) in live.into_iter().rev() {
            unsafe {
                check(p, l.size(), 0x51);
                heap.release(&mut source, p, l);
            }
        }
        source.empty(&heap);
    }

    #[test]
    fn every_class_spills_reuses_slots_and_reclaims_all_pages() {
        let mut source = Source::new(16);
        let mut heap = HintedHeap::empty();
        for class in 0..CLASSES {
            let l = layout(stride(class));
            let mut allocations = Vec::new();
            for index in 0..slots(class) * 3 + 1 {
                let p = unsafe {
                    heap.allocate(&mut source, l, WritePriority((class % 3 * 127) as u8))
                };
                assert!(!p.is_null());
                assert_eq!(p.addr() % l.align(), 0);
                unsafe {
                    fill(p, l.size(), index as u8);
                }
                allocations.push((p, index as u8));
            }
            // Non-LIFO frees exercise all partial-list transitions and buddy merges.
            for parity in [0, 1] {
                for &(p, value) in allocations.iter().skip(parity).step_by(2) {
                    unsafe {
                        check(p, l.size(), value);
                        heap.release(&mut source, p, l);
                    }
                }
            }
            source.empty(&heap);
        }
    }

    #[test]
    fn realloc_moves_across_classes_and_domains_without_losing_bytes() {
        let mut source = Source::new(32);
        let mut heap = HintedHeap::empty();
        let sizes = [
            17, 23, 129, 1600, 4096, 16384, 16385, 100_000, 100_001, 32, 8,
        ];
        let mut l = layout(sizes[0]);
        let mut p = unsafe { heap.allocate(&mut source, l, WritePriority::READ_MOSTLY) };
        unsafe {
            fill(p, l.size(), 0xa6);
        }
        for size in sizes.into_iter().skip(1) {
            let old = p;
            p = unsafe { heap.resize(&mut source, p, l, size) };
            assert!(!p.is_null());
            if small_class(l) == small_class(layout(size)) && small_class(l).is_some() {
                assert_eq!(p, old);
            }
            unsafe {
                check(p, l.size().min(size), 0xa6);
                fill(p, size, 0xa6);
            }
            l = layout(size);
        }
        unsafe {
            heap.release(&mut source, p, l);
        }
        source.empty(&heap);
    }

    #[test]
    fn failed_grow_preserves_live_allocation_and_alignment() {
        let mut source = Source::new(3);
        let mut heap = HintedHeap::empty();
        for size in [4096, 40_000] {
            let l = layout(size);
            let p = unsafe { heap.allocate(&mut source, l, WritePriority::READ_MOSTLY) };
            unsafe {
                fill(p, size, 0x35);
            }
            let before = source.calls;
            let requested = core::hint::black_box(8 * PAGE);
            let failed =
                core::hint::black_box(unsafe { heap.resize(&mut source, p, l, requested) });
            assert!(failed.is_null());
            assert_eq!(source.calls, before + 1);
            unsafe {
                check(p, size, 0x35);
                heap.release(&mut source, p, l);
            }
            source.empty(&heap);
        }
        for alignment in [1, 2, 4, 8, 16, 32, 64, 256, PAGE, 4 * PAGE, 16 * PAGE] {
            let l = Layout::from_size_align(37, alignment).unwrap();
            let p = unsafe { heap.allocate(&mut source, l, WritePriority::WRITE_HOT) };
            assert!(!p.is_null());
            assert_eq!(p.addr() % alignment, 0);
            unsafe {
                fill(p, 37, 0x8d);
                heap.release(&mut source, p, l);
            }
            source.empty(&heap);
        }
    }

    #[test]
    fn mixed_churn_keeps_pinned_payloads_and_returns_only_empty_pages() {
        let mut source = Source::new(128);
        let mut heap = HintedHeap::empty();
        let held_layout = layout(1700);
        let held = unsafe { heap.allocate(&mut source, held_layout, WritePriority::READ_MOSTLY) };
        unsafe {
            fill(held, held_layout.size(), 0x63);
        }
        let mut seed = 0x91af_2037u64;
        let mut live: Vec<(*mut u8, Layout, u8)> = Vec::new();
        for turn in 0..12_000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            if live.len() == 100 || (!live.is_empty() && seed % 3 == 0) {
                let i = seed as usize % live.len();
                let (p, l, value) = live.swap_remove(i);
                unsafe {
                    check(p, l.size(), value);
                    heap.release(&mut source, p, l);
                }
            } else {
                let size =
                    [8, 31, 200, 384, 767, 1599, 4000, 8100, 16_000, 70_000][seed as usize % 10];
                let l = layout(size);
                let p = unsafe { heap.allocate(&mut source, l, WritePriority((seed >> 8) as u8)) };
                assert!(!p.is_null());
                unsafe {
                    fill(p, size, turn as u8);
                }
                live.push((p, l, turn as u8));
            }
            unsafe {
                check(held, held_layout.size(), 0x63);
            }
        }
        for (p, l, value) in live {
            unsafe {
                check(p, l.size(), value);
                heap.release(&mut source, p, l);
            }
        }
        assert_eq!(source.used(), 1);
        unsafe {
            check(held, held_layout.size(), 0x63);
            heap.release(&mut source, held, held_layout);
        }
        source.empty(&heap);
    }

    #[test]
    fn dirty_reused_runs_and_zeroed_allocations_have_distinct_contracts() {
        let mut source = Source::new(8);
        let mut heap = HintedHeap::empty();
        for size in [64, 2048, 64_000, 150_000] {
            let l = layout(size);
            let first = unsafe { heap.allocate(&mut source, l, WritePriority::WRITE_HOT) };
            unsafe {
                fill(first, size, 0x91);
                heap.release(&mut source, first, l);
            }
            let reused = unsafe { heap.allocate(&mut source, l, WritePriority::READ_MOSTLY) };
            assert_eq!(first, reused);
            // RuntimeAllocator::alloc_zeroed owns this exact requested-byte clear.
            unsafe {
                reused.write_bytes(0, size);
                check(reused, size, 0);
                heap.release(&mut source, reused, l);
            }
            source.empty(&heap);
        }
    }

    #[test]
    fn source_excluded_holes_are_never_runtime_headers_or_payload() {
        let mut source = Source::new(16);
        source.occupied[1] = true; // stand-in for a bootstrap/Store-owned page
        let mut heap = HintedHeap::empty();
        let mut live = Vec::new();
        for _ in 0..80 {
            let l = layout(4096);
            let p = unsafe { heap.allocate(&mut source, l, WritePriority::WRITE_HOT) };
            assert!(!p.is_null());
            assert_ne!(source.offset(p) / PAGE, 1);
            unsafe {
                fill(p, l.size(), 0x11);
            }
            live.push((p, l));
        }
        unsafe {
            check(source.base.as_ptr().add(PAGE), PAGE, 0xd7);
        }
        for (p, l) in live {
            unsafe {
                heap.release(&mut source, p, l);
            }
        }
        assert_eq!(source.used(), 1);
        source.occupied[1] = false;
        source.empty(&heap);
    }

    #[test]
    fn burst_drain_restores_contiguous_large_run() {
        let mut source = Source::new(128);
        let mut heap = HintedHeap::empty();
        let l = layout(8100);
        let mut live = Vec::new();
        for _ in 0..400 {
            let p = unsafe { heap.allocate(&mut source, l, WritePriority::WRITE_HOT) };
            assert!(!p.is_null());
            live.push(p);
        }
        for p in live {
            unsafe {
                heap.release(&mut source, p, l);
            }
        }
        source.empty(&heap);
        let l = layout(6 * 1024 * 1024);
        let p = unsafe { heap.allocate(&mut source, l, WritePriority::WRITE_HOT) };
        assert!(!p.is_null());
        unsafe {
            p.write_volatile(0x42);
            p.add(l.size() - 1).write_volatile(0x37);
        }
        assert_eq!(unsafe { p.read_volatile() }, 0x42);
        assert_eq!(unsafe { p.add(l.size() - 1).read_volatile() }, 0x37);
        unsafe {
            heap.release(&mut source, p, l);
        }
        source.empty(&heap);
    }

    // The independent cell model covers both reserved bytes and every live/free
    // span. It does not derive coverage from the allocator's summaries or bins.
    fn buddy_state(source: &Source, heap: &HintedHeap, live: &[(*mut u8, usize, u8)]) {
        let mut membership = BTreeMap::new();
        for band in 0..PAGE_BANDS {
            for order in 0..ORDERS {
                let mut page = heap.pages[band][order];
                let mut previous = ptr::null_mut();
                while !page.is_null() {
                    let offset = source.offset(page.cast());
                    assert_eq!(offset % PAGE, 0);
                    assert_eq!(source.runs.get(&(offset / PAGE)), Some(&1));
                    assert!(membership.insert(offset / PAGE, order).is_none());
                    unsafe {
                        assert_eq!((*page).band as usize, band);
                        assert_eq!((*page).previous, previous);
                        assert_eq!(largest_order((*page).available), order);
                        previous = page;
                        page = (*page).next;
                    }
                }
            }
        }
        for (&page_index, &count) in &source.runs {
            assert_eq!(count, 1);
            let page = unsafe { source.base.as_ptr().add(page_index * PAGE) }.cast::<PageHeader>();
            let mut coverage = [0u8; CELLS];
            coverage[..PAGE_HEADER / MIN_BLOCK].fill(1);
            let mut live_spans = 0;
            for &(pointer, order, _) in live {
                if source.offset(pointer) / PAGE == page_index {
                    let offset = pointer.addr() - page.addr();
                    assert!(offset >= PAGE_HEADER);
                    assert_eq!(offset % block_bytes(order), 0);
                    assert!(offset + block_bytes(order) <= PAGE);
                    live_spans += 1;
                    for cell in
                        &mut coverage[offset / MIN_BLOCK..(offset + block_bytes(order)) / MIN_BLOCK]
                    {
                        *cell += 1;
                    }
                }
            }
            let mut available = 0u8;
            let mut words = 0u8;
            unsafe {
                assert_eq!((*page).live_spans as usize, live_spans);
                assert!(live_spans > 0);
                for order in 0..ORDERS {
                    for node in 0..CELLS >> order {
                        let offset = node * block_bytes(order);
                        let bit = tree_index(offset, order);
                        if (*page).free[bit / 64] & (1 << (bit % 64)) == 0 {
                            continue;
                        }
                        assert!(offset >= PAGE_HEADER, "reserved tree node selected");
                        if order + 1 < ORDERS {
                            let buddy = tree_index(offset ^ block_bytes(order), order);
                            assert_eq!(
                                (*page).free[buddy / 64] & (1 << (buddy % 64)),
                                0,
                                "coalescible buddies left free"
                            );
                        }
                        available |= 1 << order;
                        for cell in &mut coverage
                            [offset / MIN_BLOCK..(offset + block_bytes(order)) / MIN_BLOCK]
                        {
                            *cell += 1;
                        }
                    }
                }
                for word in 0..TREE_WORDS {
                    if (*page).free[word] != 0 {
                        words |= 1 << word;
                    }
                }
                assert_eq!((*page).free[TREE_WORDS - 1] >> (TREE_BITS % 64), 0);
                assert!(coverage.into_iter().all(|owners| owners == 1));
                assert_eq!((*page).available, available);
                assert_eq!((*page).nonempty_words, words);
                assert_eq!(
                    membership.get(&page_index).copied(),
                    (available != 0).then(|| largest_order(available))
                );
            }
        }
        for &(pointer, _, _) in live {
            assert!(source.runs.contains_key(&(source.offset(pointer) / PAGE)));
        }
    }

    #[test]
    fn page_bins_split_coalesce_exhaust_fail_and_preserve_survivors() {
        let mut operations = 0;
        let mut failures = 0;
        for order in 0..ORDERS {
            let mut source = Source::new(1);
            let mut heap = HintedHeap::empty();
            let mut live = Vec::new();
            loop {
                let block = unsafe { heap.acquire_span(&mut source, order, 0) };
                operations += 1;
                if let Some(block) = block {
                    let value = live.len() as u8;
                    unsafe { fill(block, block_bytes(order), value) };
                    live.push((block, order, value));
                } else {
                    failures += 1;
                    break;
                }
                buddy_state(&source, &heap, &live);
            }
            buddy_state(&source, &heap, &live);
            assert_eq!(source.used(), 1);
            if order == 0 {
                assert_eq!(live.len(), (PAGE - PAGE_HEADER) / MIN_BLOCK);
                assert!(heap.pages.iter().flatten().all(|page| page.is_null()));
            }
            // Refill interior holes, then remove in a non-LIFO permutation.
            for _ in 0..live.len() / 2 {
                let (block, order, value) = live.remove(live.len() / 2);
                unsafe {
                    check(block, block_bytes(order), value);
                    heap.release_span(&mut source, block, order);
                }
                operations += 1;
                buddy_state(&source, &heap, &live);
                let block = unsafe { heap.acquire_span(&mut source, order, 0) }.unwrap();
                unsafe { fill(block, block_bytes(order), value) };
                live.push((block, order, value));
                operations += 1;
                buddy_state(&source, &heap, &live);
            }
            while !live.is_empty() {
                let (block, order, value) = live.remove(live.len() / 2);
                unsafe {
                    check(block, block_bytes(order), value);
                    heap.release_span(&mut source, block, order);
                }
                operations += 1;
                buddy_state(&source, &heap, &live);
            }
            source.empty(&heap);
        }

        let mut source = Source::new(8);
        source.occupied[1] = true;
        let mut heap = HintedHeap::empty();
        let held = unsafe { heap.acquire_span(&mut source, 0, 0) }.unwrap();
        unsafe { fill(held, MIN_BLOCK, 0xa7) };
        let mut live = vec![(held, 0, 0xa7)];
        let mut seed = 0x6fa3_21b8u64;
        for turn in 0..6000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            if live.len() > 1 && (live.len() >= 100 || seed % 3 == 0) {
                let index = 1 + seed as usize % (live.len() - 1);
                let (block, order, value) = live.swap_remove(index);
                unsafe {
                    check(block, block_bytes(order), value);
                    heap.release_span(&mut source, block, order);
                }
            } else {
                let order = (seed >> 8) as usize % ORDERS;
                if let Some(block) = unsafe { heap.acquire_span(&mut source, order, 0) } {
                    unsafe { fill(block, block_bytes(order), turn as u8) };
                    live.push((block, order, turn as u8));
                } else {
                    failures += 1;
                }
            }
            operations += 1;
            unsafe { check(held, MIN_BLOCK, 0xa7) };
            buddy_state(&source, &heap, &live);
        }
        while let Some((block, order, value)) = live.pop() {
            unsafe {
                check(block, block_bytes(order), value);
                heap.release_span(&mut source, block, order);
            }
            operations += 1;
            buddy_state(&source, &heap, &live);
        }
        unsafe { check(source.base.as_ptr().add(PAGE), PAGE, 0xd7) };
        source.occupied[1] = false;
        source.empty(&heap);
        eprintln!(
            "page-bin model PASS: {operations} operations, {failures} failed claims, all orders, no reserved/free/live overlap, one-or-zero bin memberships; PageHeader={} B",
            core::mem::size_of::<PageHeader>()
        );
    }
}
