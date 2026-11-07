//! Exact selected suffix after a supplied real allocation, not a backend result
//! assumption or a dispatch/old-owner-consumption theorem.
use super::*;
use core::mem::MaybeUninit;
use creusot_std::{ghost::Perm, logic::Seq, prelude::*};

#[logic(opaque)]
#[trusted]
fn layout_size(_: Layout) -> usize { dead }

extern_spec! {
    impl Layout {
        #[ensures(result == layout_size(*self))]
        const fn size(&self) -> usize;
        #[requires(align == 1usize && size@ <= isize::MAX@)]
        #[ensures(match result { Ok(layout) => layout_size(layout) == size, Err(_) => false })]
        const fn from_size_align(size: usize, align: usize) -> Result<Layout, core::alloc::LayoutError>;
    }
}

#[logic(open(self))]
fn states(bytes: Seq<MaybeUninit<u8>>) -> Seq<Option<u8>> {
    pearlite! { Seq::create(bytes.len(), |i: Int| bytes[i]@) }
}
#[logic(open(self))]
fn tail_effect(before: Seq<Option<u8>>, after: Seq<Option<u8>>, old: usize, new: usize, zero: bool) -> bool {
    pearlite! { before.len() == after.len() && forall<i> 0 <= i && i < before.len() ==>
        after[i] == if zero && old < new && old@ <= i && i < new@ { Some(0u8) } else { before[i] } }
}

// Three raw standard-library laws. Each consumes only the supplied ultimate
// byte permission; none grants a resize result, allocation or owner transfer.
#[trusted]
#[erasure(<*mut u8>::add)]
#[requires(own.ward().thin() as *const u8 == pointer as *const u8)]
#[requires(count@ <= own.val_unsized()@.len())]
#[requires(own.val_unsized()@.len() <= isize::MAX@)]
#[requires(own.ward().thin().addr_logic()@ + own.val_unsized()@.len() <= usize::MAX@)]
#[ensures(result as *const MaybeUninit<u8> == own.ward().thin().offset_logic(count@))]
unsafe fn add_bytes(pointer: *mut u8, count: usize, own: Ghost<&Perm<*const [MaybeUninit<u8>]>>) -> *mut u8 {
    unsafe { pointer.add(count) }
}

#[trusted]
#[erasure(<*mut u8>::write_bytes)]
#[requires(0 <= *start && *start + count@ <= (**own).val_unsized()@.len())]
#[requires((**own).val_unsized()@.len() <= isize::MAX@)]
#[requires((**own).ward().thin().addr_logic()@ + (**own).val_unsized()@.len() <= usize::MAX@)]
#[requires(pointer as *const MaybeUninit<u8> == (**own).ward().thin().offset_logic(*start))]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures((^*own).val_unsized()@.len() == (**own).val_unsized()@.len())]
#[ensures(forall<i> 0 <= i && i < (**own).val_unsized()@.len() ==>
    (^*own).val_unsized()@[i]@ == if *start <= i && i < *start + count@ { Some(value) }
        else { (**own).val_unsized()@[i]@ })]
unsafe fn write_bytes(pointer: *mut u8, value: u8, count: usize,
    own: Ghost<&mut Perm<*const [MaybeUninit<u8>]>>, start: Ghost<Int>) {
    unsafe { pointer.write_bytes(value, count) }
}

#[trusted]
#[erasure(super::slice)]
#[ensures(result@.thin() == pointer@ as *const u8 && result@.len_logic() == size)]
fn slice_proof(pointer: NonNull<u8>, size: usize) -> NonNull<[u8]> {
    NonNull::slice_from_raw_parts(pointer, size)
}

#[erasure(super::resize_result)]
#[requires((**own).ward().thin() as *const u8 == next@ as *const u8)]
#[requires(layout_size(new)@ <= (**own).val_unsized()@.len())]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures(tail_effect(states((**own).val_unsized()@), states((^*own).val_unsized()@),
    layout_size(old), layout_size(new), zero_tail))]
