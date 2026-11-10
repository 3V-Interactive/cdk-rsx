//! Matched fixed-width collection measurements under the checked SDK lifecycle.
pub mod api;
pub mod root;
mod sketches;
mod tables;

#[cdk_rsx::update]
fn noop() {}
#[cdk_rsx::update]
fn seed(start: u64, count: u32) {
    root::with(|app| app.tables().seed(start, count));
}
#[cdk_rsx::update]
fn freeze() {
    root::with(|app| app.tables().freeze());
}
#[cdk_rsx::update]
fn lookup(kind: u8, pattern: u8, start: u64, count: u32, grouped: bool) -> api::Measurement {
    root::read(|app| app.tables().lookup(kind, pattern, start, count, grouped))
}
#[cdk_rsx::update]
fn replace(index: u64, value: u64, trap: bool) {
    root::with(|app| app.tables().replace(index, value));
    if trap {
        cdk_rsx::trap("Minima rollback probe");
    }
}
#[cdk_rsx::query]
fn snapshot(index: u64) -> Vec<u64> {
    root::read(|app| app.tables().snapshot(index))
}

#[cdk_rsx::update]
fn reuse_slot() -> Vec<u64> {
    root::with(|app| app.tables().reuse_slot())
}
#[cdk_rsx::update]
fn bloom_lookup(
    start: u64,
    count: u32,
    miss_percent: u8,
    grouped: bool,
    filtered: bool,
) -> api::Measurement {
    root::read(|app| {
        app.tables()
            .bloom_lookup(start, count, miss_percent, grouped, filtered)
    })
}

#[cdk_rsx::update]
fn hll_estimate(precision: u8) -> api::HllReport {
    root::read(|app| app.tables().hll_estimate(precision))
}
#[cdk_rsx::update]
fn hll_observe(precision: u8, start: u64, count: u32, batched: bool) -> api::Measurement {
    root::with(|app| app.tables().hll_observe(precision, start, count, batched))
}

#[cdk_rsx::update]
fn hll_reset(precision: u8) {
    root::with(|app| app.tables().hll_reset(precision));
}

#[cdk_rsx::update]
fn scan(kind: u8, start: u64, count: u32) -> api::Measurement {
    root::read(|app| app.tables().scan(kind, start, count))
}
#[cdk_rsx::update]
fn modify(kind: u8, index: u64, value: u64) -> api::Measurement {
    root::with(|app| app.tables().modify(kind, index, value))
}

#[cdk_rsx::query]
fn layout() -> Vec<u64> {
    root::read(|app| app.tables().layout())
}

#[cdk_rsx::update]
fn seed_sketches(start: u64, count: u32) {
    root::with(|app| app.sketches().seed(start, count));
}
#[cdk_rsx::update]
fn freeze_sketches() {
    root::with(|app| app.sketches().freeze());
}
#[cdk_rsx::update]
fn sketch_lookup(
    kind: u8,
    start: u64,
    count: u32,
    miss: u8,
    batched: bool,
    filtered: bool,
) -> api::Measurement {
    root::read(|app| {
        app.sketches()
            .lookup(kind, start, count, miss, batched, filtered)
    })
}
#[cdk_rsx::query]
fn sketch_status() -> Vec<u64> {
    root::read(|app| app.sketches().status())
}
#[cdk_rsx::update]
fn frequency_reset() {
    root::with(|app| app.sketches().frequency_reset());
}
#[cdk_rsx::update]
fn sketch_mutate(
    kind: u8,
    count: u32,
    batched: bool,
    remove: bool,
    trap: bool,
) -> api::Measurement {
    root::with(|app| app.sketches().mutate(kind, count, batched, remove, trap))
}

#[cdk_rsx::update]
fn sketch_edges() -> Vec<u64> {
    root::with(|app| app.sketches().edges())
}

#[cdk_rsx::query]
fn sketch_members(kind: u8, start: u64, count: u32) -> Vec<bool> {
    root::read(|app| app.sketches().members(kind, start, count))
}

#[cdk_rsx::update]
fn seed_operations(start: u64, count: u32) {
    root::with(|app| app.tables().seed_operations(start, count));
}

#[cdk_rsx::update]
fn exercise(kind: u8, start: u64, count: u32) -> api::OperationReport {
    root::with(|app| app.tables().exercise(kind, start, count))
}
