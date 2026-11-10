//! A single-threaded binary keeps test-harness allocations out of the leak proof.
use candid::{
    CandidType, Deserialize, lifecycle,
    types::{TypeId, internal::TypeContainer},
};
use cdk_rsx_executor::lifecycle::{assert_providers_drained, clear_providers};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicIsize, AtomicUsize, Ordering::Relaxed},
};

struct CountingAllocator;
static LIVE: AtomicIsize = AtomicIsize::new(0);
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;
// SAFETY: exact layouts and ownership are forwarded to System, with observation only.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            LIVE.fetch_add(1, Relaxed);
            ALLOCATIONS.fetch_add(1, Relaxed);
        }
        pointer
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            LIVE.fetch_add(1, Relaxed);
            ALLOCATIONS.fetch_add(1, Relaxed);
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
        LIVE.fetch_sub(1, Relaxed);
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        unsafe { System.realloc(pointer, layout, size) }
    }
}

/// A recursive documented record retains type graphs and documentation.
#[derive(Debug, PartialEq, CandidType, Deserialize)]
struct Node {
    /// Owned text stays valid after caches are reset.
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
fn value() -> Node {
    Node {
        text: "outer".into(),
        next: Some(Box::new(Node {
            text: "inner".into(),
            next: None,
        })),
    }
}
fn populate() {
    let bytes = candid::encode_one(value()).unwrap();
    assert_eq!(candid::decode_one::<Node>(&bytes).unwrap(), value());
    candid::encode_args((42u64, true)).unwrap();
    let mut types = TypeContainer::new();
    types.add::<Node>();
    types.add::<left::Same>();
    types.add::<right::Same>();
    assert_eq!(TypeId::of::<left::Same>().to_string(), "Same");
    assert_eq!(TypeId::of::<right::Same>().to_string(), "Same_1");
    let stats = lifecycle::cache_stats();
    assert!(stats.encoded_headers >= 2 && stats.decoded_header);
    assert!(stats.types > 0 && stats.docs > 0 && stats.type_ids > 0);
    assert!(stats.type_names >= 3 && stats.name_indices >= 2);
    assert!(!types.docs.named.is_empty());
}

fn main() {
    let baseline = LIVE.load(Relaxed);
    let allocations = ALLOCATIONS.load(Relaxed);
    assert!(lifecycle::caches_are_empty());
    lifecycle::reset_caches();
    lifecycle::reset_caches();
    clear_providers();
    assert_providers_drained();
    assert_eq!(
        ALLOCATIONS.load(Relaxed),
        allocations,
        "cold initialization/reset/registration allocated"
    );
    assert_eq!(LIVE.load(Relaxed), baseline);
    for _ in 0..3 {
        populate();
        assert!(LIVE.load(Relaxed) > baseline);
        clear_providers();
        assert!(lifecycle::caches_are_empty());
        assert_providers_drained();
        assert_eq!(
            LIVE.load(Relaxed),
            baseline,
            "codec cache owner survived cleanup"
        );
    }

    // A reset cannot free a type graph while an external owner keeps it.
    let bytes = candid::encode_one(value()).unwrap();
    let decoded: Node = candid::decode_one(&bytes).unwrap();
    let ty = Node::ty();
    lifecycle::reset_caches();
    assert!(lifecycle::caches_are_empty());
    assert!(LIVE.load(Relaxed) > baseline);
    assert_eq!(decoded, value());
    assert_eq!(candid::decode_one::<Node>(&bytes).unwrap(), decoded);
    assert!(!candid::types::internal::is_primitive(&ty));
    drop((ty, decoded, bytes));
    clear_providers();
    assert_eq!(LIVE.load(Relaxed), baseline);

    // env_clear remains the ordinary narrow derivation reset, preserving names/ID/header owners.
    populate();
    let before = lifecycle::cache_stats();
    candid::types::internal::env_clear();
    let after = lifecycle::cache_stats();
    assert_eq!((after.types, after.docs), (0, 0));
    assert_eq!(
        (after.type_ids, after.type_names, after.name_indices),
        (before.type_ids, before.type_names, before.name_indices)
    );
    assert_eq!(
        (after.encoded_headers, after.decoded_header),
        (before.encoded_headers, before.decoded_header)
    );
    clear_providers();
    assert_eq!(LIVE.load(Relaxed), baseline);
}
