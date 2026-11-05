//! N7 first interface checkpoint: Layout geometry, owned bytes and retirement.
//! Layout observations and the raw copy are explicit standard-library TCB.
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
    let mut old = creusot_std::vec![0xa5u8; 37];
    let mut new = creusot_std::vec![0x3cu8; 53];
    let old_slice: &mut [u8] = &mut old;
    let new_slice: &mut [u8] = &mut new;
    let (source, mut old_permission) = Perm::from_mut(old_slice);
    let (destination, mut new_permission) = Perm::from_mut(new_slice);
    ghost! { old_permission.inner.disjoint_lemma(&*new_permission.inner); };
    unsafe { copy_bytes(source as *const u8, destination as *mut u8, 37,
        ghost!(&*old_permission.inner), ghost!(&mut *new_permission.inner)); }
    drop(old_permission);
    drop(new_permission);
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
