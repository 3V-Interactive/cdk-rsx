//! Byte-key oracles use std::BTreeMap's unsigned lexicographic order.
use super::Case;
use super::new_common::*;
use map_bench_protocol::api::{Output, Request, checksum_step};
use std::collections::BTreeMap;

fn pairs(entries: impl IntoIterator<Item = (Vec<u8>, u64)>) -> Output {
    let mut out = Output::default();
    for (key, value) in entries {
        out.ids.push(key);
        out.values.push(Some(value));
    }
    out
}
fn numeric(entries: impl IntoIterator<Item = u64>) -> Output {
    pairs(
        entries
            .into_iter()
            .map(|key| (key.to_be_bytes().to_vec(), key)),
    )
}
fn digest(entries: impl IntoIterator<Item = u64>, pairs: bool) -> Output {
    let mut out = Output::default();
    for key in entries {
        out.checksum = checksum_step(out.checksum, key);
        if pairs {
            out.checksum = checksum_step(out.checksum, key);
        }
        out.visited += 1;
    }
    out
}
fn corpus() -> BTreeMap<Vec<u8>, u64> {
    let mut keys = vec![
        vec![],
        b"tenant".to_vec(),
        b"tenant/".to_vec(),
        b"tenant/region/".to_vec(),
        vec![0],
        vec![255],
        vec![255, 0],
        b"tenant/region/A/inventory/".to_vec(),
    ];
    for branch in b'A'..=b'H' {
        for suffix in b'0'..=b'2' {
            let mut key = b"tenant/region/".to_vec();
            key.push(branch);
            key.extend_from_slice(b"/inventory/common-name-with-a-long-shared-prefix/");
            key.push(suffix);
            keys.push(key);
        }
    }
    keys.into_iter()
        .enumerate()
        .map(|(index, key)| (key, 1000 + index as u64))
        .collect()
}
fn prepared(mut case: Case, corpus: &BTreeMap<Vec<u8>, u64>) -> Case {
    let mut prepare = Request::new("prepare_corpus");
    for (key, value) in corpus {
        prepare.ids.push(key.clone());
        prepare.keys.push(*value);
    }
    case.prepare.push(step(prepare, Output::default()));
    case
}

