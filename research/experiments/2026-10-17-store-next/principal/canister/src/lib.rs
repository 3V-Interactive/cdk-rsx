pub mod root;
pub mod state;

#[cdk_rsx::query]
fn authorize_query() -> Vec<u64> {
    let caller = cdk_rsx::api::msg_caller();
    let start = cdk_rsx::api::performance_counter(0);
    let authorized = root::read(|app| app.authorized(caller));
    vec![
        cdk_rsx::api::performance_counter(0) - start,
        u64::from(authorized),
    ]
}

#[cdk_rsx::update]
fn authorize_update() -> Vec<u64> {
    let caller = cdk_rsx::api::msg_caller();
    let start = cdk_rsx::api::performance_counter(0);
    let authorized = root::read(|app| app.authorized(caller));
    vec![
        cdk_rsx::api::performance_counter(0) - start,
        u64::from(authorized),
    ]
}

#[cdk_rsx::update]
fn prepare(population: u64) {
    assert!(matches!(population, 40 | 1024));
    root::with(|app| app.prepare(population));
}

#[cdk_rsx::query]
fn read_query(kind: u8, index: u64, count: u64) -> Vec<u64> {
    assert!(matches!(count, 1 | 32));
    let start = cdk_rsx::api::performance_counter(0);
    let checksum = root::read(|app| app.read_many(kind, index, count));
    vec![cdk_rsx::api::performance_counter(0) - start, checksum]
}

#[cdk_rsx::update]
fn read_update(kind: u8, index: u64, count: u64) -> Vec<u64> {
    assert!(matches!(count, 1 | 32));
    let start = cdk_rsx::api::performance_counter(0);
    let checksum = root::read(|app| app.read_many(kind, index, count));
    vec![cdk_rsx::api::performance_counter(0) - start, checksum]
}

#[cdk_rsx::update]
fn write_sample(kind: u8, index: u64, value: u64) -> u64 {
    let start = cdk_rsx::api::performance_counter(0);
    root::with(|app| app.write_case(kind, index, value));
    cdk_rsx::api::performance_counter(0) - start
}

#[cdk_rsx::update]
fn mutate_trap() {
    root::with(|app| {
        app.write_case(0, 0, 900)?;
        app.write_case(3, 0, 901)?;
        app.write_case(1, 7, 902)
    });
    cdk_rsx::api::trap("principal fixed field and map rollback probe");
}

#[cdk_rsx::query]
fn snapshot() -> (cdk_rsx::candid::Principal, Vec<u64>) {
    root::read(|app| app.snapshot())
}

#[cdk_rsx::query]
fn stats() -> Vec<u64> {
    let (all, retained, stable) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    vec![
        all.logical_bytes,
        all.allocated_blocks,
        all.allocated_bytes,
        all.live_resources,
        all.retired_resources,
        retained.logical_bytes,
        stable.logical_bytes,
        all.private_slots,
        all.private_slot_bytes,
        all.pool_reserved_bytes,
    ]
}
