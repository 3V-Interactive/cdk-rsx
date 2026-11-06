//! Existing owned slab span; no fresh acquisition or final return theorem.
use super::*;
use creusot_std::ghost::Perm;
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
