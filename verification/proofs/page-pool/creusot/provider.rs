//! Explicit conditional boundary for a provider with a pinned control page.
//! The physical implementation of these primitive contracts is not proved.
use super::*;
#[path="resource_admission.rs"] mod resource_admission;
#[path="borrowed_zero.rs"] mod borrowed_zero;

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

// Borrow an existing real token; page observation is bound by the caller.
#[check(ghost)]
#[ensures(physical_byte_key(*result) == *control.ward())]
#[ensures(physical_bytes(*result) == (*control).val_unsized()@)]
#[ensures(page_count(*result) == pages)]
#[ensures(end_control(*result) == ^*control)]
#[ensures(clean_pages(*result) == Seq::create(pages@, |_| false))]
#[ensures(zero_requests(*result) == Seq::empty())]
pub(super) fn borrow_control<'p>(control: Ghost<&'p mut Perm<*const [u8]>>, pages: usize) -> Ghost<PhysicalState<'p>> {
    ghost! {
        let clean = snapshot!(Seq::create(pages@, |_| false));
        let zeroes = snapshot!(Seq::empty());
        PhysicalState { control: control.into_inner(), pages,
            clean: clean.into_ghost().into_inner(), zeroes: zeroes.into_ghost().into_inner() }
    }
}

#[logic(open(super))]
pub(super) fn page_count(state: PhysicalState) -> usize { state.pages }

#[logic(open(super))]
pub(super) fn physical_bytes(state: PhysicalState) -> Seq<u8> {
    pearlite! { state.control.val_unsized()@ }
}

#[logic(open(super))]
pub(super) fn clean_pages(state: PhysicalState) -> Seq<bool> { state.clean }

#[logic(open(super))]
pub(super) fn zero_requests(state: PhysicalState) -> Seq<(usize, usize)> { state.zeroes }

#[logic(open(super))]
pub(super) fn initialized_run(state: PhysicalState, run: Run) -> bool {
    pearlite! { 1usize <= run.start && 0usize < run.count
        && run.start@ + run.count@ <= page_count(state)@
        && forall<p: usize> run.start <= p && p@ < run.start@ + run.count@ ==> clean_pages(state)[p@] }
}

#[logic(open(super))]
pub(super) fn physical_words(state: PhysicalState) -> Seq<u64> {
    control_words(*state.control)
}

#[logic(open(super))]
pub(super) fn physical_key(state: PhysicalState) -> *mut u8 {
    pearlite! { state.control.ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 }
}

#[logic(prophetic, open(super))]
pub(super) fn end_control(state: PhysicalState) -> Perm<*const [u8]> {
    pearlite! { ^state.control }
}

#[logic(open(super))]
pub(super) fn physical_byte_key(state: PhysicalState) -> *const [u8] {
    pearlite! { *state.control.ward() }
}

// Keep the byte-content quantifier inside the provider proof boundary. Sibling
// algorithms use the checked preservation/extraction lemmas below; identity,
// page count and extents remain transparent in physical_bound.
#[logic(open(self))]
pub(super) fn clean_payload(payload: Seq<u8>, clean: Seq<bool>, pages: usize) -> bool {
    pearlite! { forall<p: usize, byte> 1usize <= p && p < pages
        && clean[p@] && 0 <= byte && byte < PAGE_BYTES@ ==>
        payload[(p@ - 1) * PAGE_BYTES@ + byte] == 0u8 }
}

#[logic(open(super))]
pub(super) fn physical_bound<B: ResourceBacking>(backing: B, state: PhysicalState) -> bool {
    pearlite! { physical_bytes(state).len() == (PAGE_BYTES - ROOT_BYTES)@
        && physical_key(state) == backing_key(backing) && page_count(state) == backing_pages(backing)
        && clean_pages(state).len() == page_count(state)@
        && backing_payload(backing).len() == if page_count(state) == 0usize { 0 }
            else { (page_count(state)@ - 1) * PAGE_BYTES@ }
        && clean_payload(backing_payload(backing), clean_pages(state), page_count(state)) }
}

#[logic(open(super))]
pub(super) fn payload_zero_run<B: ResourceBacking>(backing: B, run: Run) -> bool {
    pearlite! { 1usize <= run.start && 0usize < run.count
        && run.start@ + run.count@ <= backing_pages(backing)@
        && (run.start@ + run.count@ - 1) * PAGE_BYTES@ <= backing_payload(backing).len()
        && forall<p: usize, byte> run.start <= p && p@ < run.start@ + run.count@
            && 0 <= byte && byte < PAGE_BYTES@ ==>
            backing_payload(backing)[(p@ - 1) * PAGE_BYTES@ + byte] == 0u8 }
}

