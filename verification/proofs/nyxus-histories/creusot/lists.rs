//! One actual prepend under supplied, distinct typed-header permissions.
//! The existing head's next link is an opaque remainder, never dereferenced.
use super::super::*;
use creusot_std::{ghost::Perm, prelude::*};

#[logic(open(self))]
fn prior_key(prior: Option<&mut Perm<*const PageHeader>>) -> Option<*const PageHeader> {
    match prior { None => None, Some(own) => Some(*own.ward()) }
}
#[logic(open(self))]
fn prior_value(prior: Option<&mut Perm<*const PageHeader>>) -> Option<PageHeader> {
    match prior { None => None, Some(own) => Some(own.val()) }
}
#[logic(prophetic, open(self))]
fn prior_future(prior: Option<&mut Perm<*const PageHeader>>) -> Option<Perm<*const PageHeader>> {
    pearlite! { match prior { None => None, Some(own) => Some(^own) } }
}
#[logic(open(self))]
fn metadata(before: PageHeader, after: PageHeader) -> bool {
    pearlite! { before.free == after.free && before.live_spans == after.live_spans
        && before.available == after.available && before.nonempty_words == after.nonempty_words
        && before.band == after.band }
}
#[logic(open(self))]
fn prior_effect(before: Option<PageHeader>, after: Option<PageHeader>, page: *mut PageHeader) -> bool {
    match (before, after) {
        (None, None) => true,
        (Some(old), Some(new)) => pearlite! { new.previous == page && new.next == old.next && metadata(old, new) },
        _ => false,
    }
}
#[logic(open(self))]
fn heap_frame(before: Heap, after: Heap, page: *mut PageHeader, order: usize) -> bool {
    pearlite! { before.partial_heads == after.partial_heads && forall<i> 0 <= i && i < 8 ==>
        after.pages[0][i] == if i == order@ { page } else { before.pages[0][i] } }
}

impl Heap {
    #[erasure(super::super::Heap::link_page)]
    #[requires(order < 8usize)]
    #[requires(*(**own).ward() == page as *const PageHeader && (**own).val().band == 0u8)]
    #[requires(match **prior {
        None => self.pages[0][order@].is_null_logic(),
        Some(cap) => *cap.ward() == self.pages[0][order@] as *const PageHeader
            && !self.pages[0][order@].is_null_logic() && self.pages[0][order@] != page
            && cap.val().previous.is_null_logic(),
    })]
    #[ensures((^*own).ward() == (**own).ward())]
    #[ensures(metadata((**own).val(), (^*own).val()))]
    #[ensures((^*own).val().previous.is_null_logic() && (^*own).val().next == self.pages[0][order@])]
    #[ensures(prior_key(^*prior) == prior_key(**prior))]
    #[ensures(prior_future(^*prior) == prior_future(**prior))]
    #[ensures(prior_effect(prior_value(**prior), prior_value(^*prior), page))]
    #[ensures(heap_frame(*self, ^self, page, order))]
    unsafe fn link_page_checked(&mut self, page: *mut PageHeader, order: usize,
        mut own: Ghost<&mut Perm<*const PageHeader>>,
        mut prior: Ghost<&mut Option<&mut Perm<*const PageHeader>>>) {
        unsafe {
            let band = (*Perm::as_mut(page, ghost!(&mut **own))).band as usize;
            (*Perm::as_mut(page, ghost!(&mut **own))).previous = core::ptr::null_mut();
            (*Perm::as_mut(page, ghost!(&mut **own))).next = self.pages[band][order];
            if !self.pages[band][order].is_null() {
                let existing_head = self.pages[band][order];
                let mut token = ghost! { (**prior).as_mut().unwrap() };
                (*Perm::as_mut(existing_head, ghost!(&mut ***token))).previous = page;
            }
            self.pages[band][order] = page;
        }
    }
}

fn owning_prepend(mut page_value: PageHeader, mut head_value: PageHeader,
    tail: *mut PageHeader, populated: bool) {
    page_value.band = 0;
    head_value.previous = core::ptr::null_mut();
    head_value.next = tail;
    let initial_page = snapshot!(page_value);
    let initial_head = snapshot!(head_value);
    let (page, mut page_own) = Perm::from_mut(&mut page_value);
    let (head, mut head_own) = Perm::from_mut(&mut head_value);
    ghost! { page_own.inner.disjoint_lemma(&*head_own.inner); };
    proof_assert!(page != head);
    let mut heap = Heap { partial_heads: [[core::ptr::null_mut(); 77]; 2], pages: [[core::ptr::null_mut(); 8]; 1] };
    heap.pages[0][3] = if populated { head } else { core::ptr::null_mut() };
    let initial_heap = snapshot!(heap);
    ghost_let!(mut page_token = &mut *page_own.inner);
    ghost_let!(mut head_token = &mut *head_own.inner);
    let mut prior = ghost! { if populated { Some(&mut **head_token) } else { None } };
    unsafe { heap.link_page_checked(page, 3, ghost!(&mut **page_token), ghost!(&mut *prior)); }
    proof_assert!(heap_frame(*initial_heap, heap, page, 3usize));
    drop(prior);
    proof_assert!((**head_token).val().next == tail);
    proof_assert!(if populated { (**head_token).val().previous == page } else { (**head_token).val().previous.is_null_logic() });
    proof_assert!(metadata(*initial_head, (**head_token).val()));
    proof_assert!((**page_token).val().previous.is_null_logic());
    proof_assert!(if populated { (**page_token).val().next == head } else { (**page_token).val().next.is_null_logic() });
    proof_assert!(metadata(*initial_page, (**page_token).val()));
    drop(head_token); drop(page_token);
    drop(head_own); drop(page_own);
    proof_assert!(head_value.next == tail);
    proof_assert!(metadata(*initial_head, head_value) && metadata(*initial_page, page_value));
}

fn populated_witness(page: PageHeader, head: PageHeader, tail: *mut PageHeader) { owning_prepend(page, head, tail, true); }
fn empty_witness(page: PageHeader, head: PageHeader, tail: *mut PageHeader) { owning_prepend(page, head, tail, false); }
