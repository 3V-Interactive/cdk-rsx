//! Small-order owned existing-bin path. Native64, singleton page, source-selected arm.
//! No physical PageSource constructor, fresh page, general heap or final return.
use super::*;
use creusot_std::invariant::Guarded;
use core::mem::MaybeUninit;

struct PageParts<'a> {
    header: Guarded<&'a mut Perm<*const PageHeader>, *const PageHeader>,
    payload: Guarded<&'a mut Perm<*const [MaybeUninit<u8>]>, *const [MaybeUninit<u8>]>,
}

// Narrow native repr(C)/field-origin leaf. Both permissions are obtained from
// disjoint fields projected through ONE PageImage parent raw pointer. No later
// safe reborrow from image may invalidate that parent-derived origin. This
// remains an explicit projection/aliasing leaf, not a Rust alias-model proof.
// The runner binds the complete body and the real compile-time layout asserts.
#[trusted]
#[ensures(result.2.header.guard() == result.0 as *const PageHeader)]
#[ensures(result.2.payload.guard().thin() == result.1 as *const MaybeUninit<u8>)]
#[ensures(result.2.header.inner.val() == image.header)]
#[ensures(result.2.payload.inner.val_unsized()@ == image.payload@)]
#[ensures((^image).header == (^result.2.header.inner).val())]
#[ensures((^image).payload@ == (^result.2.payload.inner).val_unsized()@)]
#[ensures(result.2.payload.inner.val_unsized()@.len() == 65024)]
#[ensures(result.1 as *const u8 == (result.0 as *const u8).offset_logic(512))]
#[ensures(!(result.0 as *const PageHeader).is_null_logic())]
#[ensures((result.0 as *const u8).is_aligned_to_logic(65536usize))]
fn page_parts_proof(image: &mut super::super::super::PageImage)
    -> (*mut PageHeader, *mut MaybeUninit<u8>, Ghost<PageParts<'_>>)
{
    let parent = image as *mut super::super::super::PageImage;
    let header = parent.cast::<PageHeader>();
    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast::<MaybeUninit<u8>>() };
    let (_, header_permission) = Perm::from_mut(unsafe { &mut *header });
    let (_, payload_permission) = Perm::from_mut(unsafe { &mut (&mut (*parent).payload)[..] });
    (header, payload, ghost! { PageParts {
        header: header_permission.into_inner(), payload: payload_permission.into_inner(),
    } })
}

// Raw offset/provenance leaf, not an allocator contract. The page header and
// payload have the same native allocation provenance supplied by page_parts.
#[trusted]
#[erasure(<*mut u8>::add)]
#[requires(payload.val_unsized()@.len() == 65024)]
#[requires(payload.ward().thin() as *const u8 == (base as *const u8).offset_logic(512))]
#[requires(512usize <= count && count < 65536usize)]
#[ensures(result as *const u8 == (base as *const u8).offset_logic(count@))]
#[ensures(result as *const MaybeUninit<u8> == payload.ward().thin().offset_logic(count@ - 512))]
unsafe fn page_add(base: *mut u8, count: usize,
    payload: Ghost<&Perm<*const [MaybeUninit<u8>]>>) -> *mut u8 {
    unsafe { base.add(count) }
}

