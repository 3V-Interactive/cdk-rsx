//! Statically dispatched logical adjacency, independent of graph storage.
//!
//! Implementations keep their own persisted edge/key types, errors and identity
//! contracts. Read adapters and their provider/workspace borrows are transient.
#![no_std]

pub const GRAPH_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Outgoing,
    Incoming,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NeighborPage {
    pub written: usize,
    pub has_more: bool,
}

/// One exact labelled relationship. Keys order by `(relation, target)` and
/// exclude the replaceable weight. Incoming edges use the predecessor as target.
pub trait Neighbor: Copy {
    type Key: Copy + Ord;
    fn key(self) -> Self::Key;
    fn target(self) -> u64;
    fn relation(self) -> u32;
    fn weight(self) -> u32;
}

/// A synchronous logical read capability. Mutable access permits an adapter to
/// reuse borrowed workspace; it does not require mutable access to graph data.
/// Native graphs implement this for a shared graph reference.
///
/// Pages are strictly key-ordered, filtered by the optional relation and
/// exclusive anchor. Empty output is valid; `has_more` still reports a qualifying
/// edge. End all graph, provider and workspace borrows before await. This trait
/// supplies no durable identity or permission to resume a saved cursor.
pub trait AdjacencyRead {
    type Edge: Neighbor;
    type Error;
    fn vertex_count(&self) -> u64;
    fn revision(&self) -> u64;
    fn has_reverse(&self) -> bool;
    fn neighbors_into(
        &mut self,
        vertex: u64,
        direction: Direction,
        relation: Option<u32>,
        after: Option<<Self::Edge as Neighbor>::Key>,
        output: &mut [Self::Edge],
    ) -> Result<NeighborPage, Self::Error>;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MergeProgress {
    pub left_consumed: usize,
    pub right_consumed: usize,
    pub written: usize,
    pub work: usize,
}

/// Merge strictly ordered neighbor slices, emitting each common identity with
/// both original records and weights. Inputs may come from different backends.
/// One comparison consumes one work unit; result/work limits consume no further
/// input. Resume with the unconsumed suffixes, refilling an exhausted input page
/// before continuing. Reaching a limit does not prove the intersection empty.
/// This performs no allocation, provider access or retained-state mutation.
#[inline]
pub fn merge_neighbors<L: Neighbor, R: Neighbor>(
    left: &[L],
    right: &[R],
    max_work: usize,
    max_results: usize,
    mut emit: impl FnMut(L, R),
) -> MergeProgress {
    let mut progress = MergeProgress::default();
    while progress.left_consumed < left.len()
        && progress.right_consumed < right.len()
        && progress.work < max_work
        && progress.written < max_results
    {
        let left = left[progress.left_consumed];
        let right = right[progress.right_consumed];
        progress.work += 1;
        match (left.relation(), left.target()).cmp(&(right.relation(), right.target())) {
            core::cmp::Ordering::Less => progress.left_consumed += 1,
            core::cmp::Ordering::Greater => progress.right_consumed += 1,
            core::cmp::Ordering::Equal => {
                emit(left, right);
                progress.written += 1;
                progress.left_consumed += 1;
                progress.right_consumed += 1;
            }
        }
    }
    progress
}
