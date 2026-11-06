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
fn extent(class: usize) -> usize { if class == 0usize { 256usize } else { 512usize } }
#[logic(open(self))]
fn requested(class: usize) -> usize { if class == 0usize { 1usize } else { 121usize } }
#[logic(open(self))]
fn encoded(bytes: creusot_std::logic::Seq<MaybeUninit<u8>>, word: u16) -> bool {
    pearlite! { 2 <= bytes.len() && bytes[0]@ == Some(word as u8)
        && bytes[1]@ == Some((word >> 8usize) as u8) }
}

struct SlabParts<'a> {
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
#[ensures(result.2.bytes.inner.val_unsized()@.len() == 480)]
#[ensures(result.1 as *const MaybeUninit<u8> == (result.0 as *const MaybeUninit<u8>).offset_logic(32))]
#[ensures((result.0 as *const u8).is_aligned_to_logic(512usize))]
#[ensures((result.0 as *const u8).addr_logic()@ + 511 <= usize::MAX@)]
#[ensures(!(result.0 as *const Slab).is_null_logic())]
fn slab_parts_proof(image: &mut SlabImage)
    -> (*mut Slab, *mut MaybeUninit<u8>, Ghost<SlabParts<'_>>)
{
    let parent = image as *mut SlabImage;
    let header = parent.cast::<Slab>();
    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast::<MaybeUninit<u8>>() };
    let (_, header_permission) = Perm::from_mut(unsafe { &mut *header });
    let (_, payload_permission) = Perm::from_mut(unsafe { &mut (&mut (*parent).payload)[..] });
    (header, payload, ghost! { SlabParts {
        header: header_permission.into_inner(), bytes: payload_permission.into_inner(),
    } })
}

