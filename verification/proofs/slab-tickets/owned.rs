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
    match cell { None => creusot_std::logic::Seq::empty(), Some(cap) => cap.inner.val_unsized()@ }
}
#[logic(prophetic, open(self))]
fn future(cell: Option<Cell>) -> Option<Perm<*const [MaybeUninit<u8>]>> {
    match cell { None => None, Some(cap) => Some(^cap.inner) }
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
