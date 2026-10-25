use super::{Case, Expected, Step};
use map_bench_protocol::api::{Output, Request, checksum_step};

fn values(values: impl IntoIterator<Item = Option<u64>>) -> Output {
    let values: Vec<_> = values.into_iter().collect();
    let checksum = values.iter().fold(0, |sum, value| {
        checksum_step(sum, value.unwrap_or(u64::MAX))
    });
    Output {
        values,
        checksum,
        ..Output::default()
    }
}
fn request(operation: &str, ordinals: &[u64], ids: &[Vec<u8>]) -> Request {
    let mut request = Request::new(operation);
    request.ids = ordinals.iter().map(|i| ids[*i as usize].clone()).collect();
    request
}
fn one(
    name: &'static str,
    methods: &'static [&'static str],
    read: bool,
    request: Request,
    expected: impl Into<Expected>,
    expected_len: u64,
    operations: u64,
) -> Case {
    Case {
        name,
        methods,
        read,
        prepare: vec![],
        steps: vec![Step {
            request,
            expected: expected.into(),
        }],
        checks: vec![],
        finalize: vec![],
        expected_len,
        operations,
        unit: "call",
    }
}
fn scan_step(after: Option<u64>, limit: u64, size: u64, ids: &[Vec<u8>]) -> Step {
    let mut request = Request::new("scan");
    request.ids = after
        .map(|i| vec![ids[i as usize].clone()])
        .unwrap_or_default();
    request.limit = limit;
    let start = after.map_or(0, |i| i + 1);
    let end = (start + limit).min(size);
    let mut output = values((start..end).map(Some));
    output.ids = (start..end).map(|i| ids[i as usize].clone()).collect();
    output.next = (end > start).then_some(end.saturating_sub(1));
    Step {
        request,
        expected: output.into(),
    }
}

