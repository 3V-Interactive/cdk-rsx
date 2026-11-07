use cdk_rsx_collections::nyxus::{NyxusData, SharedBytes, SharedBytesBuilder, SharedSlice};
use std::{cell::Cell, panic::{AssertUnwindSafe, catch_unwind}, sync::atomic::{AtomicUsize, Ordering}};

static DROPS: AtomicUsize = AtomicUsize::new(0);
#[derive(NyxusData)]
struct Value(u8);
impl Clone for Value {
    fn clone(&self) -> Self {
        assert!(self.0 != 2, "native injected constructor failure");
        Self(self.0)
    }
}
impl Drop for Value {
    fn drop(&mut self) { DROPS.fetch_add(1, Ordering::Relaxed); }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    const CAPACITY: usize = 3 * cdk_rsx_engine_nyxus::PAGE_BYTES;
    for failure in 0..3 {
        let mut builder = SharedBytesBuilder::new(CAPACITY);
        let first = builder.append_copy(&[7, 8]).unwrap();
        let prefix = first.as_slice();
        let origin = prefix.as_ptr() as usize;
        let called = Cell::new(0);
        let failed = catch_unwind(AssertUnwindSafe(|| {
            builder.append_from_reader(2, |destination| {
                called.set(called.get() + 1);
                assert_eq!(destination.as_ptr() as usize, origin + 2);
                destination[0].write(0xa5);
                destination[1] = std::mem::MaybeUninit::uninit();
                match failure {
                    0 => panic!("native injected append failure"),
                    1 => destination[..1].write_copy_of_slice(&[9]),
                    _ => Box::leak(vec![9, 9].into_boxed_slice()),
                }
            })
        }));
        assert!(failed.is_err() && called.get() == 1);
        assert_eq!(builder.len(), 2);
        assert_eq!(prefix, [7, 8]);
        // The public callback receives MaybeUninit. Probing initialization by
        // assume_init would assume the very postcondition under investigation.
        // Actual zeroing is checked separately by the exact cleanup Kani body.
        let second = builder.append_copy(&[3, 4]).unwrap();
        assert_eq!(second.as_slice().as_ptr() as usize, origin + 2);
        assert_eq!(prefix, [7, 8]);
        assert_eq!(second.as_slice(), [3, 4]);
        assert_eq!(SharedBytes::strong_count(&first), 3);
        drop(builder);
        assert_eq!(prefix, [7, 8]);
        assert_eq!(SharedBytes::strong_count(&first), 2);
        drop(first);
        assert_eq!(SharedBytes::strong_count(&second), 1);
        assert!(cdk_rsx_engine_nyxus::contains(origin..origin + CAPACITY));
        assert_eq!(second.as_slice(), [3, 4]);
        drop(second);
        assert!(!cdk_rsx_engine_nyxus::contains(origin..origin + CAPACITY));
    }
    let source = [Value(0), Value(1), Value(2)];
    assert!(catch_unwind(|| SharedSlice::from_slice(&source)).is_err());
    assert_eq!(DROPS.load(Ordering::Relaxed), 2);
    drop(source);
    assert_eq!(DROPS.load(Ordering::Relaxed), 5);
    let owner = SharedSlice::from_std_vec(vec![Value(3), Value(4)]);
    let alias = owner.clone();
    drop(owner);
    assert_eq!(DROPS.load(Ordering::Relaxed), 5);
    drop(alias);
    assert_eq!(DROPS.load(Ordering::Relaxed), 7);
    println!("SHARED_TAIL_ACTUAL_NATIVE_OK");
}
