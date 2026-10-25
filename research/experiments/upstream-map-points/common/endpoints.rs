use ic_stable_structures::{BTreeMap, Memory};
use map_bench_protocol::{MESSAGE_BATCH, Operation, Sample, State, TRANSACTION_BATCH, ordinal};
use std::cell::RefCell;

thread_local! {
    static MAP: RefCell<BTreeMap<u64, u64, Backing>> = RefCell::new(BTreeMap::init(memory()));
}

#[ic_cdk::init]
fn init() {
    MAP.with(|_| {});
}

#[ic_cdk::update]
fn fill(keys: Vec<u64>) -> Sample {
    assert!(!keys.is_empty() && keys.len() <= MESSAGE_BATCH);
    let mut inner = 0;
    let begin = ic_cdk::api::instruction_counter();
    MAP.with(|map| {
        let mut map = map.borrow_mut();
        for batch in keys.chunks(TRANSACTION_BATCH) {
            let start = ic_cdk::api::instruction_counter();
            for key in batch {
                map.insert(*key, ordinal(*key));
            }
            inner += ic_cdk::api::instruction_counter() - start;
        }
    });
    let instructions = ic_cdk::api::instruction_counter() - begin;
    Sample {
        instructions,
        loop_instructions: inner,
        operations: keys.len() as u64,
        checked_reads: 0,
    }
}

#[ic_cdk::update]
fn measure(operation: Operation, keys: Vec<u64>) -> Sample {
    assert!(!keys.is_empty() && keys.len() <= TRANSACTION_BATCH);
    let mut flags = vec![false; keys.len()];
    let mut inner = 0;
    let begin = ic_cdk::api::instruction_counter();
    if operation.is_read() {
        MAP.with(|map| {
            let map = map.borrow();
            let start = ic_cdk::api::instruction_counter();
            for (i, key) in keys.iter().enumerate() {
                let expected = if matches!(operation, Operation::LookupMiss) {
                    None
                } else {
                    Some(ordinal(*key))
                };
                flags[i] = map.get(key) == expected;
            }
            inner = ic_cdk::api::instruction_counter() - start;
        });
    } else {
        MAP.with(|map| {
            let mut map = map.borrow_mut();
            let start = ic_cdk::api::instruction_counter();
            for key in &keys {
                match operation {
                    Operation::InsertNew => {
                        map.insert(*key, ordinal(*key));
                    }
                    Operation::Replace => {
                        map.insert(*key, ordinal(*key) + 1);
                    }
                    Operation::Delete => {
                        map.remove(key);
                    }
                    _ => unreachable!(),
                }
            }
            inner = ic_cdk::api::instruction_counter() - start;
        });
    }
    let instructions = ic_cdk::api::instruction_counter() - begin;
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

#[ic_cdk::query]
fn verify(keys: Vec<u64>, value_offset: Option<u64>) -> u64 {
    assert!(keys.len() <= MESSAGE_BATCH);
    MAP.with(|map| {
        let map = map.borrow();
        for key in &keys {
            assert_eq!(
                map.get(key),
                value_offset.map(|offset| ordinal(*key) + offset)
            );
        }
    });
    keys.len() as u64
}

#[ic_cdk::query]
fn state() -> State {
    State {
        entries: MAP.with(|map| map.borrow().len()),
        counters: vec![
            ("map_region_capacity_bytes".to_owned(), memory().size() * 65_536),
            ("map_placement_stable".to_owned(), 1),
        ],
    }
}

include!("search.rs");

ic_cdk::export_candid!();
