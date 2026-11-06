//! B8-6 fallback: checked fixed-direct dispatch facts and selected direct bodies.
//! Ordinary and hinted native64 receivers; not a full entry/slab theorem.
//! Layout observations, raw copy and provider poison are explicit std TCB.
use super::*;
use core::{alloc::Layout, mem::MaybeUninit};
use creusot_std::{ghost::{Perm, perm::PermTarget}, logic::Seq, prelude::*};

#[logic(opaque)]
#[trusted]
fn layout_size(_: Layout) -> usize { dead }
#[logic(opaque)]
#[trusted]
fn layout_align(_: Layout) -> usize { dead }

extern_spec! {
    // The fixed-direct classifier returns before this std operation. This weak
    // contract admits its ordinary valid domain and assumes no result law.
    impl usize {
        #[requires(rhs != 0usize && self@ + rhs@ - 1 <= usize::MAX@)]
        const fn next_multiple_of(self, rhs: usize) -> usize;
        #[requires(rhs != 0usize)]
        const fn div_ceil(self, rhs: usize) -> usize;
    }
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

#[erasure(super::guard_selection)]
#[requires(layout_align(old) == PAGE && layout_size(old) == 37usize)]
#[requires(layout_align(new) == PAGE && layout_size(new) == 65537usize)]
#[ensures(result.is_null_logic())]
unsafe fn guard_selection_proof(pointer: *mut u8, old: Layout, new: Layout) -> *mut u8 {
        let previous = small_class_proof(old);
        let next = small_class_proof(new);
        proof_assert!(previous == None && next == None);
        if previous.is_some() && previous == next {
            return pointer;
        }
        if previous.is_none() && next.is_none() && run_geometry_proof(old) == run_geometry_proof(new) {
            return pointer;
        }
    ptr::null_mut()
}

// The intrinsic's physical effect is a visible std TCB boundary, not an
// allocation/resize law. It demands two independently owned disjoint regions.
#[trusted]
#[erasure(core::ptr::copy_nonoverlapping::<u8>)]
#[requires((**old).ward().thin() as *const u8 == source)]
#[requires((**new).ward().thin() as *mut u8 == destination)]
#[requires(count@ <= (**old).val_unsized()@.len() && count@ <= (**new).val_unsized()@.len())]
#[requires((**old).ward().is_disjoint((**old).val_unsized(), (**new).ward(), (**new).val_unsized()))]
#[ensures((^*new).ward() == (**new).ward())]
#[ensures((^*new).val_unsized()@.len() == (**new).val_unsized()@.len())]
#[ensures(forall<i> 0 <= i && i < (**new).val_unsized()@.len() ==>
    (^*new).val_unsized()@[i]@ == if i < count@ { (**old).val_unsized()@[i]@ }
        else { (**new).val_unsized()@[i]@ })]
unsafe fn copy_bytes(source: *const u8, destination: *mut u8, count: usize,
    old: Ghost<&Perm<*const [MaybeUninit<u8>]>>, new: Ghost<&mut Perm<*const [MaybeUninit<u8>]>>) {
    unsafe { core::ptr::copy_nonoverlapping(source, destination, count) }
}

struct RunCaps<'a> {
    old_live: Option<&'a mut Perm<*const [MaybeUninit<u8>]>>,
    new_available: Option<&'a mut Perm<*const [MaybeUninit<u8>]>>,
    new_live: Option<&'a mut Perm<*const [MaybeUninit<u8>]>>,
    returned_old: Option<&'a mut Perm<*const [MaybeUninit<u8>]>>,
}
// Preserve the original mutable loan's eventual token when its role moves.
// Current ward/view equality alone does not reconnect the original owner.
#[logic(prophetic, open(self))]
fn future(slot: Option<&mut Perm<*const [MaybeUninit<u8>]>>) -> Option<Perm<*const [MaybeUninit<u8>]>> {
    pearlite! { match slot { None => None, Some(own) => Some(^own) } }
}
#[check(ghost)]
#[bitwise_proof]
#[ensures(PAGE != 0usize && PAGE & (PAGE - 1usize) == 0usize)]
fn page_alignment() {}
#[logic(open(self))]
fn key(slot: Option<&mut Perm<*const [MaybeUninit<u8>]>>) -> Option<*const [MaybeUninit<u8>]> {
    match slot { None => None, Some(own) => Some(*own.ward()) }
}
#[logic(open(self))]
fn states(image: Seq<MaybeUninit<u8>>) -> Seq<Option<u8>> {
    pearlite! { Seq::create(image.len(), |i: Int| image[i]@) }
}
#[logic(open(self))]
fn bytes(slot: Option<&mut Perm<*const [MaybeUninit<u8>]>>) -> creusot_std::logic::Seq<Option<u8>> {
    pearlite! { match slot { None => Seq::empty(), Some(own) => states(own.val_unsized()@) } }
}
#[logic(open(self))]
fn source_ready(source: ResizeSource, caps: RunCaps) -> bool {
    pearlite! {
        source.old_count == 1usize && source.new_count == 2usize
        && !source.old_base.is_null_logic() && !source.new_base.is_null_logic()
        && source.old_live && !source.new_live && source.allocations == 1usize && source.releases == 0usize
        && (match caps.old_live { None => false, Some(own) => own.ward().thin() as *const u8 == source.old_base
            && own.val_unsized()@.len() == PAGE@ && own.ward().is_aligned_to_logic(PAGE) })
        && (match caps.new_available { None => false, Some(own) => own.ward().thin() as *const u8 == source.new_base
            && own.val_unsized()@.len() == 2 * PAGE@ && own.ward().is_aligned_to_logic(PAGE) })
        && key(caps.new_live) == None && key(caps.returned_old) == None
    }
}

