// Native representation bridges only. Neither leaf provides an allocator,
// release, final-span-count or PageSource postcondition.
struct SlabPart<'a> {
    slab: Guarded<&'a mut Perm<*const Slab>, *const Slab>,
}

#[trusted]
#[requires(*(**owner).ward() == parent as *const SlabPageImage)]
#[ensures(result.2.slab.guard() == result.0 as *const Slab)]
#[ensures(result.2.slab.inner.val() == (**owner).val().slab)]
#[ensures((^*owner).ward() == (**owner).ward())]
#[ensures((^*owner).val().slab == (^result.2.slab.inner).val())]
#[ensures((^*owner).val().header == (**owner).val().header)]
#[ensures((^*owner).val().padding@ == (**owner).val().padding@)]
#[ensures((^*owner).val().cells@ == (**owner).val().cells@)]
#[ensures((^*owner).val().free_suffix@ == (**owner).val().free_suffix@)]
#[ensures(result.0 as *const u8 == (parent as *const u8).offset_logic(512))]
#[ensures(result.1 as *const u8 == (parent as *const u8).offset_logic(544))]
#[ensures(result.1 as *const u8 == (result.0 as *const u8).offset_logic(32))]
#[ensures((parent as *const u8).is_aligned_to_logic(65536usize))]
#[ensures((result.0 as *const u8).is_aligned_to_logic(256usize))]
#[ensures(!(result.0 as *const Slab).is_null_logic())]
fn slab_part_proof<'a>(parent: *mut SlabPageImage, mut owner: Ghost<&'a mut Perm<*const SlabPageImage>>)
    -> (*mut Slab, *mut u8, Ghost<SlabPart<'a>>) {
    let image = unsafe { Perm::as_mut(parent, ghost!(&mut **owner)) };
    let origin = image as *mut SlabPageImage;
    let slab = unsafe { core::ptr::addr_of_mut!((*origin).slab) };
    let cell = unsafe { core::ptr::addr_of_mut!((*origin).cells).cast::<u8>() };
    let (_, permission) = Perm::from_mut(unsafe { &mut *slab });
    (slab, cell, ghost! { SlabPart { slab: permission.into_inner() } })
}

// After the typed Slab loan ends, one same-parent byte view loans the complete
// 65024-byte payload. If that view's future state is unchanged, every typed
// payload field rejoins unchanged. An unconditional frame would be false:
// arbitrary writes through this view may alter those fields.
#[trusted]
#[requires(*(**owner).ward() == parent as *const SlabPageImage)]
#[requires((**owner).val().slab.previous.is_null_logic() && (**owner).val().slab.next.is_null_logic())]
#[ensures(result.0 == parent as *mut PageHeader)]
#[ensures(result.1 as *const u8 == (parent as *const u8).offset_logic(512))]
#[ensures(result.2.header.guard() == result.0 as *const PageHeader)]
#[ensures(result.2.padding.guard().thin() as *const u8 == (parent as *const u8).offset_logic(88))]
#[ensures(result.2.payload.guard().thin() == result.1 as *const MaybeUninit<u8>)]
#[ensures(result.2.header.inner.val() == (**owner).val().header)]
#[ensures(result.2.padding.inner.val_unsized()@ == (**owner).val().padding@)]
#[ensures(result.2.padding.inner.val_unsized()@.len() == 424)]
#[ensures(result.2.payload.inner.val_unsized()@.len() == 65024)]
#[ensures((^*owner).ward() == (**owner).ward())]
#[ensures((^*owner).val().header == (^result.2.header.inner).val())]
#[ensures((^*owner).val().padding@ == (^result.2.padding.inner).val_unsized()@)]
#[ensures((^result.2.payload.inner).val_unsized()@ == result.2.payload.inner.val_unsized()@ ==>
    (^*owner).val().slab == (**owner).val().slab
    && (^*owner).val().cells@ == (**owner).val().cells@
    && (^*owner).val().free_suffix@ == (**owner).val().free_suffix@)]
#[ensures((parent as *const u8).is_aligned_to_logic(65536usize))]
#[ensures(!(result.0 as *const PageHeader).is_null_logic())]
fn slab_page_bytes_proof<'a>(parent: *mut SlabPageImage, mut owner: Ghost<&'a mut Perm<*const SlabPageImage>>)
    -> (*mut PageHeader, *mut MaybeUninit<u8>, Ghost<PageParts<'a>>) {
    let image = unsafe { Perm::as_mut(parent, ghost!(&mut **owner)) };
    let origin = image as *mut SlabPageImage;
    let header = origin.cast::<PageHeader>();
    let padding = unsafe { core::ptr::addr_of_mut!((*origin).padding).cast::<MaybeUninit<u8>>() };
    let payload = unsafe { core::ptr::addr_of_mut!((*origin).slab).cast::<MaybeUninit<u8>>() };
    let (_, header_permission) = Perm::from_mut(unsafe { &mut *header });
    let (_, padding_permission) = Perm::from_mut(unsafe { core::slice::from_raw_parts_mut(padding, 424) });
    let (_, payload_permission) = Perm::from_mut(unsafe { core::slice::from_raw_parts_mut(payload, 65024) });
    (header, payload, ghost! { PageParts {
        header: header_permission.into_inner(), padding: padding_permission.into_inner(),
        payload: payload_permission.into_inner(),
    } })
}

// Fixed-class native arithmetic/address observations, separately checked on
// the unchanged production functions by the current Kani origin producer.
#[trusted]
#[erasure(super::super::super::slots)]
#[requires(class == 0usize)]
#[ensures(result == 28usize)]
fn slots_import(class: usize) -> usize { (span_bytes(class) - SLAB_HEADER) / stride(class) }

#[trusted]
#[erasure(super::super::super::span_order)]
#[requires(class == 0usize)]
#[ensures(result == 0usize)]
fn span_order_import(class: usize) -> usize { (span_bytes(class) / MIN_BLOCK).trailing_zeros() as usize }

#[trusted]
#[erasure(super::super::super::span_base)]
#[requires(class == 0usize)]
#[requires(pointer as *const u8 == (*origin as *const u8).offset_logic(32))]
#[requires((*origin as *const u8).is_aligned_to_logic(256usize))]
#[ensures(result == *origin)]
fn span_base_import(pointer: *mut u8, class: usize, origin: Ghost<*mut u8>) -> *mut u8 {
    pointer.with_addr(pointer.addr() & !(span_bytes(class) - 1))
}
