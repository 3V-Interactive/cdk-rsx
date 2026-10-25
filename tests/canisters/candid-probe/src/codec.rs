use candid::{
    CandidType, Deserialize,
    types::{TypeId, internal::TypeContainer},
};
use cdk_rsx_executor::lifecycle::CleanupProvider;
use std::cell::Cell;
thread_local! {
    pub(crate) static FAIL_CLEANUP: Cell<bool> = const { Cell::new(false) };
    // Installed before any codec use; the later Candid registration is cleared first.
    static AFTER_CANDID: CleanupProvider = const {
        CleanupProvider::new("Candid probe failure injection", || {
            if FAIL_CLEANUP.get() {
                assert!(candid::lifecycle::caches_are_empty(), "Candid caches were not cleared");
                cdk_rsx::trap("intentional failure after Candid cache cleanup");
            }
        }, || true)
    };
}
pub(crate) fn register_test_provider() {
    CleanupProvider::register(&AFTER_CANDID);
}
/// A recursive record with owned documentation, strings, and a nested type graph.
#[derive(Debug, PartialEq, CandidType, Deserialize)]
struct Node {
    /// This field's documentation is cached independently of its value.
    text: String,
    next: Option<Box<Node>>,
}
mod left {
    #[derive(candid::CandidType)]
    pub struct Same {
        a: u64,
    }
}
mod right {
    #[derive(candid::CandidType)]
    pub struct Same {
        b: u32,
    }
}
pub(crate) fn warm(seed: u64) {
    let value = Node {
        text: format!("node-{seed}"),
        next: Some(Box::new(Node {
            text: "child".into(),
            next: None,
        })),
    };
    let bytes = candid::encode_one(&value).unwrap();
    assert_eq!(candid::decode_one::<Node>(&bytes).unwrap(), value);
    candid::encode_args((seed, true)).unwrap();
    let mut types = TypeContainer::new();
    types.add::<Node>();
    types.add::<left::Same>();
    types.add::<right::Same>();
    assert_eq!(TypeId::of::<left::Same>().to_string(), "Same");
    assert_eq!(TypeId::of::<right::Same>().to_string(), "Same_1");
    assert!(!types.docs.named.is_empty());
    assert!(state().iter().all(|count| *count > 0));
}
pub(crate) fn state() -> [u64; 7] {
    let stats = candid::lifecycle::cache_stats();
    [
        stats.encoded_headers as u64,
        stats.decoded_header as u64,
        stats.types as u64,
        stats.docs as u64,
        stats.type_ids as u64,
        stats.type_names as u64,
        stats.name_indices as u64,
    ]
}