#[logic(open(self))]
fn image_outcome(refuse: bool, old_before: Seq<Option<u8>>, new_before: Seq<Option<u8>>,
    old_after: Seq<Option<u8>>, new_after: Seq<Option<u8>>) -> bool {
    pearlite! {
        old_after.len() == PAGE@ && new_after.len() == 2 * PAGE@
        && if refuse { old_after == old_before && new_after == new_before }
        else {
            (forall<i> 0 <= i && i < PAGE@ ==> old_after[i] == Some(0xd9u8))
            && (forall<i> 0 <= i && i < 2 * PAGE@ ==>
                new_after[i] == if i < 37 { old_before[i] } else { new_before[i] })
        }
    }
}

/// Own actual caller-supplied images; neither capacity needs initialized u8s.
/// The explicit alignment admission is reached by native constructed owners.
#[requires(old_image@.len() == PAGE@ && new_image@.len() == 2 * PAGE@)]
#[requires(layout_align(old) == PAGE && layout_size(old) == 37usize)]
#[requires(layout_align(new) == PAGE && layout_size(new) == 65537usize)]
#[ensures(^heap == *heap)]
#[ensures(match result {
    None => states((^old_image)@) == states(old_image@) && states((^new_image)@) == states(new_image@),
    Some(moved) => moved == !refuse && image_outcome(refuse, states(old_image@), states(new_image@),
        states((^old_image)@), states((^new_image)@)),
})]
unsafe fn owning_images<const BANDS: usize, const PAGE_BANDS: usize>(
    heap: &mut AllocatorHeap<BANDS, PAGE_BANDS>, old_image: &mut [MaybeUninit<u8>],
    new_image: &mut [MaybeUninit<u8>], old: Layout, new: Layout, refuse: bool) -> Option<bool> {
    let old_before = snapshot!(states(old_image@));
    let new_before = snapshot!(states(new_image@));
    let (old_pointer, mut old_permission) = Perm::from_mut(old_image);
    let (new_pointer, mut new_permission) = Perm::from_mut(new_image);
    ghost! { page_alignment(); };
    if !(old_pointer as *mut MaybeUninit<u8>).is_aligned_to(PAGE)
        || !(new_pointer as *mut MaybeUninit<u8>).is_aligned_to(PAGE) {
        return None;
    }
    ghost! {
        let _old_live = old_permission.inner.live();
        let _new_live = new_permission.inner.live();
    };
    ghost_let!(mut old_token = &mut *old_permission.inner);
    ghost_let!(mut new_token = &mut *new_permission.inner);
    let mut caps = ghost! { RunCaps {
        old_live: Some(&mut **old_token),
        new_available: Some(&mut **new_token),
        new_live: None, returned_old: None,
    } };
    let mut source = ResizeSource {
        old_base: old_pointer as *mut u8, new_base: new_pointer as *mut u8,
        old_count: 1, new_count: 2, old_live: true, new_live: false,
        allocations: 1, calls: 1, refuse, releases: 0,
        released_base: ptr::null_mut(), released_count: 0,
    };
    proof_assert!(source_ready(source, *caps));
    let selection = unsafe { guard_selection_proof(source.old_base, old, new) };
    assert!(selection.is_null());
    let result = unsafe { heap.resize_proof(&mut source, old_pointer as *mut u8,
        old, new, WritePriority(128), caps.borrow_mut()) };
    assert!(result.is_null() == refuse && source.calls == 2usize);
    if refuse {
        assert!(source.old_live && !source.new_live && source.allocations == 1usize && source.releases == 0usize);
        proof_assert!(key(caps.old_live) == Some(old_pointer as *const [MaybeUninit<u8>])
            && key(caps.returned_old) == None);
    } else {
        assert!(!source.old_live && source.new_live && source.releases == 1usize);
        proof_assert!(key(caps.old_live) == None
            && key(caps.returned_old) == Some(old_pointer as *const [MaybeUninit<u8>]));
    }
    drop(caps);
    drop(old_token);
    drop(new_token);
    drop(old_permission);
    drop(new_permission);
    proof_assert!(image_outcome(refuse, *old_before, *new_before,
        states(old_image@), states(new_image@)));
    Some(!result.is_null())
}

