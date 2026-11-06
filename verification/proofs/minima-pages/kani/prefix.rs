#[kani::proof]
#[kani::unwind(40)]
fn actual_raw_block_transfer_and_directory_retirement() {
    let (mut arena, mut first, second, block) = populated();
    let root = arena.root();
    let old = first.identity();
    let payload = bytes(&arena, BLOCK_BYTES as usize + 31);
    let neighbor = bytes(&arena, 2 * BLOCK_BYTES as usize + 31);
    let linear = bytes(&arena, 3 * BLOCK_BYTES as usize + 31);
    let page = block.into_page(&first.authority.root, first.identity()).unwrap();
    first.blocks.push(page);
    assert!(first.blocks.len() == 1 && first.blocks[0].physical == 1 && first.blocks[0].generation == 7,
        "disarmed raw Block moves its exact page into one actual directory");
    assert!(slot(&root, 0) == (7, LIVE) && root.inner.authority.borrow().free == 0,
        "consumed Block destruction cannot release its transferred page");
    first.truncate_nodes(&mut arena, 0).unwrap();
    assert!(first.blocks.len() == 0 && slot(&root, 0) == (7, 0) && root.inner.authority.borrow().free == 1,
        "actual truncation releases exactly the directory page once");
    drop(first);
    assert!(root.validate(old).is_err() && root.validate(second.identity()).is_ok(),
        "owner retirement rejects its old identity while preserving the second owner");
    assert!(slot(&root, 1) == (13, LIVE) && slot(&root, 2) == (19, LIVE),
        "collection retirement preserves the live neighbor and Hylix physical slots");
    assert!(second.blocks.len() == 1 && second.blocks[0].physical == 2
        && root.inner.authority.borrow().linear[0].physical == 3,
        "the unrelated actual directories retain their disjoint pages");
    assert!(bytes(&arena, BLOCK_BYTES as usize + 31) == payload
        && bytes(&arena, 2 * BLOCK_BYTES as usize + 31) == neighbor
        && bytes(&arena, 3 * BLOCK_BYTES as usize + 31) == linear,
        "metadata transfer and retirement preserve the supplied real byte owner");
    assert!(arena.shared.memory.borrow().writes.len() == 0, "retirement emits no physical byte mutation");
    kani::cover!(payload != 0 && neighbor != 0 && linear != 0, "dirty real page resources survive ownership transitions");
    drop(second);
    let memory = arena.into_memory().unwrap();
    assert!(!root.inner.provider_live.get(), "consuming the actual provider releases its live lease");
    assert!(memory.image.bytes[3 * BLOCK_BYTES as usize + 31] == linear,
        "final provider consumption rejoins the original image and live linear value");
}
