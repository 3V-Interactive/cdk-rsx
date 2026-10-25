//! Approximate membership oracle: inserted values must be present; absent-query
//! positives are observations, not errors or claims of exact cardinality.
use super::Case;
use super::bloom_model::Model;
use super::new_common::*;
use map_bench_protocol::api::{Output, Request};

pub fn cases(size: u64, _ids: &[Vec<u8>]) -> Vec<Case> {
    let model = Model::populated(size);
    let mut result = vec![
        case(
            "capacity",
            &["BloomFilter::capacity"],
            true,
            Request::new("capacity"),
            values([Some(size)]),
            size,
            1,
            "calls",
        ),
        case(
            "is_empty_populated",
            &["BloomFilter::is_empty"],
            true,
            Request::new("is_empty"),
            values([Some(0)]),
            size,
            1,
            "calls",
        ),
        case(
            "contains_hit_single",
            &["BloomFilter::contains"],
            true,
            request("contains", vec![size / 2], 0, 0),
            values([Some(1)]),
            size,
            1,
            "queries",
        ),
        case(
            "contains_hit_batch32",
            &["BloomFilter::contains"],
            true,
            request("contains", spread(size), 0, 0),
            values([Some(1); 32]),
            size,
            32,
            "queries",
        ),
    ];
    for (name, count) in [
        ("contains_miss_single", 1),
        ("contains_miss_batch32", 32),
        ("contains_miss_batch4096", 4096),
    ] {
        let absent = case(
            name,
            &["BloomFilter::contains"],
            true,
            request("contains", (size..size + count).collect(), 0, 0),
            values((size..size + count).map(|key| Some(u64::from(model.contains(key))))),
            size,
            count,
            "absent queries",
        );
        result.push(absent);
    }
    result.push(case(
        "info",
        &["BloomFilter::info"],
        true,
        Request::new("info"),
        values(model.info().map(Some)),
        size,
        1,
        "calls",
    ));
    result.push(case(
        "insert_duplicate_single",
        &["BloomFilter::insert"],
        false,
        request("insert", vec![size / 2], 0, 0),
        values([Some(0)]),
        size,
        1,
        "insertions",
    ));
    let mut novel = case(
        "insert_new_single",
        &["BloomFilter::insert"],
        false,
        request("insert", vec![size], 0, 0),
        values([Some(u64::from(!model.contains(size)))]),
        size,
        1,
        "insertions",
    );
    novel.checks.push(step(
        request("contains", vec![size], 0, 0),
        values([Some(1)]),
    ));
    result.push(novel);
    result.push(case(
        "extend_duplicates32",
        &["BloomFilter::extend"],
        false,
        request("extend", spread(size), 0, 0),
        values([Some(0)]),
        size,
        32,
        "insertions",
    ));
    let mut extended = Model::populated(size);
    let changed = (size..size + 32)
        .filter(|key| extended.insert(*key))
        .count() as u64;
    let mut extend = case(
        "extend_new32",
        &["BloomFilter::extend"],
        false,
        request("extend", (size..size + 32).collect(), 0, 0),
        values([Some(changed)]),
        size,
        32,
        "insertions",
    );
    extend.checks.push(step(
        request("contains", (size..size + 32).collect(), 0, 0),
        values([Some(1); 32]),
    ));
    extend.checks.push(step(
        Request::new("info"),
        values(extended.info().map(Some)),
    ));
    result.push(extend);
    let mut clear = case(
        "clear",
        &["BloomFilter::clear"],
        false,
        Request::new("clear"),
        Output::default(),
        size,
        1,
        "calls",
    );
    clear
        .checks
        .push(step(Request::new("is_empty"), values([Some(1)])));
    clear.checks.push(step(
        request("contains", spread(size), 0, 0),
        values([Some(0); 32]),
    ));
    let mut cleared_info = model.info();
    cleared_info[2] = 0;
    clear
        .checks
        .push(step(Request::new("info"), values(cleared_info.map(Some))));
    result.push(clear);
    let mut empty = case(
        "is_empty_cleared",
        &["BloomFilter::is_empty"],
        true,
        Request::new("is_empty"),
        values([Some(1)]),
        size,
        1,
        "calls",
    );
    empty
        .prepare
        .push(step(Request::new("clear"), Output::default()));
    result.push(empty);
    let mut first = case(
        "insert_after_clear",
        &["BloomFilter::insert"],
        false,
        request("insert", vec![size], 0, 0),
        values([Some(1)]),
        size,
        1,
        "insertions",
    );
    first
        .prepare
        .push(step(Request::new("clear"), Output::default()));
    first.checks.push(step(
        request("contains", vec![size], 0, 0),
        values([Some(1)]),
    ));
    first
        .checks
        .push(step(Request::new("is_empty"), values([Some(0)])));
    result.push(first);
    for (name, methods, req) in [
        (
            "new_empty",
            &["BloomFilter::new"][..],
            Request::new("new_empty"),
        ),
        (
            "with_config",
            &["BloomConfig::new", "BloomFilter::with_config"][..],
            request("with_config", vec![], 17, 16),
        ),
    ] {
        let mut new = case(
            name,
            methods,
            false,
            req,
            values([Some(size)]),
            size,
            1,
            "calls",
        );
        new.checks
            .push(step(Request::new("scratch"), values([Some(size), Some(1)])));
        let bits_per_item = if name == "with_config" { 16 } else { 12 };
        let blocks = (size * bits_per_item).div_ceil(256);
        let seed = if name == "with_config" { 17 } else { 0 };
        new.checks.push(step(
            Request::new("scratch_info"),
            values([size, blocks * 256, 0, blocks, seed].map(Some)),
        ));
        result.push(new);
    }
    result
}
