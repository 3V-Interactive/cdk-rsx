fn negative_link<const B: usize, const P: usize>() {
    let mut heap = AllocatorHeap::<B,P>::empty();
    let mut node = spec::page([0; 8]);
    let mut head = spec::page([0; 8]);
    node.band = 0;
    head.previous = ptr::null_mut();
    heap.pages[0][0] = &mut head;
    unsafe { heap.link_page(&mut node, 0) };
    assert!(heap.pages[0][0] == &mut node && node.next == &mut head);
    assert!(head.previous == &mut node);
    assert!(head.previous.is_null(), "NEGATIVE_CONTROL_BIN_PREDECESSOR");
}
