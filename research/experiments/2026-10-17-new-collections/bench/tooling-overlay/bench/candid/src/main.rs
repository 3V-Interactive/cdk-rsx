fn main() {
    let did = match std::env::args().nth(1).as_deref() {
        Some("retained") => cdk_rsx_bench_map_retained::root::candid(),
        Some("stable") => cdk_rsx_bench_map_stable::root::candid(),
        Some("set") => cdk_rsx_bench_set::root::candid(),
        Some("deque") => cdk_rsx_bench_deque::root::candid(),
        Some("history-ring") => cdk_rsx_bench_history_ring::root::candid(),
        Some("append-log") => cdk_rsx_bench_append_log::root::candid(),
        Some("node-store") => cdk_rsx_bench_node_store::root::candid(),
        Some("rtree") => cdk_rsx_bench_rtree::root::candid(),
        Some("cell") => cdk_rsx_bench_cell::root::candid(),
        Some("blob") => cdk_rsx_bench_blob::root::candid(),
        Some("radix-map") => cdk_rsx_bench_radix_map::root::candid(),
        Some("hash-map") => cdk_rsx_bench_hash_map::root::candid(),
        Some("hash-set") => cdk_rsx_bench_hash_set::root::candid(),
        Some("bloom-filter") => cdk_rsx_bench_bloom_filter::root::candid(),
        _ => panic!("expected retained, stable or a collection benchmark name"),
    }
    .unwrap();
    println!("{did}");
}
