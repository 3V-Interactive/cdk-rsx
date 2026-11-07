#[kani::proof]
#[kani::unwind(5)]
fn actual_no_growth_wrapper_rejoins_backend_after_live_mutable_loan() {
    let drops = Cell::new(0);
    let (arena, root) = supplied(&drops);
    let mut linear = arena.hylix_memory();
    let origin;
    let q = BLOCK_BYTES as usize + kani::any::<u16>() as usize;
    let old;
    {
        let mut backend = arena.shared.memory.borrow_mut();
        origin = backend.bytes.as_ptr();
        old = backend.bytes[q];
        // A second physical-provider loan would panic. The real public wrapper
        // must borrow only Root metadata and release that mutable guard again.
        let len = (kani::any::<u32>() % (BLOCK_BYTES as u32 + 1)) as u64;
        assert!(linear.grow_to(len).is_ok(), "no-growth wrapper succeeds with an existing physical loan");
        assert_eq!(backend.bytes.as_ptr(), origin, "no-growth wrapper keeps the physical allocation");
        assert_eq!(backend.bytes[q], old, "no-growth wrapper frames the owned payload");
        backend.bytes[q] = old;
    }
    assert_eq!(root.inner.authority.borrow_mut().linear.len(), 1, "metadata loan rejoins Root after wrapper return");
    assert_eq!(linear.len(), BLOCK_BYTES, "no-growth wrapper preserves the linear map");
    drop(linear);
    assert!(!arena.shared.linear_leased.get(), "natural Hylix wrapper Drop releases its view lease");
    let backend = arena.into_memory().unwrap();
    assert!(!root.inner.provider_live.get(), "into_memory naturally releases the sole provider lease");
    assert_eq!(backend.bytes.as_ptr(), origin, "returned sole backend owns the original allocation");
    assert_eq!(backend.bytes[q], old, "returned sole backend retains its payload");
    assert_eq!(drops.get(), 0, "returning backend does not destroy its capability");
    drop(backend);
    assert_eq!(drops.get(), 1, "owning backend destroys exactly once");
    kani::cover!(old != 0, "dirty supplied physical page survives actual mutable wrapper phase");
}

#[kani::proof]
#[kani::unwind(5)]
fn actual_last_shared_wrapper_drops_provider_exactly_once() {
    let drops = Cell::new(0);
    let (arena, root) = supplied(&drops);
    let linear = arena.hylix_memory();
    assert!(arena.into_memory().is_err(), "live Hylix wrapper refuses backend extraction");
    assert!(root.inner.provider_live.get(), "failed extraction leaves live wrapper provider leased");
    assert_eq!(drops.get(), 0, "failed extraction preserves the sole byte capability");
    drop(linear);
    assert!(!root.inner.provider_live.get(), "last natural wrapper Drop releases provider lease");
    assert_eq!(drops.get(), 1, "last natural wrapper Drop destroys sole backend once");
    assert_eq!(root.inner.authority.borrow_mut().linear.len(), 1, "retained mapping survives transient provider destruction");
    kani::cover!(!root.inner.provider_live.get() && drops.get() == 1, "actual shared provider lifetime closes naturally");
}
