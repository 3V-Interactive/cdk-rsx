impl Heap {
    #[erasure(super::super::super::Heap::unlink_slab)]
    #[requires(class == 0usize && self.partial_heads[0][0] == slab)]
    #[requires(*(**own).ward() == slab as *const Slab)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic())]
    #[requires((**own).val().domain == 0u8)]
    #[ensures((^self).partial_heads[0][0].is_null_logic())]
    #[ensures(forall<i,j> 0 <= i && i < 2 && 0 <= j && j < 77 && !(i == 0 && j == 0) ==>
        (^self).partial_heads[i][j] == self.partial_heads[i][j])]
    #[ensures((^self).pages == self.pages)]
    #[ensures((^*own).ward() == (**own).ward() && (^*own).val() == (**own).val())]
    unsafe fn unlink_last_slab_proof(&mut self, slab: *mut Slab, class: usize,
        mut own: Ghost<&mut Perm<*const Slab>>) {
        unsafe {
            let previous = (*Perm::as_mut(slab, ghost!(&mut **own))).previous;
            let next = (*Perm::as_mut(slab, ghost!(&mut **own))).next;
            if previous.is_null() {
                self.partial_heads[(*Perm::as_mut(slab, ghost!(&mut **own))).domain as usize][class] = next;
            } else {
                (*Perm::as_mut(previous, ghost!(&mut **own))).next = next;
            }
            if !next.is_null() {
                (*Perm::as_mut(next, ghost!(&mut **own))).previous = previous;
            }
        }
    }

    #[erasure(super::super::super::Heap::release_last_slab_prefix)]
    #[requires(class == 0usize && self.partial_heads[0][0] == *origin)]
    #[requires(*(**own).ward() == *origin as *const Slab)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic())]
    #[requires((**own).val().domain == 0u8 && (**own).val().live == 1u16)]
    #[requires(pointer as *const u8 == (*origin as *const u8).offset_logic(32))]
    #[requires((*origin as *const u8).is_aligned_to_logic(256usize))]
    #[ensures((^self).partial_heads[0][0].is_null_logic())]
    #[ensures(forall<i,j> 0 <= i && i < 2 && 0 <= j && j < 77 && !(i == 0 && j == 0) ==>
        (^self).partial_heads[i][j] == self.partial_heads[i][j])]
    #[ensures((^self).pages == self.pages)]
    #[ensures((^*own).ward() == (**own).ward())]
    #[ensures((^*own).val().live == 0u16)]
    #[ensures((^*own).val().previous == (**own).val().previous && (^*own).val().next == (**own).val().next)]
    #[ensures((^*own).val().free == (**own).val().free && (^*own).val().bump == (**own).val().bump)]
    #[ensures((^*own).val().domain == (**own).val().domain && (^*own).val().reserved == (**own).val().reserved)]
    unsafe fn release_last_slab_prefix_proof(&mut self, pointer: *mut u8, class: usize,
        mut own: Ghost<&mut Perm<*const Slab>>, origin: Ghost<*mut Slab>) {
        let slab = span_base_import(pointer, class, ghost!((*origin).cast())).cast::<Slab>();
        unsafe {
            let was_full = (*Perm::as_mut(slab, ghost!(&mut **own))).live as usize == slots_import(class);
            (*Perm::as_mut(slab, ghost!(&mut **own))).live -= 1;
            if (*Perm::as_mut(slab, ghost!(&mut **own))).live == 0 {
                if !was_full {
                    self.unlink_last_slab_proof(slab, class, ghost!(&mut **own));
                }
            }
        }
    }
}

// This constructor is private to the owning caller: it contains the permission
// for the complete real page, not a census integer or a clonable numeric ID.
struct SoleSlab<'a> { parent: *mut SlabPageImage, owner: Ghost<&'a mut Perm<*const SlabPageImage>> }

