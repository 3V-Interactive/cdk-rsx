//! Explicit conditional boundary for a provider with a pinned control page.
//! The physical implementation of these primitive contracts is not proved.
use super::*;
#[path="resource_admission.rs"] mod resource_admission;

// Models for the two Backing observations used by the physical bridges.
// An implementation must qualify its concrete control_ptr/pages bodies against
// these functions; their names alone supply no ownership or observation theorem.
// The borrowed-image implementation is checked by strict source erasure.
pub unsafe trait ResourceBacking: Backing {
    #[logic]
    fn resource_base(self) -> *mut u8;
    #[logic]
    fn resource_pages(self) -> usize;
    #[logic]
    fn resource_payload(self) -> Seq<u8>;
    #[logic(prophetic)]
    fn resource_end(self) -> Seq<u8>;
}

#[logic(open(super))]
pub(super) fn backing_key<B: ResourceBacking>(backing: B) -> *mut u8 {
    backing.resource_base()
}

#[logic(open(super))]
pub(super) fn backing_pages<B: ResourceBacking>(backing: B) -> usize {
    backing.resource_pages()
}

#[logic(open(super))]
pub(super) fn backing_payload<B: ResourceBacking>(backing: B) -> Seq<u8> {
    backing.resource_payload()
}

#[logic(prophetic, open(super))]
pub(super) fn backing_end<B: ResourceBacking>(backing: B) -> Seq<u8> {
    backing.resource_end()
}

// Actual metadata-only byte permission. A borrowed owner supplies the token;
// the receiver relation binds both its base and its actual count observation.
// The root prefix is not inside this mutable permission.
pub(super) struct PhysicalState<'p> {
    control: &'p mut Perm<*const [u8]>,
    pages: usize,
}

// Borrow an existing real token; page observation is bound by the caller.
#[check(ghost)]
#[ensures(result.control == control)]
#[ensures(page_count(result) == pages)]
#[ensures(end_control(result) == ^control)]
pub(super) fn borrow_control<'p>(control: &'p mut Perm<*const [u8]>, pages: usize) -> PhysicalState<'p> {
    PhysicalState { control, pages }
}

#[logic(open(self))]
pub(super) fn page_count(state: PhysicalState) -> usize { state.pages }

#[logic(open(self))]
pub(super) fn physical_bytes(state: PhysicalState) -> Seq<u8> {
    pearlite! { state.control.val_unsized()@ }
}

#[logic(open(self))]
pub(super) fn physical_words(state: PhysicalState) -> Seq<u64> {
    control_words(*state.control)
}

#[logic(open(self))]
pub(super) fn physical_key(state: PhysicalState) -> *mut u8 {
    pearlite! { state.control.ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 }
}

#[logic(prophetic, open(self))]
pub(super) fn end_control(state: PhysicalState) -> Perm<*const [u8]> {
    pearlite! { ^state.control }
}

#[logic(open(self))]
pub(super) fn physical_byte_key(state: PhysicalState) -> *const [u8] {
    pearlite! { *state.control.ward() }
}

#[logic(open(super))]
pub(super) fn physical_bound<B: ResourceBacking>(backing: B, state: PhysicalState) -> bool {
    pearlite! { physical_bytes(state).len() == (PAGE_BYTES - ROOT_BYTES)@
        && physical_key(state) == backing_key(backing) && page_count(state) == backing_pages(backing) }
}

impl<'p> PhysicalState<'p> {
    #[check(ghost)]
    #[ensures(result.val_unsized()@ == physical_bytes(*self))]
    #[ensures(result.val_unsized()@ == self.control.val_unsized()@)]
    #[ensures(control_words(*result) == physical_words(*self))]
    #[ensures(result.ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 == physical_key(*self))]
    pub(super) fn control(&self) -> &Perm<*const [u8]> { &*self.control }

