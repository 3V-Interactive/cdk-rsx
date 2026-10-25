pub mod probe;
pub mod root;

#[cdk_rsx::update]
fn populate(kind: u8, width: u8, start: u64, end: u64, middle: u64) -> Vec<u8> {
    assert!(start <= end && end - start <= 512 && end <= 100_000);
    let target = cdk_rsx::checked(probe::prepare(kind, width, &[]));
    root::with(|app| app.populate(&target, start, end, middle))
}

/// 0=get, 1=edit, 2=Map replace, 3=iteration. Transport and ID decode are untimed.
#[cdk_rsx::update]
fn measure(kind: u8, width: u8, op: u8, key: u64, limit: u64, id: Vec<u8>) -> Vec<u64> {
    assert!(op <= 3 && limit <= 100_000 && key <= 100_000 && !(kind == 1 && op == 2));
    let target = cdk_rsx::checked(probe::prepare(kind, width, &id));
    let mut inner = 0;
    let begin = cdk_rsx::api::instruction_counter();
    let output = if op == 0 || op == 3 {
        root::read(|app| {
            let start = cdk_rsx::api::instruction_counter();
            let output = app.read(&target, op, key, limit)?;
            inner = cdk_rsx::api::instruction_counter() - start;
            Ok(output)
        })
    } else {
        root::with(|app| {
            let start = cdk_rsx::api::instruction_counter();
            let output = app.write(&target, op, key, key + 100_000)?;
            inner = cdk_rsx::api::instruction_counter() - start;
            Ok(output)
        })
    };
    let body = cdk_rsx::api::instruction_counter() - begin;
    vec![body, inner, output.0, output.1]
}

#[cdk_rsx::query]
fn check(kind: u8, width: u8, key: u64, id: Vec<u8>) -> u64 {
    let target = cdk_rsx::checked(probe::prepare(kind, width, &id));
    root::read(|app| Ok(app.read(&target, 0, key, 0)?.1))
}

#[cdk_rsx::update]
fn restore(kind: u8, width: u8, key: u64, id: Vec<u8>) {
    let target = cdk_rsx::checked(probe::prepare(kind, width, &id));
    root::with(|app| app.write(&target, 2, key, key));
}

#[cdk_rsx::query]
fn state() -> Vec<(String, u64)> {
    let (s, r, t) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    [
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
        ("retained_exposed_bytes", r.physical_bytes),
        ("stable_capacity_bytes", t.physical_bytes),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect()
}
