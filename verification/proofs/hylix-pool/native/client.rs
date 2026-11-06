use super::*;

pub fn run() {
    let pool = Rc::new(Pool::new(512));
    let weak = Rc::downgrade(&pool);
    assert_eq!(pool.free.get(), u128::MAX);
    assert_eq!(pool.initialized.get(), 0);
    let mut first = pool.acquire().unwrap();
    let second = pool.acquire().unwrap();
    assert_eq!(first.bytes(), &[0; 512]);
    assert_eq!(second.bytes(), &[0; 512]);
    let first_pointer = first.pointer();
    assert_eq!(second.pointer(), first_pointer.wrapping_add(512));
    for (index, byte) in first.bytes_mut().iter_mut().enumerate() {
        *byte = (index as u8).wrapping_add(1);
    }
    let neighbor = second.bytes();
    let neighbor_pointer = neighbor.as_ptr();
    drop(first);
    let reused = pool.acquire().unwrap();
    assert_eq!(reused.pointer(), first_pointer);
    assert_eq!(neighbor.as_ptr(), neighbor_pointer);
    assert_eq!(neighbor, &[0; 512]);
    for index in 0..512 {
        assert_eq!(reused.bytes()[index], (index as u8).wrapping_add(1));
    }
    drop(reused);
    drop(second);
    assert_eq!(pool.free.get(), u128::MAX);
    let mut all = Vec::new();
    for index in 0..128 {
        let mut buffer = pool.acquire().unwrap();
        buffer.bytes_mut()[511] = index as u8;
        all.push(buffer);
    }
    assert_eq!(pool.free.get(), 0);
    assert_eq!(pool.initialized.get(), u128::MAX);
    assert!(pool.acquire().is_none());
    for (index, buffer) in all.iter().enumerate() {
        assert_eq!(buffer.bytes()[511], index as u8);
    }
    drop(all);
    assert_eq!(pool.free.get(), u128::MAX);
    assert_eq!(Rc::strong_count(&pool), 1);
    drop(pool);
    assert!(weak.upgrade().is_none());
    println!("HYLIX_POOL_NATIVE_OK");
}