// Three narrow std raw-memory laws, not a slab operation contract. Header
// permission alone never authorizes these cell accesses.
#[trusted]
#[erasure(<*mut u8>::add)]
#[requires(32usize <= count && count < 512usize && count@ % 8 == 0)]
#[requires((base as *const u8).is_aligned_to_logic(512usize))]
#[requires((base as *const u8).addr_logic()@ + 511 <= usize::MAX@)]
#[requires(2 <= cell.val_unsized()@.len() && count@ + cell.val_unsized()@.len() <= 512)]
#[requires(cell.ward().thin() == (base as *const MaybeUninit<u8>).offset_logic(count@))]
#[ensures(result as *const MaybeUninit<u8> == cell.ward().thin())]
#[ensures((result as *const u8).addr_logic()@ == (base as *const u8).addr_logic()@ + count@)]
#[ensures((result as *const u8).is_aligned_to_logic(8usize))]
unsafe fn slab_add(base: *mut u8, count: usize,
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
#[requires(word == 0u16 || word == NO_SLOT)]
#[ensures(word as u8 == if word == 0u16 { 0u8 } else { 255u8 })]
#[ensures((word >> 8usize) as u8 == if word == 0u16 { 0u8 } else { 255u8 })]
fn word_extremes(word: u16) {}

// A linear whole-stride resource. A requested-byte loan may borrow this
// permission, and must end before this ticket is consumed by release.
struct LiveTicket<'a> {
    pointer: *mut u8,
    index: usize,
    requested: usize,
    bytes: &'a mut Perm<*const [MaybeUninit<u8>]>,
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
fn payload_fields(before: Slab, after: Slab) -> bool {
    pearlite! { after.free == before.free && after.bump == before.bump
        && after.live == before.live && after.domain == before.domain
        && after.reserved@ == before.reserved@ }
}
#[logic(open(self))]
fn heap_frame(before: Heap, after: Heap, class: usize, head: *mut Slab) -> bool {
    pearlite! { after.pages == before.pages
        && forall<d, c> 0 <= d && d < 2 && 0 <= c && c < 77 ==>
            after.partial_heads[d][c] == if d == 0 && c == class@ { head }
                else { before.partial_heads[d][c] } }
}

impl Heap {
    #[erasure(super::Heap::unlink_slab)]
    #[requires(small_class_scope(class))]
    #[requires(*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)]
    #[requires((**own).val().previous == *previous && (**own).val().next == *next)]
    #[requires(previous.is_null_logic() ==> self.partial_heads[0][class] == slab)]
    #[requires(!previous.is_null_logic() ==> *(**prev_own).ward() == *previous as *const Slab
        && (**prev_own).val().next == slab && *previous != slab)]
    #[requires(!next.is_null_logic() ==> *(**next_own).ward() == *next as *const Slab
        && (**next_own).val().previous == slab && *next != slab)]
    #[requires(previous.is_null_logic() || next.is_null_logic() || *previous != *next)]
    #[ensures(heap_frame(*self, ^self, class,
        if previous.is_null_logic() { *next } else { self.partial_heads[0][class] }))]
    #[ensures((^*own).ward() == (**own).ward() && (^*own).val() == (**own).val())]
    #[ensures((^*prev_own).ward() == (**prev_own).ward()
        && payload_fields((**prev_own).val(), (^*prev_own).val()))]
    #[ensures((^*prev_own).val().previous == (**prev_own).val().previous)]
    #[ensures((^*prev_own).val().next == if previous.is_null_logic() {
        (**prev_own).val().next } else { *next })]
    #[ensures((^*next_own).ward() == (**next_own).ward()
        && payload_fields((**next_own).val(), (^*next_own).val()))]
    #[ensures((^*next_own).val().next == (**next_own).val().next)]
    #[ensures((^*next_own).val().previous == if next.is_null_logic() {
        (**next_own).val().previous } else { *previous })]
    unsafe fn unlink_slab_proof(&mut self, slab: *mut Slab, class: usize,
        previous: Ghost<*mut Slab>, next: Ghost<*mut Slab>,
        mut own: Ghost<&mut Perm<*const Slab>>,
        mut prev_own: Ghost<&mut Perm<*const Slab>>,
        mut next_own: Ghost<&mut Perm<*const Slab>>) {
        unsafe {
            let previous = (*Perm::as_mut(slab, ghost!(&mut **own))).previous;
            let next = (*Perm::as_mut(slab, ghost!(&mut **own))).next;
            if previous.is_null() {
                self.partial_heads[(*Perm::as_mut(slab, ghost!(&mut **own))).domain as usize][class] = next;
            } else {
                (*Perm::as_mut(previous, ghost!(&mut **prev_own))).next = next;
            }
            if !next.is_null() {
                (*Perm::as_mut(next, ghost!(&mut **next_own))).previous = previous;
            }
        }
    }

    #[trusted]
    #[erasure(super::Heap::link_slab)]
    #[requires(small_class_scope(class))]
    #[requires(*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)]
    #[requires(*head_key == self.partial_heads[0][class] && *head_key != slab)]
    #[requires(!head_key.is_null_logic() ==> *(**head_own).ward() == *head_key as *const Slab
        && (**head_own).val().previous.is_null_logic())]
    #[ensures(heap_frame(*self, ^self, class, slab))]
    #[ensures((^*own).ward() == (**own).ward()
        && payload_fields((**own).val(), (^*own).val()))]
    #[ensures((^*own).val().previous.is_null_logic() && (^*own).val().next == *head_key)]
    #[ensures((^*head_own).ward() == (**head_own).ward()
        && payload_fields((**head_own).val(), (^*head_own).val()))]
    #[ensures((^*head_own).val().previous == if head_key.is_null_logic() {
        (**head_own).val().previous } else { slab })]
    #[ensures((^*head_own).val().next == (**head_own).val().next)]
    unsafe fn link_slab_import(&mut self, slab: *mut Slab, class: usize,
        head_key: Ghost<*mut Slab>, mut own: Ghost<&mut Perm<*const Slab>>,
        mut head_own: Ghost<&mut Perm<*const Slab>>) {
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
    #[requires((small_class_scope(class) && (*selected == 0usize || *selected == 2usize))
        && (*successor == 0u16 || *successor == NO_SLOT)
        && (*successor != 0u16 || *selected == 2usize)
        && (*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)
        && ((**own).val().previous.is_null_logic() && (**own).val().next == *next_key)
        && ((**own).val().free as usize == *selected)
        && (3 <= (**own).val().bump@ && (**own).val().bump@ <= capacity(class)@)
        && ((**own).val().live@ + (if *successor == 0u16 { 2 } else { 1 }) == (**own).val().bump@)
        && (self.partial_heads[0][class] == slab)
        && (!next_key.is_null_logic() && *next_key != slab)
        && (*(**next_own).ward() == *next_key as *const Slab && (**next_own).val().previous == slab)
        && (cell.val_unsized()@.len() == cell_width(class)@ && encoded(cell.val_unsized()@, *successor))
        && (cell.ward().thin() == (slab as *const MaybeUninit<u8>).offset_logic(32 + selected@ * cell_width(class)@))
        && ((slab as *const u8).is_aligned_to_logic(512usize) && (slab as *const u8).addr_logic()@ + 511 <= usize::MAX@))]
    #[ensures((result as *const MaybeUninit<u8> == cell.ward().thin())
        && ((result as *const u8).addr_logic()@ == (slab as *const u8).addr_logic()@ + 32 + selected@ * cell_width(class)@)
        && ((result as *const u8).is_aligned_to_logic(8usize))
        && ((^*own).ward() == (**own).ward() && (^*own).val().free == *successor)
        && ((^*own).val().live@ == (**own).val().live@ + 1)
        && ((^*own).val().bump == (**own).val().bump && (^*own).val().domain == 0u8)
        && ((^*own).val().reserved@ == (**own).val().reserved@)
        && ((^*own).val().previous == (**own).val().previous && (^*own).val().next == *next_key)
        && (heap_frame(*self, ^self, class,
        if (**own).val().live@ + 1 == capacity(class)@ { *next_key } else { slab }))
        && ((^*next_own).ward() == (**next_own).ward() && payload_fields((**next_own).val(), (^*next_own).val()))
        && ((^*next_own).val().previous == if (**own).val().live@ + 1 == capacity(class)@ {
        (**own).val().previous } else { (**next_own).val().previous })
        && ((^*next_own).val().next == (**next_own).val().next)
        && ((^*dummy).ward() == (**dummy).ward() && (^*dummy).val() == (**dummy).val()))]
    unsafe fn pop_allocate_proof(&mut self, slab: *mut Slab, class: usize, mut index: u16,
        selected: Ghost<usize>, successor: Ghost<u16>, next_key: Ghost<*mut Slab>,
        mut own: Ghost<&mut Perm<*const Slab>>, cell: Ghost<&Perm<*const [MaybeUninit<u8>]>>,
        mut dummy: Ghost<&mut Perm<*const Slab>>, mut next_own: Ghost<&mut Perm<*const Slab>>) -> *mut u8 {
        let stride = super::stride(class);
        unsafe {
            index = (*Perm::as_mut(slab, ghost!(&mut **own))).free;
            let cell_pointer = slab_add(slab.cast::<u8>(), SLAB_HEADER + index as usize * stride, cell);
            ghost! { word_alignment(cell_pointer); };
            (*Perm::as_mut(slab, ghost!(&mut **own))).free = read_link(cell_pointer.cast::<u16>(), cell, successor);
            (*Perm::as_mut(slab, ghost!(&mut **own))).live += 1;
            if (*Perm::as_mut(slab, ghost!(&mut **own))).live as usize == super::slots(class) {
                let previous = snapshot!((**own).val().previous);
                let next = snapshot!((**own).val().next);
                self.unlink_slab_proof(slab, class,
                    ghost! { previous.into_ghost().into_inner() }, ghost! { next.into_ghost().into_inner() },
                    ghost!(&mut **own), ghost!(&mut **dummy), ghost!(&mut **next_own));
            }
            slab_add(slab.cast::<u8>(), SLAB_HEADER + index as usize * stride, cell)
        }
    }

    #[erasure(super::Heap::nonfinal_release)]
    #[requires((small_class_scope(class))
        && (live.pointer == pointer && (live.index == 0usize || live.index == 2usize))
        && (live.requested == requested(class) && live.bytes.val_unsized()@.len() == cell_width(class)@)
        && (live.bytes.ward().thin() as *const u8 == pointer as *const u8)
        && ((pointer as *const u8).addr_logic()@ == (slab as *const u8).addr_logic()@ + 32 + live.index@ * cell_width(class)@)
        && ((pointer as *const u8).is_aligned_to_logic(8usize) && (slab as *const u8).addr_logic()@ + 511 <= usize::MAX@)
        && (*(**own).ward() == slab as *const Slab && (**own).val().domain == 0u8)
        && ((**own).val().previous.is_null_logic() && (**own).val().next == *next_key)
        && ((**own).val().free == NO_SLOT && (**own).val().live == (**own).val().bump)
        && (3 <= (**own).val().bump@ && (**own).val().bump@ <= capacity(class)@)
        && (!next_key.is_null_logic() && *next_key != slab && *(**next_own).ward() == *next_key as *const Slab)
        && (if (**own).val().live@ == capacity(class)@ {
        self.partial_heads[0][class] == *next_key && (**next_own).val().previous.is_null_logic()
    } else { self.partial_heads[0][class] == slab && (**next_own).val().previous == slab }))]
    #[ensures(((^*own).ward() == (**own).ward() && (^*own).val().free as usize == live.index)
        && ((^*own).val().live@ + 1 == (**own).val().live@ && (^*own).val().bump == (**own).val().bump)
        && ((^*own).val().domain == 0u8 && (^*own).val().reserved@ == (**own).val().reserved@)
        && ((^*own).val().previous.is_null_logic() && (^*own).val().next == *next_key)
        && (heap_frame(*self, ^self, class, slab))
        && ((^*next_own).ward() == (**next_own).ward() && payload_fields((**next_own).val(), (^*next_own).val()))
        && ((^*next_own).val().previous == slab && (^*next_own).val().next == (**next_own).val().next)
        && ((^live.bytes).ward() == live.bytes.ward())
        && ((^live.bytes).val_unsized()@.len() == live.bytes.val_unsized()@.len())
        && (encoded((^live.bytes).val_unsized()@, NO_SLOT))
        && (forall<i> 2 <= i && i < live.bytes.val_unsized()@.len() ==>
        (^live.bytes).val_unsized()@[i] == live.bytes.val_unsized()@[i]))]
    unsafe fn nonfinal_release_proof<'a>(&mut self, pointer: *mut u8, slab: *mut Slab, class: usize,
        mut live: Ghost<LiveTicket<'a>>, next_key: Ghost<*mut Slab>,
        mut own: Ghost<&mut Perm<*const Slab>>, mut next_own: Ghost<&mut Perm<*const Slab>>) {
        unsafe {
            let was_full = (*Perm::as_mut(slab, ghost!(&mut **own))).live as usize == super::slots(class);
            (*Perm::as_mut(slab, ghost!(&mut **own))).live -= 1;
            let index = (pointer.addr() - slab.addr() - SLAB_HEADER) / super::stride(class);
            ghost! { word_alignment(pointer); };
            write_link(pointer.cast::<u16>(), (*Perm::as_mut(slab, ghost!(&mut **own))).free, ghost!(&mut *live.bytes));
            (*Perm::as_mut(slab, ghost!(&mut **own))).free = index as u16;
            if was_full {
                let head = snapshot!(self.partial_heads[0][class]);
                self.link_slab_import(slab, class, ghost! { head.into_ghost().into_inner() },
                    ghost!(&mut **own), ghost!(&mut **next_own));
            }
        }
    }
}