#[requires(old_image@.len() == PAGE@ && new_image@.len() == 2 * PAGE@)]
#[requires(layout_align(old) == PAGE && layout_size(old) == 37usize)]
#[requires(layout_align(new) == PAGE && layout_size(new) == 65537usize)]
#[ensures(^heap == *heap)]
#[ensures(match result {
    None => states((^old_image)@) == states(old_image@) && states((^new_image)@) == states(new_image@),
    Some(moved) => moved == !refuse && image_outcome(refuse, states(old_image@), states(new_image@),
        states((^old_image)@), states((^new_image)@)),
})]
unsafe fn ordinary_owning_images(heap: &mut AllocatorHeap<2, 1>,
    old_image: &mut [MaybeUninit<u8>], new_image: &mut [MaybeUninit<u8>],
    old: Layout, new: Layout, refuse: bool) -> Option<bool> {
    unsafe { owning_images(heap, old_image, new_image, old, new, refuse) }
}

#[requires(old_image@.len() == PAGE@ && new_image@.len() == 2 * PAGE@)]
#[requires(layout_align(old) == PAGE && layout_size(old) == 37usize)]
#[requires(layout_align(new) == PAGE && layout_size(new) == 65537usize)]
#[ensures(^heap == *heap)]
#[ensures(match result {
    None => states((^old_image)@) == states(old_image@) && states((^new_image)@) == states(new_image@),
    Some(moved) => moved == !refuse && image_outcome(refuse, states(old_image@), states(new_image@),
        states((^old_image)@), states((^new_image)@)),
})]
unsafe fn hinted_owning_images(heap: &mut AllocatorHeap<3, 2>,
    old_image: &mut [MaybeUninit<u8>], new_image: &mut [MaybeUninit<u8>],
    old: Layout, new: Layout, refuse: bool) -> Option<bool> {
    unsafe { owning_images(heap, old_image, new_image, old, new, refuse) }
}
#[logic(open(self))]
fn acquired(source: ResizeSource, caps: RunCaps) -> bool {
    pearlite! {
        source.old_count == 1usize && source.new_count == 2usize
        && !source.old_base.is_null_logic() && !source.new_base.is_null_logic()
        && source.old_live && source.new_live && source.allocations == 2usize && source.releases == 0usize && source.calls == 2usize
        && (match caps.old_live { None => false, Some(own) => own.ward().thin() as *const u8 == source.old_base
            && own.val_unsized()@.len() == PAGE@ && own.ward().is_aligned_to_logic(PAGE) })
        && (match caps.new_live { None => false, Some(own) => own.ward().thin() as *const u8 == source.new_base
            && own.val_unsized()@.len() == 2 * PAGE@ && own.ward().is_aligned_to_logic(PAGE) })
        && key(caps.new_available) == None && key(caps.returned_old) == None
    }
}

#[trusted]
#[erasure(core::ptr::write_bytes::<u8>)]
#[requires((**own).ward().thin() as *mut u8 == pointer && count@ == (**own).val_unsized()@.len())]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures((^*own).val_unsized()@.len() == count@)]
#[ensures(forall<i> 0 <= i && i < count@ ==> (^*own).val_unsized()@[i]@ == Some(value))]
unsafe fn overwrite_returned(pointer: *mut u8, value: u8, count: usize, own: Ghost<&mut Perm<*const [MaybeUninit<u8>]>>) {
    unsafe { core::ptr::write_bytes(pointer, value, count) }
}

