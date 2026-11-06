use super::*;

#[kani::proof]
#[kani::unwind(130)]
fn actual_full_pool_refuses_without_mutating_or_unpinning_live_slots() {
    let pool = Rc::new(Pool::new(512));
    let mut buffers = Vec::new();
    for _ in 0..128 {
        buffers.push(pool.acquire().unwrap());
    }
    assert!(pool.free.get() == 0 && pool.initialized.get() == u128::MAX, "all actual slots acquired and initialized");
    let index = (kani::any::<u8>() & 127) as usize;
    let byte = (kani::any::<u16>() & 511) as usize;
    let pointer = buffers[index].pointer();
    assert!(pool.acquire().is_none(), "full pool returns None");
    assert!(pool.free.get() == 0 && pool.initialized.get() == u128::MAX, "refusal changes no pool masks");
    assert!(buffers[index].pointer() == pointer && buffers[index].bytes()[byte] == 0, "refusal preserves live initialized payload and pointer");
    kani::cover!(index == 127 && byte == 511, "last live slot byte reached");
    drop(buffers);
    assert!(pool.free.get() == u128::MAX, "dropping all buffers returns every slot");
}
