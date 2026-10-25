//! Independent host oracles. Every case starts from the same populated snapshot.
use map_bench_protocol::api::{Output, Request};

pub mod deque;
pub mod node_store;
pub mod rtree;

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
}
impl From<Output> for Expected {
    fn from(output: Output) -> Self {
        Self {
            output,
            ignore_ids: false,
            ignore_visited: false,
            unordered_values: false,
            allowed_values: None,
        }
    }
}
impl Expected {
    pub fn check(&self, actual: &Output, context: &str) {
        let mut actual = actual.clone();
        let mut expected = self.output.clone();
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
pub fn cases(kind: &str, size: u64, ids: &[Vec<u8>]) -> Vec<Case> {
    match kind {
        "deque" => deque::cases(size, ids),
        "node-store" => node_store::cases(size, ids),
        "rtree" => rtree::cases(size, ids),
        _ => panic!("unsupported collection: {kind}"),
    }
}
