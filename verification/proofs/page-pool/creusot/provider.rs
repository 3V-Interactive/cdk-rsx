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

use creusot_std::std::ptr::{PointerExt, SizedPointerExt};

#[logic(open(super))]
pub(super) fn physical_ready(state: PhysicalState) -> bool {
    pearlite! {
        1usize <= page_count(state)
        && well_sized(physical_words(state))
        && (physical_key(state) as *mut u8).addr_logic()@ + PAGE_BYTES@ <= usize::MAX@
    }
}

// Physical TCB, pinned-control scope: growth preserves the existing control
// allocation and its words. This is the exact, failure-atomic count contract
// required by unsafe Backing::grow_to; implementations are still physical TCB.
#[trusted]
#[check(terminates)]
#[erasure(<B as Backing>::grow_to)]
#[requires(physical_bound(*backing, **state) && physical_ready(**state))]
#[ensures(physical_bound(^backing, ^*state) && physical_ready(^*state))]
#[ensures(backing_key(^backing) == backing_key(*backing))]
#[ensures(physical_key(^*state) == physical_key(**state))]
#[ensures(physical_words(^*state) == physical_words(**state))]
#[ensures(page_count(**state) <= page_count(^*state))]
#[ensures(page_count(^*state) == if result { if page_count(**state) < pages { pages } else { page_count(**state) } }
    else { page_count(**state) })]
pub(super) fn grow_pages<B: Backing>(
    backing: &mut B, pages: usize, state: Ghost<&mut PhysicalState>,
) -> bool {
    backing.grow_to(pages)
}

// The raw pointer names the exact allocation held by the actual Perm resource.
#[trusted]
#[check(terminates)]
#[erasure(<B as Backing>::control_ptr)]
#[requires(physical_bound(*backing, **state) && physical_ready(**state))]
#[ensures(result == physical_key(**state) as *mut u8)]
pub(super) fn observed_control_ptr<B: Backing>(
    backing: &B, state: Ghost<&PhysicalState>,
) -> *mut u8 {
    backing.control_ptr()
}

// A narrow permission-aware raw add, including the actual pointer's provenance.
#[trusted]
#[check(terminates)]
#[erasure(<*mut u8>::add)]
#[requires(physical_ready(**state))]
#[requires(pointer == physical_key(**state) as *mut u8 && offset <= PAGE_BYTES)]
#[ensures(result == pointer.offset_logic(offset@))]
pub(super) unsafe fn control_add(
    pointer: *mut u8, offset: usize, state: Ghost<&PhysicalState>,
) -> *mut u8 {
    unsafe { pointer.add(offset) }
}

// Physical TCB: the single production memset, with exact word effect and frame.
// This contract says nothing about headers, partitions or summary consistency.
#[trusted]
#[check(terminates)]
#[erasure(core::ptr::write_bytes::<u8>)]
#[requires(physical_ready(**state))]
#[requires(pointer == (physical_key(**state) as *mut u8).offset_logic(HEADER_OFFSET@))]
#[requires(value == 0u8 && count == METADATA_END - HEADER_OFFSET)]
#[ensures(physical_ready(^*state))]
#[ensures(physical_key(^*state) == physical_key(**state))]
#[ensures(page_count(^*state) == page_count(**state))]
#[ensures(forall<i> 0 <= i && i < physical_words(**state).len() ==>
    physical_words(^*state)[i] == if HEADER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8 {
        0u64
    } else { physical_words(**state)[i] })]
pub(super) unsafe fn zero_metadata(
    pointer: *mut u8, value: u8, count: usize, state: Ghost<&mut PhysicalState>,
) {
    unsafe { ptr::write_bytes(pointer, value, count) }
}

// Physical TCB: clear only payload bytes. The proof tracks the exact requested
// range and control-page frame; byte-level payload contents are not modeled.
#[trusted]
#[check(terminates)]
#[erasure(<B as Backing>::zero)]
#[requires(physical_bound(*backing, **state) && physical_ready(**state))]
#[requires(PAGE_BYTES <= bytes.start && bytes.start <= bytes.end)]
#[requires(bytes.end@ <= page_count(**state)@ * PAGE_BYTES@)]
#[ensures(physical_bound(^backing, ^*state) && physical_ready(^*state))]
#[ensures(backing_key(^backing) == backing_key(*backing))]
#[ensures(physical_key(^*state) == physical_key(**state))]
#[ensures(physical_words(^*state) == physical_words(**state))]
#[ensures(page_count(^*state) == page_count(**state))]
pub(super) unsafe fn zero_payload<B: Backing>(
    backing: &mut B, bytes: Range<usize>, state: Ghost<&mut PhysicalState>,
) {
    unsafe { backing.zero(bytes) }
}