#[requires(small_class_scope(class))]
fn populated_list_witness(mut first: Slab, mut middle: Slab, mut last: Slab, class: usize) {
    first.previous = ptr::null_mut(); first.next = ptr::null_mut();
    first.free = NO_SLOT; first.bump = 1; first.live = 1; first.domain = 0;
    middle.previous = ptr::null_mut(); middle.next = ptr::null_mut();
    middle.free = NO_SLOT; middle.bump = 1; middle.live = 1; middle.domain = 0;
    last.previous = ptr::null_mut(); last.next = ptr::null_mut();
    last.free = NO_SLOT; last.bump = 1; last.live = 1; last.domain = 0;
    let (a, mut a_own) = Perm::new(first);
    let (b, mut b_own) = Perm::new(middle);
    let (c, mut c_own) = Perm::new(last);
    ghost! {
        a_own.disjoint_lemma(&*b_own);
        a_own.disjoint_lemma(&*c_own);
        b_own.disjoint_lemma(&*c_own);
    };
    proof_assert!(a != b && a != c && b != c);
    unsafe {
        (*Perm::as_mut(a, ghost!(&mut *a_own))).next = b;
        (*Perm::as_mut(b, ghost!(&mut *b_own))).previous = a;
        (*Perm::as_mut(b, ghost!(&mut *b_own))).next = c;
        (*Perm::as_mut(c, ghost!(&mut *c_own))).previous = b;
    }
    let a_before = snapshot!(a_own.val());
    let b_before = snapshot!(b_own.val());
    let c_before = snapshot!(c_own.val());
    let mut heap = Heap {
        partial_heads: [[ptr::null_mut(); 77]; 2],
        pages: [[ptr::null_mut(); 8]; 1],
    };
    heap.partial_heads[0][class] = a;
    let before = snapshot!(heap);
    unsafe {
        heap.unlink_slab_proof(b, class, ghost!(a), ghost!(c),
            ghost!(&mut *b_own), ghost!(&mut *a_own), ghost!(&mut *c_own));
    }
    proof_assert!(heap.partial_heads[0][class] == a);
    proof_assert!(a_own.val().next == c && c_own.val().previous == a);
    proof_assert!(b_own.val().previous == a && b_own.val().next == c);
    unsafe { heap.link_slab_import(b, class, ghost!(a), ghost!(&mut *b_own), ghost!(&mut *a_own)); }
    proof_assert!(heap.partial_heads[0][class] == b);
    proof_assert!(b_own.val().previous.is_null_logic() && b_own.val().next == a);
    proof_assert!(a_own.val().previous == b && a_own.val().next == c);
    let tail_next = unsafe { (*Perm::as_mut(c, ghost!(&mut *c_own))).next };
    unsafe {
        heap.unlink_slab_proof(c, class, ghost!(a), ghost!(tail_next),
            ghost!(&mut *c_own), ghost!(&mut *a_own), ghost!(&mut *b_own));
    }
    proof_assert!(a_own.val().next.is_null_logic() && heap.partial_heads[0][class] == b);
    proof_assert!(c_own.val().previous == a && c_own.val().next.is_null_logic());
    let head_previous = unsafe { (*Perm::as_mut(b, ghost!(&mut *b_own))).previous };
    unsafe {
        heap.unlink_slab_proof(b, class, ghost!(head_previous), ghost!(a),
            ghost!(&mut *b_own), ghost!(&mut *c_own), ghost!(&mut *a_own));
    }
    proof_assert!(heap_frame(*before, heap, class, a));
    proof_assert!(a_own.val().previous.is_null_logic() && a_own.val().next.is_null_logic());
    proof_assert!(payload_fields(*a_before, a_own.val()));
    proof_assert!(payload_fields(*b_before, b_own.val()));
    proof_assert!(payload_fields(*c_before, c_own.val()));
    unsafe { Perm::to_box(a, a_own); Perm::to_box(b, b_own); Perm::to_box(c, c_own); }
}