#[logic(open(self))]
fn singleton(heap: super::super::super::Heap, page: *mut PageHeader, bin: usize) -> bool {
    pearlite! { forall<i> 0 <= i && i < 8 ==>
        if i == bin@ { heap.pages[0][i] == page } else { heap.pages[0][i].is_null_logic() } }
}
#[logic(open(self))]
fn seed(header: PageHeader) -> bool {
    pearlite! {
        header.previous.is_null_logic() && header.next.is_null_logic() && header.band == 0u8
        && header.live_spans == 6u16 && header.available == 128u8 && header.nonempty_words == 128u8
        && (forall<i> 0 <= i && i < 8 ==> header.free@[i] == if i == 7 { 0x2000000000000000u64 } else { 0u64 })
    }
}
// Exact bitmap after the real sequence of right-buddy insertions. Each level
// uses its actual packed position; levels0/1 cross into different bitmap words.
#[logic(open(self))]
fn split_word(found: usize, word: Int) -> u64 {
    if word == 2 { if found == 0usize { 2u64 } else { 0u64 } }
    else if word == 5 { if found <= 1usize { 2u64 } else { 0u64 } }
    else if word == 6 { if found <= 2usize { 0x0000000200000000u64 } else { 0u64 } }
    else if word == 7 {
        (if found <= 6usize { 0x0800000000000000u64 } else { 0u64 })
        | (if found <= 5usize { 0x0020000000000000u64 } else { 0u64 })
        | (if found <= 4usize { 0x0000020000000000u64 } else { 0u64 })
        | (if found <= 3usize { 0x0000000000020000u64 } else { 0u64 })
    } else { 0u64 }
}
#[logic(open(self))]
fn split_available(found: usize) -> u8 {
    if found == 7usize { 0u8 } else if found == 6usize { 64u8 }
    else if found == 5usize { 96u8 } else if found == 4usize { 112u8 }
    else if found == 3usize { 120u8 } else if found == 2usize { 124u8 }
    else if found == 1usize { 126u8 } else { 127u8 }
}
#[logic(open(self))]
fn split_words(found: usize) -> u8 {
    if found == 7usize { 0u8 } else if found >= 3usize { 128u8 }
    else if found == 2usize { 192u8 } else if found == 1usize { 224u8 }
    else { 228u8 }
}
#[logic(open(self))]
fn selected(header: PageHeader, order: usize) -> bool {
    pearlite! {
        header.previous.is_null_logic() && header.next.is_null_logic() && header.band == 0u8
        && header.live_spans == 7u16 && header.available == split_available(order)
        && header.nonempty_words == split_words(order)
        && (forall<i> 0 <= i && i < 8 ==> header.free@[i] == split_word(order,i))
    }
}

impl super::super::super::Heap {
    #[erasure(super::super::super::Heap::unlink_page)]
    #[requires(order == 7usize && singleton(*self, page, 7usize))]
    #[requires(*(**own).ward() == page as *const PageHeader)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic() && (**own).val().band == 0u8)]
    #[ensures(singleton(^self, page, 8usize))]
    #[ensures((^*own).ward() == (**own).ward() && (^*own).val() == (**own).val())]
    unsafe fn unlink_page_proof(&mut self, page: *mut PageHeader, order: usize,
        mut own: Ghost<&mut Perm<*const PageHeader>>) {
        unsafe {
            let previous = (*Perm::as_mut(page, ghost!(&mut **own))).previous;
            let next = (*Perm::as_mut(page, ghost!(&mut **own))).next;
            if previous.is_null() {
                self.pages[(*Perm::as_mut(page, ghost!(&mut **own))).band as usize][order] = next;
            } else {
                (*Perm::as_mut(previous, ghost!(&mut **own))).next = next;
            }
            if !next.is_null() {
                (*Perm::as_mut(next, ghost!(&mut **own))).previous = previous;
            }
        }
    }