    #[check(ghost)]
    #[ensures(result.val_unsized()@ == physical_bytes(*self))]
    #[ensures(result.val_unsized()@ == self.control.val_unsized()@)]
    #[ensures((^result).val_unsized()@ == physical_bytes(^self))]
    #[ensures((^result).val_unsized()@ == (^self).control.val_unsized()@)]
    #[ensures(control_words(*result) == physical_words(*self))]
    #[ensures(control_words(^result) == physical_words(^self))]
    #[ensures(result.ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 == physical_key(*self))]
    #[ensures((^result).ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 == physical_key(^self))]
    #[ensures(page_count(^self) == page_count(*self))]
    #[ensures(end_control(^self) == end_control(*self))]
    #[ensures(result.ward() == self.control.ward())]
    #[ensures((^result).ward() == (^self).control.ward())]
    pub(super) fn control_mut(&mut self) -> &mut Perm<*const [u8]> { &mut *self.control }

}

// Physical TCB: this observation reads the count represented by the exclusive
// provider resource. It does not assume saved-header agreement or any contents.
#[trusted]
#[check(terminates)]
#[erasure(<B as Backing>::pages)]
#[requires(physical_bound(*backing, **state))]
#[ensures(result == page_count(**state))]
pub(super) fn observed_pages<B: Backing + provider::ResourceBacking>(backing: &B, state: Ghost<&PhysicalState>) -> usize {
    backing.pages()
}


#[logic(open(super))]
pub(super) fn physical_ready(state: PhysicalState) -> bool {
    pearlite! {
        1usize <= page_count(state)
        && physical_bytes(state).len() == (PAGE_BYTES - ROOT_BYTES)@
        && well_sized(physical_words(state))
        && (physical_key(state)).addr_logic()@ + page_count(state)@ * PAGE_BYTES@ <= usize::MAX@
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
#[ensures(physical_byte_key(^*state) == physical_byte_key(**state))]
#[ensures(end_control(^*state) == end_control(**state))]
#[ensures(physical_words(^*state) == physical_words(**state))]
#[ensures(page_count(**state) <= page_count(^*state))]
#[ensures(page_count(^*state) == if result { if page_count(**state) < pages { pages } else { page_count(**state) } }
    else { page_count(**state) })]
pub(super) fn grow_pages<B: Backing + provider::ResourceBacking>(
    backing: &mut B, pages: usize, state: Ghost<&mut PhysicalState>,
) -> bool {
    backing.grow_to(pages)
}

// The raw pointer names the exact allocation held by the actual Perm resource.
#[trusted]
#[check(terminates)]
#[erasure(<B as Backing>::control_ptr)]
#[requires(physical_bound(*backing, **state) && physical_ready(**state))]
#[ensures(result == physical_key(**state))]
pub(super) fn observed_control_ptr<B: Backing + provider::ResourceBacking>(
    backing: &B, state: Ghost<&PhysicalState>,
) -> *mut u8 {
    backing.control_ptr()
}

// A narrow permission-aware raw add, including the actual pointer's provenance.
#[trusted]
#[check(terminates)]
#[erasure(<*mut u8>::add)]
#[requires(physical_ready(**state))]
#[requires(pointer == physical_key(**state) && offset <= PAGE_BYTES)]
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
#[requires(pointer == (physical_key(**state)).offset_logic(HEADER_OFFSET@))]
#[requires(value == 0u8 && count == METADATA_END - HEADER_OFFSET)]
#[ensures(physical_ready(^*state))]
#[ensures(physical_key(^*state) == physical_key(**state))]
#[ensures(physical_byte_key(^*state) == physical_byte_key(**state))]
#[ensures(end_control(^*state) == end_control(**state))]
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
#[ensures(physical_byte_key(^*state) == physical_byte_key(**state))]
#[ensures(end_control(^*state) == end_control(**state))]
#[ensures(physical_words(^*state) == physical_words(**state))]
#[ensures(page_count(^*state) == page_count(**state))]
pub(super) unsafe fn zero_payload<B: Backing + provider::ResourceBacking>(
    backing: &mut B, bytes: Range<usize>, state: Ghost<&mut PhysicalState>,
) {
    unsafe { backing.zero(bytes) }
}
