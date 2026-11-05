use super::*;

#[kani::proof]
#[kani::unwind(18)]
fn negative_live_view_allows_early_provider_return() {
    let drops = Rc::new(Cell::new(0));
    let (arena, root) = supplied([0xa5; 16], drops.clone());
    let view = arena.hylix_memory();
    let result = arena.into_memory();
    assert!(root.inner.provider_live.get() && drops.get() == 0);
    kani::cover!(view.shared.linear_leased.get(), "a genuine live virtual lease reaches early-return control");
    assert!(result.is_ok(), "NEGATIVE_CONTROL_STABLE_EARLY_RETURN");
    drop(result);
    drop(view);
}

#[kani::proof]
#[kani::unwind(18)]
fn negative_actual_second_virtual_lease_is_rejected() {
    let drops = Rc::new(Cell::new(0));
    let (arena, root) = supplied([0xa5; 16], drops.clone());
    let first = arena.hylix_memory();
    assert!(root.inner.provider_live.get() && drops.get() == 0);
    assert!(arena.shared.linear_leased.get());
    kani::cover!(Rc::ptr_eq(&arena.shared, &first.shared), "the actual first virtual lease reaches duplicate admission");
    // The sole failing property must be the actual SDK admission assertion,
    // pinned by selected source, function, description and staged location.
    let _second = arena.hylix_memory();
}
