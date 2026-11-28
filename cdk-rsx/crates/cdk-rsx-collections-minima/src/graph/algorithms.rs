//! Exact algorithms shared by frozen and mutable `GraphRead` implementations.
//!
//! Cursors own every continuation byte and bind both collection identity and
//! revision. They are admitted Nyxus Data, with no provider/loan/workspace across
//! calls. The owner must include the cursor CONTRACT in memory admission.
//!
//! Budgets count algorithm work, fresh neighbor records and neighbor API calls;
//! they are not IC instruction or physical-page budgets. Each neighbor API call
//! can additionally seek through its layout's bounded directory. Batches use
//! up to 256 edges, avoiding a scalar graph query for each edge. Small caller
//! budgets can still reread a source node on later calls. Constructor allocation
//! and initialization are explicit, separately bounded work, not resume work.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("algorithms.rs", "mod.rs");

use super::{
    Adjacency, AdjacencyRead, Direction, EdgeKey, GraphEdge, GraphRead, RelationId, VertexId,
    merge_neighbors,
};
use crate::{CollectionId, Error, Fixed, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};

pub const GRAPH_BATCH_EDGES: usize = 256;
/// Hard bound on one cursor's visited count, queue and table initialization.
pub const BFS_MAX_VISITED: usize = 1_048_576;

pub const GRAPH_ALGORITHMS_POLICY: [u8; 32] = crate::contract(
    "minima-exact-graph-algorithms-v1",
    &[
        "exact revision/identity/domain-bound owned graph continuations",
        "FIFO BFS; exact Nyxus visited table; budget each probe and transition",
        "256-edge saved batches; exclusive logical anchors; explicit inconclusive",
        "persisted presence and direction flags are bools with plain scalar values",
        "sorted identity intersection preserves both payload weights",
    ],
    &[
        crate::MINIMA_POLICY,
        SOURCE_POLICY,
        cdk_rsx_graph::GRAPH_POLICY,
        GraphEdge::CONTRACT,
        cdk_rsx_engine_nyxus::ALLOCATOR_POLICY,
    ],
);

/// Failures while resuming a persisted graph cursor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CursorError {
    /// The graph identity, revision or vertex count differs from the snapshot.
    Stale,
    /// A provider or graph operation failed. Abort a persistent update for rollback.
    Storage(Error),
}

impl From<Error> for CursorError {
    fn from(error: Error) -> Self {
        Self::Storage(error)
    }
}

impl core::fmt::Display for CursorError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Stale => f.write_str("stale graph cursor"),
            Self::Storage(error) => core::fmt::Display::fmt(error, f),
        }
    }
}

impl core::error::Error for CursorError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Stale => None,
            Self::Storage(error) => Some(error),
        }
    }
}

fn validate_graph<G: GraphRead + ?Sized>(
    graph: &G,
    identity: CollectionId,
    revision: u64,
    vertices: u64,
) -> core::result::Result<(), CursorError> {
    if graph.identity() != identity
        || graph.revision() != revision
        || graph.vertex_count() != vertices
    {
        return Err(CursorError::Stale);
    }
    Ok(())
}