    #[trusted]
    #[erasure(super::super::super::Heap::link_page)]
    #[requires(order == 6usize && singleton(*self, page, 8usize))]
    #[requires(*(**own).ward() == page as *const PageHeader)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic() && (**own).val().band == 0u8)]
    #[ensures(singleton(^self, page, 6usize))]
    #[ensures((^*own).ward() == (**own).ward() && (^*own).val() == (**own).val())]
    unsafe fn link_page_import(&mut self, page: *mut PageHeader, order: usize,
        mut own: Ghost<&mut Perm<*const PageHeader>>) {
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

    #[erasure(super::super::super::Heap::rebin_page)]
    #[requires(previous == 7usize && singleton(*self, page, 7usize))]
    #[requires(*(**own).ward() == page as *const PageHeader)]
    #[requires(selected((**own).val(), *order) && (*order == 0usize || *order == 1usize))]
    #[ensures(singleton(^self, page, 6usize))]
    #[ensures((^*own).ward() == (**own).ward() && (^*own).val() == (**own).val())]
    unsafe fn rebin_page_proof(&mut self, page: *mut PageHeader, previous: usize, order: Ghost<usize>,
        mut own: Ghost<&mut Perm<*const PageHeader>>) {
        unsafe {
            let next = largest_order_proof((*Perm::as_mut(page, ghost!(&mut **own))).available);
            if previous != next {
                if previous != ORDERS {
                    self.unlink_page_proof(page, previous, ghost!(&mut **own));
                }
                if next != ORDERS {
                    self.link_page_import(page, next, ghost!(&mut **own));
                }
            }
        }
    }

    #[bitwise_proof]
    #[erasure(super::super::super::Heap::existing_acquire)]
    #[requires(band == 0usize && (order == 0usize || order == 1usize))]
    #[requires(*(**own).ward() == page_key as *const PageHeader && seed((**own).val()))]
    #[requires(singleton(*self, page_key, 7usize) && !page_key.is_null_logic())]
    #[requires(payload.val_unsized()@.len() == 65024)]
    #[requires(payload.ward().thin() as *const u8 == (page_key as *const u8).offset_logic(512))]
    #[ensures(match result { Some(pointer) => pointer as *const u8 == (page_key as *const u8).offset_logic(32768), None => false })]
    #[ensures(match result { Some(pointer) => pointer as *const MaybeUninit<u8> == payload.ward().thin().offset_logic(32256), None => false })]
    #[ensures((^*own).ward() == (**own).ward() && selected((^*own).val(), order))]
    #[ensures(singleton(^self, page_key, 6usize))]
    unsafe fn existing_acquire_proof(&mut self, order: usize, band: usize, page_key: *mut PageHeader,
        mut own: Ghost<&mut Perm<*const PageHeader>>, payload: Ghost<&Perm<*const [MaybeUninit<u8>]>>) -> Option<*mut u8> {
        let original_loan = snapshot!(*own);
        let mut previous_bin = order;
        #[invariant(order <= previous_bin && previous_bin <= 7usize)]
        #[invariant(singleton(*self, page_key, 7usize))]
        #[variant(7 - previous_bin@)]
        while previous_bin < ORDERS && self.pages[band][previous_bin].is_null() {
            previous_bin += 1;
        }
        let page = self.pages[band][previous_bin];
        unsafe {
            let mut found = ((*Perm::as_mut(page, ghost!(&mut **own))).available & (u8::MAX << order)).trailing_zeros() as usize;
            proof_assert!(found == 7usize);
            let word = ((*Perm::as_mut(page, ghost!(&mut **own))).nonempty_words & order_word_mask_proof(found)).trailing_zeros() as usize;
            proof_assert!(word == 7usize);
            let bit = ((*Perm::as_mut(page, ghost!(&mut **own))).free[word] & order_bit_mask_proof(found)).trailing_zeros() as usize;
            proof_assert!(bit == 61usize);
            let offset = (word * 64 + bit - tree_start_proof(found)) * block_bytes_proof(found);
            proof_assert!(offset == 32768usize);
            clear::clear_free_import(page, offset, found, ghost!(&mut **own));
            #[invariant(^*original_loan == ^*own)]
            #[invariant(*(**own).ward() == page as *const PageHeader)]
            #[invariant(order <= found && found <= 7usize)]
            #[invariant((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic())]
            #[invariant((**own).val().band == 0u8 && (**own).val().live_spans == 6u16)]
            #[invariant((**own).val().available == split_available(found))]
            #[invariant((**own).val().nonempty_words == split_words(found))]
            #[invariant(forall<i> 0 <= i && i < 8 ==> (**own).val().free@[i] ==
                split_word(found,i))]
            #[variant(found@ - order@)]
            while found > order {
                found -= 1;
                set_free_proof(page, offset + block_bytes_proof(found), found, ghost!(&mut **own));
            }
            (*Perm::as_mut(page, ghost!(&mut **own))).live_spans += 1;
            self.rebin_page_proof(page, previous_bin, ghost!(order), ghost!(&mut **own));
            Some(page_add(page.cast::<u8>(), offset, payload))
        }
    }
}

// Absolute alignment follows from the real PageImage origin, not merely from
// an offset divisible by the requested block size. No new physical leaf.
#[check(ghost)]
#[bitwise_proof]
#[requires(base.is_aligned_to_logic(65536usize))]
#[requires(order == 0usize || order == 1usize)]
#[ensures(base.addr_logic()@ + 65535 <= usize::MAX@)]
#[ensures(base.offset_logic(32768).is_aligned_to_logic(width(order)))]
fn small_span_alignment(base: *const u8, order: usize) {
    proof_assert!(base.addr_logic()@ + 65535 <= usize::MAX@);
    proof_assert!(base.offset_logic(32768).addr_logic()@ == base.addr_logic()@ + 32768);
    proof_assert!(base.offset_logic(32768).addr_logic() == base.addr_logic() + 32768usize);
    proof_assert!((base.addr_logic() + 32768usize) & 511usize == 0usize);
}

struct Span<'a> { bytes: &'a mut [MaybeUninit<u8>] }

