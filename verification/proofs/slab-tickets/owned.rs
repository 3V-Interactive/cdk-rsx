//! Existing owned slab span; no fresh acquisition or final return theorem.
use super::*;
use creusot_std::ghost::Perm;
use creusot_std::invariant::Guarded;
use core::mem::MaybeUninit;

#[logic(open(self))]
fn small_class_scope(class: usize) -> bool { class == 0usize || class == 15usize }
#[logic(open(self))]
fn cell_width(class: usize) -> usize { if class == 0usize { 8usize } else { 128usize } }
#[logic(open(self))]
fn capacity(class: usize) -> usize { if class == 0usize { 28usize } else { 3usize } }
#[logic(open(self))]
fn extent(class: usize) -> usize { if class == 0usize { 256usize } else { 256usize } }
#[logic(open(self))]
fn requested(class: usize) -> usize { if class == 0usize { 1usize } else { 121usize } }
#[logic(open(self))]
fn encoded(bytes: creusot_std::logic::Seq<MaybeUninit<u8>>, word: u16) -> bool {
    pearlite! { 2 <= bytes.len() && bytes[0]@ == Some(word as u8)
        && bytes[1]@ == Some((word >> 8usize) as u8) }
}

struct TicketParts<'a> {
    header: Guarded<&'a mut Perm<*const Slab>, *const Slab>,
    bytes: Guarded<&'a mut Perm<*const [MaybeUninit<u8>]>, *const [MaybeUninit<u8>]>,
}

// Native representation/origin leaf. The algorithm base is derived from the
// parent raw owner before safe disjoint field permissions are projected.
#[trusted]
#[ensures(result.2.header.guard() == result.0 as *const Slab)]
#[ensures(result.2.bytes.guard().thin() == result.1 as *const MaybeUninit<u8>)]
#[ensures(result.2.header.inner.val() == image.header)]
#[ensures(result.2.bytes.inner.val_unsized()@ == image.payload@)]
#[ensures((^image).header == (^result.2.header.inner).val())]
#[ensures((^image).payload@ == (^result.2.bytes.inner).val_unsized()@)]
#[ensures(result.2.bytes.inner.val_unsized()@.len() == 224)]
#[ensures(result.1 as *const MaybeUninit<u8> == (result.0 as *const MaybeUninit<u8>).offset_logic(32))]
#[ensures((result.0 as *const u8).is_aligned_to_logic(256usize))]
#[ensures((result.0 as *const u8).addr_logic()@ + 255 <= usize::MAX@)]
#[ensures(!(result.0 as *const Slab).is_null_logic())]
fn ticket_parts_proof(image: &mut TicketImage)
    -> (*mut Slab, *mut MaybeUninit<u8>, Ghost<TicketParts<'_>>)
{
    let parent = image as *mut TicketImage;
    let header = parent.cast::<Slab>();
    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast::<MaybeUninit<u8>>() };
    let (_, header_permission) = Perm::from_mut(unsafe { &mut *header });
    let (_, payload_permission) = Perm::from_mut(unsafe { &mut (&mut (*parent).payload)[..] });
    (header, payload, ghost! { TicketParts {
        header: header_permission.into_inner(), bytes: payload_permission.into_inner(),
    } })
}

// Three narrow std raw-memory laws, not a slab operation contract. Header
// permission alone never authorizes these cell accesses.
#[trusted]
#[erasure(<*mut u8>::add)]
#[requires(32usize <= count && count < 256usize && count@ % 8 == 0)]
#[requires((base as *const u8).is_aligned_to_logic(256usize))]
#[requires((base as *const u8).addr_logic()@ + 255 <= usize::MAX@)]
#[requires(2 <= cell.val_unsized()@.len() && count@ + cell.val_unsized()@.len() <= 256)]
#[requires(cell.ward().thin() == (base as *const MaybeUninit<u8>).offset_logic(count@))]
#[ensures(result as *const MaybeUninit<u8> == cell.ward().thin())]
#[ensures((result as *const u8).addr_logic()@ == (base as *const u8).addr_logic()@ + count@)]
#[ensures((result as *const u8).is_aligned_to_logic(8usize))]
unsafe fn cell_add(base: *mut u8, count: usize,
    cell: Ghost<&Perm<*const [MaybeUninit<u8>]>>) -> *mut u8 {
    unsafe { base.add(count) }
}

