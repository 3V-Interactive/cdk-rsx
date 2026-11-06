#[kani::proof]
// The supplied world has3 slots and at most1 directory entry. Every executed
// loop is bounded by3; all ordinary unwinding assertions remain enabled.
#[kani::unwind(5)]
fn actual_retained_world_raw_block_transfer_and_directory_retirement() {
    let world = retained_world();
    let root = world.arena.root();
    let old = world.first.as_ref().unwrap().identity();
    let origin = world.arena.shared.memory.borrow().image.bytes.as_ptr();
    let payload = bytes(&world.arena, BLOCK_BYTES as usize + 31);
    let neighbor = bytes(&world.arena, 2 * BLOCK_BYTES as usize + 31);
    let linear = bytes(&world.arena, 3 * BLOCK_BYTES as usize + 31);
    let block = world.block.take().unwrap();
    let first = world.first.as_ref().unwrap();
    let page = block.into_page(&first.authority.root, first.identity()).unwrap();
    world.first.as_mut().unwrap().blocks.push(page);
    let first = world.first.as_ref().unwrap();
    assert!(first.blocks.len() == 1 && first.blocks[0].physical == 1 && first.blocks[0].generation == 7,
        "disarmed raw Block moves its exact page into one actual directory");
    assert!(slot(&root, 0) == (7, LIVE) && root.inner.authority.borrow().free == 0,
        "consumed Block destruction cannot release its transferred page");
    world.first.as_mut().unwrap().truncate_nodes(&mut world.arena, 0).unwrap();
    assert!(world.first.as_ref().unwrap().blocks.len() == 0 && slot(&root, 0) == (7, 0) && root.inner.authority.borrow().free == 1,
        "actual truncation releases exactly the directory page once");
    drop(world.first.take());
    assert!(root.validate(old).is_err() && root.validate(world.second.identity()).is_ok(),
        "owner retirement rejects its old identity while preserving the second owner");
    assert!(slot(&root, 1) == (13, LIVE) && slot(&root, 2) == (19, LIVE),
        "collection retirement preserves the live neighbor and Hylix physical slots");
    assert!(world.second.blocks.len() == 1 && world.second.blocks[0].physical == 2
        && root.inner.authority.borrow().linear[0].physical == 3,
        "the unrelated actual directories retain their disjoint pages");
    assert!(bytes(&world.arena, BLOCK_BYTES as usize + 31) == payload
        && bytes(&world.arena, 2 * BLOCK_BYTES as usize + 31) == neighbor
        && bytes(&world.arena, 3 * BLOCK_BYTES as usize + 31) == linear,
        "metadata transfer and retirement preserve the supplied real byte owner");
    assert!(world.arena.shared.memory.borrow().writes.len() == 0, "retirement emits no physical byte mutation");
    kani::cover!(payload != 0 && neighbor != 0 && linear != 0, "dirty real page resources survive ownership transitions");
    let mut read = [0];
    world.second.read_at(&world.arena, 31, &mut read).unwrap();
    assert!(read[0] == neighbor, "the actual surviving collection remains usable after retirement");
    let view = world.arena.hylix_memory();
    view.read(31, &mut read).unwrap();
    assert!(read[0] == linear, "the actual Hylix mapping remains usable through the same sole provider");
    drop(view);
    assert!(root.inner.provider_live.get() && !world.arena.shared.linear_leased.get()
        && world.arena.shared.memory.borrow().image.bytes.as_ptr() == origin,
        "the addressable ultimate owner retains the same live byte authority after both views end");
}
