use cdk_rsx::{query, update};
use map_insert_profile_protocol::{Phase, Request, Sample, State, Trace, MemoryEvent, FILL_BATCH, ordinal};
pub mod root;
mod map_service;

#[update]
fn fill(keys: Vec<u64>) -> u64 {
    assert!(!keys.is_empty() && keys.len() <= FILL_BATCH);
    root::with(|app| {
        for key in &keys { app.put(*key, ordinal(*key))?; }
        Ok(keys.len() as u64)
    })
}

#[update]
fn measure(request: Request) -> Sample {
    assert!(request.keys.len() <= 128);
    cdk_rsx_store::profile::prepare();
    cdk_rsx_store::profile_memory::prepare();
    if !request.warm_read {
        cdk_rsx_store::profile::start();
        cdk_rsx_store::profile_memory::start();
    }
    let start = cdk_rsx::api::instruction_counter();
    let mut sample = {
        let _body = cdk_rsx_store::profile::Span::enter(cdk_rsx_store::profile::Phase::EndpointBody);
        root::with(|app| app.probe(&request))
    };
    sample.body = cdk_rsx::api::instruction_counter() - start;
    cdk_rsx_store::profile_memory::stop();
    let profile = cdk_rsx_store::profile::finish();
    sample.phases = profile.phases.into_iter().map(|p| Phase {
        name: p.name.to_owned(), calls: p.calls, inclusive: p.inclusive, exclusive: p.exclusive,
    }).collect();
    sample.operation_phases = profile.operation_phases.into_iter().map(|p| Phase {
        name: p.name.to_owned(), calls: p.calls, inclusive: p.inclusive, exclusive: p.exclusive,
    }).collect();
    sample.profile_total = profile.total;
    sample.profile_spans = profile.spans;
    sample.profile_max_depth = profile.max_depth;
    sample.profile_overflow = profile.overflow;
    sample.profile_unfinished_depth = profile.unfinished_depth;
    sample.profile_buffer_address = profile.buffer_address;
    sample.profile_buffer_bytes = profile.buffer_bytes;
    if cfg!(feature = "trace") {
        let trace = cdk_rsx_store::profile_memory::snapshot();
        sample.trace = Some(Trace {
            dropped: trace.dropped, buffer_address: trace.buffer_address, buffer_bytes: trace.buffer_bytes,
            events: trace.events.into_iter().map(|e| MemoryEvent {
                kind: e.kind, phase: e.phase, offset: e.offset, len: e.len,
                native_address: e.native_address, other_address: e.other_address,
                start_instructions: e.start_instructions, instructions: e.instructions,
            }).collect(),
        });
    }
    sample
}

#[query]
fn verify(keys: Vec<u64>) -> Vec<Option<u64>> {
    assert!(keys.len() <= FILL_BATCH);
    root::read(|app| keys.iter().map(|key| app.get(key)).collect())
}

#[query]
fn shape(keys: Vec<u64>) -> Vec<(u64,u64,u64)> {
    assert!(keys.len() <= 128);
    root::read(|app| keys.iter().map(|key| app.shape(key)).collect())
}

#[query]
fn state() -> State {
    let (entries, placement) = root::read(|app| Ok((app.len()?, app.storage()?)));
    let (s, r, t) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    State { entries, placement: format!("{placement:?}"), counters: vec![
        ("store_exposed_bytes".into(), s.physical_bytes),
        ("allocated_block_bytes".into(), s.allocated_bytes),
        ("allocated_blocks".into(), s.allocated_blocks),
        ("private_slots".into(), s.private_slots),
        ("private_slot_bytes".into(), s.private_slot_bytes),
        ("pool_reserved_bytes".into(), s.pool_reserved_bytes),
        ("live_resources".into(), s.live_resources),
        ("retired_resources".into(), s.retired_resources),
        ("group_reserved_bytes".into(), s.group_reserved_bytes),
        ("retained_exposed_bytes".into(), r.physical_bytes),
        ("stable_capacity_bytes".into(), t.physical_bytes),
    ] }
}
