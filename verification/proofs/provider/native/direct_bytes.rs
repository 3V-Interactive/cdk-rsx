//! Finite native complement, using actual construction and reopen validation.
#![allow(dead_code, unexpected_cfgs)]
mod memory;
use memory::{Memory, MemoryError, VecMemory};
const PAGE: usize = memory::page_pool::PAGE_BYTES;

fn main() {
    let mut image = memory::native_fixture::actual_fixture();
    image.validate_retained_storage().unwrap();
    let before = image.as_bytes().to_vec();
    for (offset, len, admitted) in [
        (0, 512, true), (512, 0, true), (512, 1, false), (513, 0, false),
        (PAGE, PAGE, true), (2 * PAGE, 0, true), (2 * PAGE, 1, false),
        (2 * PAGE + 1, 0, false), (3 * PAGE, PAGE, true), (4 * PAGE, 1, false),
        (5 * PAGE, 0, true), (5 * PAGE, 1, false),
    ] {
        let mut called = false;
        let result = image.with_retained_bytes(offset as u64, len, |window| {
            called = true;
            assert_eq!(window, &before[offset..offset + len]);
            Ok(())
        });
        assert_eq!(result.is_ok(), admitted);
        assert_eq!(called, admitted);
    }
    assert_eq!(image.with_retained_bytes(u64::MAX, 2, |_| Ok(())), Err(MemoryError::Bounds));
    assert_eq!(image.as_bytes(), before);
    let mut expected = before.clone();
    expected[PAGE + 7..PAGE + 11].copy_from_slice(&[1, 2, 3, 4]);
    let result: Result<(), MemoryError> = image.with_retained_bytes_mut((PAGE + 7) as u64, 4, |window| {
        window.copy_from_slice(&[1, 2, 3, 4]);
        Err(MemoryError::Capacity)
    });
    assert_eq!(result, Err(MemoryError::Capacity));
    // Ordinary Err preserves callback writes. Only a host trap has rollback.
    assert_eq!(image.as_bytes(), expected);
    let mut called = false;
    assert!(image.with_retained_bytes_mut((2 * PAGE) as u64, 1, |_| {
        called = true;
        Ok(())
    }).is_err());
    assert!(!called);
    assert_eq!(image.as_bytes(), expected);
    let reopened = VecMemory::reopen_retained(image.into_bytes()).unwrap();
    assert_eq!(reopened.as_bytes(), expected);
    println!("actual_direct_byte_callbacks_ok");
}
