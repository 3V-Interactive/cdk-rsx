//! Actual-IC growth policy qualification using ordinary module access.
pub mod api;
mod probe;
pub mod root;
use api::{ReadManySample, ReadSample, Sample, State, Stats, WriteSample};
use probe::Kind;

// Dispatch is outside the instruction interval; each selected operation opens
// exactly one ordinary root scope, including its normal finalization.
macro_rules! select {
    ($kind:expr, |$map:ident| $body:expr) => {
        match $kind {
            Kind::Ordinary => {
                let $map = probe::Ordinary;
                $body
            }
            Kind::Directed => {
                let $map = probe::Directed;
                $body
            }
            Kind::Interleaved(index) => {
                let $map = probe::Interleaved(index);
                $body
            }
        }
    };
}

fn timed<T>(operation: impl FnOnce() -> T) -> (u64, T) {
    let before = cdk_rsx::api::performance_counter(0);
    let value = operation();
    (cdk_rsx::api::performance_counter(0) - before, value)
}

fn validate_fill(start: u64, stride: u64, count: u32) {
    assert!(count <= 4096, "fill count exceeds 4096");
    assert!(stride > 0, "fill stride must be positive");
    if count > 0 {
        start
            .checked_add(
                u64::from(count - 1)
                    .checked_mul(stride)
                    .expect("fill stride overflow"),
            )
            .expect("fill range overflow");
    }
}

#[cdk_rsx::update]
fn fill(kind: u8, start: u64, stride: u64, count: u32) -> Sample {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    validate_fill(start, stride, count);
    let (instructions, count) = select!(kind, |map| timed(|| root::with(
        |probe| probe.fill(map, start, stride, count)
    )));
    Sample {
        instructions,
        count,
    }
}

#[cdk_rsx::update]
fn fill_trap(kind: u8, start: u64, stride: u64, count: u32) {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    validate_fill(start, stride, count);
    select!(kind, |map| root::with(
        |probe| probe.fill(map, start, stride, count)
    ));
    cdk_rsx::api::trap("intentional growth probe rollback");
}

#[cdk_rsx::update]
fn fill_interleaved(start: u64, count: u32) -> Sample {
    validate_fill(start, 1, count);
    start
        .checked_add(u64::from(count))
        .expect("interleaved range overflow");
    let (instructions, count) = timed(|| root::with(|probe| probe.fill_interleaved(start, count)));
    Sample {
        instructions,
        count,
    }
}

#[cdk_rsx::query]
fn lookup(kind: u8, key: u64, nonce: u64) -> ReadSample {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    let _ = nonce;
    let (instructions, value) = select!(kind, |map| timed(|| root::read(
        |probe| probe.lookup(map, key)
    )));
    ReadSample {
        instructions,
        value,
    }
}

#[cdk_rsx::query]
fn get_many(requests: Vec<(u8, u64)>, nonce: u64) -> ReadManySample {
    assert!(requests.len() <= 32, "get_many count exceeds 32");
    let requests = requests
        .into_iter()
        .map(|(kind, key)| (cdk_rsx::checked(Kind::parse(kind)), key))
        .collect::<Vec<_>>();
    let _ = nonce;
    let (instructions, values) = timed(|| root::read(|probe| probe.get_many(&requests)));
    ReadManySample {
        instructions,
        values,
    }
}

#[cdk_rsx::update]
fn put(kind: u8, key: u64, value: u64) -> WriteSample {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    let (instructions, inserted) = select!(kind, |map| timed(|| root::with(
        |probe| probe.put(map, key, value)
    )));
    WriteSample {
        instructions,
        inserted,
    }
}

#[cdk_rsx::update]
fn put_trap(kind: u8, key: u64, value: u64) {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    select!(kind, |map| root::with(|probe| probe.put(map, key, value)));
    cdk_rsx::api::trap("intentional growth probe rollback");
}

#[cdk_rsx::query]
fn check(kind: u8, keys: Vec<u64>) -> Vec<Option<u64>> {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    assert!(keys.len() <= 512, "check count exceeds 512");
    select!(kind, |map| root::read(|probe| probe.check(map, &keys)))
}

#[cdk_rsx::query]
fn first_keys(kind: u8, limit: u32) -> Vec<u64> {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    assert!(limit <= 1024, "first_keys limit exceeds 1024");
    select!(kind, |map| root::read(|probe| probe.first_keys(map, limit)))
}

#[cdk_rsx::query]
fn state(kind: u8) -> State {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    let (len, actual_stable, expected_len) =
        select!(kind, |map| root::read(|probe| probe.state(map)));
    let (all, retained, stable) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    State {
        len,
        actual_stable,
        expected_len,
        stats: Stats {
            physical_bytes: all.physical_bytes,
            logical_bytes: all.logical_bytes,
            live_resources: all.live_resources,
            retired_resources: all.retired_resources,
            allocated_blocks: all.allocated_blocks,
            allocated_bytes: all.allocated_bytes,
            descriptor_pages: all.descriptor_pages,
            arena_count: all.arena_count,
            allocation_groups: all.allocation_groups,
            group_reserved_bytes: all.group_reserved_bytes,
            private_slots: all.private_slots,
            private_slot_bytes: all.private_slot_bytes,
            pool_reserved_bytes: all.pool_reserved_bytes,
            retained_physical_bytes: retained.physical_bytes,
            retained_logical_bytes: retained.logical_bytes,
            stable_physical_bytes: stable.physical_bytes,
            stable_logical_bytes: stable.logical_bytes,
        },
    }
}

#[cdk_rsx::update]
fn clear(kind: u8, budget: u32) -> Sample {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    let (instructions, count) = select!(kind, |map| timed(|| root::with(
        |probe| probe.clear(map, budget)
    )));
    Sample {
        instructions,
        count,
    }
}

#[cdk_rsx::update]
fn set_expected_len(kind: u8, value: u64) {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    select!(kind, |map| root::with(
        |probe| probe.set_expected_len(map, value)
    ));
}

#[cdk_rsx::update]
fn set_expected_len_trap(kind: u8, value: u64) {
    let kind = cdk_rsx::checked(Kind::parse(kind));
    select!(kind, |map| root::with(
        |probe| probe.set_expected_len(map, value)
    ));
    cdk_rsx::api::trap("intentional growth hint rollback");
}

#[cdk_rsx::update]
fn reclaim() -> u64 {
    root::with(|probe| probe.reclaim())
}
