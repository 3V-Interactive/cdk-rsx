// Full-page linear resource transfer; native field-origin and page-base leaves
// remain explicit. The allocator algorithm and provider callback are checked.
use creusot_std::logic::Seq;
use creusot_std::std::option::OptionExt;
struct PageCaps<'a> {
    live_header: Option<&'a mut Perm<*const PageHeader>>,
    live_padding: Option<&'a mut Perm<*const [MaybeUninit<u8>]>>,
    live_payload: Option<&'a mut Perm<*const [MaybeUninit<u8>]>>,
    returned_header: Option<&'a mut Perm<*const PageHeader>>,
    returned_padding: Option<&'a mut Perm<*const [MaybeUninit<u8>]>>,
    returned_payload: Option<&'a mut Perm<*const [MaybeUninit<u8>]>>,
}
#[logic(open(self))]
fn header_key(slot: Option<&mut Perm<*const PageHeader>>) -> Option<*const PageHeader> {
    match slot { Some(own) => Some(*own.ward()), None => None }
}
#[logic(open(self))]
fn payload_key(slot: Option<&mut Perm<*const [MaybeUninit<u8>]>>) -> Option<*const [MaybeUninit<u8>]> {
    match slot { Some(own) => Some(*own.ward()), None => None }
}
#[logic(open(self))]
fn payload_bytes(slot: Option<&mut Perm<*const [MaybeUninit<u8>]>>) -> Seq<MaybeUninit<u8>> {
    pearlite! { match slot { Some(own) => own.val_unsized()@, None => Seq::empty() } }
}
#[logic(open(self))]
fn header_value(slot: Option<&mut Perm<*const PageHeader>>) -> Option<PageHeader> {
    match slot { Some(own) => Some(own.val()), None => None }
}
#[logic(prophetic, open(self))]
fn header_future(slot: Option<&mut Perm<*const PageHeader>>) -> Option<Perm<*const PageHeader>> {
    pearlite! { match slot { Some(own) => Some(^own), None => None } }
}
#[logic(prophetic, open(self))]
fn payload_future(slot: Option<&mut Perm<*const [MaybeUninit<u8>]>>) -> Option<Perm<*const [MaybeUninit<u8>]>> {
    pearlite! { match slot { Some(own) => Some(^own), None => None } }
}
#[logic(open(self))]
fn bound(source: ReturnSource, caps: PageCaps) -> bool {
    pearlite! { source.live && source.releases == 0u8
        && !source.base.is_null_logic()
        && header_key(caps.live_header) == Some(source.base as *const PageHeader)
        && (match caps.live_payload { Some(own) => own.val_unsized()@.len() == 65024
            && own.ward().thin() as *const u8 == (source.base as *const u8).offset_logic(512), None => false })
        && (match caps.live_padding { Some(own) => own.val_unsized()@.len() == 424
            && own.ward().thin() as *const u8 == (source.base as *const u8).offset_logic(88), None => false })
        && header_key(caps.returned_header) == None && payload_key(caps.returned_payload) == None
        && payload_key(caps.returned_padding) == None }
}
#[logic(open(self))]
fn singleton(heap: Heap, page: *mut PageHeader, bin: usize) -> bool {
    pearlite! { forall<i> 0 <= i && i < 8 ==>
        if i == bin@ { heap.pages[0][i] == page } else { heap.pages[0][i].is_null_logic() } }
}

// Exact native pointer body. Its fixed-offset address observation is refreshed
// independently by the actual-source Kani producer. Native field provenance,
// standard pointer semantics and cross-tool refinement remain explicit leaves.
#[trusted]
#[erasure(super::super::super::page_base)]
#[requires(pointer as *const u8 == (*base as *const u8).offset_logic(if *low { 512 } else { 32768 }))]
#[requires(!(*base as *const PageHeader).is_null_logic())]
#[requires((*base as *const u8).is_aligned_to_logic(65536usize))]
#[ensures(result == *base)]
fn page_base_import(pointer: *mut u8, base: Ghost<*mut PageHeader>, low: Ghost<bool>) -> *mut PageHeader {
    pointer.with_addr(pointer.addr() & !(PAGE - 1)).cast()
}