impl ResizeSource {
    #[erasure(<ResizeSource as PageSource>::allocate_pages)]
    #[requires(source_ready(*self, **caps) && self.calls == 1usize && count == 2usize && alignment_pages == 1usize)]
    #[ensures(self.refuse ==> source_ready(^self, ^*caps))]
    #[ensures(!self.refuse ==> acquired(^self, ^*caps))]
    #[ensures((^self).calls == 2usize && (^self).refuse == self.refuse)]
    #[ensures(key((^*caps).old_live) == key((**caps).old_live))]
    #[ensures(bytes((^*caps).old_live) == bytes((**caps).old_live))]
    #[ensures(key((^*caps).new_live) == if self.refuse { None } else { key((**caps).new_available) })]
    #[ensures(bytes((^*caps).new_live) == if self.refuse { Seq::empty() } else { bytes((**caps).new_available) })]
    #[ensures(key((^*caps).new_available) == if self.refuse { key((**caps).new_available) } else { None })]
    #[ensures(bytes((^*caps).new_available) == if self.refuse { bytes((**caps).new_available) } else { Seq::empty() })]
    #[ensures(key((^*caps).returned_old) == None)]
    #[ensures((^self).old_base == self.old_base && (^self).new_base == self.new_base)]
    #[ensures(match result { None => self.refuse, Some(pointer) => !self.refuse && pointer@ == self.new_base })]
    #[ensures(future((^*caps).old_live) == future((**caps).old_live))]
    #[ensures(future((^*caps).new_live) == if self.refuse { None } else { future((**caps).new_available) })]
    #[ensures(future((^*caps).new_available) == if self.refuse { future((**caps).new_available) } else { None })]
    unsafe fn allocate_pages_proof(&mut self, count: usize, alignment_pages: usize,
        mut caps: Ghost<&mut RunCaps>) -> Option<NonNull<u8>> {
        self.calls += 1;
        assert!(alignment_pages == 1);
        if self.allocations != 0 && self.refuse {
            return None;
        }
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
    #[ensures((^self).calls == self.calls && (^self).refuse == self.refuse)]
    #[ensures(bytes((^*caps).returned_old).len() == PAGE@)]
    #[ensures(forall<i> 0 <= i && i < PAGE@ ==> bytes((^*caps).returned_old)[i] == Some(0xd9u8))]
    #[ensures(future((^*caps).returned_old) == future((**caps).old_live))]
    #[ensures(future((^*caps).new_live) == future((**caps).new_live))]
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
            ghost!(&mut **(**caps).returned_old.as_mut().unwrap())); }
    }
}

