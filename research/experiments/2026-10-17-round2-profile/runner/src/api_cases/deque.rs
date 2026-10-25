use super::{Case, Step};
use map_bench_protocol::api::{Output, Request};

pub(super) fn request(operation: &str, offset: u64, limit: u64, keys: Vec<u64>) -> Request {
    Request {
        operation: operation.into(),
        offset,
        limit,
        keys,
        ..Request::default()
    }
}

pub(super) fn values(values: impl IntoIterator<Item = Option<u64>>) -> Output {
    Output {
        values: values.into_iter().collect(),
        ..Output::default()
    }
}

pub(super) fn stream(values: impl IntoIterator<Item = u64>) -> Output {
    let mut out = Output::default();
    for value in values {
        out.visited += 1;
        out.checksum = out.checksum.wrapping_mul(1_099_511_628_211) ^ value;
    }
    out
}

pub(super) fn step(request: Request, output: Output) -> Step {
    Step {
        request,
        expected: output.into(),
    }
}

pub(super) fn case(
    name: &'static str,
    methods: &'static [&'static str],
    read: bool,
    request: Request,
    output: Output,
    expected_len: u64,
    operations: u64,
) -> Case {
    Case {
        name,
        methods,
        read,
        prepare: vec![],
        finalize: vec![],
        unit: if operations == 0
            || matches!(
                request.operation.as_str(),
                "len"
                    | "is_empty"
                    | "capacity"
                    | "oldest_sequence"
                    | "next_sequence"
                    | "first_position"
                    | "next_position"
                    | "iter_remaining"
                    | "iter_size_hint"
            ) {
            "call"
        } else {
            "entry"
        },
        steps: vec![step(request, output)],
        checks: vec![],
        expected_len,
        operations: operations.max(1),
    }
}

/// Shared sequence oracle. Every fixture contains the integers 0..size, so the
/// host computes expected results independently of the persistent structure.
pub(super) fn read_cases(size: u64, kind: &str) -> Vec<Case> {
    let mut cases = vec![
        case(
            "len",
            &["Deque::len"],
            true,
            Request::new("len"),
            values([Some(size)]),
            size,
            1,
        ),
        case(
            "is_empty",
            &["Deque::is_empty"],
            true,
            Request::new("is_empty"),
            values([Some(0)]),
            size,
            1,
        ),
    ];
    for (name, keys) in [
        ("get_hit_single", vec![size / 2]),
        ("get_miss_single", vec![size]),
        (
            "get_hit_batch32",
            (0..32).map(|i| i * (size - 1) / 31).collect(),
        ),
    ] {
        let expected = values(keys.iter().map(|key| (*key < size).then_some(*key)));
        let count = keys.len() as u64;
        cases.push(case(
            name,
            &["Deque::get"],
            true,
            request("get", 0, 0, keys),
            expected,
            size,
            count,
        ));
    }
    for (name, start, limit) in [
        ("read_page_middle32", size / 2, 32),
        ("read_page_tail32", size - 8, 32),
        ("read_page_end", size, 32),
    ] {
        let end = (start + limit).min(size);
        cases.push(case(
            name,
            &["Deque::read_page"],
            true,
            request("read_page", start, limit, vec![]),
            values((start..end).map(Some)),
            size,
            end - start,
        ));
    }
    for (name, operation, methods, start, limit) in [
        (
            "iter_full",
            "iter",
            &["iter", "Iterator::next"][..],
            0,
            size,
        ),
        (
            "iter_prefix32",
            "iter",
            &["iter", "Iterator::next"][..],
            0,
            32,
        ),
        (
            "iter_from_middle32",
            "iter_from",
            &["iter_from", "Iterator::next"][..],
            size / 2,
            32,
        ),
        (
            "iter_try_next32",
            "iter_try_next",
            &["iter_from", "SequenceIter::try_next"][..],
            size / 2,
            32,
        ),
    ] {
        let end = (start + limit).min(size);
        cases.push(case(
            name,
            methods,
            true,
            request(operation, start, limit, vec![]),
            stream(start..end),
            size,
            end - start,
        ));
    }
    let start = size / 2;
    let mut page = values((start..start + 32).map(Some));
    page.next = Some(size - start - 32);
    cases.push(case(
        "iter_read_page32",
        &[
            "iter_from",
            "SequenceIter::read_page",
            "SequenceIter::remaining",
        ],
        true,
        request("iter_read_page", start, 32, vec![]),
        page,
        size,
        32,
    ));
    cases.push(case(
        "iter_remaining",
        &["iter_from", "SequenceIter::remaining"],
        true,
        request("iter_remaining", start, 0, vec![]),
        values([Some(size - start)]),
        size,
        1,
    ));
    cases.push(case(
        "iter_size_hint",
        &["SequenceIter::size_hint"],
        true,
        request("iter_size_hint", start, 0, vec![]),
        values([Some(0), Some(size - start)]),
        size,
        1,
    ));
    cases.push(case(
        "iter_from_end",
        &["SequenceIter::next"],
        true,
        request("iter_from", size, 32, vec![]),
        Output::default(),
        size,
        0,
    ));
    for (name, operation, target) in [
        ("iter_find_middle", "iter_find", size / 2),
        ("iter_find_miss", "iter_find", size),
        ("iter_any_hit", "iter_any", size / 2),
        ("iter_any_miss", "iter_any", size),
        ("iter_all_true", "iter_all", size),
        ("iter_all_false", "iter_all", size / 2),
    ] {
        let count = (target + 1).min(size);
        let found = target < size;
        let mut expected = stream(0..count);
        expected.values.push(match operation {
            "iter_find" => found.then_some(target),
            "iter_any" => Some(u64::from(found)),
            _ => Some(u64::from(!found)),
        });
        cases.push(case(
            name,
            &["iter_from", "Iterator::next"],
            true,
            request(operation, 0, size, vec![target]),
            expected,
            size,
            count,
        ));
    }
    let mut folded = stream(0..size);
    folded.values.push(Some(size * (size - 1) / 2));
    cases.push(case(
        "iter_try_fold_full",
        &["iter_from", "Iterator::try_fold"],
        true,
        request("iter_fold", 0, size, vec![]),
        folded,
        size,
        size,
    ));
    for case in &mut cases {
        case.methods = sequence_methods(kind, &case.steps[0].request.operation);
    }
    cases
}

