use super::*;

#[kani::proof]
#[kani::unwind(18)]
fn actual_view_drop_reacquire_returns_same_owned_provider() {
    let original: [u8; 16] = kani::any();
    let query: u8 = kani::any();
    kani::assume(query < 16);
    let drops = Rc::new(Cell::new(0));
    let (arena, root) = supplied(original, drops.clone());
    let pointer = arena.shared.memory.borrow().bytes.as_ptr();
    let first = arena.hylix_memory();
    assert!(arena.shared.linear_leased.get());
    assert!(Rc::ptr_eq(&arena.shared, &first.shared));
    assert!(root.inner.provider_live.get() && drops.get() == 0);
    assert!(first.shared.memory.borrow().bytes.as_ptr() == pointer);
    drop(first);
    assert!(!arena.shared.linear_leased.get());
    assert!(root.inner.provider_live.get() && drops.get() == 0);
    let second = arena.hylix_memory();
    assert!(arena.shared.linear_leased.get());
    assert!(second.shared.memory.borrow().bytes[query as usize] == original[query as usize]);
    drop(second);
    let memory = match arena.into_memory() { Ok(memory) => memory, Err(_) => panic!("sole provider return") };
    assert!(!root.inner.provider_live.get() && drops.get() == 0);
    assert!(memory.bytes.as_ptr() == pointer && memory.bytes[query as usize] == original[query as usize]);
    kani::cover!(query == 0, "actual lease drop and reacquisition return the first owned byte");
    kani::cover!(query == 15, "actual lease drop and reacquisition frame the last owned byte");
    drop(memory);
    assert!(drops.get() == 1);
}

#[kani::proof]
#[kani::unwind(18)]
fn actual_live_view_refuses_return_and_pins_provider() {
    let original: [u8; 16] = kani::any();
    let query: u8 = kani::any();
    kani::assume(query < 16);
    let drops = Rc::new(Cell::new(0));
    let (arena, root) = supplied(original, drops.clone());
    let view = arena.hylix_memory();
    let result = arena.into_memory();
    assert!(matches!(result, Err(Error::InvalidInput("live shared stable provider"))));
    assert!(root.inner.provider_live.get() && drops.get() == 0);
    assert!(view.shared.linear_leased.get());
    assert!(view.shared.memory.borrow().bytes[query as usize] == original[query as usize]);
    kani::cover!(query == 8, "provider return refuses while the actual virtual view retains owned bytes");
    drop(result);
    drop(view);
    assert!(!root.inner.provider_live.get() && drops.get() == 1);
}

#[kani::proof]
#[kani::unwind(18)]
fn actual_arena_drop_leaves_view_as_sole_provider_owner() {
    let original: [u8; 16] = kani::any();
    let drops = Rc::new(Cell::new(0));
    let (arena, root) = supplied(original, drops.clone());
    let view = arena.hylix_memory();
    drop(arena);
    assert!(root.inner.provider_live.get() && drops.get() == 0);
    assert!(Rc::strong_count(&view.shared) == 1);
    assert!(view.shared.memory.borrow().bytes[7] == original[7]);
    kani::cover!(view.shared.linear_leased.get(), "the last Shared owner is a live Hylix view");
    drop(view);
    assert!(!root.inner.provider_live.get() && drops.get() == 1);
}