impl<const BANDS: usize, const PAGE_BANDS: usize> AllocatorHeap<BANDS, PAGE_BANDS> {
    #[ensures(^self == *self)]
    #[erasure(super::AllocatorHeap::<BANDS, PAGE_BANDS>::allocate)]
    #[requires(source_ready(*source, **caps) && source.calls == 1usize)]
    #[requires(layout_align(layout) == PAGE && layout_size(layout) == 65537usize)]
    #[ensures(source.refuse ==> source_ready(^source, ^*caps))]
    #[ensures(!source.refuse ==> acquired(^source, ^*caps))]
    #[ensures(result.is_null_logic() == source.refuse)]
    #[ensures(!source.refuse ==> result == source.new_base)]
    #[ensures((^source).calls == 2usize && (^source).refuse == source.refuse)]
    #[ensures((^source).old_base == source.old_base && (^source).new_base == source.new_base)]
    #[ensures(bytes((^*caps).old_live) == bytes((**caps).old_live))]
    #[ensures(key((^*caps).old_live) == key((**caps).old_live))]
    #[ensures(bytes((^*caps).new_live) == if source.refuse { Seq::empty() } else { bytes((**caps).new_available) })]
    #[ensures(key((^*caps).new_live) == if source.refuse { None } else { key((**caps).new_available) })]
    #[ensures(bytes((^*caps).new_available) == if source.refuse { bytes((**caps).new_available) } else { Seq::empty() })]
    #[ensures(key((^*caps).new_available) == if source.refuse { key((**caps).new_available) } else { None })]
    #[ensures(key((^*caps).returned_old) == None)]
    #[ensures(future((^*caps).old_live) == future((**caps).old_live))]
    #[ensures(future((^*caps).new_live) == if source.refuse { None } else { future((**caps).new_available) })]
    #[ensures(future((^*caps).new_available) == if source.refuse { future((**caps).new_available) } else { None })]
    unsafe fn allocate_proof(&mut self, source: &mut ResizeSource, layout: Layout, priority: WritePriority,
        mut caps: Ghost<&mut RunCaps>) -> *mut u8 {
        let Some((count, alignment)) = run_geometry_proof(layout) else {
            return ptr::null_mut();
        };
        unsafe {
            source
                .allocate_pages_proof(count, alignment, ghost!(&mut **caps))
                .map_or(ptr::null_mut(), NonNull::as_ptr)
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
    #[ensures((^source).calls == source.calls && (^source).refuse == source.refuse)]
    #[ensures(bytes((^*caps).returned_old).len() == PAGE@)]
    #[ensures(forall<i> 0 <= i && i < PAGE@ ==> bytes((^*caps).returned_old)[i] == Some(0xd9u8))]
    #[ensures(future((^*caps).returned_old) == future((**caps).old_live))]
    #[ensures(future((^*caps).new_live) == future((**caps).new_live))]
    unsafe fn release_proof(&mut self, source: &mut ResizeSource, pointer: *mut u8, layout: Layout,
        caps: Ghost<&mut RunCaps>) {
        let (count, _) = run_geometry_proof(layout).expect("live allocation has valid geometry");
        unsafe { source.release_pages_proof(NonNull::new_unchecked(pointer), count, caps); }
    }

    #[ensures(^self == *self)]
    #[erasure(super::AllocatorHeap::<BANDS, PAGE_BANDS>::resize)]
    #[requires(source_ready(*source, **caps) && source.calls == 1usize && pointer == source.old_base)]
    #[requires(layout_align(old) == PAGE && layout_size(old) == 37usize)]
    #[requires(layout_align(new) == PAGE && layout_size(new) == 65537usize)]
    #[ensures(result.is_null_logic() == source.refuse)]
    #[ensures(!source.refuse ==> result == source.new_base)]
    #[ensures((^source).old_base == source.old_base && (^source).new_base == source.new_base)]
    #[ensures((^source).calls == 2usize && (^source).refuse == source.refuse)]
    #[ensures(source.refuse ==> source_ready(^source, ^*caps)
        && key((^*caps).old_live) == key((**caps).old_live)
        && bytes((^*caps).old_live) == bytes((**caps).old_live)
        && key((^*caps).new_available) == key((**caps).new_available)
        && bytes((^*caps).new_available) == bytes((**caps).new_available))]
    #[ensures(!source.refuse ==> !(^source).old_live && (^source).new_live && (^source).releases == 1usize
        && (^source).released_base == source.old_base && (^source).released_count == 1usize
        && key((^*caps).old_live) == None && key((^*caps).new_available) == None
        && key((^*caps).returned_old) == key((**caps).old_live)
        && key((^*caps).new_live) == key((**caps).new_available))]
    #[ensures(!source.refuse ==> bytes((^*caps).new_live).len() == 2 * PAGE@)]
    #[ensures(!source.refuse ==> forall<i> 0 <= i && i < 2 * PAGE@ ==> bytes((^*caps).new_live)[i] ==
        if i < 37 { bytes((**caps).old_live)[i] } else { bytes((**caps).new_available)[i] })]
    #[ensures(!source.refuse ==> bytes((^*caps).returned_old).len() == PAGE@
        && forall<i> 0 <= i && i < PAGE@ ==> bytes((^*caps).returned_old)[i] == Some(0xd9u8))]
    #[ensures(source.refuse ==> future((^*caps).old_live) == future((**caps).old_live)
        && future((^*caps).new_available) == future((**caps).new_available))]
    #[ensures(!source.refuse ==> future((^*caps).returned_old) == future((**caps).old_live)
        && future((^*caps).new_live) == future((**caps).new_available))]
    unsafe fn resize_proof(&mut self, source: &mut ResizeSource, pointer: *mut u8,
        old: Layout, new: Layout, priority: WritePriority, mut caps: Ghost<&mut RunCaps>) -> *mut u8 {
        let old_prefix = snapshot!(bytes((**caps).old_live));
        let replacement_before = snapshot!(bytes((**caps).new_available));
        let result = unsafe { self.allocate_proof(source, new, priority, ghost!(&mut **caps)) };
        if !result.is_null() {
            unsafe {
                let (old_loan, new_loan) = ghost! {
                    let state = &mut **caps;
                    let old = &mut **state.old_live.as_mut().unwrap();
                    let new = &mut **state.new_live.as_mut().unwrap();
                    old.disjoint_lemma(&*new);
                    (old, new)
                }.split();
                copy_bytes(pointer, result, old.size().min(new.size()), ghost!(&**old_loan), new_loan);
                ghost! { drop(old_loan.into_inner()); };
                self.release_proof(source, pointer, old, ghost!(&mut **caps));
                proof_assert!(bytes((**caps).new_live)[36] == old_prefix[36]);
                proof_assert!(bytes((**caps).new_live)[37] == replacement_before[37]);
                proof_assert!(key((**caps).old_live) == None);
            }
        }
        result
    }
}
