//! B8-6 full fixed-direct entry bodies; resource generalization in progress.
//! Native64 fixed layouts; unreachable slab support is not a slab theorem.
//! Layout observations, raw copy and provider poison are explicit std TCB.
use super::*;
use core::alloc::Layout;
use creusot_std::{ghost::{Perm, perm::PermTarget}, prelude::*};

#[logic(opaque)]
#[trusted]
fn layout_size(_: Layout) -> usize { dead }
#[logic(opaque)]
#[trusted]
fn layout_align(_: Layout) -> usize { dead }

extern_spec! {
    impl Layout {
        #[ensures(result == layout_size(*self))]
        const fn size(&self) -> usize;
        #[ensures(result == layout_align(*self))]
        const fn align(&self) -> usize;
        #[ensures(match result {
            Ok(layout) => layout_size(layout) == size && layout_align(layout) == align,
            Err(_) => align == 0usize || align & (align - 1usize) != 0usize
                || isize::MAX@ < size@ + align@ - 1,
        })]
        const fn from_size_align(size: usize, align: usize) -> Result<Layout, core::alloc::LayoutError>;
    }
}

#[erasure(super::run_geometry)]
#[requires(layout_align(layout) == PAGE)]
#[requires(layout_size(layout) == 37usize || layout_size(layout) == 65537usize)]
#[ensures(result == Some((if layout_size(layout) == 37usize { 1usize } else { 2usize }, 1usize)))]
fn run_geometry_proof(layout: Layout) -> Option<(usize, usize)> {
    let bytes = layout.size().max(1).checked_add(PAGE - 1)?;
    let count = bytes / PAGE;
    // PageSource's owned run is also used as the provenance of the user slice.
    if count.checked_mul(PAGE)? > isize::MAX as usize {
        return None;
    }
    Some((count, layout.align().max(PAGE) / PAGE))
}

#[erasure(super::small_class)]
#[requires(layout_align(layout) == PAGE)]
#[ensures(result == None)]
fn small_class_proof(layout: Layout) -> Option<usize> {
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

// The intrinsic's physical effect is a visible std TCB boundary, not an
// allocation/resize law. It demands two independently owned disjoint regions.
#[trusted]
#[erasure(core::ptr::copy_nonoverlapping::<u8>)]
#[requires((**old).ward().thin() == source)]
#[requires((**new).ward().thin() == destination)]
#[requires(count@ <= (**old).val_unsized()@.len() && count@ <= (**new).val_unsized()@.len())]
#[requires((**old).ward().is_disjoint((**old).val_unsized(), (**new).ward(), (**new).val_unsized()))]
#[ensures((^*new).ward() == (**new).ward())]
#[ensures((^*new).val_unsized()@.len() == (**new).val_unsized()@.len())]
#[ensures(forall<i> 0 <= i && i < (**new).val_unsized()@.len() ==>
    (^*new).val_unsized()@[i] == if i < count@ { (**old).val_unsized()@[i] }
        else { (**new).val_unsized()@[i] })]
unsafe fn copy_bytes(source: *const u8, destination: *mut u8, count: usize,
    old: Ghost<&Perm<*const [u8]>>, new: Ghost<&mut Perm<*const [u8]>>) {
    unsafe { core::ptr::copy_nonoverlapping(source, destination, count) }
}

struct Retirement {
    live: Option<Perm<*const [u8]>>,
    returned: Option<Perm<*const [u8]>>,
}
#[logic(open(self))]
fn live_key(state: Retirement) -> Option<*const [u8]> {
    match state.live { None => None, Some(own) => Some(*own.ward()) }
}
#[logic(open(self))]
fn returned_key(state: Retirement) -> Option<*const [u8]> {
    match state.returned { None => None, Some(own) => Some(*own.ward()) }
}
#[check(ghost)]
#[requires(live_key(**state) != None && returned_key(**state) == None)]
#[ensures(live_key(^*state) == None)]
#[ensures(returned_key(^*state) == live_key(**state))]
fn retire(mut state: Ghost<&mut Retirement>) {
    ghost! { (**state).returned = (**state).live.take(); };
}