#[trusted]
#[erasure(<*mut u16>::read)]
#[requires(cell.ward().thin() as *const u16 == pointer as *const u16)]
#[requires((pointer as *const u16).is_aligned_logic())]
#[requires(encoded(cell.val_unsized()@, *word))]
#[ensures(result == *word)]
unsafe fn read_link(pointer: *mut u16, cell: Ghost<&Perm<*const [MaybeUninit<u8>]>>,
    word: Ghost<u16>) -> u16 {
    unsafe { pointer.read() }
}

#[trusted]
#[erasure(<*mut u16>::write)]
#[requires((**cell).ward().thin() as *const u16 == pointer as *const u16)]
#[requires((pointer as *const u16).is_aligned_logic() && 2 <= (**cell).val_unsized()@.len())]
#[ensures((^*cell).ward() == (**cell).ward())]
#[ensures((^*cell).val_unsized()@.len() == (**cell).val_unsized()@.len())]
#[ensures(encoded((^*cell).val_unsized()@, word))]
#[ensures(forall<i> 2 <= i && i < (**cell).val_unsized()@.len() ==>
    (^*cell).val_unsized()@[i] == (**cell).val_unsized()@[i])]
unsafe fn write_link(pointer: *mut u16, word: u16,
    mut cell: Ghost<&mut Perm<*const [MaybeUninit<u8>]>>) {
    unsafe { pointer.write(word) }
}

#[check(ghost)]
#[bitwise_proof]
#[requires((pointer as *const u8).is_aligned_to_logic(8usize))]
#[ensures((pointer as *const u16).is_aligned_logic())]
fn word_alignment(pointer: *mut u8) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(word == 0u16 || word == 3u16 || word == NO_SLOT)]
#[ensures(word as u8 == if word == NO_SLOT {255u8} else {if word == 3u16 {3u8} else {0u8}})]
#[ensures((word >> 8usize) as u8 == if word == NO_SLOT {255u8} else {0u8})]
fn seed_word_bytes(word:u16) {}

// The complete Guarded exclusive capability is moved, not reborrowed from a
// caller-retained per-cell guard. The ultimate typed image remains supplied.
type Cell<'a> = Guarded<&'a mut Perm<*const [MaybeUninit<u8>]>, *const [MaybeUninit<u8>]>;
struct SlabOwner<'a> { cells: [Option<Cell<'a>>; 5] }
struct LiveTicket<'a> { pointer: *mut u8, index: usize, cell: Cell<'a> }

#[logic(open(self))]
fn key(cell: Option<Cell>) -> Option<*const [MaybeUninit<u8>]> {
    match cell { None => None, Some(cap) => Some(cap.guard()) }
}
#[logic(open(self))]
fn contents(cell: Option<Cell>) -> creusot_std::logic::Seq<MaybeUninit<u8>> {
    pearlite! { match cell { None => creusot_std::logic::Seq::empty(), Some(cap) => cap.inner.val_unsized()@ } }
}
#[logic(prophetic, open(self))]
fn future(cell: Option<Cell>) -> Option<Perm<*const [MaybeUninit<u8>]>> {
    pearlite! { match cell { None => None, Some(cap) => Some(^cap.inner) } }
}
#[check(ghost)]
#[requires(index < 5usize && key(owner.cells[index@]) != None)]
#[requires(match key(owner.cells[index@]) {None=>false,Some(p)=>p.thin() as *mut u8 == pointer})]
#[ensures(result.pointer == pointer && result.index == index)]
#[ensures(Some(result.cell.guard()) == key(owner.cells[index@]))]
#[ensures(result.cell.inner.val_unsized()@ == contents(owner.cells[index@]))]
#[ensures(Some(^result.cell.inner) == future(owner.cells[index@]))]
#[ensures(key((^owner).cells[index@]) == None)]
#[ensures(forall<i> 0 <= i && i < 5 && i != index@ ==> (^owner).cells[i] == owner.cells[i])]
fn take_cell<'a>(owner: &mut SlabOwner<'a>, index: usize, pointer: *mut u8) -> LiveTicket<'a> {
    let cell = owner.cells[index].take().unwrap();
    LiveTicket { pointer, index, cell }
}
#[check(ghost)]
#[requires(ticket.index < 5usize && key(owner.cells[ticket.index@]) == None)]
#[ensures(key((^owner).cells[ticket.index@]) == Some(ticket.cell.guard()))]
#[ensures(contents((^owner).cells[ticket.index@]) == ticket.cell.inner.val_unsized()@)]
#[ensures(future((^owner).cells[ticket.index@]) == Some(^ticket.cell.inner))]
#[ensures(forall<i> 0 <= i && i < 5 && i != ticket.index@ ==> (^owner).cells[i] == owner.cells[i])]
fn return_cell<'a>(owner: &mut SlabOwner<'a>, ticket: LiveTicket<'a>) {
    owner.cells[ticket.index] = Some(ticket.cell);
}

