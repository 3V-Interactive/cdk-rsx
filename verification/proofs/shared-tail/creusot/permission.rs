//! A permission-aware reborrow attempt; strict erasure must preserve the actual
//! original field-address operation. Header and tail resources are conditional;
//! their construction from the ultimate dynamic allocation remains open.
use super::*;
use creusot_std::{ghost::Perm, prelude::*};

#[erasure(super::elements::<u8>)]
#[requires(*header_permission.ward() == header@ as *const Header<u8>)]
#[requires(tail_permission.ward().thin() == (header@ as *const u8).offset_logic(16))]
#[requires(tail_permission.val_unsized()@.len() == 4)]
#[ensures(result as *const u8 == tail_permission.ward().thin())]
fn elements_origin(header: NonNull<Header<u8>>,
    header_permission: Ghost<&mut Perm<*const Header<u8>>>,
    tail_permission: Ghost<&Perm<*const [u8]>>) -> *mut u8 {
    unsafe { ptr::addr_of_mut!((*Perm::as_mut(header.as_ptr(), header_permission)).elements).cast::<u8>() }
}
