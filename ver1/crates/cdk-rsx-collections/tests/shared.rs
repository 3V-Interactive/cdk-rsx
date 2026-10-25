use cdk_rsx_collections::nyxus::{NyxusData, SharedSlice, SharedString};
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn owners_share_immutable_values_and_only_the_last_drop_destroys_them() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    #[derive(NyxusData)]
    struct Value(u64);
    impl Drop for Value {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::Relaxed);
        }
    }
    let values = SharedSlice::from_std_vec(vec![Value(4), Value(9)]);
    let alias = values.clone();
    assert!(SharedSlice::ptr_eq(&values, &alias));
    assert_eq!(SharedSlice::strong_count(&values), 2);
    let start = values.as_ptr() as usize;
    assert!(cdk_rsx_engine_nyxus::contains(
        start..start + size_of_val(&*values)
    ));
    drop(values);
    assert_eq!(DROPS.load(Ordering::Relaxed), 0);
    assert_eq!(alias[1].0, 9);
    drop(alias);
    assert_eq!(DROPS.load(Ordering::Relaxed), 2);
}

#[test]
fn a_panicking_clone_destroys_only_the_initialized_prefix() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    #[derive(NyxusData)]
    struct Value(u64);
    impl Clone for Value {
        fn clone(&self) -> Self {
            assert_ne!(self.0, 2, "injected element clone failure");
            Self(self.0)
        }
    }
    impl Drop for Value {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::Relaxed);
        }
    }
    let originals = [Value(0), Value(1), Value(2)];
    let failed = std::panic::catch_unwind(|| SharedSlice::from_slice(&originals));
    assert!(failed.is_err());
    assert_eq!(DROPS.load(Ordering::Relaxed), 2);
    drop(originals);
    assert_eq!(DROPS.load(Ordering::Relaxed), 5);
}

#[test]
fn over_aligned_elements_use_the_real_header_tail_offset() {
    #[repr(C, align(256))]
    #[derive(Clone, Copy, NyxusData)]
    struct Aligned(u64);
    let values = SharedSlice::copy_from_slice(&[Aligned(7), Aligned(11)]);
    assert_eq!(values.as_ptr() as usize % 256, 0);
    assert_eq!((values.as_ptr() as usize + size_of::<Aligned>()) % 256, 0);
    assert_eq!(values[0].0 + values[1].0, 18);
    let alias = values.clone();
    drop(values);
    assert_eq!(alias[1].0, 11);
}

#[test]
fn zero_sized_elements_keep_their_logical_length_and_drop_count() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);
    #[derive(NyxusData)]
    struct Zero;
    impl Drop for Zero {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::Relaxed);
        }
    }
    let values = SharedSlice::from_std_vec((0..37).map(|_| Zero).collect());
    let alias = values.clone();
    assert_eq!(alias.len(), 37);
    drop(values);
    assert_eq!(DROPS.load(Ordering::Relaxed), 0);
    drop(alias);
    assert_eq!(DROPS.load(Ordering::Relaxed), 37);
    assert!(SharedSlice::<Zero>::from_std_vec(Vec::new()).is_empty());
    assert_eq!(SharedSlice::copy_from_slice(&[(); 37]).len(), 37);
}

#[test]
fn moving_nyxus_values_preserves_their_existing_shared_allocations() {
    let original =
        cdk_rsx_collections::nyxus::Rc::new(cdk_rsx_collections::nyxus::Vec::from([1u8, 2, 3]));
    let values = SharedSlice::from_vec(cdk_rsx_collections::nyxus::Vec::from([original.clone()]));
    assert!(cdk_rsx_collections::nyxus::Rc::ptr_eq(
        &original, &values[0]
    ));
    let alias = values.clone();
    assert_eq!(cdk_rsx_collections::nyxus::Rc::strong_count(&original), 2);
    drop(values);
    assert_eq!(alias[0].as_slice(), &[1, 2, 3]);
    drop(alias);
    assert_eq!(cdk_rsx_collections::nyxus::Rc::strong_count(&original), 1);
}

#[test]
fn text_preserves_utf8_bytes_and_value_serialization_without_mutable_aliases() {
    let value = SharedString::from("replay.\u{3b1}\u{1f30d}");
    let alias = value.clone();
    assert!(SharedString::ptr_eq(&value, &alias));
    assert_eq!(value.as_bytes(), "replay.\u{3b1}\u{1f30d}".as_bytes());
    assert_eq!(
        serde_json::to_string(&value).unwrap(),
        serde_json::to_string(value.as_str()).unwrap()
    );
    let mut lookup = std::collections::HashMap::new();
    lookup.insert(value.clone(), 7);
    assert_eq!(
        lookup.get(value.as_str()),
        Some(&7),
        "Borrow<str> shares str hashing"
    );
    drop(value);
    assert_eq!(alias.as_str(), "replay.\u{3b1}\u{1f30d}");
    assert!(SharedString::from("").is_empty());
}