#[requires((**own).ward().thin() == pointer as *const MaybeUninit<u8>
    && (**own).val_unsized()@.len() == length@)]
#[ensures((*result)@ == (**own).val_unsized()@)]
#[ensures((^*own).ward() == (**own).ward() && (^*own).val_unsized()@ == (^result)@)]
unsafe fn bytes_view<'a>(pointer: *mut u8, length: usize,
    mut own: Ghost<&'a mut Perm<*const [MaybeUninit<u8>]>>) -> &'a mut [MaybeUninit<u8>] {
    let wide = core::ptr::slice_from_raw_parts_mut(pointer.cast::<MaybeUninit<u8>>(), length);
    proof_assert!((**own).ward().len_logic() == length);
    let _ = snapshot!((wide as *const [MaybeUninit<u8>]).slice_ptr_ext(*(**own).ward()));
    unsafe { Perm::as_mut(wide, own) }
}

#[logic(open(self))]
fn frame(before: Heap, after: Heap, head: *mut Slab) -> bool {
    pearlite! { before.pages == after.pages && forall<d,c> 0 <= d && d < 2 && 0 <= c && c < 77 ==>
        after.partial_heads[d][c] == if d == 0 && c == 0 { head } else { before.partial_heads[d][c] } }
}
#[logic(open(self))]
fn header_frame(before: Slab, after: Slab) -> bool {
    pearlite! { before.previous == after.previous && before.next == after.next
        && before.domain == after.domain && before.reserved@ == after.reserved@ }
}

