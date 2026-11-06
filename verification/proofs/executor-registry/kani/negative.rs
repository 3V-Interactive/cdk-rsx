#[kani::proof]
#[kani::unwind(3)]
fn negative_removed_identity_still_resolves() {
    let mut registry = MethodRegistry::default();
    let id = registry.insert(MethodContext::new_update());
    assert!(registry.get(id).is_some(), "negative stale control starts from a live constructor identity");
    registry.remove(id).unwrap();
    kani::cover!(registry.is_empty(), "negative stale control removal reached");
    assert!(registry.get(id).is_some(), "NEGATIVE_CONTROL_EXECUTOR_STALE_ID");
}

#[kani::proof]
#[kani::unwind(3)]
fn negative_context_removed_twice() {
    let mut registry = MethodRegistry::default();
    let id = registry.insert(MethodContext::new_query());
    assert!(registry.remove(id).is_some(), "negative double removal first return is reachable");
    kani::cover!(registry.is_empty(), "negative double removal drained state reached");
    assert!(registry.remove(id).is_some(), "NEGATIVE_CONTROL_EXECUTOR_DOUBLE_REMOVE");
}

#[kani::proof]
#[kani::unwind(3)]
fn negative_removal_preserves_live_count() {
    let mut registry = MethodRegistry::default();
    let id = registry.insert(MethodContext::new_update());
    assert!(registry.live == 1, "negative live count starts from one actual live context");
    registry.remove(id).unwrap();
    kani::cover!(registry.is_empty(), "negative live count removal reached");
    assert!(registry.live == 1, "NEGATIVE_CONTROL_EXECUTOR_LIVE_COUNT");
}

#[kani::proof]
#[kani::unwind(3)]
fn negative_overflow_removal_preserves_frontier_head() {
    let mut registry = MethodRegistry::default();
    let _inline = registry.insert(MethodContext::new_update());
    let id = registry.insert(MethodContext::new_query());
    assert!(registry.free_head == 2, "negative free chain starts at actual next fresh frontier");
    registry.remove(id).unwrap();
    kani::cover!(registry.free_head == 1, "negative free chain exact freed overflow head reached");
    assert!(registry.free_head == 2, "NEGATIVE_CONTROL_EXECUTOR_FREE_HEAD");
}

#[kani::proof]
#[kani::unwind(3)]
fn negative_exhausted_generation_wraps_into_same_slot() {
    let generation = NonZeroU32::new(u32::MAX).unwrap();
    let mut registry = high_generation_seed(generation, 0, 0);
    let old = MethodId { slot: 1, generation };
    assert!(registry.remove(old).is_some(), "negative exhaustion starts from supplied valid maximum generation");
    let replacement = registry.insert(MethodContext::new_update());
    kani::cover!(registry.overflow[0].generation.is_none(), "negative generation retirement reached");
    assert!(replacement.slot == old.slot, "NEGATIVE_CONTROL_EXECUTOR_GENERATION_ALIAS");
}