#[requires(small_class_scope(class) && 3 <= bump@ && bump@ <= capacity(class)@)]
fn embedded_cells_witness(mut first: SlabImage, mut middle: SlabImage, mut last: SlabImage,
    class: usize, bump: u16) {
    let width = super::stride(class);
    // Keep both supported geometries in one caller path, including fault
    // controls; the checked equalities retain their exact request/extent.
    let request = width - 7;
    let span = 256 * (1 + class / 15);
    proof_assert!(request@ == requested(class)@ && span@ == extent(class)@);
    first.header.previous = ptr::null_mut(); first.header.next = ptr::null_mut();
    first.header.free = 2; first.header.bump = bump; first.header.live = bump - 2; first.header.domain = 0;
    middle.header.previous = ptr::null_mut(); middle.header.next = ptr::null_mut();
    middle.header.free = NO_SLOT; middle.header.bump = 1; middle.header.live = 1; middle.header.domain = 0;
    last.header.previous = ptr::null_mut(); last.header.next = ptr::null_mut();
    last.header.free = NO_SLOT; last.header.bump = 1; last.header.live = 1; last.header.domain = 0;
    first.payload[0] = MaybeUninit::new(255);
    first.payload[1] = MaybeUninit::new(255);
    first.payload[2 * width] = MaybeUninit::new(0);
    first.payload[2 * width + 1] = MaybeUninit::new(0);
    first.payload[width] = MaybeUninit::new(0xa5);
    first.payload[2 * width - 1] = MaybeUninit::new(0xe1);
    first.payload[width - 1] = MaybeUninit::new(0xd0);
    first.payload[3 * width - 1] = MaybeUninit::new(0xd2);
    middle.payload[0] = MaybeUninit::new(0xb1);
    last.payload[0] = MaybeUninit::new(0xc1);
    let (a, _, a_parts) = slab_parts_proof(&mut first);
    let (b, _, b_parts) = slab_parts_proof(&mut middle);
    let (c, _, c_parts) = slab_parts_proof(&mut last);
    let (mut ah, mut ab) = ghost! { let SlabParts { header, bytes } = a_parts.into_inner(); (header, bytes) }.split();
    let (mut bh, bb) = ghost! { let SlabParts { header, bytes } = b_parts.into_inner(); (header, bytes) }.split();
    let (mut ch, cb) = ghost! { let SlabParts { header, bytes } = c_parts.into_inner(); (header, bytes) }.split();
    ghost_let!(mut a_header = &mut *ah.inner);
    ghost_let!(mut b_header = &mut *bh.inner);
    ghost_let!(mut c_header = &mut *ch.inner);
    ghost! {
        a_header.disjoint_lemma(&**b_header);
        a_header.disjoint_lemma(&**c_header);
        b_header.disjoint_lemma(&**c_header);
    };
    proof_assert!(a != b && a != c && b != c);
    unsafe {
        (*Perm::as_mut(a, ghost!(&mut **a_header))).next = b;
        (*Perm::as_mut(b, ghost!(&mut **b_header))).previous = a;
        (*Perm::as_mut(b, ghost!(&mut **b_header))).next = c;
        (*Perm::as_mut(c, ghost!(&mut **c_header))).previous = b;
    }
    let b_bytes_before = snapshot!(bb.inner.val_unsized()@);
    let c_bytes_before = snapshot!(cb.inner.val_unsized()@);
    let payload_key = snapshot!(ab.inner.ward().thin());
    let initial_payload = snapshot!(ab.inner.val_unsized()@);
    proof_assert!(initial_payload[0]@ == Some(255u8) && initial_payload[1]@ == Some(255u8));
    proof_assert!(initial_payload[2 * width@]@ == Some(0u8) && initial_payload[2 * width@ + 1]@ == Some(0u8));
    let span_cut = snapshot!(span@ - 32);
    let (mut inside, outside) = ghost! { ab.inner.split_at_mut(span_cut.into_ghost().into_inner()) }.split();
    let outside_before = snapshot!(outside.inner.val_unsized()@);
    let width_cut = snapshot!(width@);
    let request_cut = snapshot!(request@);
    let (mut cell0, mut after0) = ghost! { inside.inner.split_at_mut(width_cut.into_ghost().into_inner()) }.split();
    let (mut cell1, mut after1) = ghost! { after0.inner.split_at_mut(width_cut.into_ghost().into_inner()) }.split();
    let (mut cell2, rest) = ghost! { after1.inner.split_at_mut(width_cut.into_ghost().into_inner()) }.split();
    let rest_before = snapshot!(rest.inner.val_unsized()@);
    let _ = snapshot!((a as *const MaybeUninit<u8>).offset_logic_assoc(32, width@));
    let _ = snapshot!((a as *const MaybeUninit<u8>).offset_logic_assoc(32, 2 * width@));
    let _ = snapshot!((*payload_key).offset_logic_assoc(width@, width@));
    let neighbor = unsafe { slab_add(a.cast(), 32 + width, ghost!(&*cell1.inner)) };
    let (mut request1, padding1) = ghost! { cell1.inner.split_at_mut(request_cut.into_ghost().into_inner()) }.split();
    let padding1_before = snapshot!(padding1.inner.val_unsized()@);
    ghost_let!(mut neighbor_token = &mut *request1.inner);
    let neighbor_view = unsafe { bytes_view(neighbor, request, ghost!(&mut **neighbor_token)) };
    let neighbor_before = snapshot!(neighbor_view@);
    let mut heap = Heap { partial_heads: [[ptr::null_mut(); 77]; 2], pages: [[ptr::null_mut(); 8]; 1] };
    heap.partial_heads[0][class] = a;
    let before_heap = snapshot!(heap);
    proof_assert!(cell0.inner.val_unsized()@[0]@ == Some(255u8) && cell0.inner.val_unsized()@[1]@ == Some(255u8));
    proof_assert!(cell2.inner.val_unsized()@[0]@ == Some(0u8) && cell2.inner.val_unsized()@[1]@ == Some(0u8));
    ghost! { word_extremes(0u16); word_extremes(NO_SLOT); };
    proof_assert!(encoded(cell2.inner.val_unsized()@, 0u16));
    proof_assert!(encoded(cell0.inner.val_unsized()@, NO_SLOT));
    let first_pointer = unsafe { heap.pop_allocate_proof(a, class, 0, ghost!(2usize), ghost!(0u16), ghost!(b),
        ghost!(&mut **a_header), ghost!(&*cell2.inner), ghost!(&mut **c_header), ghost!(&mut **b_header)) };
    ghost_let!(mut ticket2 = LiveTicket { pointer: first_pointer, index: 2, requested: request, bytes: &mut *cell2.inner });
    let (mut request2, padding2) = ghost! { ticket2.bytes.split_at_mut(request_cut.into_ghost().into_inner()) }.split();
    let padding2_before = snapshot!(padding2.inner.val_unsized()@);
    ghost_let!(mut user2_token = &mut *request2.inner);
    let user2 = unsafe { bytes_view(first_pointer, request, ghost!(&mut **user2_token)) };
    user2[0] = MaybeUninit::new(0x5a);
    let second_pointer = unsafe { heap.pop_allocate_proof(a, class, 0, ghost!(0usize), ghost!(NO_SLOT), ghost!(b),
        ghost!(&mut **a_header), ghost!(&*cell0.inner), ghost!(&mut **c_header), ghost!(&mut **b_header)) };
    proof_assert!(first_pointer != second_pointer);
    ghost_let!(mut ticket0 = LiveTicket { pointer: second_pointer, index: 0, requested: request, bytes: &mut *cell0.inner });
    let (mut request0, padding0) = ghost! { ticket0.bytes.split_at_mut(request_cut.into_ghost().into_inner()) }.split();
    let padding0_before = snapshot!(padding0.inner.val_unsized()@);
    ghost_let!(mut user0_token = &mut *request0.inner);
    let user0 = unsafe { bytes_view(second_pointer, request, ghost!(&mut **user0_token)) };
    user0[0] = MaybeUninit::new(0xc0);
    let user0_before = snapshot!(user0@);
    proof_assert!(user2[0]@ == Some(0x5au8));
    proof_assert!(padding2.inner.val_unsized()@ == *padding2_before);
    drop(user2); drop(user2_token); drop(request2); drop(padding2);
    let before_release = snapshot!(ticket2.bytes.val_unsized()@);
    unsafe { heap.nonfinal_release_proof(first_pointer, a, class, ticket2, ghost!(b),
        ghost!(&mut **a_header), ghost!(&mut **b_header)); }
    proof_assert!(encoded(cell2.inner.val_unsized()@, NO_SLOT));
    proof_assert!(forall<i> 2 <= i && i < cell2.inner.val_unsized()@.len() ==>
        cell2.inner.val_unsized()@[i] == before_release[i]);
    let reused = unsafe { heap.pop_allocate_proof(a, class, 0, ghost!(2usize), ghost!(NO_SLOT), ghost!(b),
        ghost!(&mut **a_header), ghost!(&*cell2.inner), ghost!(&mut **c_header), ghost!(&mut **b_header)) };
    proof_assert!(reused == first_pointer && reused != second_pointer);
    ghost_let!(mut ticket2_again = LiveTicket { pointer: reused, index: 2, requested: request, bytes: &mut *cell2.inner });
    proof_assert!(user0@ == *user0_before && neighbor_view@ == *neighbor_before);
    proof_assert!(user0[0]@ == Some(0xc0u8) && neighbor_view[0]@ == Some(0xa5u8));
    proof_assert!(padding0.inner.val_unsized()@ == *padding0_before);
    proof_assert!(padding1.inner.val_unsized()@ == *padding1_before);
    proof_assert!(bb.inner.val_unsized()@ == *b_bytes_before && cb.inner.val_unsized()@ == *c_bytes_before);
    proof_assert!(rest.inner.val_unsized()@ == *rest_before && outside.inner.val_unsized()@ == *outside_before);
    proof_assert!((**a_header).val().bump == bump && (**a_header).val().live == bump && (**a_header).val().free == NO_SLOT);
    proof_assert!(heap_frame(*before_heap, heap, class, if bump@ == capacity(class)@ { b } else { a }));
    drop(user0); drop(user0_token); drop(request0); drop(padding0); drop(ticket0);
    drop(neighbor_view); drop(neighbor_token); drop(request1); drop(padding1);
    drop(ticket2_again);
    drop(cell0); drop(cell1); drop(cell2); drop(rest); drop(after1); drop(after0); drop(inside); drop(outside);
    drop(ab); drop(a_header); drop(b_header); drop(c_header); drop(ah); drop(bh); drop(ch); drop(bb); drop(cb);
}
