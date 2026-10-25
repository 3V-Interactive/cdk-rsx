use super::{Case, Expected, Step};
use map_bench_protocol::api::{Output, Request, checksum_step};

fn spatial_hash(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}
fn write_output(values: impl IntoIterator<Item = u64>) -> Output {
    let values: Vec<_> = values.into_iter().collect();
    let checksum = values.iter().fold(0, |sum, &v| checksum_step(sum, v));
    Output {
        values: values.into_iter().map(Some).collect(),
        checksum,
        ..Output::default()
    }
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
fn search_step(
    operation: &str,
    bounds: [u64; 4],
    limit: u64,
    budget: u64,
    found: impl IntoIterator<Item = u64>,
) -> Step {
    let mut request = Request::new(operation);
    request.keys = bounds.to_vec();
    request.limit = limit;
    request.offset = budget;
    let found: Vec<_> = found.into_iter().collect();
    let checksum = found
        .iter()
        .fold(0u64, |sum, &v| sum.wrapping_add(spatial_hash(v)));
    let output = Output {
        values: if operation == "search_pages" {
            vec![Some(found.len() as u64)]
        } else {
            found.into_iter().map(Some).collect()
        },
        checksum,
        ..Output::default()
    };
    let mut expected: Expected = output.into();
    expected.ignore_visited = true;
    expected.unordered_values = true;
    Step { request, expected }
}
fn point(value: u64) -> [u64; 4] {
    [value % 1024, value / 1024, value % 1024, value / 1024]
}

pub fn cases(size: u64, _: &[Vec<u8>]) -> Vec<Case> {
    let mut cases = vec![
        one(
            "len",
            &["RTree::len"],
            true,
            Request::new("len"),
            Output {
                values: vec![Some(size)],
                ..Output::default()
            },
            size,
            1,
        ),
        one(
            "is-empty",
            &["RTree::is_empty"],
            true,
            Request::new("is_empty"),
            Output {
                values: vec![Some(0)],
                ..Output::default()
            },
            size,
            1,
        ),
    ];
    let full = [0, 0, 1023, (size - 1) / 1024];
    for (name, bounds, found) in [
        ("search-point-hit", point(size / 2), vec![size / 2]),
        ("search-point-miss", point(size + 1024), vec![]),
        ("search-boundary", [31, 0, 32, 0], vec![31, 32]),
        ("search-window", [0, 0, 31, 0], (0..32).collect()),
    ] {
        let step = search_step("search_page", bounds, 64, 65_536, found);
        cases.push(one(
            name,
            &["RTree::search_page"],
            true,
            step.request,
            step.expected,
            size,
            1,
        ));
    }
    // A one-node page visits the internal root and suspends before its child.
    // Minimum suite size is 64, which necessarily has more than one tree node.
    let mut pending = search_step("search_page", full, 32, 1, []);
    pending.expected.output.next = Some(1);
    pending.expected.output.visited = 1;
    pending.expected.ignore_visited = false;
    cases.push(one(
        "search-page-node-budget",
        &["RTree::search_page"],
        true,
        pending.request,
        pending.expected,
        size,
        1,
    ));
    for (name, result_limit, budget) in [
        ("search-pages-budget-1", 32, 1),
        ("search-pages-budget-8", 32, 8),
        ("search-pages-budget-128", 32, 128),
        ("search-pages-result-1", 1, 128),
        ("search-pages-result-256", 256, 128),
    ] {
        let step = search_step("search_pages", full, result_limit, budget, 0..size);
        let mut case = one(
            name,
            &["RTree::search_page"],
            true,
            step.request,
            step.expected,
            size,
            size,
        );
        case.unit = "entry";
        cases.push(case);
    }
    for (name, count) in [("insert-single", 1), ("insert-batch", 32)] {
        let mut request = Request::new("insert");
        request.keys = (size..size + count).collect();
        let mut case = one(
            name,
            &["RTree::insert"],
            false,
            request,
            write_output(size..size + count),
            size + count,
            count,
        );
        for value in size..size + count {
            case.checks
                .push(search_step("search_page", point(value), 2, 65_536, [value]));
        }
        cases.push(case);
    }
    let mut duplicate = Request::new("insert");
    duplicate.keys = vec![size / 2];
    let mut case = one(
        "insert-duplicate",
        &["RTree::insert"],
        false,
        duplicate,
        write_output([size / 2]),
        size + 1,
        1,
    );
    case.checks.push(search_step(
        "search_page",
        point(size / 2),
        3,
        65_536,
        [size / 2, size / 2],
    ));
    cases.push(case);
    for (name, count) in [("remove-single", 1), ("remove-batch", 32)] {
        let keys: Vec<_> = (0..count)
            .map(|i| {
                if count == 1 {
                    size / 2
                } else {
                    i * (size - 1) / (count - 1)
                }
            })
            .collect();
        let mut request = Request::new("remove");
        request.keys = keys.clone();
        let mut case = one(
            name,
            &["RTree::remove"],
            false,
            request,
            write_output(vec![1; count as usize]),
            size - count,
            count,
        );
        for value in keys {
            case.checks
                .push(search_step("search_page", point(value), 2, 65_536, []));
        }
        cases.push(case);
    }
    for (name, budget) in [
        ("remove-budget-4096", 4096),
        ("remove-budget-65536", 65_536),
    ] {
        let mut request = Request::new("remove_with_budget");
        request.keys = vec![size / 2];
        request.offset = budget;
        let mut case = one(
            name,
            &["RTree::remove_with_budget"],
            false,
            request,
            write_output([1]),
            size - 1,
            1,
        );
        case.checks
            .push(search_step("search_page", point(size / 2), 2, 65_536, []));
        cases.push(case);
    }
    for (name, operation, budget, methods) in [
        ("remove-missing", "remove", 0, &["RTree::remove"][..]),
        (
            "remove-missing-budget-1",
            "remove_with_budget",
            1,
            &["RTree::remove_with_budget"][..],
        ),
    ] {
        let mut request = Request::new(operation);
        request.keys = vec![size + 1024];
        request.offset = budget;
        cases.push(one(
            name,
            methods,
            false,
            request,
            write_output([0]),
            size,
            1,
        ));
    }
    cases
}
