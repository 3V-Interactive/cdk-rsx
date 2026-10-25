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
pub fn checked_survivors(mut case: Case, size: u64, removed: u64, pairs: bool) -> Case {
    let mut check = step(
        request("iter_prefix", vec![], 0, size),
        values(vec![None; (size - removed) as usize]),
    );
    if pairs {
        check.expected.numeric_pairs_upper = Some(size);
    } else {
        check.expected.numeric_values_upper = Some(size);
    }
    case.checks.push(check);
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
    fn surviving_output(pairs: bool) -> Output {
        // A scattered subset ensures the oracle does not assume removal order.
        let keys: Vec<u64> = (0..100)
            .filter(|key| !(1..96).step_by(3).any(|removed| removed == *key))
            .rev()
            .collect();
        Output {
            ids: if pairs {
                keys.iter().map(|key| key.to_le_bytes().to_vec()).collect()
            } else {
                vec![]
            },
            ..values(keys.into_iter().map(Some))
        }
    }
    #[test]
    fn unordered_clear_verifies_every_survivor() {
        for (kind, pairs) in [("hash-map", true), ("hash-set", false)] {
            let case = super::super::cases(kind, 100, &[])
                .into_iter()
                .find(|case| case.name == "clear_step32")
                .unwrap();
            assert_eq!(case.checks.len(), 1);
            let check = &case.checks[0];
            assert_eq!(check.request.operation, "iter_prefix");
            assert_eq!(check.request.limit, 100);
            assert!(check.request.keys.is_empty());
            check
                .expected
                .check(&surviving_output(pairs), "valid unordered clear");
        }
    }
    #[test]
    fn unordered_clear_rejects_wrong_count_values_and_membership() {
        for (kind, pairs) in [("hash-map", true), ("hash-set", false)] {
            let case = super::super::cases(kind, 100, &[])
                .into_iter()
                .find(|case| case.name == "clear_step32")
                .unwrap();
            let expected = &case.checks[0].expected;
            let valid = surviving_output(pairs);
            let mut wrong = valid.clone();
            wrong.values.pop(); // 33 removed, not 32.
            if pairs {
                wrong.ids.pop();
            }
            assert!(
                std::panic::catch_unwind(|| expected.check(&wrong, "too few survivors")).is_err()
            );
            wrong = valid.clone();
            wrong.values.push(Some(1)); // Only 31 removed.
            if pairs {
                wrong.ids.push(1u64.to_le_bytes().to_vec());
            }
            assert!(
                std::panic::catch_unwind(|| expected.check(&wrong, "too many survivors")).is_err()
            );
            wrong = valid.clone();
            wrong.values[0] = wrong.values[1];
            if pairs {
                wrong.ids[0] = wrong.ids[1].clone();
            }
            assert!(
                std::panic::catch_unwind(|| expected.check(&wrong, "duplicate survivor")).is_err()
            );
            wrong = valid.clone();
            wrong.values[0] = Some(100);
            if pairs {
                wrong.ids[0] = 100u64.to_le_bytes().to_vec();
            }
            assert!(
                std::panic::catch_unwind(|| expected.check(&wrong, "non-original key")).is_err()
            );
            wrong = valid.clone();
            wrong.values[0] = None;
            assert!(
                std::panic::catch_unwind(|| expected.check(&wrong, "missing survivor value"))
                    .is_err()
            );
            if pairs {
                wrong = valid.clone();
                wrong.values[0] = Some(1);
                assert!(
                    std::panic::catch_unwind(|| expected.check(&wrong, "wrong survivor value"))
                        .is_err()
                );
            }
        }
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
