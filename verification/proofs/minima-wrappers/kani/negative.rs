#[kani::proof]
#[kani::unwind(5)]
fn negative_hylix_pin_destroys_provider_early() {
    let drops = Cell::new(0);
    let (arena, root) = supplied(&drops);
    let linear = arena.hylix_memory();
    drop(arena);
    assert_eq!(drops.get(), 0, "negative keeps its real physical capability live");
    assert!(!root.inner.provider_live.get(), "NEGATIVE_CONTROL_MINIMA_WRAPPER_EARLY_RELEASE");
    drop(linear);
}