#[ensures(match result { Ok(bytes) => bytes@.thin() == next@ as *const u8
    && bytes@.len_logic() == layout_size(new), Err(_) => false })]
unsafe fn resize_result_proof(next: NonNull<u8>, old: Layout, new: Layout, zero_tail: bool,
    mut own: Ghost<&mut Perm<*const [MaybeUninit<u8>]>>) -> Result<NonNull<[u8]>, AllocError> {
    ghost! { let _live = (**own).live(); };
    let start = snapshot!(layout_size(old)@);
    if zero_tail && new.size() > old.size() {
        unsafe {
            write_bytes(add_bytes(next.as_ptr(), old.size(), ghost!(&**own)), 0,
                new.size() - old.size(), ghost!(&mut **own), ghost! { start.into_ghost().into_inner() });
        }
    }
    Ok(slice_proof(next, new.size()))
}

#[requires(layout_size(new)@ <= image@.len())]
#[ensures(tail_effect(states(image@), states((^image)@), layout_size(old), layout_size(new), zero_tail))]
#[ensures(result@.len_logic() == layout_size(new))]
unsafe fn owning_result(image: &mut [MaybeUninit<u8>], old: Layout, new: Layout, zero_tail: bool) -> NonNull<[u8]> {
    let before = snapshot!(states(image@));
    let (pointer, mut permission) = Perm::from_mut(image);
    let next = unsafe { NonNull::new_unchecked(pointer as *mut u8) };
    ghost_let!(mut original = &mut *permission.inner);
    let result = unsafe { resize_result_proof(next, old, new, zero_tail, ghost!(&mut **original)) }.unwrap();
    proof_assert!(tail_effect(*before, states((**original).val_unsized()@), layout_size(old), layout_size(new), zero_tail));
    drop(original);
    drop(permission);
    proof_assert!(tail_effect(*before, states(image@), layout_size(old), layout_size(new), zero_tail));
    result
}

fn new_tail_witness() {
    let mut image = [MaybeUninit::new(0x51u8), MaybeUninit::uninit(), MaybeUninit::new(0xa5u8), MaybeUninit::uninit()];
    let old = Layout::from_size_align(1, 1).unwrap();
    let new = Layout::from_size_align(3, 1).unwrap();
    let result = unsafe { owning_result(&mut image, old, new, true) };
    proof_assert!(result@.len_logic() == 3usize);
    proof_assert!(image[0]@ == Some(0x51u8));
    proof_assert!(image[1]@ == Some(0u8) && image[2]@ == Some(0u8));
    proof_assert!(image[3]@ == None);
}

fn no_zero_witness() {
    let mut image = [MaybeUninit::new(0x51u8), MaybeUninit::uninit(), MaybeUninit::new(0xa5u8), MaybeUninit::uninit()];
    let old = Layout::from_size_align(1, 1).unwrap();
    let new = Layout::from_size_align(3, 1).unwrap();
    unsafe { owning_result(&mut image, old, new, false) };
    proof_assert!(image[0]@ == Some(0x51u8) && image[2]@ == Some(0xa5u8));
    proof_assert!(image[1]@ == None && image[3]@ == None);
}

fn shrinking_witness() {
    let mut image = [MaybeUninit::uninit(), MaybeUninit::new(0xa5u8)];
    let old = Layout::from_size_align(2, 1).unwrap();
    let new = Layout::from_size_align(1, 1).unwrap();
    unsafe { owning_result(&mut image, old, new, true) };
    proof_assert!(image[0]@ == None && image[1]@ == Some(0xa5u8));
}

fn empty_witness() {
    let mut image: [MaybeUninit<u8>; 0] = [];
    let zero = Layout::from_size_align(0, 1).unwrap();
    let result = unsafe { owning_result(&mut image, zero, zero, true) };
    proof_assert!(result@.len_logic() == 0usize);
}