#[bitwise_proof]
fn geometry_owning_witness() {
    let old = match Layout::from_size_align(37, PAGE) { Ok(layout) => layout, Err(_) => panic!("valid old layout") };
    let new = match Layout::from_size_align(65537, PAGE) { Ok(layout) => layout, Err(_) => panic!("valid new layout") };
    assert!(run_geometry_proof(old) == Some((1, 1)));
    assert!(run_geometry_proof(new) == Some((2, 1)));
}

fn copy_owning_witness() {
    let (source, mut old_permission) = Perm::from_box(creusot_std::vec![0xa5u8; 37].into_boxed_slice());
    let (destination, mut new_permission) = Perm::from_box(creusot_std::vec![0x3cu8; 53].into_boxed_slice());
    ghost! { old_permission.disjoint_lemma(&*new_permission); };
    unsafe { copy_bytes(source as *const u8, destination as *mut u8, 37,
        ghost!(&*old_permission), ghost!(&mut *new_permission)); }
    let _old = unsafe { Perm::to_box(source, old_permission) };
    let new = unsafe { Perm::to_box(destination, new_permission) };
    assert!(new[0] == 0xa5u8 && new[36] == 0xa5u8);
    assert!(new[37] == 0x3cu8 && new[52] == 0x3cu8);
}

fn retirement_owning_witness() {
    let bytes = creusot_std::vec![0xa5u8; 37].into_boxed_slice();
    let (pointer, own) = Perm::from_box(bytes);
    let mut state = ghost! { Retirement { live: Some(own.into_inner()), returned: None } };
    retire(state.borrow_mut());
    proof_assert!(live_key(*state) == None && returned_key(*state) == Some(pointer as *const [u8]));
    let owner = ghost! { state.returned.take().unwrap() };
    let bytes = unsafe { Perm::to_box(pointer, owner) };
    assert!(bytes.len() == 37);
}

struct RunCaps {
    old_live: Option<Perm<*const [u8]>>,
    new_available: Option<Perm<*const [u8]>>,
    new_live: Option<Perm<*const [u8]>>,
    returned_old: Option<Perm<*const [u8]>>,
}
#[logic(open(self))]
fn key(slot: Option<Perm<*const [u8]>>) -> Option<*const [u8]> {
    match slot { None => None, Some(own) => Some(*own.ward()) }
}
#[logic(open(self))]
fn bytes(slot: Option<Perm<*const [u8]>>) -> creusot_std::logic::Seq<u8> {
    pearlite! { match slot { None => creusot_std::logic::Seq::empty(), Some(own) => own.val_unsized()@ } }
}
#[logic(open(self))]
fn source_ready(source: ResizeSource, caps: RunCaps) -> bool {
    pearlite! {
        source.old_count == 1usize && source.new_count == 2usize
        && !source.old_base.is_null_logic() && !source.new_base.is_null_logic()
        && source.old_live && !source.new_live && source.allocations == 1usize && source.releases == 0usize
        && (match caps.old_live { None => false, Some(own) => own.ward().thin() == source.old_base
            && own.val_unsized()@.len() == PAGE@ && own.ward().is_aligned_to_logic(PAGE) })
        && (match caps.new_available { None => false, Some(own) => own.ward().thin() == source.new_base
            && own.val_unsized()@.len() == 2 * PAGE@ && own.ward().is_aligned_to_logic(PAGE) })
        && key(caps.new_live) == None && key(caps.returned_old) == None
    }
}
#[logic(open(self))]
fn acquired(source: ResizeSource, caps: RunCaps) -> bool {
    pearlite! {
        source.old_count == 1usize && source.new_count == 2usize
        && !source.old_base.is_null_logic() && !source.new_base.is_null_logic()
        && source.old_live && source.new_live && source.allocations == 2usize && source.releases == 0usize
        && (match caps.old_live { None => false, Some(own) => own.ward().thin() == source.old_base
            && own.val_unsized()@.len() == PAGE@ && own.ward().is_aligned_to_logic(PAGE) })
        && (match caps.new_live { None => false, Some(own) => own.ward().thin() == source.new_base
            && own.val_unsized()@.len() == 2 * PAGE@ && own.ward().is_aligned_to_logic(PAGE) })
        && key(caps.new_available) == None && key(caps.returned_old) == None
    }
}

