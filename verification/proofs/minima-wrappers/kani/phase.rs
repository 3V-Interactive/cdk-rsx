// This is a borrowed live-Arena phase. Its owning fixture stays live beyond
// the operation; this theorem does not claim final Shared/provider teardown.
#[kani::proof]
#[kani::unwind(5)]
fn actual_live_provider_mutable_loan_and_natural_view_drop() {
    let drops = Box::leak(Box::new(Cell::new(0)));
    let (arena, root) = supplied(drops);
    let arena = Box::leak(Box::new(arena));
    let mut linear = arena.hylix_memory();
    let q = BLOCK_BYTES as usize + kani::any::<u16>() as usize;
    {
        let mut backend = arena.shared.memory.borrow_mut();
        let pointer = backend.bytes.as_ptr();
        let old = backend.bytes[q];
        let bytes = (kani::any::<u32>() % (BLOCK_BYTES as u32 + 1)) as u64;
        assert!(linear.grow_to(bytes).is_ok(), "actual no-growth wrapper permits a live mutable backend loan");
        assert_eq!(backend.bytes.as_ptr(), pointer, "actual no-growth wrapper frames backing allocation");
        assert_eq!(backend.bytes[q], old, "actual no-growth wrapper frames arbitrary owned page byte");
        backend.bytes[q] = old;
        kani::cover!(old != 0 && bytes != 0, "actual nonzero request preserves dirty physical byte while backend is lent");
    }
    assert_eq!(root.inner.authority.borrow_mut().linear.len(), 1, "actual metadata mutable guard returns after no-growth");
    assert!(arena.shared.linear_leased.get(), "actual live view owns the linear lease");
    drop(linear);
    assert!(!arena.shared.linear_leased.get(), "natural actual view Drop releases linear lease");
    assert!(root.inner.provider_live.get(), "natural view Drop preserves still-owned provider lease");
    assert_eq!(drops.get(), 0, "natural view Drop does not destroy the sole backend");
    let second = arena.hylix_memory();
    assert_eq!(second.len(), BLOCK_BYTES, "new actual view observes the same retained mapping");
    drop(second);
    assert!(!arena.shared.linear_leased.get(), "second natural view Drop releases its own lease");
    assert_eq!(arena.shared.memory.borrow_mut().len(), 2 * BLOCK_BYTES, "backend loan rejoins its unique live owner");
    kani::cover!(!arena.shared.linear_leased.get() && root.inner.provider_live.get(), "view lifecycle closes while provider owner stays live");
}

#[kani::proof]
#[kani::unwind(5)]
fn negative_live_view_drop_releases_provider() {
    let drops = Box::leak(Box::new(Cell::new(0)));
    let (arena, root) = supplied(drops);
    let arena = Box::leak(Box::new(arena));
    let linear = arena.hylix_memory();
    drop(linear);
    assert_eq!(drops.get(), 0, "negative keeps genuine owning backend alive");
    assert!(!root.inner.provider_live.get(), "NEGATIVE_CONTROL_MINIMA_VIEW_DROP_RELEASES_PROVIDER");
}