impl Heap {
    #[erasure(super::Heap::unlink_slab)]
    #[requires(class == 0usize && self.partial_heads[0][0] == slab)]
    #[requires(*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic())]
    #[ensures(frame(*self,^self,(^self).partial_heads[0][0]))]
    #[ensures((^self).partial_heads[0][0].is_null_logic())]
    #[ensures((^*own).ward() == (**own).ward() && (^*own).val() == (**own).val())]
    unsafe fn unlink_checked(&mut self, slab: *mut Slab, class: usize, mut own: Ghost<&mut Perm<*const Slab>>) {
        unsafe {
            let previous = (*Perm::as_mut(slab,ghost!(&mut **own))).previous;
            let next = (*Perm::as_mut(slab,ghost!(&mut **own))).next;
            if previous.is_null() {
                self.partial_heads[(*Perm::as_mut(slab,ghost!(&mut **own))).domain as usize][class] = next;
            } else {
                (*Perm::as_mut(previous,ghost!(&mut **own))).next = next;
            }
            if !next.is_null() {
                (*Perm::as_mut(next,ghost!(&mut **own))).previous = previous;
            }
        }
    }
    #[trusted]
    #[erasure(super::Heap::link_slab)]
    #[requires(class == 0usize && self.partial_heads[0][0].is_null_logic())]
    #[requires(*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)]
    #[ensures(frame(*self,^self,slab))]
    #[ensures((^*own).ward() == (**own).ward() && (^*own).val().previous.is_null_logic() && (^*own).val().next.is_null_logic())]
    #[ensures((^*own).val().free == (**own).val().free && (^*own).val().bump == (**own).val().bump
        && (^*own).val().live == (**own).val().live && (^*own).val().domain == (**own).val().domain
        && (^*own).val().reserved@ == (**own).val().reserved@)]
    unsafe fn link_import(&mut self, slab: *mut Slab, class: usize, mut own: Ghost<&mut Perm<*const Slab>>) {
        unsafe {
            let head = &mut self.partial_heads[(*slab).domain as usize][class];
            (*slab).previous = ptr::null_mut();
            (*slab).next = *head;
            if !(*head).is_null() {
                (**head).previous = slab;
            }
            *head = slab;
        }
    }

    #[erasure(super::Heap::pop_allocate)]
    #[requires(class == 0usize && *selected < 5usize && self.partial_heads[0][0] == slab)]
    #[requires(*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic())]
    #[requires((**own).val().free as usize == *selected && 1 <= (**own).val().live@
        && (**own).val().live@ < (**own).val().bump@ && (**own).val().bump@ <= 5)]
    #[requires(cell.val_unsized()@.len() == 8 && encoded(cell.val_unsized()@,*successor))]
    #[requires(cell.ward().thin() == (slab as *const MaybeUninit<u8>).offset_logic(32 + selected@ * 8))]
    #[requires((slab as *const u8).is_aligned_to_logic(256usize) && (slab as *const u8).addr_logic()@ + 255 <= usize::MAX@)]
    #[ensures(result as *const MaybeUninit<u8> == cell.ward().thin())]
    #[ensures((result as *const u8).addr_logic()@ == (slab as *const u8).addr_logic()@ + 32 + selected@ * 8)]
    #[ensures((result as *const u8).is_aligned_to_logic(8usize))]
    #[ensures((^*own).ward() == (**own).ward() && header_frame((**own).val(),(^*own).val()))]
    #[ensures((^*own).val().free == *successor && (^*own).val().live@ == (**own).val().live@ + 1
        && (^*own).val().bump == (**own).val().bump)]
    #[ensures(frame(*self,^self,slab))]
    unsafe fn pop_checked(&mut self, slab: *mut Slab, class: usize, mut index: u16,
        selected: Ghost<usize>, successor: Ghost<u16>, mut own: Ghost<&mut Perm<*const Slab>>,
        cell: Ghost<&Perm<*const [MaybeUninit<u8>]>>) -> *mut u8 {
        let stride = super::stride(class);
        unsafe {
            index = (*Perm::as_mut(slab,ghost!(&mut **own))).free;
            let cell_pointer = cell_add(slab.cast::<u8>(),SLAB_HEADER + index as usize * stride,cell);
            ghost! { word_alignment(cell_pointer); };
            (*Perm::as_mut(slab,ghost!(&mut **own))).free = read_link(cell_pointer.cast::<u16>(),cell,successor);
            (*Perm::as_mut(slab,ghost!(&mut **own))).live += 1;
            if (*Perm::as_mut(slab,ghost!(&mut **own))).live as usize == super::slots(class) {
                self.unlink_checked(slab,class,ghost!(&mut **own));
            }
            cell_add(slab.cast::<u8>(),SLAB_HEADER + index as usize * stride,cell)
        }
    }

    #[erasure(super::Heap::bump_allocate)]
    #[requires(class == 0usize && self.partial_heads[0][0] == slab)]
    #[requires(*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic())]
    #[requires((**own).val().free == NO_SLOT && (**own).val().live == 4u16 && (**own).val().bump == 4u16)]
    #[requires(cell.val_unsized()@.len() == 8
        && cell.ward().thin() == (slab as *const MaybeUninit<u8>).offset_logic(64))]
    #[requires((slab as *const u8).is_aligned_to_logic(256usize) && (slab as *const u8).addr_logic()@ + 255 <= usize::MAX@)]
    #[ensures(result as *const MaybeUninit<u8> == cell.ward().thin())]
    #[ensures((result as *const u8).addr_logic()@ == (slab as *const u8).addr_logic()@ + 64)]
    #[ensures((result as *const u8).is_aligned_to_logic(8usize))]
    #[ensures((^*own).ward() == (**own).ward() && header_frame((**own).val(),(^*own).val()))]
    #[ensures((^*own).val().free == NO_SLOT && (^*own).val().live == 5u16 && (^*own).val().bump == 5u16)]
    #[ensures(frame(*self,^self,slab))]
    unsafe fn bump_checked(&mut self, slab: *mut Slab, class: usize, mut index: u16,
        mut own: Ghost<&mut Perm<*const Slab>>,cell:Ghost<&Perm<*const [MaybeUninit<u8>]>>) -> *mut u8 {
        let stride = super::stride(class);
        unsafe {
            index = (*Perm::as_mut(slab,ghost!(&mut **own))).bump;
            (*Perm::as_mut(slab,ghost!(&mut **own))).bump += 1;
            (*Perm::as_mut(slab,ghost!(&mut **own))).live += 1;
            if (*Perm::as_mut(slab,ghost!(&mut **own))).live as usize == super::slots(class) {
                self.unlink_checked(slab,class,ghost!(&mut **own));
            }
            cell_add(slab.cast::<u8>(),SLAB_HEADER + index as usize * stride,cell)
        }
    }

    #[erasure(super::Heap::nonfinal_release)]
    #[requires(class == 0usize && self.partial_heads[0][0] == slab)]
    #[requires(*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic())]
    #[requires(2 <= (**own).val().live@ && (**own).val().live@ <= 5 && (**own).val().bump@ <= 5)]
    #[requires((**live).pointer == pointer && (**live).index < 5usize)]
    #[requires((**live).cell.inner.val_unsized()@.len() == 8 && (**live).cell.guard().thin() as *const u8 == pointer as *const u8)]
    #[requires((pointer as *const u8).addr_logic()@ == (slab as *const u8).addr_logic()@ + 32 + (**live).index@ * 8)]
    #[requires((pointer as *const u8).is_aligned_to_logic(8usize) && (slab as *const u8).addr_logic()@ + 255 <= usize::MAX@)]
    #[ensures((^*own).ward() == (**own).ward() && header_frame((**own).val(),(^*own).val()))]
    #[ensures((^*own).val().free as usize == (**live).index && (^*own).val().live@ + 1 == (**own).val().live@
        && (^*own).val().bump == (**own).val().bump)]
    #[ensures(frame(*self,^self,slab))]
    #[ensures((^*live).pointer == (**live).pointer && (^*live).index == (**live).index)]
    #[ensures((^*live).cell.guard() == (**live).cell.guard())]
    #[ensures(encoded((^*live).cell.inner.val_unsized()@,(**own).val().free))]
    #[ensures((^*live).cell.inner.val_unsized()@.len() == 8)]
    #[ensures(forall<i> 2 <= i && i < 8 ==> (^*live).cell.inner.val_unsized()@[i] == (**live).cell.inner.val_unsized()@[i])]
    unsafe fn release_step_checked<'a>(&mut self,pointer:*mut u8,slab:*mut Slab,class:usize,
        mut live:Ghost<&mut LiveTicket<'a>>,mut own:Ghost<&mut Perm<*const Slab>>) {
        ghost_let!(mut cell_token = &mut *live.cell.inner);
        unsafe {
            let was_full = (*Perm::as_mut(slab,ghost!(&mut **own))).live as usize == super::slots(class);
            (*Perm::as_mut(slab,ghost!(&mut **own))).live -= 1;
            let index = (pointer.addr() - slab.addr() - SLAB_HEADER) / super::stride(class);
            ghost! { word_alignment(pointer); };
            write_link(pointer.cast::<u16>(),(*Perm::as_mut(slab,ghost!(&mut **own))).free,ghost!(&mut **cell_token));
            (*Perm::as_mut(slab,ghost!(&mut **own))).free = index as u16;
            if was_full { self.link_import(slab,class,ghost!(&mut **own)); }
        }
    }
    #[requires(class == 0usize && self.partial_heads[0][0] == slab)]
    #[requires(*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)]
    #[requires((**own).val().previous.is_null_logic() && (**own).val().next.is_null_logic())]
    #[requires(2 <= (**own).val().live@ && (**own).val().live@ <= 5 && (**own).val().bump@ <= 5)]
    #[requires(live.pointer == pointer && live.index < 5usize && key(cells.cells[live.index@]) == None)]
    #[requires(live.cell.inner.val_unsized()@.len() == 8 && live.cell.guard().thin() as *const u8 == pointer as *const u8)]
    #[requires((pointer as *const u8).addr_logic()@ == (slab as *const u8).addr_logic()@ + 32 + live.index@ * 8)]
    #[requires((pointer as *const u8).is_aligned_to_logic(8usize) && (slab as *const u8).addr_logic()@ + 255 <= usize::MAX@)]
    #[ensures((^*own).ward() == (**own).ward() && header_frame((**own).val(),(^*own).val()))]
    #[ensures((^*own).val().free as usize == live.index && (^*own).val().live@ + 1 == (**own).val().live@
        && (^*own).val().bump == (**own).val().bump)]
    #[ensures(frame(*self,^self,slab))]
    #[ensures(key((^*cells).cells[live.index@]) == Some(live.cell.guard()))]
    #[ensures(encoded(contents((^*cells).cells[live.index@]),(**own).val().free))]
    #[ensures(forall<i> 2 <= i && i < 8 ==> contents((^*cells).cells[live.index@])[i] == live.cell.inner.val_unsized()@[i])]
    #[ensures(forall<i> 0 <= i && i < 5 && i != live.index@ ==> (^*cells).cells[i] == (**cells).cells[i])]
    unsafe fn release_checked<'a>(&mut self,pointer:*mut u8,slab:*mut Slab,class:usize,
        mut live:Ghost<LiveTicket<'a>>,mut own:Ghost<&mut Perm<*const Slab>>,mut cells:Ghost<&mut SlabOwner<'a>>) {
        unsafe { self.release_step_checked(pointer,slab,class,ghost!(&mut *live),ghost!(&mut **own)); }
        ghost! { return_cell(&mut **cells,live.into_inner()); };
    }

}

