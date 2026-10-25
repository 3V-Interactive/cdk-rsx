pub mod root;
mod service;
use cdk_rsx::{query, update};
include!("../../common/api_endpoints.rs");
use map_bench_protocol::{
    State,
    collections::{Measurement, Output, Request},
};
#[update]
fn measure(request: Request) -> Measurement {
    assert!(
        request.keys.len() <= 1024 && request.bytes.len() <= 262144 && request.ids.len() <= 1024
    );
    let read = request.action.is_read();
    let prepared = cdk_rsx::checked(service::prepare(request));
    let mut inner = 0;
    let begin = cdk_rsx::api::instruction_counter();
    let output = if read {
        root::read(|app| {
            let start = cdk_rsx::api::instruction_counter();
            let out = app.read(&prepared)?;
            inner = cdk_rsx::api::instruction_counter() - start;
            Ok(out)
        })
    } else {
        root::with(|app| {
            let start = cdk_rsx::api::instruction_counter();
            let out = app.write(prepared)?;
            inner = cdk_rsx::api::instruction_counter() - start;
            Ok(out)
        })
    };
    let instructions = cdk_rsx::api::instruction_counter() - begin;
    Measurement {
        instructions,
        loop_instructions: inner,
        output,
    }
}
#[query]
fn check(request: Request) -> Output {
    assert!(request.action.is_read());
    let prepared = cdk_rsx::checked(service::prepare(request));
    root::read(|app| app.read(&prepared))
}
#[query]
fn state() -> State {
    let entries = None;
    let info = root::read(|app| app.statistics());
    let placement = if cfg!(feature = "stable") {
        cdk_rsx_store::Storage::Stable
    } else {
        cdk_rsx_store::Storage::Retained
    };
    let (s, r, t) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    let counters = vec![
        ("bloom_capacity", info.capacity),
        ("bloom_bit_capacity", info.bit_capacity),
        ("bloom_set_bits", info.set_bits),
        ("bloom_blocks", u64::from(info.blocks)),
        ("bloom_seed", info.seed),
        ("store_exposed_bytes", s.physical_bytes),
        ("store_logical_high_water_bytes", s.logical_bytes),
        ("allocated_block_bytes", s.allocated_bytes),
        ("allocated_blocks", s.allocated_blocks),
        ("private_slots", s.private_slots),
        ("private_slot_bytes", s.private_slot_bytes),
        ("pool_reserved_bytes", s.pool_reserved_bytes),
        ("live_resources", s.live_resources),
        ("retired_resources", s.retired_resources),
        ("descriptor_pages", s.descriptor_pages),
        ("arenas", s.arena_count),
        ("allocation_groups", s.allocation_groups),
        ("group_reserved_bytes", s.group_reserved_bytes),
        (
            "declared_placement_stable",
            u64::from(placement == cdk_rsx_store::Storage::Stable),
        ),
        ("retained_exposed_bytes", r.physical_bytes),
        ("stable_capacity_bytes", t.physical_bytes),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value))
    .collect();
    State { entries, counters }
}