#[check(ghost)]
#[requires(physical_bound(*backing, **state) && initialized_run(**state, run))]
#[ensures(payload_zero_run(*backing, run))]
pub(super) fn initialized_bytes<B: ResourceBacking>(backing: Snapshot<B>, state: Ghost<&PhysicalState>, run: Run) {}

#[check(ghost)]
#[requires(payload_zero_run(*backing, run))]
#[requires(run.start <= page && page@ < run.start@ + run.count@ && byte < PAGE_BYTES)]
#[ensures(0 <= (page@ - 1) * PAGE_BYTES@ + byte@)]
#[ensures((page@ - 1) * PAGE_BYTES@ + byte@ < backing_payload(*backing).len())]
#[ensures(backing_payload(*backing)[(page@ - 1) * PAGE_BYTES@ + byte@] == 0u8)]
pub(super) fn initialized_byte<B: ResourceBacking>(backing: Snapshot<B>, run: Run, page: usize, byte: usize) {}

// Rebuild the physical binding after a metadata-only operation. The operation
// may change metadata bytes, but cannot change their extent or the payload.
#[check(ghost)]
#[requires(physical_bound(*before_backing, *before) && physical_ready(*before))]
#[requires(backing_key(*after_backing) == backing_key(*before_backing))]
#[requires(backing_pages(*after_backing) == backing_pages(*before_backing))]
#[requires(backing_payload(*after_backing) == backing_payload(*before_backing))]
#[requires(page_count(*after) == page_count(*before) && clean_pages(*after) == clean_pages(*before))]
#[requires(physical_byte_key(*after) == physical_byte_key(*before))]
#[requires(physical_bytes(*after).len() == physical_bytes(*before).len())]
#[ensures(physical_bound(*after_backing, *after) && physical_ready(*after))]
pub(super) fn metadata_frame<B: ResourceBacking>(before_backing: Snapshot<B>, after_backing: Snapshot<B>,
    before: Snapshot<PhysicalState>, after: Snapshot<PhysicalState>) {}

// Forgetting cleanliness only weakens a bound; the forget operation itself
// needs no payload owner or ownership premise.
#[check(ghost)]
#[requires(physical_bound(*backing, *before))]
#[requires(physical_ready(*after))]
#[requires(page_count(*after) == page_count(*before))]
#[requires(physical_byte_key(*after) == physical_byte_key(*before))]
#[requires(forall<p: usize> p < page_count(*before) && clean_pages(*after)[p@] ==>
    clean_pages(*before)[p@])]
#[ensures(physical_bound(*backing, *after))]
pub(super) fn forget_bound<B: ResourceBacking>(backing: Snapshot<B>,
    before: Snapshot<PhysicalState>, after: Snapshot<PhysicalState>) {}

impl<'p> PhysicalState<'p> {
    #[check(ghost)]
    #[ensures(result.val_unsized()@ == physical_bytes(*self))]
    #[ensures(control_words(*result) == physical_words(*self))]
    #[ensures(result.ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 == physical_key(*self))]
    pub(super) fn control(&self) -> &Perm<*const [u8]> { &*self.control }

    #[check(ghost)]
    #[ensures(result.val_unsized()@ == physical_bytes(*self))]
    #[ensures((^result).val_unsized()@ == physical_bytes(^self))]
    #[ensures(control_words(*result) == physical_words(*self))]
    #[ensures(control_words(^result) == physical_words(^self))]
    #[ensures(result.ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 == physical_key(*self))]
    #[ensures((^result).ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 == physical_key(^self))]
    #[ensures(page_count(^self) == page_count(*self))]
    #[ensures(clean_pages(^self) == clean_pages(*self))]
    #[ensures(zero_requests(^self) == zero_requests(*self))]
    #[ensures(end_control(^self) == end_control(*self))]
    #[ensures(*result.ward() == physical_byte_key(*self))]
    #[ensures(*(^result).ward() == physical_byte_key(^self))]
    pub(super) fn control_mut(&mut self) -> &mut Perm<*const [u8]> { &mut *self.control }

}

// Dropping an allocation into external ownership forfeits any continuing
// zero-content claim. This ghost transition precedes arbitrary payload writes.
#[check(ghost)]
#[requires(physical_ready(**state))]
#[requires(run.start@ + run.count@ <= page_count(**state)@)]
#[ensures(physical_ready(^*state))]
#[ensures(physical_words(^*state) == physical_words(**state))]
#[ensures(physical_key(^*state) == physical_key(**state))]
#[ensures(physical_byte_key(^*state) == physical_byte_key(**state))]
#[ensures(end_control(^*state) == end_control(**state))]
#[ensures(page_count(^*state) == page_count(**state))]
#[ensures(zero_requests(^*state) == zero_requests(**state))]
#[ensures(forall<p: usize> p < page_count(**state) ==> clean_pages(^*state)[p@] ==
    if run.start <= p && p@ < run.start@ + run.count@ { false } else { clean_pages(**state)[p@] })]