impl ReturnSource {
    #[erasure(<ReturnSource as PageSource>::release_pages)]
    #[requires(bound(*self, **caps) && base@ == self.base && count == 1usize)]
    #[ensures(!(^self).live && (^self).releases == 1u8)]
    #[ensures((^self).base == self.base && (^self).returned_base == self.base && (^self).returned_count == 1usize)]
    #[ensures(header_key((^*caps).live_header) == None && payload_key((^*caps).live_payload) == None)]
    #[ensures(header_key((^*caps).returned_header) == header_key((**caps).live_header))]
    #[ensures(payload_key((^*caps).returned_payload) == payload_key((**caps).live_payload))]
    #[ensures(header_value((^*caps).returned_header) == header_value((**caps).live_header))]
    #[ensures(payload_bytes((^*caps).returned_payload) == payload_bytes((**caps).live_payload))]
    #[ensures(header_future((^*caps).returned_header) == header_future((**caps).live_header))]
    #[ensures(payload_future((^*caps).returned_payload) == payload_future((**caps).live_payload))]
    #[ensures(payload_key((^*caps).live_padding) == None)]
    #[ensures(payload_key((^*caps).returned_padding) == payload_key((**caps).live_padding))]
    #[ensures(payload_bytes((^*caps).returned_padding) == payload_bytes((**caps).live_padding))]
    #[ensures(payload_future((^*caps).returned_padding) == payload_future((**caps).live_padding))]
    unsafe fn release_pages_proof(&mut self, base: NonNull<u8>, count: usize, mut caps: Ghost<&mut PageCaps>) {
        assert!(self.live && self.releases == 0);
        assert!(base.as_ptr() == self.base && count == 1);
        self.live = false;
        self.releases += 1;
        self.returned_base = base.as_ptr();
        self.returned_count = count;
        ghost! {
            (**caps).returned_header = (**caps).live_header.take();
            (**caps).returned_payload = (**caps).live_payload.take();
            (**caps).returned_padding = (**caps).live_padding.take();
        };
    }
}
impl Heap {
    #[erasure(super::super::super::Heap::unlink_page)]
    #[requires((order == 6usize || order == 7usize) && singleton(*self, page, order))]
    #[requires(*(**own).ward() == page as *const PageHeader)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic() && (**own).val().band == 0u8)]
    #[ensures(forall<i> 0 <= i && i < 8 ==> (^self).pages[0][i].is_null_logic())]
    #[ensures((^self).partial_heads == self.partial_heads)]
    #[ensures((^*own).ward() == (**own).ward() && (^*own).val() == (**own).val())]
    unsafe fn unlink_page_proof(&mut self, page: *mut PageHeader, order: usize, mut own: Ghost<&mut Perm<*const PageHeader>>) {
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
    #[erasure(super::super::super::Heap::release_final)]
    #[requires(bound(*source, **caps))]
    #[requires(header_value((**caps).live_header).unwrap_logic().live_spans == 1u16)]
    #[requires(header_value((**caps).live_header).unwrap_logic().available == if *low { 253u8 } else { 126u8 })]
    #[requires(header_value((**caps).live_header).unwrap_logic().previous.is_null_logic())]
    #[requires(header_value((**caps).live_header).unwrap_logic().next.is_null_logic())]
    #[requires(header_value((**caps).live_header).unwrap_logic().band == 0u8)]
    #[requires(singleton(*self, source.base as *mut PageHeader, if *low { 7usize } else { 6usize }))]
    #[requires(block as *const u8 == (source.base as *const u8).offset_logic(if *low { 512 } else { 32768 }))]
    #[requires((source.base as *const u8).is_aligned_to_logic(65536usize))]
    #[requires(order == if *low { 0usize } else { 7usize })]
    #[ensures(!(^source).live && (^source).releases == 1u8)]
    #[ensures((^source).base == source.base && (^source).returned_base == source.base && (^source).returned_count == 1usize)]
    #[ensures(header_key((^*caps).live_header) == None && payload_key((^*caps).live_payload) == None)]
    #[ensures(header_key((^*caps).returned_header) == header_key((**caps).live_header))]
    #[ensures(payload_key((^*caps).returned_payload) == payload_key((**caps).live_payload))]
    #[ensures(payload_bytes((^*caps).returned_payload) == payload_bytes((**caps).live_payload))]
    #[ensures(header_value((^*caps).returned_header).unwrap_logic().live_spans == 0u16)]
    #[ensures(header_value((^*caps).returned_header).unwrap_logic().free == header_value((**caps).live_header).unwrap_logic().free)]
    #[ensures(header_value((^*caps).returned_header).unwrap_logic().available == header_value((**caps).live_header).unwrap_logic().available)]
    #[ensures(header_value((^*caps).returned_header).unwrap_logic().nonempty_words == header_value((**caps).live_header).unwrap_logic().nonempty_words)]
    #[ensures(header_value((^*caps).returned_header).unwrap_logic().band == header_value((**caps).live_header).unwrap_logic().band
        && header_value((^*caps).returned_header).unwrap_logic().previous == header_value((**caps).live_header).unwrap_logic().previous
        && header_value((^*caps).returned_header).unwrap_logic().next == header_value((**caps).live_header).unwrap_logic().next)]
    #[ensures(header_future((^*caps).returned_header) == header_future((**caps).live_header))]
    #[ensures(payload_future((^*caps).returned_payload) == payload_future((**caps).live_payload))]
    #[ensures(payload_key((^*caps).live_padding) == None)]
    #[ensures(payload_key((^*caps).returned_padding) == payload_key((**caps).live_padding))]
    #[ensures(payload_bytes((^*caps).returned_padding) == payload_bytes((**caps).live_padding))]
    #[ensures(payload_future((^*caps).returned_padding) == payload_future((**caps).live_padding))]
    #[ensures(forall<i> 0 <= i && i < 8 ==> (^self).pages[0][i].is_null_logic())]
    #[ensures((^self).partial_heads == self.partial_heads)]
    unsafe fn release_final_proof(&mut self, source: &mut ReturnSource, block: *mut u8, mut order: usize,
        mut caps: Ghost<&mut PageCaps>, low: Ghost<bool>) {
        let page = page_base_import(block, ghost!(source.base as *mut PageHeader), low);
        let mut own = ghost! { &mut **caps.live_header.as_mut().unwrap() };
        unsafe {
            let previous_bin = largest_order_proof((*Perm::as_mut(page, ghost!(&mut **own))).available);
            (*Perm::as_mut(page, ghost!(&mut **own))).live_spans -= 1;
            if (*Perm::as_mut(page, ghost!(&mut **own))).live_spans == 0 {
                if previous_bin != ORDERS {
                    self.unlink_page_proof(page, previous_bin, ghost!(&mut **own));
                }
                ghost! { drop(own.into_inner()); };
                source.release_pages_proof(NonNull::new_unchecked(page.cast()), 1, ghost!(&mut **caps));
                return;
            }
        }
    }
}