#[trusted]
#[erasure(core::ptr::write_bytes::<u8>)]
#[requires((**own).ward().thin() == pointer && count@ == (**own).val_unsized()@.len())]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures((^*own).val_unsized()@.len() == count@)]
#[ensures(forall<i> 0 <= i && i < count@ ==> (^*own).val_unsized()@[i] == value)]
unsafe fn overwrite_returned(pointer: *mut u8, value: u8, count: usize, own: Ghost<&mut Perm<*const [u8]>>) {
    unsafe { core::ptr::write_bytes(pointer, value, count) }
}

impl ResizeSource {
    #[erasure(<ResizeSource as PageSource>::allocate_pages)]
    #[requires(source_ready(*self, **caps) && count == 2usize && alignment_pages == 1usize)]
    #[ensures(acquired(^self, ^*caps))]
    #[ensures(key((^*caps).old_live) == key((**caps).old_live))]
    #[ensures(bytes((^*caps).old_live) == bytes((**caps).old_live))]
    #[ensures(key((^*caps).new_live) == key((**caps).new_available))]
    #[ensures(bytes((^*caps).new_live) == bytes((**caps).new_available))]
    #[ensures((^self).old_base == self.old_base && (^self).new_base == self.new_base)]
    #[ensures(match result { None => false, Some(pointer) => pointer@ == self.new_base })]
    unsafe fn allocate_pages_proof(&mut self, count: usize, alignment_pages: usize,
        mut caps: Ghost<&mut RunCaps>) -> Option<NonNull<u8>> {
        assert!(alignment_pages == 1);
        let pointer = if self.allocations == 0 {
            assert!(count == self.old_count && !self.old_live);
            self.old_live = true;
            self.old_base
        } else {
            assert!(self.allocations == 1 && self.old_live && !self.new_live && count == self.new_count);
            self.new_live = true;
            self.new_base
        };
        self.allocations += 1;
        ghost! { (**caps).new_live = (**caps).new_available.take(); };
        NonNull::new(pointer)
    }

    #[erasure(<ResizeSource as PageSource>::release_pages)]
    #[requires(acquired(*self, **caps))]
    #[requires(base@ == self.old_base && count == 1usize)]
    #[ensures((^self).old_base == self.old_base && (^self).new_base == self.new_base)]
    #[ensures((^self).old_count == self.old_count && (^self).new_count == self.new_count)]
    #[ensures(!(^self).old_live && (^self).new_live && (^self).releases == 1usize && (^self).allocations == 2usize)]
    #[ensures((^self).released_base == self.old_base && (^self).released_count == 1usize)]
    #[ensures(key((^*caps).old_live) == None && key((^*caps).new_available) == None)]
    #[ensures(key((^*caps).returned_old) == key((**caps).old_live))]
    #[ensures(key((^*caps).new_live) == key((**caps).new_live))]
    #[ensures(bytes((^*caps).new_live) == bytes((**caps).new_live))]
    unsafe fn release_pages_proof(&mut self, base: NonNull<u8>, count: usize,
        mut caps: Ghost<&mut RunCaps>) {
        assert!(self.old_live && self.new_live && self.releases == 0);
        assert!(base.as_ptr() == self.old_base && count == self.old_count);
        self.old_live = false;
        self.releases += 1;
        self.released_base = base.as_ptr();
        self.released_count = count;
        ghost! { (**caps).returned_old = (**caps).old_live.take(); };
        unsafe { overwrite_returned(self.old_base, 0xd9, self.old_count * PAGE,
            ghost!((**caps).returned_old.as_mut().unwrap())); }
    }
}

impl<const BANDS: usize, const PAGE_BANDS: usize> AllocatorHeap<BANDS, PAGE_BANDS> {
    #[ensures(^self == *self)]
    #[erasure(super::AllocatorHeap::<BANDS, PAGE_BANDS>::allocate)]
    #[requires(source_ready(*source, **caps))]
    #[requires(layout_align(layout) == PAGE && layout_size(layout) == 65537usize)]
    #[ensures(acquired(^source, ^*caps))]
    #[ensures(result == source.new_base && !result.is_null_logic())]
    #[ensures((^source).old_base == source.old_base && (^source).new_base == source.new_base)]
    #[ensures(bytes((^*caps).old_live) == bytes((**caps).old_live))]
    #[ensures(bytes((^*caps).new_live) == bytes((**caps).new_available))]
    #[ensures(key((^*caps).old_live) == key((**caps).old_live))]
    #[ensures(key((^*caps).new_live) == key((**caps).new_available))]
    unsafe fn allocate_proof(&mut self, source: &mut ResizeSource, layout: Layout, priority: WritePriority,
        mut caps: Ghost<&mut RunCaps>) -> *mut u8 {
        if let Some(class) = small_class_proof(layout) {
            let domain = if BANDS == 2 { 0 } else { priority.band() };
            let mut slab = self.partial_heads[domain][class];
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
            let Some((count, alignment)) = run_geometry_proof(layout) else {
                return ptr::null_mut();
            };
            unsafe {
                source
                    .allocate_pages_proof(count, alignment, ghost!(&mut **caps))
                    .map_or(ptr::null_mut(), NonNull::as_ptr)
            }
        }
    }

