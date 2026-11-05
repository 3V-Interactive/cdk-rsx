// Native checks use exactly the same fixture and actual SDK bodies, with finite
// query choices. They qualify this representation only, not Kani generally.
#[cfg(all(not(kani), not(buddy_owned_retirement)))]
pub fn native_main() {
    for cell in 0..=255u8 {
        NATIVE_CELL.store(cell, std::sync::atomic::Ordering::Relaxed);
        for last in [false, true] {
            NATIVE_LAST.store(last, std::sync::atomic::Ordering::Relaxed);
            owned_split_heap(); owned_split_hinted();
            owned_exhaust_heap(); owned_exhaust_hinted();
        }
    }
    println!("OWNED_BUDDY_NATIVE_PASS");
}

#[cfg(all(not(kani), buddy_owned_retirement))]
pub fn native_main() {
    let mut owned = MaybeUninit::<OwnedPage>::uninit();
    let resource = seed(&mut owned);
    let page = (&raw mut *resource).cast::<PageHeader>();
    let mut heap = HintedHeap::empty();
    heap.pages[0][7] = page;
    let mut source = NoProvider { allocations: 0, releases: 0 };
    let result = unsafe { heap.acquire_span(&mut source, 6, 0) }.unwrap();
    let selected = &mut resource.payload[32768 - 512..49152 - 512];
    assert!(result == selected.as_mut_ptr().cast::<u8>());
    let token = Span { bytes: selected };
    drop(owned);
    assert!(token.bytes.len() == 16384);
}