struct SoleSpan<'a> { block: *mut u8, caps: Ghost<PageCaps<'a>> }

fn owning_return(mut image: super::super::super::PageImage, neighbor: &mut [u8], value: u8, low: bool) {
    // Two admitted valid post-acquisition forests. Reserved[0,512), one
    // sole live order0 span[512,768) or order7 span[32768,65536); the remaining
    // represented intervals are free. Constructor history is not assumed proved.
    let index = if low { 0 } else { 32256 };
    image.header = PageHeader { previous: ptr::null_mut(), next: ptr::null_mut(),
        free: if low { [8,0,0,0,0,0,2,0x2202000200000002] } else { [0,0,0,0,2,0,2,0x0202000200000002] },
        live_spans: 1, available: if low { 253 } else { 126 },
        nonempty_words: if low { 193 } else { 208 }, band: 0 };
    image.payload[index] = MaybeUninit::new(value);
    let initial_payload = snapshot!(image.payload@);
    let initial_padding = snapshot!(image.padding@);
    let initial_neighbor = snapshot!(neighbor@);
    let (page, _, parts) = page_parts_proof(&mut image);
    let (mut header, mut padding, mut payload) = ghost! {
        let PageParts { header, padding, payload } = parts.into_inner(); (header, padding, payload)
    }.split();
    let block = unsafe { page_add(page.cast(), if low { 512 } else { 32768 }, ghost!(&*payload.inner)) };
    let mut heap = Heap { partial_heads: [[ptr::null_mut();77];2], pages: [[ptr::null_mut();8];1] };
    heap.pages[0][if low { 7 } else { 6 }] = page;
    let mut source = ReturnSource { base: page.cast(), live: true, releases: 0, returned_base: ptr::null_mut(), returned_count: 0 };
    ghost_let!(mut header_token = &mut *header.inner);
    ghost_let!(mut padding_token = &mut *padding.inner);
    ghost_let!(mut payload_token = &mut *payload.inner);
    let ticket = SoleSpan { block, caps: ghost! { PageCaps {
        live_header: Some(&mut **header_token), live_padding: Some(&mut **padding_token), live_payload: Some(&mut **payload_token),
        returned_header: None, returned_padding: None, returned_payload: None,
    } } };
    let SoleSpan { block, mut caps } = ticket;
    unsafe { heap.release_final_proof(&mut source, block, if low { 0 } else { 7 }, caps.borrow_mut(), ghost!(low)); }
    proof_assert!(source.releases == 1u8 && !source.live);
    proof_assert!(source.returned_base == page as *mut u8 && source.returned_count == 1usize);
    proof_assert!(header_key(caps.live_header) == None && payload_key(caps.live_payload) == None);
    proof_assert!(header_key(caps.returned_header) == Some(page as *const PageHeader));
    proof_assert!(payload_bytes(caps.returned_payload) == *initial_payload);
    proof_assert!(payload_bytes(caps.returned_padding) == *initial_padding);
    drop(caps);
    drop(payload_token); drop(padding_token); drop(header_token);
    drop(payload); drop(padding); drop(header);
    assert!(image.header.live_spans == 0);
    assert!(unsafe { image.payload[index].assume_init() } == value);
    proof_assert!(image.payload@ == *initial_payload);
    proof_assert!(image.padding@ == *initial_padding);
    proof_assert!(neighbor@ == *initial_neighbor);
}
