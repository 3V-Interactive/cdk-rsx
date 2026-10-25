//! Actual-IC allocation, alias ownership and rollback qualification.
pub mod probe;
pub mod root;

#[cdk_rsx::update]
fn prepare() {
    root::with(|probe| probe.prepare());
}

#[cdk_rsx::update]
fn replace(encoded_size: u64, revision: u8) {
    let before = cdk_rsx::checked(cdk_rsx::storage_statistics()).0;
    let old_size = root::with(|probe| probe.replace(encoded_size, revision));
    let after = cdk_rsx::checked(cdk_rsx::storage_statistics()).0;
    assert_eq!(
        after.private_slots + u64::from(old_size <= 1024),
        before.private_slots + u64::from(encoded_size <= 1024)
    );
    assert_eq!(
        after.private_slot_bytes + probe::pool_capacity(old_size),
        before.private_slot_bytes + probe::pool_capacity(encoded_size)
    );
}

#[cdk_rsx::update]
fn transition() {
    root::with(|probe| probe.transition());
}

#[cdk_rsx::update]
fn transition_trap() {
    root::with(|probe| probe.transition());
    // Includes finalization: a has lost its last saved aliases by this point.
    cdk_rsx::api::trap("intentional pooled-value transition rollback");
}

#[cdk_rsx::query]
fn verify() -> Vec<u64> {
    let snapshot = root::read(|probe| probe.snapshot());
    cdk_rsx::read_store(|store| cdk_rsx::checked(probe::inspect(store, snapshot)))
}

#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (all, retained, stable) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    vec![
        all.private_slots,
        all.private_slot_bytes,
        all.pool_reserved_bytes,
        all.logical_bytes,
        all.allocated_blocks,
        all.allocated_bytes,
        all.live_resources,
        all.retired_resources,
        retained.logical_bytes,
        stable.logical_bytes,
    ]
}

#[cdk_rsx::update]
fn clear() -> u64 {
    root::with(|probe| probe.clear())
}

#[cdk_rsx::update]
fn reclaim() -> u64 {
    root::with(|probe| probe.reclaim())
}

#[cdk_rsx::update]
fn hash_geometry() -> Vec<u64> {
    root::with(|probe| probe.hash_geometry())
}

// Timed operations deliberately omit ownership-probe assertions and readback.
#[cdk_rsx::update]
fn timing_prepare(encoded_size: u64) {
    let payload_size = cdk_rsx::checked(probe::timing_payload_size(encoded_size));
    root::with(|probe| probe.timing_prepare(payload_size));
}

#[cdk_rsx::update]
fn timing_replace(encoded_size: u64, revision: u8, count: u64) -> Vec<u64> {
    let payload_size = cdk_rsx::checked(probe::timing_payload_size(encoded_size));
    cdk_rsx::checked(probe::timing_count(count));
    let before = cdk_rsx::api::performance_counter(0);
    root::with(|probe| probe.timing_replace(payload_size, revision, count));
    let instructions = cdk_rsx::api::performance_counter(0) - before;
    vec![instructions, count]
}

#[cdk_rsx::query]
fn timing_verify(encoded_size: u64, revision: u8, count: u64) -> Vec<u64> {
    cdk_rsx::checked(probe::timing_payload_size(encoded_size));
    cdk_rsx::checked(probe::timing_count(count));
    root::read(|probe| probe.timing_verify(encoded_size, revision, count))
}

#[cdk_rsx::update]
fn inline_insert(kind: u8) -> Vec<u64> {
    root::with(|probe| probe.inline_insert(kind))
}

#[cdk_rsx::query]
fn inline_verify() -> Vec<u64> {
    root::read(|probe| probe.inline_verify())
}

#[cdk_rsx::update]
fn inline_clear(kind: u8) -> Vec<u64> {
    root::with(|probe| probe.inline_clear(kind))
}

#[cdk_rsx::update]
fn clear_prepare() -> Vec<u64> {
    root::with(|probe| probe.clear_prepare());
    clear_verify()
}

#[cdk_rsx::query]
fn clear_verify() -> Vec<u64> {
    let snapshot = root::read(|probe| probe.clear_snapshot());
    cdk_rsx::read_store(|store| cdk_rsx::checked(probe::inspect_clear(store, snapshot)))
}

#[cdk_rsx::update]
fn clear_step(kind: u8, budget: u64) -> Vec<u64> {
    root::with(|probe| probe.clear_step(kind, budget))
}

#[cdk_rsx::update]
fn clear_trap(kind: u8, budget: u64) {
    root::with(|probe| probe.clear_step(kind, budget));
    cdk_rsx::api::trap("intentional bounded clear rollback");
}

#[cdk_rsx::update]
fn packed_prepare() {
    root::with(|probe| probe.packed_prepare());
}

#[cdk_rsx::query]
fn packed_verify() -> Vec<u64> {
    root::read(|probe| probe.packed_verify())
}

#[cdk_rsx::update]
fn packed_mutate() {
    root::with(|probe| probe.packed_mutate());
}

#[cdk_rsx::update]
fn packed_trap() {
    root::with(|probe| probe.packed_mutate());
    cdk_rsx::api::trap("intentional packed leaf rollback");
}

#[cdk_rsx::update]
fn packed_clear() -> u64 {
    root::with(|probe| probe.packed_clear())
}

#[cdk_rsx::update]
fn radix_links_prepare() -> u64 {
    root::with(|probe| probe.radix_links_prepare())
}

#[cdk_rsx::query]
fn radix_links_verify() -> Vec<Vec<u8>> {
    root::read(|probe| probe.radix_links_verify())
}

#[cdk_rsx::update]
fn radix_links_mutate() -> u64 {
    root::with(|probe| probe.radix_links_mutate())
}

#[cdk_rsx::update]
fn radix_links_trap() {
    root::with(|probe| probe.radix_links_mutate());
    cdk_rsx::api::trap("intentional radix parent-link rollback");
}

#[cdk_rsx::update]
fn radix_links_clear() -> u64 {
    root::with(|probe| probe.radix_links_clear())
}

#[cdk_rsx::update]
fn hash_inline_prepare() -> u64 {
    root::with(|probe| probe.hash_inline_prepare())
}

#[cdk_rsx::query]
fn hash_inline_verify() -> Vec<u64> {
    root::read(|probe| probe.hash_inline_verify())
}

#[cdk_rsx::update]
fn hash_inline_mutate() -> u64 {
    root::with(|probe| probe.hash_inline_mutate())
}

#[cdk_rsx::update]
fn hash_inline_trap() {
    root::with(|probe| probe.hash_inline_mutate());
    cdk_rsx::api::trap("intentional inline hash rollback");
}

#[cdk_rsx::update]
fn hash_inline_collapse() -> u64 {
    root::with(|probe| probe.hash_inline_collapse())
}

#[cdk_rsx::update]
fn hash_inline_clear(budget: u64) -> Vec<u64> {
    root::with(|probe| probe.hash_inline_clear(budget))
}
