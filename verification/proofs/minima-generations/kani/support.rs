// Owner tokens are actual empty move-only Collection values. Physical release
// consumes an actual Block paired with a supplied whole-page mutable permission.
fn root_fixture(owners: &[Owner], free_owners: u64, slots: &[Slot], free: u64) -> Root {
    let mut owner_rows = RetainedVec::with_capacity_in(4, Nyxus);
    owner_rows.extend_from_slice(owners);
    let mut slot_rows = RetainedVec::with_capacity_in(4, Nyxus);
    slot_rows.extend_from_slice(slots);
    Root { inner: Rc::new_in(RootInner { domain: 7, provider_live: Cell::new(true),
        authority: RefCell::new(Authority { owners: owner_rows, free_owners,
            slots: slot_rows, free, linear: RetainedVec::new_in(Nyxus) }) }, Nyxus) }
}
fn empty_owner(root: &Root) -> Collection {
    let id = root.owner().unwrap();
    Collection { authority: BlockAuthority { root: root.clone(), owner: id }, blocks: PageDirectory::new() }
}
fn owner_neighbor(root: &Root) -> (u64, u64) {
    let state = root.inner.authority.borrow();
    (state.owners[1].generation, state.owners[1].next_free)
}
fn slot_neighbor(root: &Root) -> (u64, u64) {
    let state = root.inner.authority.borrow();
    (state.slots[1].generation, state.slots[1].next_free)
}

struct LivePage<'a> { block: Block, bytes: &'a mut [u8] }
struct FreePage<'a> { physical: u64, generation: u64, bytes: &'a mut [u8] }
struct ReservedPage<'a> { physical: u64, generation: u64, bytes: &'a mut [u8] }
impl<'a> LivePage<'a> {
    fn release(self) -> FreePage<'a> {
        let LivePage { block, bytes } = self;
        let physical = block.page.physical;
        let generation = block.page.generation;
        drop(block);
        FreePage { physical, generation, bytes }
    }
}
fn live_page<'a>(root: &Root, generation: u64, bytes: &'a mut [u8]) -> LivePage<'a> {
    LivePage { block: Block { authority: BlockAuthority { root: root.clone(),
        owner: CollectionId { domain: 7, owner: 0, generation: 1 } },
        page: Page { physical: 1, generation } }, bytes }
}
fn reserve_existing<'a>(root: &Root, free: FreePage<'a>) -> ReservedPage<'a> {
    let FreePage { physical, generation: _, bytes } = free;
    let mut state = root.inner.authority.borrow_mut();
    let planned = selected_claim_prefix(&state).unwrap();
    assert!(planned.0 && planned.1 == physical);
    selected_reuse_metadata(&mut state, planned.1, planned.2);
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
