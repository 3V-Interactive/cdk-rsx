use super::*;

#[kani::proof]
fn actual_two_slot_loans_drop_and_nonzero_reuse_preserve_the_neighbor() {
    let pool = Rc::new(Pool::new(512));
    let mut first = pool.acquire().unwrap();
    let second = pool.acquire().unwrap();
    let index = (kani::any::<u16>() & 511) as usize;
    let value = kani::any::<u8>();
    let original = first.pointer();
    assert!(second.pointer() == original.wrapping_add(512)
        && first.len() == 512 && second.len() == 512, "live slots have exact disjoint adjacent ranges");
    assert!(pool.free.get() == u128::MAX - 3 && pool.initialized.get() == 3, "exactly two slots reserved and initialized");
    first.bytes_mut()[index] = value;
    let neighbor = second.bytes();
    let neighbor_pointer = neighbor.as_ptr();
    drop(first);
    assert!(pool.free.get() == u128::MAX - 2, "drop frees only the returned slot");
    let mut reused = pool.acquire().unwrap();
    assert!(reused.pointer() == original, "reacquire selects the returned slot");
    assert!(reused.bytes()[index] == value, "initialized reuse preserves old value");
    reused.bytes_mut()[index] = value.wrapping_add(1);
    assert!(neighbor.as_ptr() == neighbor_pointer && neighbor[index] == 0, "live neighbor loan is framed through release reuse and mutation");
    kani::cover!(value != 0 && index == 511, "nonzero last byte reuse reached");
    drop(reused);
    assert!(pool.free.get() == u128::MAX - 2, "second drop frees only first slot");
    drop(second);
    assert!(pool.free.get() == u128::MAX && pool.initialized.get() == 3, "all issued slots return while initialized facts persist");
    drop(pool);
}
