use super::*;

#[kani::proof]
fn actual_last_buffer_keeps_pool_alive_then_destroys_the_owner() {
    let pool = Rc::new(Pool::new(512));
    let buffer = pool.acquire().unwrap();
    let weak = Rc::downgrade(&pool);
    let original = buffer.pointer();
    drop(pool);
    assert!(weak.strong_count() == 1, "only the live Buffer retains the Pool");
    assert!(buffer.pointer() == original && buffer.len() == 512, "last Buffer pins its exact slot");
    assert!(buffer.bytes()[511] == 0, "last Buffer retains initialized backing after external owner drop");
    kani::cover!(weak.strong_count() == 1, "last-buffer-only owner reached");
    drop(buffer);
    assert!(weak.upgrade().is_none(), "last Buffer destruction drops the Pool");
}
