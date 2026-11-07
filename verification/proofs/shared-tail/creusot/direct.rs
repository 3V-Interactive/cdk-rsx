//! Deliberately untrusted actual raw-origin bridge. No pointer-origin axiom.
//! Its allocation permission is supplied conditionally, not manufactured here.
use super::*;
use creusot_std::{ghost::Perm, prelude::*};

#[erasure(super::elements::<u8>)]
#[requires(allocation.ward().thin() == header@ as *const u8)]
#[requires(allocation.val_unsized()@.len() == 24)]
#[requires((header@ as *const u8).is_aligned_to_logic(8usize))]
#[ensures(result as *const u8 == allocation.ward().thin().offset_logic(16))]
fn elements_origin(header: NonNull<Header<u8>>, allocation: Ghost<&Perm<*const [u8]>>) -> *mut u8 {
    // This is the original production operation, specialized only to u8.
    unsafe { ptr::addr_of_mut!((*header.as_ptr()).elements).cast::<u8>() }
}
