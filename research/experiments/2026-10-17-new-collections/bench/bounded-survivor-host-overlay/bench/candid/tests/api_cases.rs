//! Run the exact host benchmark oracles through native application bindings.
//! PocketIC separately qualifies the built Wasm and all three measured sizes.
#[path = "../../runner/src/api_cases/mod.rs"]
mod api_cases;

use cdk_rsx_store::{HybridMemory, Result, Store, VecMemory};
use map_bench_protocol::api::Request;

macro_rules! assert_fixture_length {
    (exact, $app:ident, $store:ident, $case:ident, $size:ident, $context:ident) => {
        assert_eq!(
            $app.read(&$store, |app| app.len())?,
            $case.expected_len,
            "{}: length",
            $context
        );
    };
    (capacity, $app:ident, $store:ident, $case:ident, $size:ident, $context:ident) => {
        let capacity = $app.read(&$store, |app| app.api_read(&Request::new("capacity")))?;
        assert_eq!(
            capacity.values,
            vec![Some($size)],
            "{}: capacity (not cardinality)",
            $context
        );
    };
}
macro_rules! fixture {
    ($name:ident, $canister:ident, $kind:literal, $args:expr, $setup:expr) => {
        fixture!($name, $canister, $kind, $args, $setup, exact);
    };
    ($name:ident, $canister:ident, $kind:literal, $args:expr, $setup:expr, $length:ident) => {
        #[test]
        fn $name() -> Result<()> {
            for size in [100u64, 1100] {
                let mut store =
                    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
                let app = $canister::root::create(&mut store, ($args)(size))?;
                let mut ids = vec![];
                for request in ($setup)(size) {
                    let output = app.update(&mut store, |app| app.api_write(&request))?;
                    ids.extend(output.ids);
                }
                let snapshot = store.memory().clone();
                for case in api_cases::cases($kind, size, &ids) {
                    let mut store = Store::open(snapshot.clone())?;
                    let app = $canister::root::open(&store)?;
                    let context = format!("{} size={size} case={}", $kind, case.name);
                    for step in &case.prepare {
                        let actual = app.update(&mut store, |app| app.api_write(&step.request))?;
                        step.expected.check(&actual, &format!("{context} prepare"));
                    }
                    for step in &case.steps {
                        let actual = if case.read {
                            app.read(&store, |app| app.api_read(&step.request))?
                        } else {
                            app.update(&mut store, |app| app.api_write(&step.request))?
                        };
                        step.expected.check(&actual, &context);
                    }
                    for step in &case.finalize {
                        let actual = app.update(&mut store, |app| app.api_write(&step.request))?;
                        step.expected.check(&actual, &format!("{context} finalize"));
                    }
                    let mut check_verifier = case.check_verifier();
                    for step in &case.checks {
                        let actual = app.read(&store, |app| app.api_read(&step.request))?;
                        check_verifier.check(&actual, &format!("{context} check"));
                    }
                    check_verifier.finish(&format!("{context} check"));
                    assert_fixture_length!($length, app, store, case, size, context);
                }
            }
            Ok(())
        }
    };
}

fn numbers(operation: &str, size: u64) -> Vec<Request> {
    vec![Request {
        operation: operation.into(),
        keys: (0..size).collect(),
        ..Request::default()
    }]
}
fn maps(size: u64) -> Vec<Request> {
    vec![Request {
        operation: "put".into(),
        keys: map_bench_protocol::shuffled(size),
        ..Request::default()
    }]
}
fn bytes(operation: &str, size: u64) -> Vec<Request> {
    vec![Request {
        operation: operation.into(),
        bytes: (0..size)
            .map(|i| (i.wrapping_mul(37) as u8).wrapping_add(11))
            .collect(),
        ..Request::default()
    }]
}

fixture!(
    map_retained_cases,
    cdk_rsx_bench_map_retained,
    "map",
    |_| (),
    maps
);
fixture!(
    map_stable_cases,
    cdk_rsx_bench_map_stable,
    "map",
    |_| (),
    maps
);
fixture!(set_cases, cdk_rsx_bench_set, "set", |n| (n,), |n| numbers(
    "insert", n
));
fixture!(deque_cases, cdk_rsx_bench_deque, "deque", |n| (n,), |n| {
    numbers("push_back", n)
});
fixture!(
    history_ring_cases,
    cdk_rsx_bench_history_ring,
    "history-ring",
    |n| (n,),
    |n| numbers("push", n)
);
fixture!(
    append_log_cases,
    cdk_rsx_bench_append_log,
    "append-log",
    |n| (n,),
    |n| numbers("append", n)
);
fixture!(
    node_store_cases,
    cdk_rsx_bench_node_store,
    "node-store",
    |n| (n,),
    |n| numbers("insert", n)
);
fixture!(rtree_cases, cdk_rsx_bench_rtree, "rtree", |n| (n,), |n| {
    numbers("insert", n)
});
fixture!(cell_cases, cdk_rsx_bench_cell, "cell", |n| (n,), |n| bytes(
    "set", n
));
fixture!(blob_cases, cdk_rsx_bench_blob, "blob", |n| (n,), |n| bytes(
    "append", n
));

fixture!(
    hash_map_cases,
    cdk_rsx_bench_hash_map,
    "hash-map",
    |n| (n,),
    |n| numbers("put", n)
);
fixture!(
    hash_set_cases,
    cdk_rsx_bench_hash_set,
    "hash-set",
    |n| (n,),
    |n| numbers("insert", n)
);
fixture!(
    radix_map_cases,
    cdk_rsx_bench_radix_map,
    "radix-map",
    |n| (n,),
    |n| numbers("put", n)
);
fixture!(
    bloom_filter_cases,
    cdk_rsx_bench_bloom_filter,
    "bloom-filter",
    |n| (n,),
    |n| numbers("insert", n),
    capacity
);
