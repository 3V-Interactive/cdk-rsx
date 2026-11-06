use super::*;

#[kani::proof]
fn actual_pool_construction_initializes_the_first_complete_slot() {
    let pool = Rc::new(Pool::new(512));
    assert!(POOL_BYTES == 65_536 && POOL_WORDS == 8192, "real pool geometry");
    assert!(pool.segment_bytes == 512, "real slot width");
    assert!(pool.free.get() == u128::MAX, "all 128 slots initially free");
    assert!(pool.initialized.get() == 0, "no initialized slots before acquire");
    let first = pool.acquire().unwrap();
    let index = (kani::any::<u16>() & 511) as usize;
    assert!(first.len() == 512, "complete acquired slot length");
    assert!(first.pointer() == pool.pointer(0), "slot origin is actual backing");
    assert!(first.bytes()[index] == 0, "every selected first-use byte is initialized zero");
    assert!(pool.free.get() == u128::MAX - 1, "first acquire reserves exactly slot zero");
    assert!(pool.initialized.get() == 1, "only first slot initialized");
    kani::cover!(index == 0, "first byte reached");
    kani::cover!(index == 511, "last byte reached");
    drop(first);
    assert!(pool.free.get() == u128::MAX, "drop returns exact slot");
    assert!(pool.initialized.get() == 1, "drop retains initialization fact");
}