pub fn cases(size: u64, _ids: &[Vec<u8>]) -> Vec<Case> {
    let mut cases = read_cases(size, "Deque");
    cases.push(case(
        "front",
        &["Deque::front"],
        true,
        Request::new("front"),
        values([Some(0)]),
        size,
        1,
    ));
    cases.push(case(
        "back",
        &["Deque::back"],
        true,
        Request::new("back"),
        values([Some(size - 1)]),
        size,
        1,
    ));
    for (name, operation, methods, count) in [
        (
            "push_back_single",
            "push_back",
            &["Deque::push_back"][..],
            1,
        ),
        (
            "push_back_batch32",
            "push_back",
            &["Deque::push_back"][..],
            32,
        ),
        (
            "push_front_single",
            "push_front",
            &["Deque::push_front"][..],
            1,
        ),
        (
            "push_front_batch32",
            "push_front",
            &["Deque::push_front"][..],
            32,
        ),
    ] {
        let mut current = case(
            name,
            methods,
            false,
            request(operation, 0, 0, (size..size + count).collect()),
            Output::default(),
            size + count,
            count,
        );
        let (first, last) = if operation == "push_front" {
            (size + count - 1, size - 1)
        } else {
            (0, size + count - 1)
        };
        current.checks = vec![
            step(Request::new("front"), values([Some(first)])),
            step(Request::new("back"), values([Some(last)])),
        ];
        current.checks.push(if operation == "push_front" {
            step(
                request("read_page", 0, count, vec![]),
                values((size..size + count).rev().map(Some)),
            )
        } else {
            step(
                request("read_page", size, count, vec![]),
                values((size..size + count).map(Some)),
            )
        });
        cases.push(current);
    }
    for (name, operation, methods, count) in [
        (
            "pop_front_single",
            "pop_front",
            &["Deque::pop_front"][..],
            1,
        ),
        (
            "pop_front_batch32",
            "pop_front",
            &["Deque::pop_front"][..],
            32,
        ),
        ("pop_back_single", "pop_back", &["Deque::pop_back"][..], 1),
        ("pop_back_batch32", "pop_back", &["Deque::pop_back"][..], 32),
    ] {
        let expected = if operation == "pop_front" {
            values((0..count).map(Some))
        } else {
            values((size - count..size).rev().map(Some))
        };
        let mut current = case(
            name,
            methods,
            false,
            request(operation, 0, count, vec![]),
            expected,
            size - count,
            count,
        );
        let (first, last) = if operation == "pop_front" {
            (count, size - 1)
        } else {
            (0, size - count - 1)
        };
        current.checks = vec![
            step(Request::new("front"), values([Some(first)])),
            step(Request::new("back"), values([Some(last)])),
        ];
        cases.push(current);
    }
    for (name, budget) in [
        ("truncate_front_single", 1),
        ("truncate_front_budget32", 32),
        ("truncate_front_budget256", 256),
    ] {
        let removed = size.min(budget);
        let mut current = case(
            name,
            &["Deque::truncate_front"],
            false,
            request("truncate_front", 0, budget, vec![]),
            values([Some(removed)]),
            size - removed,
            removed,
        );
        current.checks = vec![
            step(
                Request::new("front"),
                values([(removed < size).then_some(removed)]),
            ),
            step(
                Request::new("back"),
                values([(removed < size).then_some(size - 1)]),
            ),
        ];
        cases.push(current);
    }
    cases
}

fn sequence_methods(kind: &str, operation: &str) -> &'static [&'static str] {
    macro_rules! methods {
        ($name:literal) => {
            match operation {
                "len" => &[concat!($name, "::len")],
                "is_empty" => &[concat!($name, "::is_empty")],
                "get" => &[concat!($name, "::get")],
                "read_page" => &[concat!($name, "::read_page")],
                "iter" => &[concat!($name, "::iter"), "SequenceIter::next"],
                "iter_from" => &[concat!($name, "::iter_from"), "SequenceIter::next"],
                "iter_try_next" => &[concat!($name, "::iter_from"), "SequenceIter::try_next"],
                "iter_read_page" => &[
                    concat!($name, "::iter_from"),
                    "SequenceIter::read_page",
                    "SequenceIter::remaining",
                ],
                "iter_remaining" => &[concat!($name, "::iter_from"), "SequenceIter::remaining"],
                "iter_size_hint" => &[concat!($name, "::iter_from"), "SequenceIter::size_hint"],
                "iter_fold" => &[
                    concat!($name, "::iter_from"),
                    "SequenceIter::next",
                    "Iterator::try_fold",
                ],
                "iter_find" | "iter_any" | "iter_all" => {
                    &[concat!($name, "::iter_from"), "SequenceIter::next"]
                }
                _ => panic!("unrecognized sequence operation: {operation}"),
            }
        };
    }
    match kind {
        "Deque" => methods!("Deque"),
        "HistoryRing" => methods!("HistoryRing"),
        "AppendLog" => methods!("AppendLog"),
        _ => panic!("unrecognized sequence kind: {kind}"),
    }
}