pub(super) fn handoff_payload(mut state: Ghost<&mut PhysicalState>, run: Run) {
    ghost! {
        let clean = snapshot!(Seq::create((**state).clean.len(), |p|
            if run.start@ <= p && p < run.start@ + run.count@ { false } else { (**state).clean[p] }));
        (**state).clean = clean.into_ghost().into_inner();
    };
}

#[check(ghost)]
#[requires(physical_ready(**state))]
#[requires(1usize <= run.start && 0usize < run.count)]
#[requires(run.start@ + run.count@ <= page_count(**state)@)]
pub(super) fn handed_out_payload_is_dirty(mut state: Ghost<&mut PhysicalState>, run: Run) {
    handoff_payload(ghost!(&mut **state), run);
    proof_assert!(!clean_pages(**state)[run.start@]);
    proof_assert!(!initialized_run(**state, run));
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
        && clean_pages(state).len() == page_count(state)@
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
#[ensures(zero_requests(^*state) == zero_requests(**state))]
#[ensures(!result ==> clean_pages(^*state) == clean_pages(**state))]
#[ensures(forall<p: usize> p < page_count(^*state) ==> clean_pages(^*state)[p@] ==
    if p < page_count(**state) { clean_pages(**state)[p@] } else { true })]
#[ensures(backing_end(^backing) == backing_end(*backing))]
#[ensures(forall<i> 0 <= i && i < backing_payload(*backing).len() ==>
    backing_payload(^backing)[i] == backing_payload(*backing)[i])]
#[ensures(forall<i> backing_payload(*backing).len() <= i && i < backing_payload(^backing).len() ==>
    backing_payload(^backing)[i] == 0u8)]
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
#[ensures(clean_pages(^*state) == clean_pages(**state))]
#[ensures(zero_requests(^*state) == zero_requests(**state))]
#[ensures(forall<i> 0 <= i && i < physical_words(**state).len() ==>
    physical_words(^*state)[i] == if HEADER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8 {
        0u64
    } else { physical_words(**state)[i] })]
pub(super) unsafe fn zero_metadata(
    pointer: *mut u8, value: u8, count: usize, state: Ghost<&mut PhysicalState>,
) {
    unsafe { ptr::write_bytes(pointer, value, count) }
}

// Physical TCB: the actual Backing::zero supplies zero content for this exact
// whole-page request. The log records the call, not a persistent promise about
// later app writes. The backing implementation remains a separate producer.
#[trusted]
#[check(terminates)]
#[erasure(<B as Backing>::zero)]
#[requires(physical_bound(*backing, **state) && physical_ready(**state))]
#[requires(PAGE_BYTES <= bytes.start && bytes.start <= bytes.end)]
#[requires(bytes.end@ <= page_count(**state)@ * PAGE_BYTES@)]
#[requires(bytes.start@ % PAGE_BYTES@ == 0 && bytes.end@ % PAGE_BYTES@ == 0)]
#[ensures(physical_bound(^backing, ^*state) && physical_ready(^*state))]
#[ensures(backing_key(^backing) == backing_key(*backing))]
#[ensures(physical_key(^*state) == physical_key(**state))]
#[ensures(physical_byte_key(^*state) == physical_byte_key(**state))]
#[ensures(end_control(^*state) == end_control(**state))]
#[ensures(physical_words(^*state) == physical_words(**state))]
#[ensures(page_count(^*state) == page_count(**state))]
#[ensures(zero_requests(^*state) == zero_requests(**state).push_back((bytes.start, bytes.end)))]
#[ensures(backing_end(^backing) == backing_end(*backing))]
#[ensures(forall<i> 0 <= i && i < backing_payload(*backing).len() ==>
    backing_payload(^backing)[i] == if bytes.start@ - PAGE_BYTES@ <= i && i < bytes.end@ - PAGE_BYTES@ {
        0u8
    } else { backing_payload(*backing)[i] })]
#[ensures(forall<p: usize> p < page_count(**state) ==> clean_pages(^*state)[p@] ==
    if bytes.start@ / PAGE_BYTES@ <= p@ && p@ < bytes.end@ / PAGE_BYTES@ { true }
    else { clean_pages(**state)[p@] })]
pub(super) unsafe fn zero_payload<B: Backing + provider::ResourceBacking>(
    backing: &mut B, bytes: Range<usize>, state: Ghost<&mut PhysicalState>,
) {
    unsafe { backing.zero(bytes) }
}