pub fn cases(size: u64, ids: &[Vec<u8>]) -> Vec<Case> {
    assert_eq!(ids.len(), size as usize);
    let mut cases = vec![];
    for (name, method, value) in [
        ("len", "NodeStore::len", size),
        ("is-empty", "NodeStore::is_empty", 0),
    ] {
        let methods = if method == "NodeStore::len" {
            &["NodeStore::len"][..]
        } else {
            &["NodeStore::is_empty"][..]
        };
        cases.push(one(
            name,
            methods,
            true,
            Request::new(if name == "len" { "len" } else { "is_empty" }),
            Output {
                values: vec![Some(value)],
                ..Output::default()
            },
            size,
            1,
        ));
    }
    let probes: Vec<_> = (0..32).map(|i| i * (size - 1) / 31).collect();
    for (name, ordinals) in [
        ("get-single", vec![size / 2]),
        ("get-batch", probes.clone()),
    ] {
        cases.push(one(
            name,
            &["NodeStore::get"],
            true,
            request("get", &ordinals, ids),
            values(ordinals.iter().copied().map(Some)),
            size,
            ordinals.len() as u64,
        ));
    }
    for (name, ordinals) in [
        ("contains-single", vec![size / 2]),
        ("contains-batch", probes.clone()),
    ] {
        cases.push(one(
            name,
            &["NodeStore::contains"],
            true,
            request("contains", &ordinals, ids),
            values(vec![Some(1); ordinals.len()]),
            size,
            ordinals.len() as u64,
        ));
    }
    for (name, operation, method, output) in [
        ("get-missing", "get", &["NodeStore::get"][..], None),
        (
            "contains-missing",
            "contains",
            &["NodeStore::contains"][..],
            Some(0),
        ),
        (
            "remove-missing",
            "remove",
            &["NodeStore::remove"][..],
            Some(0),
        ),
    ] {
        let mut case = one(
            name,
            method,
            operation != "remove",
            request(operation, &[size / 2], ids),
            values([output]),
            size - 1,
            1,
        );
        case.prepare.push(Step {
            request: request("remove", &[size / 2], ids),
            expected: values([Some(1)]).into(),
        });
        cases.push(case);
    }
    for (name, after, limit) in [
        ("scan-zero", None, 0),
        ("scan-prefix", None, 32),
        ("scan-middle", Some(size / 2), 32),
        ("scan-after-last", Some(size - 1), 32),
    ] {
        let step = scan_step(after, limit, size, ids);
        cases.push(one(
            name,
            &["NodeStore::scan"],
            true,
            step.request,
            step.expected,
            size,
            1,
        ));
    }
    let mut removed_cursor = one(
        "scan-after-removed",
        &["NodeStore::scan"],
        true,
        scan_step(Some(size / 2), 32, size, ids).request,
        scan_step(Some(size / 2), 32, size, ids).expected,
        size - 1,
        1,
    );
    removed_cursor.prepare.push(Step {
        request: request("remove", &[size / 2], ids),
        expected: values([Some(1)]).into(),
    });
    cases.push(removed_cursor);
    for (name, width) in [("scan-pages-32", 32), ("scan-pages-256", 256)] {
        let mut request = Request::new("scan_pages");
        request.offset = width;
        request.limit = size;
        let mut output = values((0..size).map(Some));
        output.values = vec![Some(size)];
        output.visited = size.div_ceil(width);
        output.next = Some(size - 1);
        let mut case = one(
            name,
            &["NodeStore::scan"],
            true,
            request,
            output,
            size,
            size,
        );
        case.unit = "entry";
        cases.push(case);
    }
    for (name, operation, methods, after, count) in [
        (
            "iter-full",
            "iter",
            &["NodeStore::iter", "NodeIter::next"][..],
            None,
            size,
        ),
        (
            "iter-from-middle",
            "iter_from",
            &["NodeStore::iter_from"][..],
            Some(size / 2),
            (size - size / 2 - 1).min(32),
        ),
        (
            "iter-from-after-last",
            "iter_from",
            &["NodeStore::iter_from"][..],
            Some(size - 1),
            0,
        ),
        (
            "iter-try-next",
            "iter_try_next",
            &["NodeIter::try_next"][..],
            None,
            size,
        ),
    ] {
        let mut req = Request::new(operation);
        req.limit = count.max(1);
        req.ids = after
            .map(|i| vec![ids[i as usize].clone()])
            .unwrap_or_default();
        let start = after.map_or(0, |i| i + 1);
        let checksum = (start..start + count).fold(0, checksum_step);
        let mut case = one(
            name,
            methods,
            true,
            req,
            Output {
                values: vec![Some(count)],
                checksum,
                ..Output::default()
            },
            size,
            count.max(1),
        );
        case.unit = if count == 0 { "call" } else { "entry" };
        cases.push(case);
    }
    let ids_checksum = ids
        .iter()
        .flat_map(|id| id.iter())
        .fold(0, |sum, &byte| checksum_step(sum, u64::from(byte)));
    for (name, operation, methods) in [
        ("ids-full", "ids", &["NodeStore::ids", "NodeIds::next"][..]),
        ("iter-ids-full", "iter_ids", &["NodeIter::ids"][..]),
        (
            "iter-try-next-id",
            "iter_try_next_id",
            &["NodeIter::try_next_id"][..],
        ),
        ("ids-try-next", "ids_try_next", &["NodeIds::try_next"][..]),
    ] {
        let mut req = Request::new(operation);
        req.limit = size;
        let mut case = one(
            name,
            methods,
            true,
            req,
            Output {
                values: vec![Some(size)],
                checksum: ids_checksum,
                ..Output::default()
            },
            size,
            size,
        );
        case.unit = "entry";
        cases.push(case);
    }
    for (name, count) in [("insert-single", 1), ("insert-batch", 32)] {
        let inserted: Vec<_> = (size..size + count).collect();
        let mut req = Request::new("insert");
        req.keys = inserted.clone();
        let mut expected: Expected = values(inserted.into_iter().map(Some)).into();
        expected.ignore_ids = true;
        let mut case = one(
            name,
            &["NodeStore::insert"],
            false,
            req,
            expected,
            size + count,
            count,
        );
        let mut verify = Request::new("scan");
        verify.ids = vec![ids[size as usize - 1].clone()];
        verify.limit = count + 1;
        let mut output = values((size..size + count).map(Some));
        output.next = Some(size + count - 1);
        let mut expected: Expected = output.into();
        expected.ignore_ids = true;
        case.checks.push(Step {
            request: verify,
            expected,
        });
        cases.push(case);
    }
    for (name, ordinals) in [
        ("edit-single", vec![size / 2]),
        ("edit-batch", probes.clone()),
    ] {
        let mut req = request("edit", &ordinals, ids);
        req.keys = ordinals.iter().map(|v| v + size).collect();
        let mut case = one(
            name,
            &["NodeStore::edit"],
            false,
            req,
            values(ordinals.iter().copied().map(Some)),
            size,
            ordinals.len() as u64,
        );
        case.checks.push(Step {
            request: request("get", &ordinals, ids),
            expected: values(ordinals.iter().map(|v| Some(v + size))).into(),
        });
        cases.push(case);
    }
    for (name, ordinals) in [("remove-single", vec![size / 2]), ("remove-batch", probes)] {
        let mut case = one(
            name,
            &["NodeStore::remove"],
            false,
            request("remove", &ordinals, ids),
            values(vec![Some(1); ordinals.len()]),
            size - ordinals.len() as u64,
            ordinals.len() as u64,
        );
        case.checks.push(Step {
            request: request("get", &ordinals, ids),
            expected: values(vec![None; ordinals.len()]).into(),
        });
        cases.push(case);
    }
    cases
}
