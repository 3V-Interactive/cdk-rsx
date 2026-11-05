//! Independent tiny operation check of the explicit copy TCB, not a page theorem.
#[cfg(not(copy_negative))]
#[kani::proof]
#[kani::unwind(16)]
fn copy_window() {
    let source: [u8;8] = kani::any();
    let original_source = source;
    let initial: [u8;12] = kani::any();
    let mut destination = initial;
    let count: u8 = kani::any();
    let query: u8 = kani::any();
    kani::assume(count <= 8 && query < 12);
    unsafe { core::ptr::copy_nonoverlapping(source.as_ptr(),destination.as_mut_ptr(),count as usize); }
    assert!(destination[query as usize] == if query < count { source[query as usize] } else { initial[query as usize] });
    assert!(source == original_source);
    kani::cover!(count == 0,"empty copy preserves dirty destination");
    kani::cover!(count == 8 && query == 7,"last copied byte of the source window");
    kani::cover!(count == 4 && query == 10,"dirty destination tail remains unchanged");
}
#[cfg(copy_negative)]
#[kani::proof]
#[kani::unwind(16)]
fn wrong_prefix() {
    let source: [u8;8] = kani::any();
    let mut destination: [u8;12] = kani::any();
    unsafe { core::ptr::copy_nonoverlapping(source.as_ptr(),destination.as_mut_ptr(),8); }
    kani::cover!(destination[7] == source[7],"real nonempty copy reaches the false prefix observation");
    assert!(destination[7] != source[7],"NEGATIVE_CONTROL_RESIZE_COPY_PREFIX");
}
