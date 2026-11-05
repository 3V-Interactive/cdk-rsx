#![allow(dead_code, unexpected_cfgs)]
mod memory;
use memory::{Memory, VecMemory};
const PAGE: usize = memory::page_pool::PAGE_BYTES;

#[cfg(case_positive)]
fn main() {
    let mut image = memory::native_fixture::fixture();
    assert_eq!(image.as_bytes(), memory::native_fixture::actual_fixture().as_bytes());
    image.with_retained_region(|cap| {
        assert_eq!(cap.get(0..512).unwrap(), &[0; 512]);
        assert!(cap.get(512..513).is_none());
        assert!(cap.get(2 * PAGE..2 * PAGE + 1).is_none());
        assert!(cap.get(4 * PAGE..4 * PAGE + 1).is_none());
        assert_eq!(cap[PAGE], 0);
        Ok(())
    }).unwrap();
    {
        let current = &mut image;
        current.with_retained_region_mut(|mut cap| {
            cap.get_mut(PAGE..PAGE + 8).unwrap().copy_from_slice(&[1,2,3,4,5,6,7,8]);
            assert_eq!(cap.as_region()[PAGE + 7], 8);
            Ok(())
        }).unwrap();
        current.write((PAGE + 8) as u64, &[0x71]).unwrap();
    }
    let bytes = image.into_bytes();
    assert_eq!(&bytes[PAGE..PAGE + 9], &[1,2,3,4,5,6,7,8,0x71]);
    assert_eq!(bytes[0], 0);
    assert_eq!(bytes[2 * PAGE], 0);
    assert_eq!(bytes[3 * PAGE], 0);
    // Native integration witness reopens and validates the complete saved
    // authority; the bounded Kani fixture deliberately excludes that large scan.
    let reopened = VecMemory::reopen_retained(bytes).unwrap();
    reopened.with_retained_region(|cap| { assert_eq!(cap[PAGE + 8], 0x71); Ok(()) }).unwrap();
    println!("actual_native_callback_context_ok");
}

#[cfg(case_escape)]
fn main() {
    let image = memory::native_fixture::fixture();
    let escaped = image.with_retained_region(|region| Ok(region)).unwrap();
    println!("{}", escaped.len());
}

#[cfg(case_shared)]
fn main() {
    let mut image = memory::native_fixture::fixture();
    image.with_retained_region_mut(|mut cap| {
        let read = cap.as_region();
        cap[PAGE] = 1;
        assert_eq!(read[PAGE], 0);
        Ok(())
    }).unwrap();
}

#[cfg(case_overlap)]
fn main() {
    let mut image = memory::native_fixture::fixture();
    image.with_retained_region_mut(|mut cap| {
        let first = cap.get_mut(PAGE..PAGE + 16).unwrap();
        let second = cap.get_mut(PAGE + 8..PAGE + 24).unwrap();
        first[0] = second[0];
        Ok(())
    }).unwrap();
}
