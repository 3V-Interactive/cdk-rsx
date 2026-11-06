#[kani::proof]
#[kani::unwind(3)]
fn actual_overflow_free_chain_and_neighbor_contexts() {
    let a: usize = kani::any();
    let b: usize = kani::any();
    let c: usize = kani::any();
    let mut registry = MethodRegistry::default();
    let inline = registry.insert(context(ContextKind::Update, a));
    let first = registry.insert(context(ContextKind::Query, b));
    let second = registry.insert(context(ContextKind::Update, c));
    assert!(inline.slot == 0 && first.slot == 1 && second.slot == 2 && registry.live == 3
        && registry.overflow.len() == 2 && registry.free_head == 3, "constructor history reaches inline and two overflow contexts");
    assert!(matches(registry.get(inline), ContextKind::Update, a) && matches(registry.get(first), ContextKind::Query, b)
        && matches(registry.get(second), ContextKind::Update, c), "all real contexts survive overflow Vec growth");
    registry.get_mut(first).unwrap().handles = c;
    assert!(matches(registry.get(inline), ContextKind::Update, a) && matches(registry.get(second), ContextKind::Update, c)
        && matches(registry.get(first), ContextKind::Query, c), "mutable overflow lookup preserves both neighbors");
    let removed = registry.remove(first).unwrap();
    assert!(matches(Some(&removed), ContextKind::Query, c) && registry.live == 2 && registry.free_head == 1
        && registry.overflow[0].next_free == 3 && registry.overflow[0].generation.unwrap().get() == 2,
        "overflow removal links exact freed slot to previous frontier");
    let before = state(&registry);
    assert!(registry.remove(first).is_none() && registry.get(first).is_none() && registry.get_mut(first).is_none(),
        "removed overflow identity refuses every lookup");
    assert!(state(&registry) == before, "stale overflow removal preserves live free chain and neighbor values");
    let reused = registry.insert(context(ContextKind::Query, b));
    assert!(reused.slot == first.slot && reused.generation.get() == 2 && registry.overflow.len() == 2
        && registry.free_head == 3 && registry.live == 3, "overflow reuse pops exact free head and changes generation");
    assert!(matches(registry.get(reused), ContextKind::Query, b) && registry.get(first).is_none()
        && matches(registry.get(inline), ContextKind::Update, a) && matches(registry.get(second), ContextKind::Update, c),
        "reuse preserves all live neighbors and rejects old id");
    kani::cover!(reused.slot == first.slot && reused != first, "constructed overflow reuse reached");
}

#[kani::proof]
#[kani::unwind(3)]
fn actual_two_overflow_frees_form_exact_lifo_chain() {
    let a: usize = kani::any();
    let b: usize = kani::any();
    let mut registry = MethodRegistry::default();
    let inline = registry.insert(context(ContextKind::Update, a));
    let first = registry.insert(context(ContextKind::Query, b));
    let second = registry.insert(context(ContextKind::Update, a));
    registry.remove(first).unwrap();
    registry.remove(second).unwrap();
    assert!(registry.free_head == 2 && registry.overflow[1].next_free == 1 && registry.overflow[0].next_free == 3
        && registry.live == 1, "two frees build exact acyclic LIFO chain to frontier");
    let popped = registry.insert(context(ContextKind::Query, b));
    assert!(popped.slot == 2 && popped.generation.get() == 2 && registry.free_head == 1
        && matches(registry.get(inline), ContextKind::Update, a), "next insert pops the newest free slot preserving inline neighbor");
    kani::cover!(popped.slot == 2 && registry.free_head == 1, "constructed two-overflow LIFO free chain reached");
}

#[kani::proof]
#[kani::unwind(3)]
fn actual_inline_preference_with_live_overflow_neighbor() {
    let a: usize = kani::any();
    let b: usize = kani::any();
    let mut registry = MethodRegistry::default();
    let inline = registry.insert(context(ContextKind::Update, a));
    let neighbor = registry.insert(context(ContextKind::Query, b));
    registry.remove(inline).unwrap();
    let replacement = registry.insert(context(ContextKind::Update, b));
    assert!(replacement.slot == 0 && replacement.generation.get() == 2 && registry.overflow.len() == 1
        && registry.live == 2 && registry.free_head == 2, "empty nonretired inline is preferred without overflow growth");
    assert!(matches(registry.get(neighbor), ContextKind::Query, b) && registry.get(inline).is_none(),
        "inline replacement preserves live overflow neighbor and rejects stale inline");
    kani::cover!(replacement.slot == 0 && registry.get(neighbor).is_some(), "inline reuse with a live overflow context reached");
}