    #[ensures(^self == *self)]
    #[erasure(super::AllocatorHeap::<BANDS, PAGE_BANDS>::release)]
    #[requires(acquired(*source, **caps) && pointer == source.old_base)]
    #[requires(layout_align(layout) == PAGE && layout_size(layout) == 37usize)]
    #[ensures(!(^source).old_live && (^source).new_live && (^source).releases == 1usize)]
    #[ensures((^source).released_base == source.old_base && (^source).released_count == 1usize)]
    #[ensures((^source).old_base == source.old_base && (^source).new_base == source.new_base)]
    #[ensures(key((^*caps).old_live) == None && key((^*caps).new_available) == None)]
    #[ensures(key((^*caps).returned_old) == key((**caps).old_live))]
    #[ensures(key((^*caps).new_live) == key((**caps).new_live))]
    #[ensures(bytes((^*caps).new_live) == bytes((**caps).new_live))]
    unsafe fn release_proof(&mut self, source: &mut ResizeSource, pointer: *mut u8, layout: Layout,
        mut caps: Ghost<&mut RunCaps>) {
        if let Some(class) = small_class_proof(layout) {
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
            let (count, _) = run_geometry_proof(layout).expect("live allocation has valid geometry");
            unsafe {
                source.release_pages_proof(NonNull::new_unchecked(pointer), count, ghost!(&mut **caps));
            }
        }
    }

    #[ensures(^self == *self)]
    #[erasure(super::AllocatorHeap::<BANDS, PAGE_BANDS>::resize_layout)]
    #[requires(source_ready(*source, **caps) && pointer == source.old_base)]
    #[requires(layout_align(old) == PAGE && layout_size(old) == 37usize)]
    #[requires(layout_align(new) == PAGE && layout_size(new) == 65537usize)]
    #[ensures(result == source.new_base && !result.is_null_logic())]
    #[ensures(!(^source).old_live && (^source).new_live && (^source).releases == 1usize)]
    #[ensures((^source).released_base == source.old_base && (^source).released_count == 1usize)]
    #[ensures(key((^*caps).old_live) == None && key((^*caps).new_available) == None)]
    #[ensures(key((^*caps).returned_old) == key((**caps).old_live))]
    #[ensures(key((^*caps).new_live) == key((**caps).new_available))]
    #[ensures(forall<i> 0 <= i && i < 2 * PAGE@ ==> bytes((^*caps).new_live)[i] ==
        if i < 37 { bytes((**caps).old_live)[i] } else { bytes((**caps).new_available)[i] })]
    unsafe fn resize_proof(&mut self, source: &mut ResizeSource, pointer: *mut u8,
        old: Layout, new: Layout, mut caps: Ghost<&mut RunCaps>) -> *mut u8 {
        let previous = small_class_proof(old);
        let next = small_class_proof(new);
        if previous.is_some() && previous == next {
            return pointer;
        }
        if previous.is_none() && next.is_none() && run_geometry_proof(old) == run_geometry_proof(new) {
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
        let result = unsafe { self.allocate_proof(source, new, priority, ghost!(&mut **caps)) };
        if !result.is_null() {
            unsafe {
                let (old_loan, new_loan) = ghost! {
                    let state = &mut **caps;
                    let old = state.old_live.as_mut().unwrap();
                    let new = state.new_live.as_mut().unwrap();
                    old.disjoint_lemma(&*new);
                    (old, new)
                }.split();
                copy_bytes(pointer, result, old.size().min(new.size()), ghost!(&**old_loan), new_loan);
                ghost! { drop(old_loan.into_inner()); };
                self.release_proof(source, pointer, old, ghost!(&mut **caps));
            }
        }
        result
    }
}
