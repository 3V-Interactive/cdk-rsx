//! Host membership oracle, independent of the persistent hash table.
use super::Case;
use super::new_common::*;
use map_bench_protocol::api::{Output, Request};

pub fn cases(size: u64, _ids: &[Vec<u8>]) -> Vec<Case> {
    let mut result = vec![
        case(
            "len",
            &["HashSet::len"],
            true,
            Request::new("len"),
            values([Some(size)]),
            size,
            1,
            "calls",
        ),
        case(
            "is_empty",
            &["HashSet::is_empty"],
            true,
            Request::new("is_empty"),
            values([Some(0)]),
            size,
            1,
            "calls",
        ),
        case(
            "storage",
            &["HashSet::storage"],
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
        ("get_hit_single", "get", &["HashSet::get"][..], size / 2),
        ("get_miss_single", "get", &["HashSet::get"][..], size),
        (
            "contains_hit_single",
            "contains",
            &["HashSet::contains"][..],
            size / 2,
        ),
        (
            "contains_miss_single",
            "contains",
            &["HashSet::contains"][..],
            size,
        ),
    ] {
        let found = (key < size).then_some(key);
        let output = values([if operation == "contains" {
            Some(u64::from(found.is_some()))
        } else {
            found
        }]);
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
        "contains_hit_batch32",
        &["HashSet::contains"],
        true,
        request("contains", keys.clone(), 0, 0),
        values([Some(1); 32]),
        size,
        32,
        "keys",
    ));
    result.push(case(
        "contains_miss_batch32",
        &["HashSet::contains"],
        true,
        request("contains", (size..size + 32).collect(), 0, 0),
        values([Some(0); 32]),
        size,
        32,
        "keys",
    ));
    for (name, operation, methods) in [
        (
            "iter_full",
            "iter",
            &["HashSet::iter", "HashSetIter::next"][..],
        ),
        (
            "try_next_full",
            "try_next",
            &["HashSet::iter", "HashSetIter::try_next"][..],
        ),
        ("for_each_full", "for_each", &["HashSet::for_each"][..]),
        ("fold_full", "fold", &["HashSet::fold"][..]),
    ] {
        result.push(case(
            name,
            methods,
            true,
            request(operation, vec![], 0, size),
            sum(size, false),
            size,
            size,
            "entries",
        ));
    }
    let mut prefix = case(
        "iter_prefix32",
        &["HashSet::iter", "HashSetIter::next"],
        true,
        request("iter_prefix", vec![], 0, 32),
        values([None; 32]),
        size,
        32,
        "entries",
    );
    prefix.steps[0].expected.numeric_values_upper = Some(size);
    result.push(prefix);
    for (name, operation, methods, target) in [
        ("find_hit", "find", &["HashSet::find"][..], size / 2),
        ("find_miss", "find", &["HashSet::find"][..], size),
        ("any_true", "any", &["HashSet::any"][..], size / 2),
        ("any_false", "any", &["HashSet::any"][..], size),
        ("all_true", "all", &["HashSet::all"][..], size),
        ("all_false", "all", &["HashSet::all"][..], size / 2),
    ] {
        let output = match operation {
            "find" => values([(target < size).then_some(target)]),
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
            "insert_existing_single",
            "insert",
            &["HashSet::insert"][..],
            size / 2,
        ),
        (
            "insert_new_single",
            "insert",
            &["HashSet::insert"][..],
            size,
        ),
        (
            "remove_hit_single",
            "remove",
            &["HashSet::remove"][..],
            size / 2,
        ),
        (
            "remove_miss_single",
            "remove",
            &["HashSet::remove"][..],
            size,
        ),
        ("take_hit_single", "take", &["HashSet::take"][..], size / 2),
        ("take_miss_single", "take", &["HashSet::take"][..], size),
    ] {
        let present = key < size;
        let insert = operation == "insert";
        let output = if operation == "take" {
            values([present.then_some(key)])
        } else {
            values([Some(u64::from(if insert { !present } else { present }))])
        };
        let len = size + u64::from(insert && !present) - u64::from(!insert && present);
        result.push(checked(
            case(
                name,
                methods,
                false,
                request(operation, vec![key], 0, 0),
                output,
                len,
                1,
                "calls",
            ),
            vec![key],
            vec![insert.then_some(key)],
        ));
    }
    for (name, operation, methods) in [
        ("extend_mixed32", "extend", &["HashSet::extend"][..]),
        (
            "try_extend_mixed32",
            "try_extend",
            &["HashSet::try_extend"][..],
        ),
    ] {
        let keys: Vec<_> = (0..16).chain(size..size + 16).collect();
        result.push(checked(
            case(
                name,
                methods,
                false,
                request(operation, keys.clone(), 0, 0),
                values([Some(16)]),
                size + 16,
                32,
                "entries",
            ),
            keys.clone(),
            keys.into_iter().map(Some).collect(),
        ));
    }
    let keys: Vec<_> = (size..size + 32).collect();
    result.push(checked(
        case(
            "insert_new_batch32",
            &["HashSet::insert"],
            false,
            request("insert", keys.clone(), 0, 0),
            values([Some(1); 32]),
            size + 32,
            32,
            "entries",
        ),
        keys.clone(),
        keys.into_iter().map(Some).collect(),
    ));
    result.push(checked(
        case(
            "insert_partition_boundary_probe",
            &["HashSet::insert"],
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
        &["HashSet::clear"],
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
            &["HashSet::clear"],
            false,
            request("clear", vec![], 0, 32),
            values([Some(32)]),
            size - 32,
            32,
            "entries",
        ),
        size,
        32,
        false,
    ));
    let mut new = case(
        "new_empty",
        &["HashSet::new"],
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
