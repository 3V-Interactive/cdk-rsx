//! Shared request construction only; each new collection oracle uses host values.
use super::{Case, Step};
use map_bench_protocol::api::{Output, Request};

pub fn request(operation: &str, keys: Vec<u64>, offset: u64, limit: u64) -> Request {
    Request {
        operation: operation.into(),
        keys,
        offset,
        limit,
        ..Request::default()
    }
}
pub fn values(items: impl IntoIterator<Item = Option<u64>>) -> Output {
    Output {
        values: items.into_iter().collect(),
        ..Output::default()
    }
}
pub fn step(request: Request, output: Output) -> Step {
    Step {
        request,
        expected: output.into(),
    }
}
pub fn case(
    name: &'static str,
    methods: &'static [&'static str],
    read: bool,
    request: Request,
    output: Output,
    size: u64,
    operations: u64,
    unit: &'static str,
) -> Case {
    Case {
        name,
        methods,
        read,
        prepare: vec![],
        finalize: vec![],
        steps: vec![step(request, output)],
        checks: vec![],
        expected_len: size,
        operations,
        unit,
    }
}
pub fn checked(mut case: Case, keys: Vec<u64>, expected: Vec<Option<u64>>) -> Case {
    case.checks
        .push(step(request("get", keys, 0, 0), values(expected)));
    case
}
pub fn clear_steps(size: u64, budget: u64) -> Vec<Step> {
    (0..size)
        .step_by(budget as usize)
        .map(|offset| {
            step(
                request("clear", vec![], 0, budget),
                values([Some((size - offset).min(budget))]),
            )
        })
        .collect()
}
pub fn spread(size: u64) -> Vec<u64> {
    (0..32).map(|i| i * (size - 1) / 31).collect()
}
pub fn sum(size: u64, pairs: bool) -> Output {
    Output {
        visited: size,
        checksum: (0..size).fold(0u64, |sum, key| {
            sum.wrapping_add(if pairs {
                key.wrapping_mul(17) ^ key
            } else {
                key
            })
        }),
        ..Output::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unordered_pairs_verify_key_value_association() {
        let case = super::super::hash_map::cases(100, &[])
            .into_iter()
            .find(|case| case.name == "iter_prefix32")
            .unwrap();
        let mut output = Output {
            ids: (0u64..32).map(|key| key.to_le_bytes().to_vec()).collect(),
            values: (0..32).map(Some).collect(),
            ..Output::default()
        };
        case.steps[0]
            .expected
            .check(&output, "valid unordered page");
        output.values[0] = Some(99);
        assert!(
            std::panic::catch_unwind(|| case.steps[0].expected.check(&output, "mismatched value"))
                .is_err()
        );
    }
    #[test]
    fn unordered_set_pages_reject_short_and_duplicate_results() {
        let case = super::super::hash_set::cases(100, &[])
            .into_iter()
            .find(|case| case.name == "iter_prefix32")
            .unwrap();
        let mut output = values((0..32).map(Some));
        case.steps[0]
            .expected
            .check(&output, "valid unordered page");
        output.values.pop();
        assert!(
            std::panic::catch_unwind(|| case.steps[0].expected.check(&output, "short page"))
                .is_err()
        );
        output.values.push(Some(0));
        assert!(
            std::panic::catch_unwind(|| case.steps[0].expected.check(&output, "duplicate key"))
                .is_err()
        );
    }
    #[test]
    fn bloom_oracle_rejects_false_negatives_and_wrong_statistics() {
        let cases = super::super::bloom_filter::cases(100, &[]);
        let hit = cases
            .iter()
            .find(|case| case.name == "contains_hit_single")
            .unwrap();
        assert!(
            std::panic::catch_unwind(|| hit.steps[0]
                .expected
                .check(&values([Some(0)]), "false negative"))
            .is_err()
        );
        let stats = cases.iter().find(|case| case.name == "info").unwrap();
        let mut wrong = stats.steps[0].expected.output.clone();
        wrong.values[2] = Some(0);
        assert!(
            std::panic::catch_unwind(|| stats.steps[0]
                .expected
                .check(&wrong, "wrong set-bit count"))
            .is_err()
        );
    }
}
