// Independent actual read-only Block/Root component. This is not the projected
// mutation history and does not import its theorem or close its receiver seam.
struct BorrowWorld {
    root: Root,
    block: Block,
    bytes: &'static mut [u8],
}
fn supplied_borrow_image() -> &'static mut [u8] {
    let bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(bytes.len() == 4 * BLOCK_BYTES as usize);
    bytes
}
#[kani::proof]
#[kani::unwind(5)]
fn actual_raw_block_borrow_validates_live_or_retired_owner() {
    let live:bool = kani::any();
    let mut owners = RetainedVec::with_capacity_in(4,Nyxus);
    owners.push(Owner {generation:5,next_free:if live {LIVE} else {0}});
    owners.push(Owner {generation:17,next_free:LIVE});
    let mut slots = RetainedVec::with_capacity_in(4,Nyxus);
    for generation in [7,13,19] {slots.push(Slot {generation,next_free:LIVE});}
    let mut linear = RetainedVec::with_capacity_in(4,Nyxus);
    linear.push(Page {physical:3,generation:19});
    let root = Root {inner:Rc::new_in(RootInner {domain:7,provider_live:Cell::new(true),
        authority:RefCell::new(Authority {owners,free_owners:if live {0} else {1},slots,free:0,linear})},Nyxus)};
    let block = Block {authority:BlockAuthority {root:root.clone(),
        owner:CollectionId {domain:7,owner:0,generation:5}},page:Page {physical:1,generation:7}};
    let world = Box::leak(Box::new(BorrowWorld {root,block,bytes:supplied_borrow_image()}));
    let origin=world.bytes.as_ptr();let q=kani::any::<u16>() as usize;
    let payload=world.bytes[BLOCK_BYTES as usize+q];
    let borrowed=world.block.borrow();
    assert!(borrowed.offset()==BLOCK_BYTES && borrowed.generation()==7,
        "actual Block borrow preserves its exact private page geometry and generation");
    assert!(world.root.validate_block(borrowed).is_ok()==live,
        "actual Root validation accepts the live owner and refuses the retired owner while Block still owns bytes");
    assert!(world.bytes.as_ptr()==origin && world.bytes[BLOCK_BYTES as usize+q]==payload
        && world.block.page.physical==1 && world.root.inner.provider_live.get(),
        "actual read-only capability remains addressable with the same genuine byte owner");
    kani::cover!(live && payload!=0,"live actual Block reads a genuinely dirty owned resource");
    kani::cover!(!live && payload!=0,"actual Block still owns dirty bytes after its separate owner was retired");
}
