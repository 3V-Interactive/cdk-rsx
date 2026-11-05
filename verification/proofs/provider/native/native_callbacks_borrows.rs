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
    let original: [u8; 32] = core::array::from_fn(|i| i as u8);
    let mut dense = VecMemory::from_bytes(original.to_vec());
    dense.with_retained_region(|cap| {
        assert_eq!(cap.get(8..16).unwrap(), &original[8..16]);
        Ok(())
    }).unwrap();
    dense.with_retained_region_mut(|mut cap| {
        {
            let (before, remaining) = cap.get_mut(0..32).unwrap().split_at_mut(8);
            let (middle, after) = remaining.split_at_mut(16);
            let before = &*before;
            let after = &*after;
            middle[7] = 0xa5;
            assert_eq!(before, &original[..8]);
            assert_eq!(after, &original[24..]);
        }
        assert_eq!(cap.as_region()[15], 0xa5);
        Ok(())
    }).unwrap();
    dense.write(16, &[0x71]).unwrap();
    let mut expected = original;
    expected[15] = 0xa5;
    expected[16] = 0x71;
    assert_eq!(dense.into_bytes(), expected);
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

#[cfg(case_dense_reborrow)]
fn main() {
    let mut image = VecMemory::from_bytes(vec![0; 32]);
    image.with_retained_region_mut(|mut cap| {
        let (before, remaining) = cap.get_mut(0..32).unwrap().split_at_mut(8);
        let (middle, after) = remaining.split_at_mut(16);
        let before = &*before;
        middle[0] = 1;
        let admitted_again = cap.as_region();
        assert_eq!(before[0], admitted_again[0]);
        assert_eq!(after[0], 0);
        Ok(())
    }).unwrap();
}
