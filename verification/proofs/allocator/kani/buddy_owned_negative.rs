include!("buddy_owned_support.rs");

#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(10))]
pub fn negative_owned_split_loses_bin() {
    let mut owned = MaybeUninit::<OwnedPage>::uninit();
    let resource = seed(&mut owned);
    let page = (&raw mut *resource).cast::<PageHeader>();
    let mut heap = HintedHeap::empty();
    heap.pages[0][7] = page;
    let mut source = NoProvider { allocations: 0, releases: 0 };
    let result = unsafe { heap.acquire_span(&mut source, 6, 0) };
    #[cfg(kani)] kani::cover!(result.is_some(), "independent owned-page split reaches the bin observation");
    assert!(heap.pages[0][6].is_null(), "NEGATIVE_CONTROL_OWNED_BUDDY_LOST_FREE_BIN");
}