fn owning_slab_return(mut image: SlabPageImage, neighbor: &mut [u8], value: u8) {
    image.header = PageHeader { previous: ptr::null_mut(), next: ptr::null_mut(),
        free: [8,0,0,0,0,0,2,0x2202000200000002], live_spans: 1,
        available: 253, nonempty_words: 193, band: 0 };
    image.slab = Slab { previous: ptr::null_mut(), next: ptr::null_mut(),
        free: u16::MAX, bump: 1, live: 1, domain: 0, reserved: [0;9] };
    image.cells[0] = MaybeUninit::new(value);
    let initial_cells = snapshot!(image.cells@);
    let initial_free = snapshot!(image.free_suffix@);
    let initial_padding = snapshot!(image.padding@);
    let initial_neighbor = snapshot!(neighbor@);
    let (parent, mut parent_part) = Perm::from_mut(&mut image);
    ghost_let!(mut page_token = &mut *parent_part.inner);
    let ticket = SoleSlab { parent, owner: ghost!(&mut **page_token) };
    let SoleSlab { parent, mut owner } = ticket;
    let (slab, pointer, parts) = slab_part_proof(parent, ghost!(&mut **owner));
    let mut part = parts;
    let mut heap = Heap { partial_heads: [[ptr::null_mut();77];2], pages: [[ptr::null_mut();8];1] };
    heap.partial_heads[0][0] = slab;
    ghost_let!(mut slab_token = &mut *part.slab.inner);
    unsafe { heap.release_last_slab_prefix_proof(pointer, 0, ghost!(&mut **slab_token), ghost!(slab)); }
    drop(slab_token); drop(part);
    proof_assert!(owner.val().slab.live == 0u16);
    proof_assert!(owner.val().cells@ == *initial_cells);
    proof_assert!(owner.val().free_suffix@ == *initial_free);
    let after_slab = snapshot!(owner.val().slab);
    let (page, payload_origin, parts) = slab_page_bytes_proof(parent, ghost!(&mut **owner));
    proof_assert!(slab as *const u8 == payload_origin as *const u8);
    let (mut header, mut padding, mut payload) = ghost! {
        let PageParts { header, padding, payload } = parts.into_inner(); (header, padding, payload)
    }.split();
    let page_payload = snapshot!(payload.inner.val_unsized()@);
    let mut source = ReturnSource { base: page.cast(), live: true, releases: 0,
        returned_base: ptr::null_mut(), returned_count: 0 };
    heap.pages[0][7] = page;
    ghost_let!(mut header_token = &mut *header.inner);
    ghost_let!(mut padding_token = &mut *padding.inner);
    ghost_let!(mut payload_token = &mut *payload.inner);
    let mut caps = ghost! { PageCaps {
        live_header: Some(&mut **header_token), live_padding: Some(&mut **padding_token),
        live_payload: Some(&mut **payload_token), returned_header: None,
        returned_padding: None, returned_payload: None,
    } };
    let order = span_order_import(0);
    unsafe { heap.release_final_proof(&mut source, payload_origin.cast(), order, caps.borrow_mut(), ghost!(true)); }
    proof_assert!(source.releases == 1u8 && !source.live);
    proof_assert!(source.returned_base == page as *mut u8 && source.returned_count == 1usize);
    proof_assert!(payload_bytes(caps.returned_payload) == *page_payload);
    drop(caps); drop(payload_token); drop(padding_token); drop(header_token);
    drop(payload); drop(padding); drop(header);
    proof_assert!(owner.val().slab == *after_slab);
    proof_assert!(owner.val().cells@ == *initial_cells);
    proof_assert!(owner.val().free_suffix@ == *initial_free);
    drop(owner); drop(page_token); drop(parent_part);
    assert!(image.header.live_spans == 0u16 && image.slab.live == 0u16);
    assert!(unsafe { image.cells[0].assume_init() } == value);
    proof_assert!(image.cells@ == *initial_cells);
    proof_assert!(image.free_suffix@ == *initial_free);
    proof_assert!(image.padding@ == *initial_padding);
    proof_assert!(neighbor@ == *initial_neighbor);
}
