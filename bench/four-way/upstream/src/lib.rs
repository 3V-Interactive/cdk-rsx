//! Unmodified upstream runtime/storage; only the shared benchmark fixture is new.
use ic_stable_structures::{BTreeMap, DefaultMemoryImpl, Memory};
use retained_native_protocol::{Kind, Operation, Outcome, Request, Sample, State, value};
use std::{cell::RefCell, collections::BTreeMap as HeapMap, hint::black_box};

thread_local! {
    static STABLE: RefCell<BTreeMap<u64, u64, DefaultMemoryImpl>> =
        RefCell::new(BTreeMap::init(DefaultMemoryImpl::default()));
    static HEAP: RefCell<HeapMap<u64, u64>> = const { RefCell::new(HeapMap::new()) };
    static REOPEN_INSTRUCTIONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[ic_cdk::init]
fn init() {
    STABLE.with(|_| {});
}

// StableBTreeMap reopens its own persisted header and allocator. There is no
// serialization, map traversal, custom runtime, or pre_upgrade hook.
#[ic_cdk::post_upgrade]
fn post_upgrade() {
    let start = ic_cdk::api::instruction_counter();
    STABLE.with(|_| {});
    REOPEN_INSTRUCTIONS.with(|saved| saved.set(ic_cdk::api::instruction_counter() - start));
}

fn validate(request: &Request) {
    assert!(matches!(request.kind, Kind::StableMap | Kind::HeapBTreeMap));
    assert!(request.keys.len() <= 1024 && request.repeat > 0 && request.repeat <= 16);
    assert!(request.operation != Operation::Insert || request.repeat == 1);
}

fn timed_reads(request: &Request, mut get: impl FnMut(u64) -> Option<u64>) -> (u64, u64, Outcome) {
    let before = ic_cdk::api::instruction_counter();
    if request.operation == Operation::WarmGetBatch {
        for &key in &request.keys {
            black_box(get(black_box(key)));
        }
    }
    let begin = ic_cdk::api::instruction_counter();
    let mut out = Outcome::default();
    for _ in 0..request.repeat {
        for &key in &request.keys {
            out.consume(black_box(get(black_box(key))));
        }
    }
    let end = ic_cdk::api::instruction_counter();
    (end - begin, begin - before, out)
}

fn run(request: &Request) -> (u64, u64, Outcome) {
    macro_rules! access {
        ($map:ident, $get:expr, $entry:expr) => {{
            if request.operation == Operation::Insert {
                $map.with(|map| {
                    let mut map = map.borrow_mut();
                    let begin = ic_cdk::api::instruction_counter();
                    let mut out = Outcome::default();
                    for &key in &request.keys {
                        map.insert(key, value(key));
                        out.consume(Some(value(key)));
                    }
                    (ic_cdk::api::instruction_counter() - begin, 0, out)
                })
            } else {
                $map.with(|map| {
                    let map = map.borrow();
                    if request.operation == Operation::Scan {
                        let begin = ic_cdk::api::instruction_counter();
                        let mut out = Outcome::default();
                        for entry in map.values() {
                            out.consume(Some(black_box(($entry)(entry))));
                        }
                        (ic_cdk::api::instruction_counter() - begin, 0, out)
                    } else {
                        timed_reads(request, |key| ($get)(&map, key))
                    }
                })
            }
        }};
    }
    match request.kind {
        Kind::StableMap => access!(
            STABLE,
            |map: &BTreeMap<u64, u64, DefaultMemoryImpl>, key| map.get(&key),
            |value: u64| value
        ),
        Kind::HeapBTreeMap => access!(
            HEAP,
            |map: &HeapMap<u64, u64>, key| map.get(&key).copied(),
            |value: &u64| *value
        ),
        _ => unreachable!("validated comparison kind"),
    }
}

/// Never touches either collection or forces lazy initialization.
#[ic_cdk::update]
fn benchmark_warmup() {}

#[ic_cdk::update]
fn measure(request: Request) -> Sample {
    validate(&request);
    let start = ic_cdk::api::instruction_counter();
    let (hot, warmup, outcome) = run(&request);
    Sample { body: ic_cdk::api::instruction_counter() - start, hot, warmup, outcome }
}

#[ic_cdk::query]
fn verify(request: Request) -> Outcome {
    validate(&request);
    assert_ne!(request.operation, Operation::Insert);
    run(&request).2
}

#[ic_cdk::query]
fn verify_exact(kind: Kind, keys: Vec<u64>, expected: Vec<Option<u64>>) {
    assert_eq!(keys.len(), expected.len());
    assert!(keys.len() <= 1024);
    match kind {
        Kind::StableMap => STABLE.with(|map| {
            let map = map.borrow();
            for (key, want) in keys.into_iter().zip(expected) { assert_eq!(map.get(&key), want, "key {key}"); }
        }),
        Kind::HeapBTreeMap => HEAP.with(|map| {
            let map = map.borrow();
            for (key, want) in keys.into_iter().zip(expected) { assert_eq!(map.get(&key).copied(), want, "key {key}"); }
        }),
        _ => panic!("unsupported comparison kind"),
    }
}

#[ic_cdk::query]
fn state(kind: Kind) -> State {
    let length = match kind {
        Kind::StableMap => STABLE.with(|map| map.borrow().len()),
        Kind::HeapBTreeMap => HEAP.with(|map| map.borrow().len() as u64),
        _ => panic!("unsupported comparison kind"),
    };
    State {
        length,
        revision: qualification_logic(),
        counters: vec![("map_region_capacity_bytes".into(), DefaultMemoryImpl::default().size() * 65_536)],
    }
}

#[ic_cdk::query]
fn qualification_logic() -> u64 { if cfg!(feature = "business-two") { 2 } else { 1 } }

#[ic_cdk::query]
fn hook_statistics() -> Vec<(String, u64)> {
    vec![("post_upgrade_stable_map_reopen_body_instructions".into(), REOPEN_INSTRUCTIONS.with(|saved| saved.get()))]
}

#[ic_cdk::update]
fn qualification_put(kind: Kind, key: u64, value: u64) {
    match kind {
        Kind::StableMap => STABLE.with(|map| { map.borrow_mut().insert(key, value); }),
        Kind::HeapBTreeMap => HEAP.with(|map| { map.borrow_mut().insert(key, value); }),
        _ => panic!("unsupported comparison kind"),
    }
}

#[ic_cdk::update]
fn qualification_delete(kind: Kind, key: u64) -> bool {
    match kind {
        Kind::StableMap => STABLE.with(|map| map.borrow_mut().remove(&key).is_some()),
        Kind::HeapBTreeMap => HEAP.with(|map| map.borrow_mut().remove(&key).is_some()),
        _ => panic!("unsupported comparison kind"),
    }
}

#[ic_cdk::update]
fn trap_after_insert(kind: Kind, keys: Vec<u64>) {
    let request = Request { kind, operation: Operation::Insert, keys, repeat: 1 };
    validate(&request);
    run(&request);
    ic_cdk::trap("intentional upstream rollback");
}

// Diagnostic only: this fixed canonical Nat64 wire bypasses ordinary upstream
// Candid/executor allocation. It is never substituted for a normal API sample.
fn raw_get(kind: Kind) {
    let mut input = [0u8; 15];
    assert_eq!(ic0::msg_arg_data_size(), input.len());
    ic0::msg_arg_data_copy(&mut input, 0);
    assert_eq!(&input[..7], b"DIDL\0\x01\x78");
    let key = u64::from_le_bytes(input[7..].try_into().unwrap());
    let start = ic_cdk::api::instruction_counter();
    let found = match kind {
        Kind::StableMap => STABLE.with(|map| map.borrow().get(&key)),
        Kind::HeapBTreeMap => HEAP.with(|map| map.borrow().get(&key).copied()),
        _ => unreachable!(),
    }.expect("diagnostic key exists");
    let end = ic_cdk::api::instruction_counter();
    let mut reply = [0u8; 33];
    reply[..9].copy_from_slice(b"DIDL\0\x03\x78\x78\x78");
    reply[9..17].copy_from_slice(&found.to_le_bytes());
    reply[17..25].copy_from_slice(&start.to_le_bytes());
    reply[25..33].copy_from_slice(&end.to_le_bytes());
    ic_cdk::api::msg_reply(reply);
}

#[unsafe(export_name = "canister_update diagnostic_get")]
pub extern "C" fn diagnostic_get() { raw_get(Kind::StableMap); }

#[unsafe(export_name = "canister_update diagnostic_heap")]
pub extern "C" fn diagnostic_heap() { raw_get(Kind::HeapBTreeMap); }

ic_cdk::export_candid!();
