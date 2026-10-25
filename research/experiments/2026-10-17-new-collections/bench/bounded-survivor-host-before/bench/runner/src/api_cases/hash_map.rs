//! Independent numeric model; no persistent hashing algorithm is reused here.
use super::Case;
use super::new_common::*;
use map_bench_protocol::api::{Output, Request};

pub fn cases(size: u64, _ids: &[Vec<u8>]) -> Vec<Case> {
    let mut result = vec![
        case(
            "len",
            &["HashMap::len"],
            true,
            Request::new("len"),
            values([Some(size)]),
            size,
            1,
            "calls",
        ),
        case(
            "is_empty",
            &["HashMap::is_empty"],
            true,
            Request::new("is_empty"),
            values([Some(0)]),
            size,
            1,
            "calls",
        ),
        case(
            "storage",
            &["HashMap::storage"],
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
    ];
    for (name, operation, methods, key) in [
        ("get_hit_single", "get", &["HashMap::get"][..], size / 2),
        ("get_miss_single", "get", &["HashMap::get"][..], size),
        (
            "contains_key_hit",
            "contains_key",
            &["HashMap::contains_key"][..],
            size / 2,
        ),
        (
            "contains_key_miss",
            "contains_key",
            &["HashMap::contains_key"][..],
            size,
        ),
        (
            "get_key_value_hit",
            "get_key_value",
            &["HashMap::get_key_value"][..],
            size / 2,
        ),
        (
            "get_key_value_miss",
            "get_key_value",
            &["HashMap::get_key_value"][..],
            size,
        ),
    ] {
        let found = (key < size).then_some(key);
        let mut output = values([if operation == "contains_key" {
            Some(u64::from(found.is_some()))
        } else {
            found
        }]);
        if operation == "get_key_value" {
            output.ids.push(if found.is_some() {
                key.to_le_bytes().to_vec()
            } else {
                vec![]
            });
        }
        result.push(case(
            name,
            methods,
            true,
            request(operation, vec![key], 0, 0),
            output,
            size,
            1,
            "calls",
        ));
    }
    let keys = spread(size);
    result.push(case(
        "get_hit_batch32",
        &["HashMap::get"],
        true,
        request("get", keys.clone(), 0, 0),
        values(keys.iter().copied().map(Some)),
        size,
        32,
        "keys",
    ));
    result.push(case(
        "get_miss_batch32",
        &["HashMap::get"],
        true,
        request("get", (size..size + 32).collect(), 0, 0),
        values([None; 32]),
        size,
        32,
        "keys",
    ));
    for (name, operation, methods, pairs) in [
        (
            "iter_full",
            "iter",
            &["HashMap::iter", "HashMapCursor::next"][..],
            true,
        ),
        (
            "keys_full",
            "keys",
            &["HashMap::keys", "HashMapKeys::next"][..],
            false,
        ),
        (
            "values_full",
            "values",
            &["HashMap::values", "HashMapValues::next"][..],
            false,
        ),
        (
            "try_next_full",
            "try_next",
            &["HashMap::iter", "HashMapCursor::try_next"][..],
            true,
        ),
        (
            "try_next_key_full",
            "try_next_key",
            &["HashMap::iter", "HashMapCursor::try_next_key"][..],
            false,
        ),
        (
            "cursor_keys_full",
            "cursor_keys",
            &["HashMap::iter", "HashMapCursor::keys", "HashMapKeys::next"][..],
            false,
        ),
        (
            "cursor_values_full",
            "cursor_values",
            &[
                "HashMap::iter",
                "HashMapCursor::values",
                "HashMapValues::next",
            ][..],
            false,
        ),
        (
            "keys_try_next_full",
            "keys_try_next",
            &["HashMap::keys", "HashMapKeys::try_next"][..],
            false,
        ),
        (
            "values_try_next_full",
            "values_try_next",
            &["HashMap::values", "HashMapValues::try_next"][..],
            false,
        ),
        (
            "for_each_full",
            "for_each",
            &["HashMap::for_each"][..],
            true,
        ),
        ("fold_full", "fold", &["HashMap::fold"][..], true),
    ] {
        result.push(case(
            name,
            methods,
            true,
            request(operation, vec![], 0, size),
            sum(size, pairs),
            size,
            size,
            "entries",
        ));
    }
    let mut prefix = case(
        "iter_prefix32",
        &["HashMap::iter", "HashMapCursor::next"],
        true,
        request("iter_prefix", vec![], 0, 32),
        values([None; 32]),
        size,
        32,
        "entries",
    );
    prefix.steps[0].expected.numeric_pairs_upper = Some(size);
    result.push(prefix);
    for (name, operation, methods, target) in [
        ("find_hit", "find", &["HashMap::find"][..], size / 2),
        ("find_miss", "find", &["HashMap::find"][..], size),
        ("any_true", "any", &["HashMap::any"][..], size / 2),
        ("any_false", "any", &["HashMap::any"][..], size),
        ("all_true", "all", &["HashMap::all"][..], size),
        ("all_false", "all", &["HashMap::all"][..], size / 2),
    ] {
        let output = match operation {
            "find" if target < size => Output {
                ids: vec![target.to_le_bytes().to_vec()],
                values: vec![Some(target)],
                ..Output::default()
            },
            "find" => Output::default(),
            "any" => values([Some(u64::from(target < size))]),
            _ => values([Some(u64::from(target >= size))]),
        };
        result.push(case(
            name,
            methods,
            true,
            request(operation, vec![], target, 0),
            output,
            size,
            1,
            "calls",
        ));
    }
    for (name, operation, methods, key) in [
        (
            "put_existing_single",
            "put",
            &["HashMap::put"][..],
            size / 2,
        ),
        ("put_new_single", "put", &["HashMap::put"][..], size),
        (
            "insert_existing_single",
            "insert",
            &["HashMap::insert"][..],
            size / 2,
        ),
        (
            "insert_new_single",
            "insert",
            &["HashMap::insert"][..],
            size,
        ),
        (
            "swap_existing_single",
            "swap",
            &["HashMap::swap"][..],
            size / 2,
        ),
        ("swap_new_single", "swap", &["HashMap::swap"][..], size),
        (
            "replace_hit_single",
            "replace",
            &["HashMap::replace"][..],
            size / 2,
        ),
        (
            "replace_miss_single",
            "replace",
            &["HashMap::replace"][..],
            size,
        ),
        ("edit_hit_single", "edit", &["HashMap::edit"][..], size / 2),
        ("edit_miss_single", "edit", &["HashMap::edit"][..], size),
        (
            "upsert_existing_single",
            "upsert",
            &["HashMap::upsert"][..],
            size / 2,
        ),
        (
            "upsert_new_single",
            "upsert",
            &["HashMap::upsert"][..],
            size,
        ),
        (
            "remove_hit_single",
            "remove",
            &["HashMap::remove"][..],
            size / 2,
        ),
        (
            "remove_miss_single",
            "remove",
            &["HashMap::remove"][..],
            size,
        ),
        ("take_hit_single", "take", &["HashMap::take"][..], size / 2),
        ("take_miss_single", "take", &["HashMap::take"][..], size),
    ] {
        let present = key < size;
        let removed = matches!(operation, "remove" | "take");
        let inserts = matches!(operation, "put" | "insert" | "swap" | "upsert");
        let output = match operation {
            "put" => Output::default(),
            "remove" => values([Some(u64::from(present))]),
            "insert" | "upsert" => values([Some(u64::from(!present))]),
            "edit" => values([present.then_some(key + 7)]),
            _ => values([present.then_some(key)]),
        };
        let expected = (!removed && (present || inserts)).then_some(key + 7);
        let len = size - u64::from(present && removed) + u64::from(!present && inserts);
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
            vec![expected],
        ));
    }
    for (name, operation, methods) in [
        ("extend_mixed32", "extend", &["HashMap::extend"][..]),
        (
            "try_extend_mixed32",
            "try_extend",
            &["HashMap::try_extend"][..],
        ),
    ] {
        let keys: Vec<_> = (0..16).chain(size..size + 16).collect();
        result.push(checked(
            case(
                name,
                methods,
                false,
                request(operation, keys.clone(), 7, 0),
                values([Some(16)]),
                size + 16,
                32,
                "entries",
            ),
            keys.clone(),
            keys.into_iter().map(|key| Some(key + 7)).collect(),
        ));
    }
    let keys: Vec<_> = (size..size + 32).collect();
    result.push(checked(
        case(
            "insert_new_batch32",
            &["HashMap::insert"],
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
    result.push(checked(
        case(
            "insert_partition_boundary_probe",
            &["HashMap::insert"],
            false,
            request("insert", vec![100_123], 0, 0),
            values([Some(1)]),
            size + 1,
            1,
            "calls",
        ),
        vec![100_123],
        vec![Some(100_123)],
    ));
    let mut clear = case(
        "clear_all_bounded",
        &["HashMap::clear"],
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
    result.push(checked_survivors(
        case(
            "clear_step32",
            &["HashMap::clear"],
            false,
            request("clear", vec![], 0, 32),
            values([Some(32)]),
            size - 32,
            32,
            "entries",
        ),
        size,
        32,
        true,
    ));
    let mut new = case(
        "new_empty",
        &["HashMap::new"],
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
    result
}
