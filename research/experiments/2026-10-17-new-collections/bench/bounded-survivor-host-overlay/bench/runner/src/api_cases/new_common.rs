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
pub fn checked_survivors(mut case: Case, size: u64) -> Case {
    // Keep Candid requests and replies far below the SDK's 128 KiB envelope.
    for start in (0..size).step_by(512) {
        let end = (start + 512).min(size);
        let mut check = step(
            request("get", (start..end).collect(), 0, 0),
            values((start..end).map(Some)),
        );
        check.expected.allow_missing_values = true;
        case.checks.push(check);
    }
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
    fn clear_case(kind: &str, size: u64) -> Case {
        super::super::cases(kind, size, &[])
            .into_iter()
            .find(|case| case.name == "clear_step32")
            .unwrap()
    }
    fn survivor_reply(step: &Step, size: u64, missing: u64) -> Output {
        let removed: std::collections::BTreeSet<_> = (0..missing)
            .map(|i| i * (size - 1) / (missing - 1))
            .collect();
        values(
            step.request
                .keys
                .iter()
                .map(|key| (!removed.contains(key)).then_some(*key)),
        )
    }
    #[test]
    fn unordered_clear_queries_every_original_key_in_bounded_chunks() {
        for kind in ["hash-map", "hash-set"] {
            for size in [100u64, 1100, 10_000, 100_000] {
                let case = clear_case(kind, size);
                assert_eq!(case.checks.len() as u64, size.div_ceil(512));
                let mut next = 0;
                let mut verifier = case.check_verifier();
                for step in &case.checks {
                    assert_eq!(step.request.operation, "get");
                    assert!(!step.request.keys.is_empty() && step.request.keys.len() <= 512);
                    for (&key, &value) in step.request.keys.iter().zip(&step.expected.output.values)
                    {
                        assert_eq!(key, next);
                        assert_eq!(value, Some(key));
                        next += 1;
                    }
                    verifier.check(&survivor_reply(step, size, 32), "valid scattered removals");
                }
                assert_eq!(next, size);
                verifier.finish("valid scattered removals");
            }
        }
    }
    #[test]
    fn unordered_clear_rejects_wrong_total_missing_count() {
        for kind in ["hash-map", "hash-set"] {
            for missing in [31, 33] {
                let case = clear_case(kind, 1100);
                let mut verifier = case.check_verifier();
                for step in &case.checks {
                    verifier.check(&survivor_reply(step, 1100, missing), "valid chunk");
                }
                assert!(
                    std::panic::catch_unwind(|| verifier.finish("wrong total missing")).is_err()
                );
            }
        }
    }
    #[test]
    fn unordered_clear_rejects_wrong_values_lengths_and_incomplete_replies() {
        for kind in ["hash-map", "hash-set"] {
            let case = clear_case(kind, 1100);
            for mutation in ["short", "long", "wrong_value", "unexpected_field"] {
                let result = std::panic::catch_unwind(|| {
                    let mut verifier = case.check_verifier();
                    for (index, step) in case.checks.iter().enumerate() {
                        let mut reply = survivor_reply(step, 1100, 32);
                        if index == 1 {
                            match mutation {
                                "short" => {
                                    reply.values.pop();
                                }
                                "long" => reply.values.push(Some(1100)),
                                "wrong_value" => reply.values[1] = Some(u64::MAX),
                                "unexpected_field" => reply.visited = 1,
                                _ => unreachable!(),
                            }
                        }
                        verifier.check(&reply, mutation);
                    }
                    verifier.finish(mutation);
                });
                assert!(result.is_err(), "accepted {mutation}");
            }
            assert!(
                std::panic::catch_unwind(|| {
                    let mut verifier = case.check_verifier();
                    verifier.check(&survivor_reply(&case.checks[0], 1100, 32), "first chunk");
                    verifier.finish("remaining chunks skipped");
                })
                .is_err()
            );
            assert!(
                std::panic::catch_unwind(|| {
                    let mut verifier = case.check_verifier();
                    let first = survivor_reply(&case.checks[0], 1100, 32);
                    verifier.check(&first, "first chunk");
                    verifier.check(&first, "duplicate first chunk");
                })
                .is_err()
            );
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
