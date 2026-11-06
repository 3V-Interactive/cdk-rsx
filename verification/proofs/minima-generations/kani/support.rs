// Supplied native page permissions and metadata seeds; no Rc/RefCell history theorem.
fn authority_fixture(owners: &[Owner], free_owners: u64, slots: &[Slot], free: u64) -> Authority {
    let mut owner_rows = RetainedVec::with_capacity_in(4, Nyxus);
    owner_rows.extend_from_slice(owners);
    let mut slot_rows = RetainedVec::with_capacity_in(4, Nyxus);
    slot_rows.extend_from_slice(slots);
    Authority { owners: owner_rows, free_owners, slots: slot_rows, free,
        linear: RetainedVec::new_in(Nyxus) }
}
fn root_fixture(owners: &[Owner], free_owners: u64, slots: &[Slot], free: u64) -> Root {
    Root { inner: Rc::new_in(RootInner { domain: 7, provider_live: Cell::new(true),
        authority: RefCell::new(authority_fixture(owners, free_owners, slots, free)) }, Nyxus) }
}
struct OwnerPermit { id: CollectionId }
impl OwnerPermit {
    fn retire(self, state: &mut Authority) { selected_retire_owner(state, self.id); }
}
fn allocated_owner(state: &mut Authority) -> OwnerPermit {
    OwnerPermit { id: selected_owner(state, 7).unwrap() }
}
fn owner_neighbor(state: &Authority) -> (u64, u64) {
    (state.owners[1].generation, state.owners[1].next_free)
}
fn slot_neighbor(state: &Authority) -> (u64, u64) {
    (state.slots[1].generation, state.slots[1].next_free)
}
struct LivePage<'a> { page: Page, bytes: &'a mut [u8] }
struct FreePage<'a> { physical: u64, generation: u64, bytes: &'a mut [u8] }
struct ReservedPage<'a> { physical: u64, generation: u64, bytes: &'a mut [u8] }
impl<'a> LivePage<'a> {
    fn release(self, state: &mut Authority) -> FreePage<'a> {
        let LivePage { page, bytes } = self;
        selected_release(state, page);
        FreePage { physical: page.physical, generation: page.generation, bytes }
    }
}
fn live_page<'a>(generation: u64, bytes: &'a mut [u8]) -> LivePage<'a> {
    LivePage { page: Page { physical: 1, generation }, bytes }
}
fn reserve_existing<'a>(state: &mut Authority, free: FreePage<'a>) -> ReservedPage<'a> {
    let FreePage { physical, generation, bytes } = free;
    let planned = selected_claim_prefix(state).unwrap();
    assert!(planned.0 && planned.1 == physical && generation.checked_add(1) == Some(planned.2));
    selected_reuse_metadata(state, planned.1, planned.2);
    ReservedPage { physical, generation: planned.2, bytes }
}
#[cfg(kani)]
fn supplied_physical_image() -> &'static mut [u8] {
    // Authenticated Kani generator supplies a fresh real initialized object.
    // Its ordinal-page embedding in this Root is a supplied fixture premise.
    let image = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(image.len() == 3 * BLOCK_BYTES as usize);
    image
}
