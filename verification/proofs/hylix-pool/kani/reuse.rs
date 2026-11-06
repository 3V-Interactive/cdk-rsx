use super::*;

#[kani::proof]
fn actual_two_slot_loans_drop_and_nonzero_reuse_preserve_the_neighbor() {
    let pool = Rc::new(Pool::new(512));
    let weak = Rc::downgrade(&pool);
    let mut first = pool.acquire().unwrap();
    let second = pool.acquire().unwrap();
    let index = (kani::any::<u16>() & 511) as usize;
    let value = kani::any::<u8>();
    let original = first.pointer();
    assert!(second.pointer() == original.wrapping_add(512), "live slots are adjacent disjoint ranges");
    assert!(first.len() == 512 && second.len() == 512, "both live ranges have exact width");
    assert!(pool.free.get() == u128::MAX - 3, "exactly two slots reserved");
    assert!(pool.initialized.get() == 3, "exactly two slots initialized");
    first.bytes_mut()[index] = value;
    let neighbor = second.bytes();
    assert!(neighbor[index] == 0, "write frames the live neighboring slot");
    let neighbor_pointer = neighbor.as_ptr();
    drop(first);
    assert!(pool.free.get() == u128::MAX - 2, "drop frees only the returned slot");
    let mut reused = pool.acquire().unwrap();
    assert!(reused.pointer() == original, "reacquire selects the returned slot");
    assert!(reused.bytes()[index] == value, "initialized reuse preserves a nonzero old value");
    assert!(neighbor.as_ptr() == neighbor_pointer && neighbor[index] == 0, "neighbor loan survives drop and reuse");
    reused.bytes_mut()[index] = value.wrapping_add(1);
    assert!(neighbor[index] == 0, "mutating reused slot still frames neighbor loan");
    kani::cover!(value != 0 && index == 511, "nonzero last byte reuse reached");
    drop(reused);
    assert!(pool.free.get() == u128::MAX - 2, "second drop frees only first slot");
    drop(second);
    assert!(pool.free.get() == u128::MAX, "all issued slots return after loans end");
    assert!(pool.initialized.get() == 3, "releases preserve initialized bits");
    drop(pool);
    assert!(weak.upgrade().is_none(), "last strong owner destroys Pool");
}
