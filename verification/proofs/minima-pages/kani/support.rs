fn supplied_image() -> &'static mut [u8] {
    // Authenticated Kani input generator supplies one fresh real initialized
    // object. This is a satisfiable structural resource premise, not an
    // algorithm assumption or a claim of constructed IC-world authority.
    let bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(bytes.len() == 4 * BLOCK_BYTES as usize);
    bytes
}
type TestArena = Arena<Domain<'static>>;
fn populated() -> (TestArena, Collection, Collection, Block) {
    let bytes = supplied_image();
    bytes[..8].copy_from_slice(&FORMAT);
    bytes[8..16].copy_from_slice(&7u64.to_le_bytes());
    let mut owners = RetainedVec::with_capacity_in(4, Nyxus);
    owners.push(Owner { generation: 5, next_free: LIVE });
    owners.push(Owner { generation: 17, next_free: LIVE });
    let mut slots = RetainedVec::with_capacity_in(4, Nyxus);
    for generation in [7, 13, 19] { slots.push(Slot { generation, next_free: LIVE }); }
    let mut linear = RetainedVec::with_capacity_in(4, Nyxus);
    linear.push(Page { physical: 3, generation: 19 });
    let root = Root { inner: Rc::new_in(RootInner { domain: 7, provider_live: Cell::new(true),
        authority: RefCell::new(Authority { owners, free_owners: 0, slots, free: 0, linear }) }, Nyxus) };
    let first = Collection { authority: BlockAuthority { root: root.clone(),
        owner: CollectionId { domain: 7, owner: 0, generation: 5 } }, blocks: PageDirectory::new() };
    let mut beside = PageDirectory::new();
    beside.push(Page { physical: 2, generation: 13 });
    let second = Collection { authority: BlockAuthority { root: root.clone(),
        owner: CollectionId { domain: 7, owner: 1, generation: 17 } }, blocks: beside };
    let block = Block { authority: BlockAuthority { root: root.clone(), owner: first.identity() },
        page: Page { physical: 1, generation: 7 } };
    let shared = Shared { memory: RefCell::new(Domain { image: writer::Image { bytes },
        reads: Cell::new(0), writes: Vec::new() }), root: root.clone(), linear_leased: Cell::new(false),
        _lease: ProviderLease(root) };
    (Arena { shared: Rc::new(shared) }, first, second, block)
}
fn slot(root: &Root, index: usize) -> (u64, u64) {
    let authority = root.inner.authority.borrow();
    (authority.slots[index].generation, authority.slots[index].next_free)
}
fn bytes(arena: &TestArena, at: usize) -> u8 { arena.shared.memory.borrow().image.bytes[at] }
struct World {
    arena: TestArena,
    first: Option<Collection>,
    second: Collection,
    block: Option<Block>,
}
fn retained_world() -> &'static mut World {
    let (arena, first, second, block) = populated();
    // This ultimate owner stays addressable. Only its final teardown is outside
    // the running-memory prefix; consumed Block/Collection Drop still execute.
    Box::leak(Box::new(World { arena, first: Some(first), second, block: Some(block) }))
}