#[requires(order == 0usize || order == 1usize)]
fn owning_transition(mut image: super::super::super::PageImage, order: usize) {
    // A real owned page value supplies arbitrary initialized/uninitialized bytes.
    // Only the small seed header is constructed here; its allocation history is
    // a fixture premise, not a theorem about PageSource.
    image.header = PageHeader { previous: core::ptr::null_mut(), next: core::ptr::null_mut(),
        free: [0, 0, 0, 0, 0, 0, 0, 0x2000000000000000u64],
        live_spans: 6, available: 128, nonempty_words: 128, band: 0 };
    image.payload[0] = MaybeUninit::new(0xa5u8);
    let (page, _payload_pointer, parts) = page_parts_proof(&mut image);
    let (mut header_part, mut payload_part) = ghost! {
        let PageParts { header, payload } = parts.into_inner();
        (header, payload)
    }.split();
    let mut heap = super::super::super::Heap {
        partial_heads: [[core::ptr::null_mut(); 77]; 2],
        pages: [[core::ptr::null_mut(); 8]; 1],
    };
    heap.pages[0][7] = page;
    let before = snapshot!(payload_part.inner.val_unsized()@);
    ghost_let!(mut header_token = &mut *header_part.inner);
    let result = unsafe { heap.existing_acquire_proof(order, 0, page,
        ghost!(&mut **header_token), ghost!(&*payload_part.inner)) }.unwrap();
    drop(header_token);
    proof_assert!(payload_part.inner.val_unsized()@ == *before);
    let old_cut = snapshot!(32256);
    let (old, mut available) = ghost! { payload_part.inner.split_at_mut(old_cut.into_ghost().into_inner()) }.split();
    let selected_cut = snapshot!(width(order)@);
    let (mut selected_bytes, free_complement) = ghost! {
        available.inner.split_at_mut(selected_cut.into_ghost().into_inner())
    }.split();
    proof_assert!(selected_bytes.guard().thin() as *const u8 == result as *const u8);
    let span_bytes = block_bytes_proof(order);
    ghost! { small_span_alignment(page as *const u8, order); };
    proof_assert!((result as *const u8).is_aligned_to_logic(span_bytes));
    proof_assert!(selected_bytes.inner.val_unsized()@.len() == span_bytes@);
    let pointer = core::ptr::slice_from_raw_parts_mut(result.cast::<MaybeUninit<u8>>(), span_bytes);
    ghost_let!(mut selected_token = &mut *selected_bytes.inner);
    proof_assert!((**selected_token).ward().thin() == result as *const MaybeUninit<u8>);
    proof_assert!((**selected_token).ward().len_logic() == span_bytes);
    proof_assert!((pointer as *const [MaybeUninit<u8>]).len_logic() == span_bytes);
    let _ = snapshot!((pointer as *const [MaybeUninit<u8>]).slice_ptr_ext(*(**selected_token).ward()));
    proof_assert!(pointer as *const [MaybeUninit<u8>] == *(**selected_token).ward());
    let span = Span { bytes: unsafe { Perm::as_mut(pointer, ghost!(&mut **selected_token)) } };
    proof_assert!(span.bytes@.len() == span_bytes@);
    span.bytes[0] = MaybeUninit::new(0x5au8);
    assert!(unsafe { span.bytes[0].assume_init() } == 0x5au8);
    proof_assert!(old.inner.val_unsized()@[0]@ == Some(0xa5u8));
    proof_assert!(old.inner.val_unsized()@ == before.subsequence(0, 32256));
    proof_assert!(free_complement.inner.val_unsized()@ == before.subsequence(32256 + span_bytes@, 65024));
    proof_assert!(free_complement.inner.val_unsized()@.len() == 32768 - span_bytes@);
    proof_assert!(selected(header_part.inner.val(), order));
    drop(span);
    drop(selected_token);
    drop(selected_bytes);
    drop(free_complement);
    drop(available);
    drop(old);
    drop(payload_part);
    drop(header_part);
    proof_assert!(image.payload[0]@ == Some(0xa5u8));
    proof_assert!(image.payload[32256]@ == Some(0x5au8));
    proof_assert!(image.header.live_spans == 7u16);
}

fn owning_minimum_witness(image: super::super::super::PageImage) { owning_transition(image, 0); }
fn owning_double_witness(image: super::super::super::PageImage) { owning_transition(image, 1); }
