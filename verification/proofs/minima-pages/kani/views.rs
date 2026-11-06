#[kani::proof]
#[kani::unwind(5)]
fn actual_owning_collection_and_linear_views_rejoin_same_provider() {
    let world = retained_world();
    let origin = world.arena.shared.memory.borrow().image.bytes.as_ptr();
    let neighbor = bytes(&world.arena, 2 * BLOCK_BYTES as usize + 31);
    let linear = bytes(&world.arena, 3 * BLOCK_BYTES as usize + 31);
    let mut out = [0];
    world.second.read_at(&world.arena, 31, &mut out).unwrap();
    assert!(out[0] == neighbor, "actual collection reads its owned physical page");
    let view = world.arena.hylix_memory();
    view.read(31, &mut out).unwrap();
    assert!(out[0] == linear, "actual linear view reads its disjoint physical page");
    assert!(view.read(u64::MAX, &mut out).is_err(), "full-width invalid linear address rejects");
    drop(view);
    assert!(!world.arena.shared.linear_leased.get(), "actual linear view destruction ends its lease");
    assert!(world.arena.shared.memory.borrow().image.bytes.as_ptr() == origin
        && world.arena.shared.memory.borrow().writes.len() == 0,
        "both actual read views rejoin the same sole byte owner without mutation");
    assert!(world.block.as_ref().unwrap().page.physical == 1
        && world.second.blocks[0].physical == 2
        && world.arena.shared.root.inner.authority.borrow().linear[0].physical == 3,
        "raw Block directory and linear resources retain a disjoint live partition");
    assert!(world.arena.shared.root.inner.provider_live.get(), "retained actual provider stays live and addressable");
    kani::cover!(neighbor != 0 && linear != 0, "dirty real resources remain readable through distinct owning views");
}
