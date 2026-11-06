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
    unsafe fn link_slab_proof(&mut self, slab: *mut Slab, class: usize,
        head_key: Ghost<*mut Slab>, mut own: Ghost<&mut Perm<*const Slab>>,
        mut head_own: Ghost<&mut Perm<*const Slab>>) {
        unsafe {
            let head = &mut self.partial_heads[(*Perm::as_mut(slab, ghost!(&mut **own))).domain as usize][class];
            (*Perm::as_mut(slab, ghost!(&mut **own))).previous = ptr::null_mut();
            (*Perm::as_mut(slab, ghost!(&mut **own))).next = *head;
            let target = *head;
            if !(*head).is_null() {
                (*Perm::as_mut(target, ghost!(&mut **head_own))).previous = slab;
            }
            *head = slab;
        }
    }
}
