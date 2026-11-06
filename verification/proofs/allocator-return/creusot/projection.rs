use super::*;
use core::mem::MaybeUninit;
use creusot_std::invariant::Guarded;

struct PageParts<'a> {
    header: Guarded<&'a mut Perm<*const PageHeader>, *const PageHeader>,
    padding: Guarded<&'a mut Perm<*const [MaybeUninit<u8>]>, *const [MaybeUninit<u8>]>,
    payload: Guarded<&'a mut Perm<*const [MaybeUninit<u8>]>, *const [MaybeUninit<u8>]>,
}
// Explicit native repr(C)/parent-origin leaf. It loans every byte of the same
// page through disjoint fields; no later parent reference is used until rejoin.
// This is not a Rust alias-model or compiled-Wasm refinement theorem.
#[trusted]
#[ensures(result.2.header.guard() == result.0 as *const PageHeader)]
#[ensures(result.2.padding.guard().thin() as *const u8 == (result.0 as *const u8).offset_logic(88))]
#[ensures(result.2.payload.guard().thin() == result.1 as *const MaybeUninit<u8>)]
#[ensures(result.2.header.inner.val() == image.header)]
#[ensures(result.2.padding.inner.val_unsized()@ == image.padding@)]
#[ensures(result.2.payload.inner.val_unsized()@ == image.payload@)]
#[ensures((^image).header == (^result.2.header.inner).val())]
#[ensures((^image).padding@ == (^result.2.padding.inner).val_unsized()@)]
#[ensures((^image).payload@ == (^result.2.payload.inner).val_unsized()@)]
#[ensures(result.2.padding.inner.val_unsized()@.len() == 424)]
#[ensures(result.2.payload.inner.val_unsized()@.len() == 65024)]
#[ensures(result.1 as *const u8 == (result.0 as *const u8).offset_logic(512))]
#[ensures(!(result.0 as *const PageHeader).is_null_logic())]
#[ensures((result.0 as *const u8).is_aligned_to_logic(65536usize))]
fn page_parts_proof(image: &mut super::super::super::PageImage)
    -> (*mut PageHeader, *mut MaybeUninit<u8>, Ghost<PageParts<'_>>) {
    let parent = image as *mut super::super::super::PageImage;
    let header = parent.cast::<PageHeader>();
    let padding = unsafe { core::ptr::addr_of_mut!((*parent).padding).cast::<MaybeUninit<u8>>() };
    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast::<MaybeUninit<u8>>() };
    let (_, header_permission) = Perm::from_mut(unsafe { &mut *header });
    let (_, padding_permission) = Perm::from_mut(unsafe { core::slice::from_raw_parts_mut(padding, 424) });
    let (_, payload_permission) = Perm::from_mut(unsafe { &mut (&mut (*parent).payload)[..] });
    (header, payload, ghost! { PageParts {
        header: header_permission.into_inner(), padding: padding_permission.into_inner(),
        payload: payload_permission.into_inner(),
    } })
}