pub fn cases(size: u64, _ids: &[Vec<u8>]) -> Vec<Case> {
    let mut result = vec![
        case(
            "len",
            &["RadixMap::len"],
            true,
            Request::new("len"),
            values([Some(size)]),
            size,
            1,
            "calls",
        ),
        case(
            "is_empty",
            &["RadixMap::is_empty"],
            true,
            Request::new("is_empty"),
            values([Some(0)]),
            size,
            1,
            "calls",
        ),
        case(
            "storage",
            &["RadixMap::storage"],
            true,
            Request::new("storage"),
            Output {
                visited: 1,
                ..Output::default()
            },
            size,
            1,
            "calls",
        ),
        case(
            "first",
            &["RadixMap::first"],
            true,
            Request::new("first"),
            numeric([0]),
            size,
            1,
            "calls",
        ),
        case(
            "last",
            &["RadixMap::last"],
            true,
            Request::new("last"),
            numeric([size - 1]),
            size,
            1,
            "calls",
        ),
    ];
    for (name, operation, methods, key) in [
        ("get_hit_single", "get", &["RadixMap::get"][..], size / 2),
        ("get_miss_single", "get", &["RadixMap::get"][..], size),
        (
            "contains_key_hit",
            "contains_key",
            &["RadixMap::contains_key"][..],
            size / 2,
        ),
        (
            "contains_key_miss",
            "contains_key",
            &["RadixMap::contains_key"][..],
            size,
        ),
    ] {
        let found = (key < size).then_some(key);
        result.push(case(
            name,
            methods,
            true,
            request(operation, vec![key], 0, 0),
            values([if operation == "contains_key" {
                Some(u64::from(found.is_some()))
            } else {
                found
            }]),
            size,
            1,
            "calls",
        ));
    }
    let keys = spread(size);
    result.push(case(
        "get_hit_batch32",
        &["RadixMap::get"],
        true,
        request("get", keys.clone(), 0, 0),
        values(keys.iter().copied().map(Some)),
        size,
        32,
        "keys",
    ));
    result.push(case(
        "get_miss_batch32",
        &["RadixMap::get"],
        true,
        request("get", (size..size + 32).collect(), 0, 0),
        values([None; 32]),
        size,
        32,
        "keys",
    ));
    for (name, key) in [
        ("longest_prefix_hit", size / 2),
        ("longest_prefix_miss", size),
    ] {
        let mut req = Request::new("longest_prefix");
        req.bytes = key.to_be_bytes().to_vec();
        req.bytes.extend_from_slice(b"/child");
        result.push(case(
            name,
            &["RadixMap::longest_prefix"],
            true,
            req,
            numeric((key < size).then_some(key)),
            size,
            1,
            "calls",
        ));
    }
    result.push(case(
        "page_first32",
        &["RadixMap::page"],
        true,
        request("page", vec![], 0, 32),
        numeric(0..32),
        size,
        32,
        "entries",
    ));
    let after = size * 3 / 4;
    let mut req = request("page", vec![], 0, 32);
    req.ids.push(after.to_be_bytes().to_vec());
    let end = (after + 33).min(size);
    result.push(case(
        "page_seek75_next32",
        &["RadixMap::page"],
        true,
        req,
        numeric(after + 1..end),
        size,
        end - after - 1,
        "entries",
    ));
    let lower = size * 3 / 4;
    let upper = (lower + 32).min(size);
    result.push(case(
        "range_seek75_page32",
        &["RadixMap::range"],
        true,
        request("range", vec![upper], lower, 32),
        numeric(lower..upper),
        size,
        upper - lower,
        "entries",
    ));
    let group = (size / 2) & !255;
    let group_end = (group + 256).min(size);
    let mut req = request("prefix", vec![], 0, 32);
    req.bytes = group.to_be_bytes()[..7].to_vec();
    let count = (group_end - group).min(32);
    result.push(case(
        "prefix_page32",
        &["RadixMap::prefix"],
        true,
        req,
        numeric(group..group + count),
        size,
        count,
        "entries",
    ));
    let mut req = request("prefix", vec![], 0, 32);
    req.bytes = vec![255];
    result.push(case(
        "prefix_miss",
        &["RadixMap::prefix"],
        true,
        req,
        Output::default(),
        size,
        1,
        "calls",
    ));
    for (name, operation, methods, paired) in [
        (
            "iter_full",
            "iter",
            &["RadixMap::iter", "RadixIter::next"][..],
            true,
        ),
        (
            "keys_full",
            "keys",
            &["RadixMap::keys", "RadixKeys::next"][..],
            false,
        ),
        (
            "values_full",
            "values",
            &["RadixMap::values", "RadixValues::next"][..],
            false,
        ),
        (
            "try_next_full",
            "try_next",
            &["RadixMap::iter", "RadixIter::try_next"][..],
            true,
        ),
        (
            "try_next_key_full",
            "try_next_key",
            &["RadixMap::iter", "RadixIter::try_next_key"][..],
            false,
        ),
        (
            "cursor_keys_full",
            "cursor_keys",
            &["RadixMap::iter", "RadixIter::keys", "RadixKeys::next"][..],
            false,
        ),
        (
            "cursor_values_full",
            "cursor_values",
            &["RadixMap::iter", "RadixIter::values", "RadixValues::next"][..],
            false,
        ),
        (
            "keys_try_next_full",
            "keys_try_next",
            &["RadixMap::keys", "RadixKeys::try_next"][..],
            false,
        ),
        (
            "values_try_next_full",
            "values_try_next",
            &["RadixMap::values", "RadixValues::try_next"][..],
            false,
        ),
    ] {
        result.push(case(
            name,
            methods,
            true,
            request(operation, vec![], 0, size),
            digest(0..size, paired),
            size,
            size,
            "entries",
        ));
    }
    result.push(case(
        "iter_prefix32",
        &["RadixMap::iter", "RadixIter::next"],
        true,
        request("iter", vec![], 0, 32),
        digest(0..32, true),
        size,
        32,
        "entries",
    ));
    result.push(case(
        "range_iter_seek75_page32",
        &["RadixMap::range_iter", "RadixIter::next"],
        true,
        request("range_iter", vec![upper], lower, 32),
        digest(lower..upper, true),
        size,
        upper - lower,
        "entries",
    ));
    let mut req = request("prefix_iter", vec![], 0, 256);
    req.bytes = group.to_be_bytes()[..7].to_vec();
    result.push(case(
        "prefix_iter_group",
        &["RadixMap::prefix_iter", "RadixIter::next"],
        true,
        req,
        digest(group..group_end, true),
        size,
        group_end - group,
        "entries",
    ));
    for (name, operation, methods, key) in [
        (
            "put_existing_single",
            "put",
            &["RadixMap::put"][..],
            size / 2,
        ),
        ("put_new_single", "put", &["RadixMap::put"][..], size),
        (
            "insert_existing_single",
            "insert",
            &["RadixMap::insert"][..],
            size / 2,
        ),
        (
            "insert_new_single",
            "insert",
            &["RadixMap::insert"][..],
            size,
        ),
        (
            "swap_existing_single",
            "swap",
            &["RadixMap::swap"][..],
            size / 2,
        ),
        ("swap_new_single", "swap", &["RadixMap::swap"][..], size),
        ("edit_hit_single", "edit", &["RadixMap::edit"][..], size / 2),
        (
            "remove_hit_single",
            "remove",
            &["RadixMap::remove"][..],
            size / 2,
        ),
        (
            "remove_miss_single",
            "remove",
            &["RadixMap::remove"][..],
            size,
        ),
        ("take_hit_single", "take", &["RadixMap::take"][..], size / 2),
        ("take_miss_single", "take", &["RadixMap::take"][..], size),
    ] {
        let present = key < size;
        let removed = matches!(operation, "remove" | "take");
        let output = match operation {
            "put" => Output::default(),
            "insert" => values([Some(u64::from(!present))]),
            "remove" => values([Some(u64::from(present))]),
            "edit" => values([Some(key + 7)]),
            _ => values([present.then_some(key)]),
        };
        let len = size - u64::from(present && removed) + u64::from(!present && !removed);
        result.push(checked(
            case(
                name,
                methods,
                false,
                request(operation, vec![key], 7, 0),
                output,
                len,
                1,
                "calls",
            ),
            vec![key],
            vec![(!removed).then_some(key + 7)],
        ));
    }
    let keys: Vec<_> = (size..size + 32).collect();
    result.push(checked(
        case(
            "insert_new_batch32",
            &["RadixMap::insert"],
            false,
            request("insert", keys.clone(), 7, 0),
            values([Some(1); 32]),
            size + 32,
            32,
            "entries",
        ),
        keys.clone(),
        keys.into_iter().map(|key| Some(key + 7)).collect(),
    ));
    let mut clear = case(
        "clear_all_bounded",
        &["RadixMap::clear"],
        false,
        Request::new("clear"),
        Output::default(),
        0,
        size,
        "entries",
    );
    clear.steps = clear_steps(size, 1024);
    clear
        .checks
        .push(step(Request::new("is_empty"), values([Some(1)])));
    result.push(checked(clear, spread(size), vec![None; 32]));
    result.push(checked(
        case(
            "clear_step32",
            &["RadixMap::clear"],
            false,
            request("clear", vec![], 0, 32),
            values([Some(32)]),
            size - 32,
            32,
            "entries",
        ),
        vec![0, size - 1],
        vec![None, Some(size - 1)],
    ));
    let mut new = case(
        "new_empty",
        &["RadixMap::new"],
        false,
        Request::new("new_empty"),
        values([Some(0)]),
        size,
        1,
        "calls",
    );
    new.checks
        .push(step(Request::new("scratch"), values([Some(0)])));
    result.push(new);
    // A fixed, separately attached 32-key diagnostic corpus: long common paths,
    // eight-way branching, proper-prefix values, empty key and non-UTF8 bytes.
    let corpus = corpus();
    let prefix = b"tenant/region/".to_vec();
    let selected: Vec<_> = corpus
        .iter()
        .filter(|(key, _)| key.starts_with(&prefix))
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    let mut req = request("corpus_prefix", vec![], 0, 64);
    req.bytes = prefix.clone();
    result.push(prepared(
        case(
            "corpus32_prefix_branching",
            &["RadixMap::prefix"],
            true,
            req,
            pairs(selected.clone()),
            size,
            selected.len() as u64,
            "auxiliary entries",
        ),
        &corpus,
    ));
    let continuation = selected[5].0.clone();
    let mut req = request("corpus_prefix", vec![], 0, 64);
    req.bytes = prefix.clone();
    req.ids.push(continuation.clone());
    let continued: Vec<_> = selected
        .into_iter()
        .filter(|(key, _)| key > &continuation)
        .collect();
    result.push(prepared(
        case(
            "corpus32_prefix_continuation",
            &["RadixMap::prefix"],
            true,
            req,
            pairs(continued.clone()),
            size,
            continued.len() as u64,
            "auxiliary entries",
        ),
        &corpus,
    ));
    let key = corpus
        .keys()
        .find(|key| key.ends_with(b"prefix/1"))
        .unwrap()
        .clone();
    let mut req = Request::new("corpus_longest_prefix");
    req.bytes = key.clone();
    req.bytes.extend_from_slice(b"/descendant");
    result.push(prepared(
        case(
            "corpus32_longest_prefix",
            &["RadixMap::longest_prefix"],
            true,
            req,
            pairs([(key.clone(), corpus[&key])]),
            size,
            1,
            "calls",
        ),
        &corpus,
    ));
    let mut req = request("corpus_get_bytes", vec![], 0, 0);
    req.ids = vec![vec![], vec![255, 0], b"absent".to_vec()];
    let out = values(req.ids.iter().map(|key| corpus.get(key).copied()));
    result.push(prepared(
        case(
            "corpus32_binary_and_empty_keys",
            &["RadixMap::get"],
            true,
            req,
            out,
            size,
            3,
            "keys",
        ),
        &corpus,
    ));
    let low = b"tenant/region/B".to_vec();
    let high = b"tenant/region/G".to_vec();
    let selected: Vec<_> = corpus
        .range(low.clone()..high.clone())
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    let mut req = request("corpus_range_bytes", vec![], 0, 64);
    req.ids = vec![low, high];
    result.push(prepared(
        case(
            "corpus32_range",
            &["RadixMap::range"],
            true,
            req,
            pairs(selected.clone()),
            size,
            selected.len() as u64,
            "auxiliary entries",
        ),
        &corpus,
    ));
    result
}
