use cdk_rsx::{query, update};
include!("api_endpoints.rs");
use map_bench_protocol::{Operation, Sample, State};

#[update]
fn fill(keys: Vec<u64>) -> Sample {
    use map_bench_protocol::{MESSAGE_BATCH, TRANSACTION_BATCH, ordinal};
    assert!(!keys.is_empty() && keys.len() <= MESSAGE_BATCH);
    let mut inner = 0;
    let begin = cdk_rsx::api::instruction_counter();
    root::with(|app| {
        // Chunks group measurements; the whole message shares one write scope.
        for batch in keys.chunks(TRANSACTION_BATCH) {
            let start = cdk_rsx::api::instruction_counter();
            for key in batch {
                app.put(*key, ordinal(*key))?;
            }
            inner += cdk_rsx::api::instruction_counter() - start;
        }
        Ok(())
    });
    let instructions = cdk_rsx::api::instruction_counter() - begin;
    Sample {
        instructions,
        loop_instructions: inner,
        operations: keys.len() as u64,
        checked_reads: 0,
    }
}

// Point reads deliberately run as updates, matching the archived Motoko bench.
#[update]
fn measure(operation: Operation, keys: Vec<u64>) -> Sample {
    use map_bench_protocol::{TRANSACTION_BATCH, ordinal};
    assert!(!keys.is_empty() && keys.len() <= TRANSACTION_BATCH);
    let mut flags = vec![false; keys.len()];
    let mut inner = 0;
    let begin = cdk_rsx::api::instruction_counter();
    if operation.is_read() {
        root::read(|app| {
            let start = cdk_rsx::api::instruction_counter();
            for (i, key) in keys.iter().enumerate() {
                let expected = if matches!(operation, Operation::LookupMiss) {
                    None
                } else {
                    Some(ordinal(*key))
                };
                flags[i] = app.get(key)? == expected;
            }
            inner = cdk_rsx::api::instruction_counter() - start;
            Ok(())
        });
    } else {
        root::with(|app| {
            let start = cdk_rsx::api::instruction_counter();
            for key in &keys {
                match operation {
                    Operation::InsertNew => app.put(*key, ordinal(*key))?,
                    Operation::Replace => app.put(*key, ordinal(*key) + 1)?,
                    Operation::Delete => {
                        app.remove(key)?;
                    }
                    _ => unreachable!(),
                }
            }
            inner = cdk_rsx::api::instruction_counter() - start;
            Ok(())
        });
    }
    let instructions = cdk_rsx::api::instruction_counter() - begin;
    if operation.is_read() {
        assert!(flags.iter().all(|f| *f));
    }
    Sample {
        instructions,
        loop_instructions: inner,
        operations: keys.len() as u64,
        checked_reads: if operation.is_read() {
            keys.len() as u64
        } else {
            0
        },
    }
}

// Read workloads execute as updates for matched IC instruction accounting.
#[update]
fn search(request: map_bench_protocol::search::Request) -> map_bench_protocol::search::Sample {
    use map_bench_protocol::search::{
        MAX_ITEMS, Operation as SearchOperation, Sample as SearchSample,
    };
    assert!(request.operation == SearchOperation::Find || request.limit <= MAX_ITEMS);
    let mut inner = 0;
    let begin = cdk_rsx::api::instruction_counter();
    let output = root::read(|app| {
        let start = cdk_rsx::api::instruction_counter();
        let output = app.search(&request)?;
        inner = cdk_rsx::api::instruction_counter() - start;
        Ok(output)
    });
    let instructions = cdk_rsx::api::instruction_counter() - begin;
    SearchSample {
        instructions,
        loop_instructions: inner,
        output,
    }
}

#[query]
fn verify(keys: Vec<u64>, value_offset: Option<u64>) -> u64 {
    use map_bench_protocol::{MESSAGE_BATCH, ordinal};
    assert!(keys.len() <= MESSAGE_BATCH);
    root::read(|app| {
        for key in &keys {
            assert_eq!(
                app.get(key)?,
                value_offset.map(|offset| ordinal(*key) + offset)
            );
        }
        Ok(keys.len() as u64)
    })
}

#[query]
fn state() -> State {
    let (entries, placement) = root::read(|app| Ok((app.len()?, app.storage()?)));
    let (s, r, t) = cdk_rsx::checked(cdk_rsx::storage_statistics());
    let counters = vec![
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
            "map_placement_stable",
            u64::from(placement == cdk_rsx_store::Storage::Stable),
        ),
        ("retained_exposed_bytes", r.physical_bytes),
        ("stable_capacity_bytes", t.physical_bytes),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value))
    .collect();
    State {
        entries: Some(entries),
        counters,
    }
}
