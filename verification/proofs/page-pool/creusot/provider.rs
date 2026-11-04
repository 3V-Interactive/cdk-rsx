//! Explicit conditional boundary for a provider with a pinned control page.
//! The physical implementation of these primitive contracts is not proved.
use super::*;

// Identity only: memory contents and page count live in the unique resource.
#[logic(opaque)]
pub(super) fn backing_key<B>(_backing: B) -> *const [u64] { dead }

// A unique borrow of the actual raw-word permission, not a freely supplied Seq.
// Private fields and no safe constructor/setter prevent forged page observations.
pub(super) struct PhysicalState<'p> {
    control: &'p mut Perm<*const [u64]>,
    pages: usize,
}

#[logic(open(self))]
pub(super) fn page_count(state: PhysicalState) -> usize { state.pages }

#[logic(open(self))]
pub(super) fn physical_words(state: PhysicalState) -> Seq<u64> {
    control_words(*state.control)
}

#[logic(open(self))]
pub(super) fn physical_key(state: PhysicalState) -> *const [u64] {
    pearlite! { *(*state.control).ward() }
}

#[logic(open(super))]
pub(super) fn physical_bound<B>(backing: B, state: PhysicalState) -> bool {
    physical_key(state) == backing_key(backing)
}

impl<'p> PhysicalState<'p> {
    #[check(ghost)]
    #[ensures(control_words(*result) == physical_words(*self))]
    #[ensures(*result.ward() == physical_key(*self))]
    pub(super) fn control(&self) -> &Perm<*const [u64]> { &*self.control }

    #[check(ghost)]
    #[ensures(control_words(*result) == physical_words(*self))]
    #[ensures(control_words(^result) == physical_words(^self))]
    #[ensures(*result.ward() == physical_key(*self))]
    #[ensures(*(^result).ward() == physical_key(^self))]
    #[ensures(page_count(^self) == page_count(*self))]
    pub(super) fn control_mut(&mut self) -> &mut Perm<*const [u64]> { &mut *self.control }
}

// Physical TCB: this observation reads the count represented by the exclusive
// provider resource. It does not assume saved-header agreement or any contents.
#[trusted]
#[check(terminates)]
#[erasure(<B as Backing>::pages)]
#[requires(physical_bound(*backing, **state))]
#[ensures(result == page_count(**state))]
pub(super) fn observed_pages<B: Backing>(backing: &B, state: Ghost<&PhysicalState>) -> usize {
    backing.pages()
}
