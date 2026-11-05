#[kani::proof] #[kani::unwind(80)]
fn negative_final_slab_keeps_partial_membership() {
    let mut storage = BoundarySpan { header: plain(0), payload: MaybeUninit::uninit() };
    let base = core::ptr::addr_of_mut!(storage).cast::<u8>();
    let slab = core::ptr::addr_of_mut!(storage.header);
    let previous = plain(0);
    let next = plain(0);
    let mut heap = BoundaryHeap::<3, 2> {
        partial: [[ptr::null_mut(); CLASSES]; 3], pages: [[ptr::null_mut(); ORDERS]; 2],
        class: 0, qb: 0, qo: 0, previous_object: &previous, next_object: &next,
        calls: 0, call: None,
    };
    heap.partial[0][0] = slab;
    let was_full = unsafe { heap.proof_release_prefix(slab, 0) };
    assert!(unsafe { (*slab).live == 0 });
    unsafe { heap.proof_release_final_tail(&mut NoPages, slab, 0, was_full) };
    let call = heap.call.unwrap();
    assert!(call.ordinal == 1 && call.block == base && call.header.live == 0);
    kani::cover!(call.selected_head.is_null(), "final partial slab is absent before span-return dispatch");
    assert!(call.selected_head == slab, "NEGATIVE_CONTROL_SLAB_FINAL_STILL_PARTIAL");
}
