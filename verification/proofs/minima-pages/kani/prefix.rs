#[kani::proof]
// The supplied world has3 slots and at most1 directory entry. Every executed
// loop is bounded by3; all ordinary unwinding assertions remain enabled.
#[kani::unwind(5)]
fn actual_retained_world_raw_block_transfer() {
    let world = retained_world();
    let root = world.arena.root();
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
    assert!(world.second.blocks[0].physical == 2
        && root.inner.authority.borrow().linear[0].physical == 3,
        "raw transfer preserves the separate directory and linear authorities");
    assert!(bytes(&world.arena, BLOCK_BYTES as usize + 31) == payload
        && bytes(&world.arena, 2 * BLOCK_BYTES as usize + 31) == neighbor
        && bytes(&world.arena, 3 * BLOCK_BYTES as usize + 31) == linear,
        "raw transfer preserves all supplied arbitrary page observations");
    assert!(world.arena.shared.memory.borrow().writes.len() == 0
        && world.arena.shared.memory.borrow().image.bytes.as_ptr() == origin
        && root.inner.provider_live.get(),
        "addressable World retains the same live sole byte owner without publication");
    kani::cover!(payload != 0 && neighbor != 0 && linear != 0,
        "dirty real resources remain owned after actual Block destruction");
}
