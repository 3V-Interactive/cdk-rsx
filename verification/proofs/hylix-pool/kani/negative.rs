use super::*;

#[kani::proof]
fn negative_first_initialized_byte_is_nonzero() {
    let pool = Rc::new(Pool::new(512));
    let first = pool.acquire().unwrap();
    let index = (kani::any::<u16>() & 511) as usize;
    assert!(first.bytes()[index] == 0, "true initialized byte fact retained");
    kani::cover!(index == 511, "negative initialization last byte reached");
    assert!(first.bytes()[index] != 0, "NEGATIVE_CONTROL_HYLIX_POOL_INITIALIZATION");
}

#[kani::proof]
fn negative_initialized_reuse_zeroes_old_nonzero_byte() {
    let pool = Rc::new(Pool::new(512));
    let mut first = pool.acquire().unwrap();
    let index = (kani::any::<u16>() & 511) as usize;
    first.bytes_mut()[index] = 7;
    drop(first);
    let reused = pool.acquire().unwrap();
    assert!(reused.bytes()[index] == 7, "true nonzero reuse fact retained");
    kani::cover!(index == 511, "negative reuse last byte reached");
    assert!(reused.bytes()[index] == 0, "NEGATIVE_CONTROL_HYLIX_POOL_REUSE_ZERO");
}

#[kani::proof]
fn negative_released_slot_remains_reserved() {
    let pool = Rc::new(Pool::new(512));
    let first = pool.acquire().unwrap();
    let second = pool.acquire().unwrap();
    let neighbor = second.bytes();
    drop(first);
    assert!(pool.free.get() == u128::MAX - 2 && neighbor[511] == 0, "true release and pinned neighbor facts retained");
    kani::cover!(pool.free.get() & 1 != 0, "negative released bit reached");
    assert!(pool.free.get() & 1 == 0, "NEGATIVE_CONTROL_HYLIX_POOL_RELEASE");
}

#[kani::proof]
fn negative_neighbor_changes_after_disjoint_write() {
    let pool = Rc::new(Pool::new(512));
    let mut first = pool.acquire().unwrap();
    let second = pool.acquire().unwrap();
    let index = (kani::any::<u16>() & 511) as usize;
    let neighbor = second.bytes();
    first.bytes_mut()[index] = 9;
    assert!(neighbor[index] == 0, "true neighboring byte fact retained");
    kani::cover!(index == 511, "negative neighbor last byte reached");
    assert!(neighbor[index] == 9, "NEGATIVE_CONTROL_HYLIX_POOL_NEIGHBOR");
}