fn validate_vertex<G: GraphRead + ?Sized>(
    graph: &G,
    vertex: VertexId,
    direction: Direction,
) -> Result<()> {
    if vertex >= graph.vertex_count() {
        return Err(Error::Bounds);
    }
    if direction == Direction::Incoming && !graph.has_reverse() {
        return Err(Error::InvalidInput("graph has no reverse index"));
    }
    Ok(())
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BfsLimits {
    pub max_visited: usize,
    /// Pending vertices plus the currently expanded vertex, not completed rows.
    pub max_frontier: usize,
}

impl Default for BfsLimits {
    fn default() -> Self {
        Self {
            max_visited: 65_536,
            max_frontier: 65_536,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BfsBudget {
    /// Every state transition and visited-table probe consumes one unit.
    pub max_work: usize,
    pub max_batches: usize,
    /// Maximum fresh records returned into the saved edge batch this call.
    pub max_edges: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BfsStop {
    WorkBudget,
    BatchBudget,
    EdgeBudget,
    VisitedLimit,
    FrontierLimit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reachability {
    /// The shortest unweighted path length under the selected relation/direction.
    /// Stored weights do not change BFS distance. A valid self path has length 0.
    Reachable {
        distance: u64,
    },
    Unreachable,
    Inconclusive(BfsStop),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BfsProgress {
    pub status: Reachability,
    pub work: usize,
    pub batches: usize,
    pub edges_loaded: usize,
    pub edges_examined: usize,
    pub visited: usize,
    pub frontier: usize,
}

type RetainedVec<T> = std::vec::Vec<T, Nyxus>;

/// Exact bounded BFS continuation, safe to save under an admitted owner.
///
/// The visited table uses at least twice min(max_visited, vertex_count) slots.
/// Each collision probe consumes work and can resume at that exact probe. Queue rows
/// remain until the cursor is dropped (at most max_visited `(vertex, depth)`
/// pairs); completed prefixes are not repeatedly moved. Total retained payload
/// is <= 48*min(max_visited, vertex_count) + 4096 bytes, before metadata/rounding.
/// No graph payload is copied except the single 256-edge continuation batch.
#[repr(C)]
pub struct BfsCursor {
    identity: CollectionId,
    revision: u64,
    vertices: u64,
    target: VertexId,
    incoming: bool,
    relation: RelationId,
    relation_set: bool,
    limits: BfsLimits,
    visited: RetainedVec<VertexId>,
    queue: RetainedVec<(VertexId, u64)>,
    head: usize,
    active_vertex: VertexId,
    active_depth: u64,
    active: bool,
    after: EdgeKey,
    after_set: bool,
    batch: [GraphEdge; GRAPH_BATCH_EDGES],
    batch_at: usize,
    batch_len: usize,
    more: bool,
    pending_probe: bool,
    probe: usize,
    // 0 searching, 1 reachable, 2 unreachable. Distance is valid for 1 only.
    terminal: u8,
    distance: u64,
}

// SAFETY: only the two explicitly Nyxus-allocated Vecs own dynamic storage.
// Every other field is inline integers/bools/arrays of integer-only records.
// No Global allocation, pointer, callback, provider or borrowed data is retained.
unsafe impl NyxusData for BfsCursor {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl BfsCursor {
    pub const CONTRACT: [u8; 32] = GRAPH_ALGORITHMS_POLICY;

    /// Initialize an exact visited table and queue with caller-admitted bounds.
    /// Work/space here is O(min(max_visited, vertex_count)), even when the
    /// reachable set is small. Limits retain the caller's original meaning.
    /// Bounds are checked before the reflexive path rule. A valid reflexive
    /// query returns distance 0 without allocating a visited table or queue.
    pub fn new<G: GraphRead + ?Sized>(
        graph: &G,
        source: VertexId,
        target: VertexId,
        direction: Direction,
        relation: Option<RelationId>,
        limits: BfsLimits,
    ) -> Result<Self> {
        validate_vertex(graph, source, direction)?;
        validate_vertex(graph, target, direction)?;
        if limits.max_visited > BFS_MAX_VISITED || limits.max_frontier > limits.max_visited {
            return Err(Error::Capacity);
        }
        if source != target && (limits.max_visited == 0 || limits.max_frontier == 0) {
            return Err(Error::Capacity);
        }
        let mut cursor = Self {
            identity: graph.identity(),
            revision: graph.revision(),
            vertices: graph.vertex_count(),
            target,
            incoming: direction == Direction::Incoming,
            relation: relation.unwrap_or(0),
            relation_set: relation.is_some(),
            limits,
            visited: RetainedVec::new_in(Nyxus),
            queue: RetainedVec::new_in(Nyxus),
            head: 0,
            active_vertex: 0,
            active_depth: 0,
            active: false,
            after: EdgeKey {
                relation: 0,
                target: 0,
            },
            after_set: false,
            batch: [GraphEdge::default(); GRAPH_BATCH_EDGES],
            batch_at: 0,
            batch_len: 0,
            more: true,
            pending_probe: false,
            probe: 0,
            terminal: if source == target { 1 } else { 0 },
            distance: 0,
        };
        if source != target {
            // Exact membership permits each valid vertex to be enqueued once.
            // No graph can use capacity beyond its immutable captured domain.
            // Retain caller limits: this changes allocation, not stop semantics.
            let effective_visited = usize::try_from(cursor.vertices)
                .unwrap_or(usize::MAX)
                .min(limits.max_visited);
            let slots = (effective_visited * 2).next_power_of_two();
            cursor
                .visited
                .try_reserve_exact(slots)
                .map_err(|_| Error::Capacity)?;
            cursor.visited.resize(slots, u64::MAX);
            cursor
                .queue
                .try_reserve_exact(effective_visited)
                .map_err(|_| Error::Capacity)?;
            let slot = visited_hash(source) as usize & (slots - 1);
            cursor.visited[slot] = source;
            cursor.queue.push((source, 0));
        }
        Ok(cursor)
    }

    pub fn visited_count(&self) -> usize {
        self.queue.len()
    }
    pub fn frontier_count(&self) -> usize {
        self.queue.len() - self.head + usize::from(self.active)
    }
    /// Exact initialized element bytes, excluding allocator/container metadata.
    pub fn scratch_bytes(&self) -> usize {
        self.visited.len() * core::mem::size_of::<VertexId>()
            + self.queue.capacity() * core::mem::size_of::<(VertexId, u64)>()
            + core::mem::size_of::<[GraphEdge; GRAPH_BATCH_EDGES]>()
    }

    fn progress(
        &self,
        status: Reachability,
        work: usize,
        batches: usize,
        edges_loaded: usize,
        edges_examined: usize,
    ) -> BfsProgress {
        BfsProgress {
            status,
            work,
            batches,
            edges_loaded,
            edges_examined,
            visited: self.visited_count(),
            frontier: self.frontier_count(),
        }
    }

    /// Continue this graph revision. Returns [`CursorError::Stale`] before cursor
    /// changes, even after a conclusive result. Zero work performs no graph reads.
    ///
    /// Capacity stops preserve the exact unprocessed edge. They never authorize
    /// Unreachable; start a new cursor with larger bounds to explore further.
    /// Provider errors can leave continuation progress changed; hosts must abort
    /// failed persistent operations and rely on IC rollback, like graph writes.
    pub fn resume<G: GraphRead + ?Sized>(
        &mut self,
        graph: &G,
        storage: &dyn Storage,
        budget: BfsBudget,
        workspace: &mut Workspace<'_>,
    ) -> core::result::Result<BfsProgress, CursorError> {
        validate_graph(graph, self.identity, self.revision, self.vertices)?;
        // Validate the provider even for a terminal/zero-budget fast path.
        storage.validate(self.identity)?;
        let mut adjacency = Adjacency::new(graph, storage, workspace);
        let mut work = 0;
        let mut batches = 0;
        let mut edges_loaded = 0;
        let mut edges_examined = 0;
        let status = loop {
            if self.terminal == 1 {
                break Reachability::Reachable {
                    distance: self.distance,
                };
            }
            if self.terminal == 2 {
                break Reachability::Unreachable;
            }
            if !self.active && self.head == self.queue.len() {
                self.terminal = 2;
                break Reachability::Unreachable;
            }
            if work == budget.max_work {
                break Reachability::Inconclusive(BfsStop::WorkBudget);
            }
            if !self.active {
                work += 1;
                (self.active_vertex, self.active_depth) = self.queue[self.head];
                self.head += 1;
                self.active = true;
                self.after_set = false;
                self.batch_at = 0;
                self.batch_len = 0;
                self.more = true;
                continue;
            }
            if self.pending_probe {
                work += 1;
                let edge = self.batch[self.batch_at];
                let seen = self.visited[self.probe];
                if seen == edge.target {
                    self.pending_probe = false;
                    self.batch_at += 1;
                } else if seen == u64::MAX {
                    if self.queue.len() == self.limits.max_visited {
                        break Reachability::Inconclusive(BfsStop::VisitedLimit);
                    }
                    if self.frontier_count() == self.limits.max_frontier {
                        break Reachability::Inconclusive(BfsStop::FrontierLimit);
                    }
                    self.visited[self.probe] = edge.target;
                    self.queue.push((edge.target, self.active_depth + 1));
                    self.pending_probe = false;
                    self.batch_at += 1;
                } else {
                    self.probe = (self.probe + 1) & (self.visited.len() - 1);
                }
                continue;
            }
            if self.batch_at < self.batch_len {
                work += 1;
                edges_examined += 1;
                let edge = self.batch[self.batch_at];
                if edge.target >= self.vertices {
                    return Err(Error::Corrupt("graph neighbor vertex").into());
                }
                if edge.target == self.target {
                    self.distance = self.active_depth + 1;
                    self.terminal = 1;
                    continue;
                }
                self.probe = visited_hash(edge.target) as usize & (self.visited.len() - 1);
                self.pending_probe = true;
                continue;
            }
            if !self.more {
                work += 1;
                self.active = false;
                continue;
            }
            if batches == budget.max_batches {
                break Reachability::Inconclusive(BfsStop::BatchBudget);
            }
            if edges_loaded == budget.max_edges {
                break Reachability::Inconclusive(BfsStop::EdgeBudget);
            }
            let take = GRAPH_BATCH_EDGES.min(budget.max_edges - edges_loaded);
            work += 1;
            let page = adjacency.neighbors_into(
                self.active_vertex,
                if self.incoming {
                    Direction::Incoming
                } else {
                    Direction::Outgoing
                },
                self.relation_set.then_some(self.relation),
                self.after_set.then_some(self.after),
                &mut self.batch[..take],
            )?;
            if page.written > take || (page.written == 0 && page.has_more) {
                return Err(Error::Corrupt("graph neighbor progress").into());
            }
            batches += 1;
            edges_loaded += page.written;
            self.batch_at = 0;
            self.batch_len = page.written;
            self.more = page.has_more;
            if page.written != 0 {
                self.after = self.batch[page.written - 1].key();
                self.after_set = true;
            }
        };
        Ok(self.progress(status, work, batches, edges_loaded, edges_examined))
    }
}

fn visited_hash(mut value: u64) -> u64 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

/// Matching edge identity with both payload weights, neither silently preferred.
/// With a single relation selected this is the ordinary target intersection.
/// Without a filter the identity is `(relation,target)`, not target alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommonNeighbor {
    pub key: EdgeKey,
    pub left_weight: u32,
    pub right_weight: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntersectionBudget {
    /// One unit per merge comparison or fresh neighbor API call.
    pub max_work: usize,
    pub max_batches: usize,
    pub max_edges: usize,
    pub max_results: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntersectionStop {
    WorkBudget,
    BatchBudget,
    EdgeBudget,
    ResultBudget,
    OutputFull,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntersectionStatus {
    Complete,
    Inconclusive(IntersectionStop),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntersectionProgress {
    pub status: IntersectionStatus,
    pub written: usize,
    pub work: usize,
    pub batches: usize,
    pub edges_loaded: usize,
}

#[repr(C)]
struct EdgeStream {
    vertex: VertexId,
    after: EdgeKey,
    after_set: bool,
    batch: [GraphEdge; GRAPH_BATCH_EDGES],
    at: usize,
    len: usize,
    more: bool,
}

impl EdgeStream {
    fn new(vertex: VertexId) -> Self {
        Self {
            vertex,
            after: EdgeKey {
                relation: 0,
                target: 0,
            },
            after_set: false,
            batch: [GraphEdge::default(); GRAPH_BATCH_EDGES],
            at: 0,
            len: 0,
            more: true,
        }
    }
    fn exhausted(&self) -> bool {
        self.at == self.len && !self.more
    }
}

/// Two sorted neighbor streams. The saved batches avoid rereads when a call
/// pauses midway through a batch. No transient scratch must survive an await.
#[repr(C)]
pub struct IntersectionCursor {
    identity: CollectionId,
    revision: u64,
    vertices: u64,
    incoming: bool,
    relation: RelationId,
    relation_set: bool,
    left: EdgeStream,
    right: EdgeStream,
    complete: bool,
}

// SAFETY: all fields are inline integer-only records and fixed arrays. No owned
// dynamic allocation or borrow exists, and no native enum is persisted.
unsafe impl NyxusData for IntersectionCursor {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl IntersectionCursor {
    pub const CONTRACT: [u8; 32] = GRAPH_ALGORITHMS_POLICY;

    pub fn new<G: GraphRead + ?Sized>(
        graph: &G,
        left: VertexId,
        right: VertexId,
        direction: Direction,
        relation: Option<RelationId>,
    ) -> Result<Self> {
        validate_vertex(graph, left, direction)?;
        validate_vertex(graph, right, direction)?;
        Ok(Self {
            identity: graph.identity(),
            revision: graph.revision(),
            vertices: graph.vertex_count(),
            incoming: direction == Direction::Incoming,
            relation: relation.unwrap_or(0),
            relation_set: relation.is_some(),
            left: EdgeStream::new(left),
            right: EdgeStream::new(right),
            complete: false,
        })
    }

    /// Sorted merge of exact identities. An empty output or zero result budget
    /// performs no neighbor reads. This does not declare the intersection empty.
    /// Returns [`CursorError::Stale`] before cursor changes. Abort failed persistent
    /// operations on other errors and rely on IC rollback.
    pub fn resume<G: GraphRead + ?Sized>(
        &mut self,
        graph: &G,
        storage: &dyn Storage,
        budget: IntersectionBudget,
        output: &mut [CommonNeighbor],
        workspace: &mut Workspace<'_>,
    ) -> core::result::Result<IntersectionProgress, CursorError> {
        validate_graph(graph, self.identity, self.revision, self.vertices)?;
        storage.validate(self.identity)?;
        let mut adjacency = Adjacency::new(graph, storage, workspace);
        let mut work = 0;
        let mut batches = 0;
        let mut edges_loaded = 0;
        let mut written = 0;
        let status = loop {
            if self.complete || self.left.exhausted() || self.right.exhausted() {
                self.complete = true;
                break IntersectionStatus::Complete;
            }
            if written == output.len() {
                break IntersectionStatus::Inconclusive(IntersectionStop::OutputFull);
            }
            if written == budget.max_results {
                break IntersectionStatus::Inconclusive(IntersectionStop::ResultBudget);
            }
            if work == budget.max_work {
                break IntersectionStatus::Inconclusive(IntersectionStop::WorkBudget);
            }
            let need_left = self.left.at == self.left.len;
            let need_right = self.right.at == self.right.len;
            if need_left || need_right {
                if batches == budget.max_batches {
                    break IntersectionStatus::Inconclusive(IntersectionStop::BatchBudget);
                }
                if edges_loaded == budget.max_edges {
                    break IntersectionStatus::Inconclusive(IntersectionStop::EdgeBudget);
                }
                let take = GRAPH_BATCH_EDGES.min(budget.max_edges - edges_loaded);
                let stream = if need_left {
                    &mut self.left
                } else {
                    &mut self.right
                };
                work += 1;
                let page = adjacency.neighbors_into(
                    stream.vertex,
                    if self.incoming {
                        Direction::Incoming
                    } else {
                        Direction::Outgoing
                    },
                    self.relation_set.then_some(self.relation),
                    stream.after_set.then_some(stream.after),
                    &mut stream.batch[..take],
                )?;
                if page.written > take || (page.written == 0 && page.has_more) {
                    return Err(Error::Corrupt("graph neighbor progress").into());
                }
                batches += 1;
                edges_loaded += page.written;
                stream.at = 0;
                stream.len = page.written;
                stream.more = page.has_more;
                if page.written != 0 {
                    stream.after = stream.batch[page.written - 1].key();
                    stream.after_set = true;
                }
                continue;
            }
            let merged = merge_neighbors(
                &self.left.batch[self.left.at..self.left.len],
                &self.right.batch[self.right.at..self.right.len],
                budget.max_work - work,
                (output.len() - written).min(budget.max_results - written),
                |left, right| {
                    output[written] = CommonNeighbor {
                        key: left.key(),
                        left_weight: left.weight,
                        right_weight: right.weight,
                    };
                    written += 1;
                },
            );
            work += merged.work;
            self.left.at += merged.left_consumed;
            self.right.at += merged.right_consumed;
        };
        Ok(IntersectionProgress {
            status,
            written,
            work,
            batches,
            edges_loaded,
        })
    }
}
