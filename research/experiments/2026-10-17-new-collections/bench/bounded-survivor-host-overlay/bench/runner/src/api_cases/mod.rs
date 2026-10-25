//! Independent host oracles. Every case starts from the same populated snapshot.
use map_bench_protocol::api::{Output, Request};

pub mod append_log;
pub mod blob;
pub mod bloom_filter;
pub mod bloom_model;
pub mod cell;
pub mod deque;
pub mod hash_map;
pub mod hash_set;
pub mod history_ring;
pub mod map;
mod new_common;
pub mod node_store;
pub mod radix_map;
pub mod rtree;
pub mod set;

#[derive(Clone, Debug)]
pub struct Expected {
    pub output: Output,
    /// Physical node identities may be allocated by the operation itself.
    pub ignore_ids: bool,
    /// Spatial tree traversal cost is recorded, not a logical-result oracle.
    pub ignore_visited: bool,
    /// RTree results are unordered; canonicalize only in the host oracle.
    pub unordered_values: bool,
    /// For a bounded spatial prefix, require a duplicate-free subset of this set.
    pub allowed_values: Option<Vec<Option<u64>>>,
    /// Unordered HashMap page: unique numeric keys in 0..upper, value == key.
    pub numeric_pairs_upper: Option<u64>,
    /// Unordered HashSet page: exact count of unique numeric keys in 0..upper.
    pub numeric_values_upper: Option<u64>,
    /// Bounded survivor query: each present value must retain its expected value.
    pub allow_missing_values: bool,
}
impl From<Output> for Expected {
    fn from(output: Output) -> Self {
        Self {
            output,
            ignore_ids: false,
            ignore_visited: false,
            unordered_values: false,
            allowed_values: None,
            numeric_pairs_upper: None,
            numeric_values_upper: None,
            allow_missing_values: false,
        }
    }
}
impl Expected {
    pub fn check(&self, actual: &Output, context: &str) {
        let mut actual = actual.clone();
        let mut expected = self.output.clone();
        if let Some(upper) = self.numeric_pairs_upper {
            assert_eq!(
                actual.ids.len(),
                actual.values.len(),
                "{context}: pair count"
            );
            assert_eq!(
                actual.values.len(),
                expected.values.len(),
                "{context}: page length"
            );
            let mut keys = std::collections::BTreeSet::new();
            for (id, value) in actual.ids.iter().zip(&actual.values) {
                let bytes: [u8; 8] = id.as_slice().try_into().expect("numeric HashMap key width");
                let key = u64::from_le_bytes(bytes);
                assert!(
                    key < upper && keys.insert(key),
                    "{context}: invalid or duplicate key"
                );
                assert_eq!(*value, Some(key), "{context}: mismatched key/value");
            }
            expected.ids = actual.ids.clone();
            expected.values = actual.values.clone();
        }
        if let Some(upper) = self.numeric_values_upper {
            assert_eq!(
                actual.values.len(),
                expected.values.len(),
                "{context}: page length"
            );
            let mut keys = std::collections::BTreeSet::new();
            for value in &actual.values {
                let key = value.expect("numeric HashSet key");
                assert!(
                    key < upper && keys.insert(key),
                    "{context}: invalid or duplicate key"
                );
            }
            expected.values = actual.values.clone();
        }
        if self.allow_missing_values {
            assert_eq!(
                actual.values.len(),
                expected.values.len(),
                "{context}: survivor response length"
            );
            for (index, (value, original)) in actual.values.iter().zip(&expected.values).enumerate()
            {
                if value.is_some() {
                    assert_eq!(value, original, "{context}: survivor at index {index}");
                }
            }
            expected.values = actual.values.clone();
        }
        if let Some(allowed) = &self.allowed_values {
            assert!(
                actual.values.iter().all(|value| allowed.contains(value)),
                "{context}: value outside spatial bounds"
            );
            let mut unique = actual.values.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(
                unique.len(),
                actual.values.len(),
                "{context}: duplicate spatial result"
            );
            assert!(
                actual.values.len() <= expected.values.len(),
                "{context}: result limit exceeded"
            );
            expected.values = actual.values.clone();
        }
        if self.unordered_values {
            actual.values.sort();
            expected.values.sort();
        }
        if self.ignore_ids {
            assert_eq!(
                actual.ids.len(),
                actual.values.len(),
                "{context}: result identity count"
            );
            assert!(
                actual.ids.iter().all(|id| !id.is_empty()),
                "{context}: empty identity"
            );
            let mut unique = actual.ids.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(
                unique.len(),
                actual.ids.len(),
                "{context}: duplicate identity"
            );
            actual.ids = self.output.ids.clone();
        }
        if self.ignore_visited {
            actual.visited = self.output.visited;
        }
        assert_eq!(actual, expected, "{context}");
    }
}
#[derive(Clone, Debug)]
pub struct Step {
    pub request: Request,
    pub expected: Expected,
}
#[derive(Clone, Debug)]
pub struct Case {
    pub name: &'static str,
    /// Exact public methods exercised by this case; used by coverage audit.
    pub methods: &'static [&'static str],
    pub read: bool,
    /// Untimed preparation after snapshot restore, before before-memory capture.
    pub prepare: Vec<Step>,
    /// Untimed writes after after-memory capture, solely to enable verification.
    pub finalize: Vec<Step>,
    /// Multiple steps permit bounded multi-message clear/retain/copy workloads.
    pub steps: Vec<Step>,
    /// Untimed query checks after the operation. Never included in counters.
    pub checks: Vec<Step>,
    pub expected_len: u64,
    pub operations: u64,
    pub unit: &'static str,
}
/// Checks bounded replies together, without retaining the replies themselves.
pub struct CheckVerifier<'a> {
    remaining: std::slice::Iter<'a, Step>,
    missing: u64,
    expected_missing: Option<u64>,
}
impl Case {
    pub fn check_verifier(&self) -> CheckVerifier<'_> {
        let survivor_chunks: Vec<_> = self
            .checks
            .iter()
            .filter(|step| step.expected.allow_missing_values)
            .collect();
        let expected_missing = (!survivor_chunks.is_empty()).then(|| {
            let queried: u64 = survivor_chunks
                .iter()
                .map(|step| step.expected.output.values.len() as u64)
                .sum();
            queried
                .checked_sub(self.expected_len)
                .expect("survivor query domain smaller than expected cardinality")
        });
        CheckVerifier {
            remaining: self.checks.iter(),
            missing: 0,
            expected_missing,
        }
    }
}
impl CheckVerifier<'_> {
    pub fn check(&mut self, actual: &Output, context: &str) {
        let step = self
            .remaining
            .next()
            .expect("unexpected verification reply");
        step.expected.check(actual, context);
        if step.expected.allow_missing_values {
            self.missing += actual.values.iter().filter(|value| value.is_none()).count() as u64;
        }
    }
    pub fn finish(self, context: &str) {
        assert_eq!(
            self.remaining.len(),
            0,
            "{context}: missing verification replies"
        );
        if let Some(expected) = self.expected_missing {
            assert_eq!(self.missing, expected, "{context}: total missing-key count");
        }
    }
}
pub fn cases(kind: &str, size: u64, ids: &[Vec<u8>]) -> Vec<Case> {
    match kind {
        "map" => map::cases(size, ids),
        "set" => set::cases(size, ids),
        "deque" => deque::cases(size, ids),
        "history-ring" => history_ring::cases(size, ids),
        "append-log" => append_log::cases(size, ids),
        "node-store" => node_store::cases(size, ids),
        "radix-map" => radix_map::cases(size, ids),
        "hash-map" => hash_map::cases(size, ids),
        "hash-set" => hash_set::cases(size, ids),
        "bloom-filter" => bloom_filter::cases(size, ids),
        "rtree" => rtree::cases(size, ids),
        "cell" => cell::cases(size, ids),
        "blob" => blob::cases(size, ids),
        _ => panic!("unsupported collection: {kind}"),
    }
}