fn owning_tickets_witness(mut image: TicketImage) {
    image.header.previous = ptr::null_mut(); image.header.next = ptr::null_mut();
    image.header.free = 2; image.header.bump = 4; image.header.live = 1; image.header.domain = 0;
    image.payload[0] = MaybeUninit::new(3); image.payload[1] = MaybeUninit::new(0);
    image.payload[16] = MaybeUninit::new(0); image.payload[17] = MaybeUninit::new(0);
    image.payload[24] = MaybeUninit::new(255); image.payload[25] = MaybeUninit::new(255);
    image.payload[8] = MaybeUninit::new(0xa5);
    let (slab,payload,parts) = ticket_parts_proof(&mut image);
    let (mut header,mut bytes) = ghost! {let TicketParts {header,bytes}=parts.into_inner();(header,bytes)}.split();
    ghost_let!(mut header_token = &mut *header.inner);
    let before = snapshot!(bytes.inner.val_unsized()@);
    let cell_cut=snapshot!(8); let user_cut=snapshot!(1);
    let (c0,mut a0)=ghost!{bytes.inner.split_at_mut(cell_cut.into_ghost().into_inner())}.split();
    let (c1,mut a1)=ghost!{a0.inner.split_at_mut(cell_cut.into_ghost().into_inner())}.split();
    let (c2,mut a2)=ghost!{a1.inner.split_at_mut(cell_cut.into_ghost().into_inner())}.split();
    let (c3,mut a3)=ghost!{a2.inner.split_at_mut(cell_cut.into_ghost().into_inner())}.split();
    let (c4,rest)=ghost!{a3.inner.split_at_mut(cell_cut.into_ghost().into_inner())}.split();
    let rest_before=snapshot!(rest.inner.val_unsized()@);
    let _=snapshot!((slab as *const MaybeUninit<u8>).offset_logic_assoc(32,8));
    let _=snapshot!((slab as *const MaybeUninit<u8>).offset_logic_assoc(32,16));
    let _=snapshot!((slab as *const MaybeUninit<u8>).offset_logic_assoc(32,24));
    let _=snapshot!((slab as *const MaybeUninit<u8>).offset_logic_assoc(32,32));
    let _=snapshot!((payload as *const MaybeUninit<u8>).offset_logic_assoc(8,8));
    let _=snapshot!((payload as *const MaybeUninit<u8>).offset_logic_assoc(16,8));
    let _=snapshot!((payload as *const MaybeUninit<u8>).offset_logic_assoc(24,8));
    proof_assert!(c0.guard().thin() == (slab as *const MaybeUninit<u8>).offset_logic(32));
    proof_assert!(c1.guard().thin() == (slab as *const MaybeUninit<u8>).offset_logic(40));
    proof_assert!(c2.guard().thin() == (slab as *const MaybeUninit<u8>).offset_logic(48));
    proof_assert!(c3.guard().thin() == (slab as *const MaybeUninit<u8>).offset_logic(56));
    proof_assert!(c4.guard().thin() == (slab as *const MaybeUninit<u8>).offset_logic(64));
    ghost!{seed_word_bytes(0u16);seed_word_bytes(3u16);seed_word_bytes(NO_SLOT);};
    proof_assert!(encoded(c0.inner.val_unsized()@,3u16) && encoded(c2.inner.val_unsized()@,0u16));
    proof_assert!(encoded(c3.inner.val_unsized()@,NO_SLOT));
    let neighbor_pointer=unsafe{cell_add(slab.cast(),40,ghost!(&*c1.inner))};
    let mut neighbor=ghost!{LiveTicket{pointer:neighbor_pointer,index:1,cell:c1.into_inner()}};
    let mut owner=ghost!{SlabOwner{cells:[Some(c0.into_inner()),None,Some(c2.into_inner()),Some(c3.into_inner()),Some(c4.into_inner())]}};
    // The caller no longer owns independent c0/c2/c3/c4 guards: their unique
    // capabilities have moved completely into SlabOwner slots.
    let (mut nr,np)=ghost!{neighbor.cell.inner.split_at_mut(user_cut.into_ghost().into_inner())}.split();
    ghost_let!(mut neighbor_token=&mut *nr.inner);
    let neighbor_view=unsafe{bytes_view(neighbor_pointer,1,ghost!(&mut **neighbor_token))};
    let neighbor_before=snapshot!(neighbor_view@);
    let mut heap=Heap{partial_heads:[[ptr::null_mut();77];2],pages:[[ptr::null_mut();8];1]};
    unsafe {
        heap.link_import(slab,0,ghost!(&mut **header_token));
        heap.unlink_checked(slab,0,ghost!(&mut **header_token));
        heap.link_import(slab,0,ghost!(&mut **header_token));
    }
    let heap_before=snapshot!(heap);
    let p2=unsafe{heap.pop_checked(slab,0,0,ghost!(2usize),ghost!(0u16),ghost!(&mut **header_token),
        ghost!(&*owner.cells[2].as_ref().unwrap().inner))};
    let mut ticket2=ghost!{take_cell(&mut *owner,2,p2)};
    proof_assert!(key(owner.cells[2]) == None);
    let (mut r2,pad2)=ghost!{ticket2.cell.inner.split_at_mut(user_cut.into_ghost().into_inner())}.split();
    ghost_let!(mut token2=&mut *r2.inner);
    let user2=unsafe{bytes_view(p2,1,ghost!(&mut **token2))};
    user2[0]=MaybeUninit::new(0x5a);
    let p0=unsafe{heap.pop_checked(slab,0,0,ghost!(0usize),ghost!(3u16),ghost!(&mut **header_token),
        ghost!(&*owner.cells[0].as_ref().unwrap().inner))};
    let mut ticket0=ghost!{take_cell(&mut *owner,0,p0)};
    let (mut r0,pad0)=ghost!{ticket0.cell.inner.split_at_mut(user_cut.into_ghost().into_inner())}.split();
    ghost_let!(mut token0=&mut *r0.inner);
    let user0=unsafe{bytes_view(p0,1,ghost!(&mut **token0))};
    user0[0]=MaybeUninit::new(0xc0);
    let user0_before=snapshot!(user0@);
    proof_assert!(p0 != p2 && neighbor_pointer != p2 && neighbor_pointer != p0);
    drop(user2);drop(token2);drop(r2);drop(pad2);
    unsafe{heap.release_checked(p2,slab,0,ticket2,ghost!(&mut **header_token),owner.borrow_mut())};
    proof_assert!((**header_token).val().free == 2u16 && (**header_token).val().live == 2u16);
    proof_assert!(encoded(contents(owner.cells[2]),3u16));
    proof_assert!(encoded(contents(owner.cells[3]),NO_SLOT));
    proof_assert!(user0@ == *user0_before && neighbor_view@ == *neighbor_before);
    let reused=unsafe{heap.pop_checked(slab,0,0,ghost!(2usize),ghost!(3u16),ghost!(&mut **header_token),
        ghost!(&*owner.cells[2].as_ref().unwrap().inner))};
    let ticket2_again=ghost!{take_cell(&mut *owner,2,reused)};
    proof_assert!(reused == p2 && key(owner.cells[2]) == None);
    let p3=unsafe{heap.pop_checked(slab,0,0,ghost!(3usize),ghost!(NO_SLOT),ghost!(&mut **header_token),
        ghost!(&*owner.cells[3].as_ref().unwrap().inner))};
    let ticket3=ghost!{take_cell(&mut *owner,3,p3)};
    proof_assert!((**header_token).val().free == NO_SLOT && (**header_token).val().live == 4u16);
    let p4=unsafe{heap.bump_checked(slab,0,0,ghost!(&mut **header_token),
        ghost!(&*owner.cells[4].as_ref().unwrap().inner))};
    let ticket4=ghost!{take_cell(&mut *owner,4,p4)};
    proof_assert!((**header_token).val().bump == 5u16 && (**header_token).val().live == 5u16);
    proof_assert!(user0@ == *user0_before && neighbor_view@ == *neighbor_before);
    unsafe{heap.release_checked(p4,slab,0,ticket4,ghost!(&mut **header_token),owner.borrow_mut())};
    unsafe{heap.release_checked(p3,slab,0,ticket3,ghost!(&mut **header_token),owner.borrow_mut())};
    drop(user0);drop(token0);drop(r0);drop(pad0);
    unsafe{heap.release_checked(p0,slab,0,ticket0,ghost!(&mut **header_token),owner.borrow_mut())};
    unsafe{heap.release_checked(reused,slab,0,ticket2_again,ghost!(&mut **header_token),owner.borrow_mut())};
    proof_assert!((**header_token).val().free == 2u16 && (**header_token).val().bump == 5u16 && (**header_token).val().live == 1u16);
    proof_assert!(encoded(contents(owner.cells[2]),0u16) && encoded(contents(owner.cells[0]),3u16));
    proof_assert!(encoded(contents(owner.cells[3]),4u16) && encoded(contents(owner.cells[4]),NO_SLOT));
    proof_assert!(neighbor_view@ == *neighbor_before && neighbor_view[0]@ == Some(0xa5u8));
    proof_assert!(rest.inner.val_unsized()@ == *rest_before);
    proof_assert!(frame(*heap_before,heap,slab));
    drop(neighbor_view);drop(neighbor_token);drop(nr);drop(np);
    drop(neighbor);drop(owner);
    drop(rest);drop(a3);drop(a2);drop(a1);drop(a0);drop(bytes);drop(header_token);drop(header);
    proof_assert!(image.payload[8]@ == Some(0xa5u8));
    proof_assert!(image.header.bump == 5u16 && image.header.live == 1u16 && image.header.free == 2u16);
    proof_assert!(image.payload@.subsequence(40,224) == before.subsequence(40,224));
}
