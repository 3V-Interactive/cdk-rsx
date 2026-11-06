// Receiver/resource projection: Root identity is an address of the one supplied
// Authority. These tokens own real, disjoint slice resources, never ownership
// booleans. Rc/RefCell refinement and automatic SDK Drop dispatch remain open.
struct RawResource<'a> {
    root: *const Authority,
    owner: CollectionId,
    page: Page,
    bytes: &'a mut [u8],
}
struct DirectoryResource<'a> {
    root: *const Authority,
    owner: CollectionId,
    blocks: PageDirectory,
    bytes: Option<&'a mut [u8]>,
}
struct FreeResource<'a> { page: Page, bytes: &'a mut [u8] }
struct ReservedResource<'a> { page: Page, bytes: &'a mut [u8] }
impl<'a> DirectoryResource<'a> {
    fn adopt(&mut self, raw: RawResource<'a>, authority: &mut Authority) {
        let RawResource { root, owner, mut page, bytes } = raw;
        let admitted = selected_into_page(&mut page, root, owner, self.root, self.owner).unwrap();
        selected_block_drop(authority, page);
        self.blocks.push(admitted);
        self.bytes = Some(bytes);
    }
    fn truncate(&mut self, authority: &mut Authority) -> FreeResource<'a> {
        let page = self.blocks[0];
        selected_truncate(&mut self.blocks, authority, 0).unwrap();
        FreeResource { page, bytes: self.bytes.take().unwrap() }
    }
    fn retire(self, authority: &mut Authority) {
        selected_collection_drop(&mut { self.blocks }, authority, self.owner);
    }
    fn retire_owned(self, authority: &mut Authority) -> FreeResource<'a> {
        let DirectoryResource { owner, mut blocks, mut bytes, .. } = self;
        let page = blocks[0];
        selected_collection_drop(&mut blocks, authority, owner);
        FreeResource { page, bytes: bytes.take().unwrap() }
    }
}
impl<'a> FreeResource<'a> {
    fn reserve(self, authority: &mut Authority) -> ReservedResource<'a> {
        let FreeResource { page, bytes } = self;
        let planned = selected_claim_prefix(authority).unwrap();
        assert!(planned.0 && planned.1 == page.physical
            && page.generation.checked_add(1) == Some(planned.2),
            "the consumed free capability matches the exact selected reservation");
        selected_reuse_metadata(authority, planned.1, planned.2);
        ReservedResource { page: Page { physical: planned.1, generation: planned.2 }, bytes }
    }
}
fn supplied_image() -> &'static mut [u8] {
    let bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(bytes.len() == 4 * BLOCK_BYTES as usize);
    bytes
}
fn authority() -> Authority {
    let mut owners = RetainedVec::with_capacity_in(4, Nyxus);
    owners.push(Owner { generation: 5, next_free: LIVE });
    owners.push(Owner { generation: 17, next_free: LIVE });
    let mut slots = RetainedVec::with_capacity_in(4, Nyxus);
    for generation in [7, 13, 19] { slots.push(Slot { generation, next_free: LIVE }); }
    let mut linear = RetainedVec::with_capacity_in(4, Nyxus);
    linear.push(Page { physical: 3, generation: 19 });
    Authority { owners, free_owners: 0, slots, free: 0, linear }
}
fn owner(index: u64, generation: u64) -> CollectionId {
    CollectionId { domain: 7, owner: index, generation }
}
