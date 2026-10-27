//! Native retained exact relationships. No stable-memory provider or Store access
//! is involved: the owner lends this value under its ordinary memory guard.
#![feature(arbitrary_self_types_pointers)]
#![deny(unsafe_op_in_unsafe_fn)]

use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};
pub use cdk_rsx_graph::{AdjacencyRead, Direction, Neighbor, NeighborPage, merge_neighbors};

pub type VertexId = u64;
pub type RelationId = u32;
pub const GRAPH_POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "nyxus-exact-graph-v1",
    &[],
    &[
        cdk_rsx_source_policy::source_policy!("lib.rs", "adjacency.rs"),
        cdk_rsx_graph::GRAPH_POLICY,
    ],
);

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, NyxusData)]
pub struct EdgeKey {
    pub relation: RelationId,
    pub target: VertexId,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, NyxusData)]
pub struct GraphEdge {
    pub target: VertexId,
    pub relation: RelationId,
    pub weight: u32,
}
impl GraphEdge {
    pub const fn key(self) -> EdgeKey {
        EdgeKey {
            relation: self.relation,
            target: self.target,
        }
    }
}
const _: () = assert!(core::mem::size_of::<GraphEdge>() == 16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Bounds,
    ReverseDisabled,
    Shrink,
    Capacity,
}
pub type Result<T> = core::result::Result<T, Error>;

// These private carriers are the sole opaque recursive admission edges. Their
// complete native field/pointee layouts are reflected by the owning memory.
#[repr(transparent)]
struct Retained<T: NyxusData>(std::vec::Vec<T, Nyxus>);
// SAFETY: growth, destruction and every element use Nyxus. No Global allocation,
// borrowed/static pointer, code address, cell or module attachment is retained.
unsafe impl<T: NyxusData> NyxusData for Retained<T> {
    const __NYXUS_POLICY: [u8; 32] = GRAPH_POLICY;
}
mod adjacency;
use adjacency::Adjacency;
pub use adjacency::Neighbors;

/// One owner-local graph. Logical IDs are dense `[0, vertex_count)` identifiers;
/// neither allocator addresses nor the liveness of foreign business records.
#[repr(C)]
#[derive(NyxusData)]
pub struct NyxusGraph {
    outgoing: Retained<Adjacency>,
    incoming: Retained<Adjacency>,
    edges: u64,
    revision: u64,
    reverse: bool,
}
impl NyxusGraph {
    pub const CONTRACT: [u8; 32] = GRAPH_POLICY;
    pub fn new(vertices: u64, reverse: bool) -> Result<Self> {
        let mut graph = Self {
            outgoing: Retained(std::vec::Vec::new_in(Nyxus)),
            incoming: Retained(std::vec::Vec::new_in(Nyxus)),
            edges: 0,
            revision: 0,
            reverse,
        };
        graph.resize(vertices)?;
        Ok(graph)
    }
    pub fn vertex_count(&self) -> u64 {
        self.outgoing.0.len() as u64
    }
    pub fn edge_count(&self) -> u64 {
        self.edges
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn has_reverse(&self) -> bool {
        self.reverse
    }
    fn index(&self, vertex: u64) -> Result<usize> {
        let index = usize::try_from(vertex).map_err(|_| Error::Bounds)?;
        if index >= self.outgoing.0.len() {
            Err(Error::Bounds)
        } else {
            Ok(index)
        }
    }
    fn resize(&mut self, vertices: u64) -> Result<()> {
        let count = usize::try_from(vertices).map_err(|_| Error::Capacity)?;
        if count
            .checked_mul(core::mem::size_of::<Adjacency>())
            .is_none_or(|bytes| bytes > isize::MAX as usize)
        {
            return Err(Error::Capacity);
        }
        self.outgoing.0.resize_with(count, Adjacency::new);
        if self.reverse {
            self.incoming.0.resize_with(count, Adjacency::new);
        }
        Ok(())
    }
    pub fn grow_vertices(&mut self, vertices: u64) -> Result<()> {
        if vertices < self.vertex_count() {
            return Err(Error::Shrink);
        }
        if vertices == self.vertex_count() {
            return Ok(());
        }
        self.resize(vertices)?;
        self.advance_revision(1);
        Ok(())
    }
    fn advance_revision(&mut self, count: u64) {
        self.revision = self
            .revision
            .checked_add(count)
            .expect("graph revision exhausted");
    }
    pub fn edge(&self, source: u64, key: EdgeKey) -> Result<Option<u32>> {
        let source = self.index(source)?;
        self.index(key.target)?;
        Ok(self.outgoing.0[source].edge(key))
    }
    pub fn upsert(&mut self, source: u64, edge: GraphEdge) -> Result<Option<u32>> {
        let s = self.index(source)?;
        let t = self.index(edge.target)?;
        let previous = self.outgoing.0[s].edge(edge.key());
        if previous == Some(edge.weight) {
            return Ok(previous);
        }
        self.outgoing.0[s].set(edge.key(), edge.weight);
        if self.reverse {
            self.incoming.0[t].set(
                EdgeKey {
                    relation: edge.relation,
                    target: source,
                },
                edge.weight,
            );
        }
        if previous.is_none() {
            self.edges += 1;
        }
        self.advance_revision(1);
        Ok(previous)
    }
    pub fn remove(&mut self, source: u64, key: EdgeKey) -> Result<Option<u32>> {
        let s = self.index(source)?;
        let t = self.index(key.target)?;
        let previous = self.outgoing.0[s].edge(key);
        if previous.is_none() {
            return Ok(None);
        }
        self.outgoing.0[s].remove(key);
        if self.reverse {
            self.incoming.0[t].remove(EdgeKey {
                relation: key.relation,
                target: source,
            });
        }
        self.edges -= 1;
        self.advance_revision(1);
        Ok(previous)
    }
    /// Sequential semantics, including repeated identities: previous values keep
    /// input order and every actual transition advances revision. Validate every
    /// vertex before any write. Allocation failure traps and needs host rollback.
    pub fn apply_batch(&mut self, changes: &[EdgeChange]) -> Result<std::vec::Vec<Option<u32>>> {
        for change in changes {
            self.index(change.source)?;
            self.index(change.edge.target)?;
        }
        if changes.len() < 32 {
            let mut previous = std::vec::Vec::with_capacity(changes.len());
            for change in changes {
                previous.push(if change.remove {
                    self.remove(change.source, change.edge.key())?
                } else {
                    self.upsert(change.source, change.edge)?
                });
            }
            return Ok(previous);
        }
        // Group independent identities while retaining input order within each
        // identity. This computes every sequential previous value and revision
        // transition before installing only the final state of each identity.
        let mut order: std::vec::Vec<usize> = (0..changes.len()).collect();
        order.sort_unstable_by_key(|&index| {
            (changes[index].source, changes[index].edge.key(), index)
        });
        let mut previous = vec![None; changes.len()];
        let mut updates = std::vec::Vec::new();
        let mut transitions = 0u64;
        let mut edge_count = self.edges;
        let mut head = 0;
        while head < order.len() {
            let first = changes[order[head]];
            let source = first.source;
            let key = first.edge.key();
            let initial = self.outgoing.0[source as usize].edge(key);
            let mut current = initial;
            while head < order.len() {
                let index = order[head];
                let change = changes[index];
                if change.source != source || change.edge.key() != key {
                    break;
                }
                previous[index] = current;
                let next = if change.remove {
                    None
                } else {
                    Some(change.edge.weight)
                };
                if next != current {
                    transitions += 1;
                }
                current = next;
                head += 1;
            }
            if current != initial {
                match (initial, current) {
                    (None, Some(_)) => edge_count += 1,
                    (Some(_), None) => edge_count -= 1,
                    _ => {}
                }
                updates.push(Update {
                    source,
                    key,
                    weight: current,
                    present: initial.is_some(),
                });
            }
        }
        let revision = self
            .revision
            .checked_add(transitions)
            .expect("graph revision exhausted");
        Self::apply_direction(&mut self.outgoing.0, &updates);
        if self.reverse {
            for update in &mut updates {
                core::mem::swap(&mut update.source, &mut update.key.target);
            }
            updates.sort_unstable_by_key(|update| (update.source, update.key));
            Self::apply_direction(&mut self.incoming.0, &updates);
        }
        self.edges = edge_count;
        self.revision = revision;
        Ok(previous)
    }
    fn apply_direction(directory: &mut [Adjacency], updates: &[Update]) {
        let mut start = 0;
        while start < updates.len() {
            let source = updates[start].source;
            let mut end = start + 1;
            while end < updates.len() && updates[end].source == source {
                end += 1;
            }
            directory[source as usize].apply_updates(&updates[start..end]);
            start = end;
        }
    }
    pub fn neighbors(
        &self,
        vertex: u64,
        direction: Direction,
        relation: Option<u32>,
        after: Option<EdgeKey>,
    ) -> Result<Neighbors<'_>> {
        let index = self.index(vertex)?;
        let adjacency = match direction {
            Direction::Outgoing => &self.outgoing.0[index],
            Direction::Incoming if self.reverse => &self.incoming.0[index],
            Direction::Incoming => return Err(Error::ReverseDisabled),
        };
        Ok(adjacency.neighbors(relation, after))
    }
    pub fn neighbors_into(
        &self,
        vertex: u64,
        direction: Direction,
        relation: Option<u32>,
        after: Option<EdgeKey>,
        output: &mut [GraphEdge],
    ) -> Result<NeighborPage> {
        let mut iter = self.neighbors(vertex, direction, relation, after)?;
        let mut written = 0;
        for destination in output {
            let Some(edge) = iter.next() else {
                return Ok(NeighborPage {
                    written,
                    has_more: false,
                });
            };
            *destination = edge;
            written += 1;
        }
        Ok(NeighborPage {
            written,
            has_more: iter.next().is_some(),
        })
    }
}

impl Neighbor for GraphEdge {
    type Key = EdgeKey;
    fn key(self) -> Self::Key {
        GraphEdge::key(self)
    }
    fn target(self) -> u64 {
        self.target
    }
    fn relation(self) -> u32 {
        self.relation
    }
    fn weight(self) -> u32 {
        self.weight
    }
}

impl AdjacencyRead for &NyxusGraph {
    type Edge = GraphEdge;
    type Error = Error;
    fn vertex_count(&self) -> u64 {
        NyxusGraph::vertex_count(self)
    }
    fn revision(&self) -> u64 {
        NyxusGraph::revision(self)
    }
    fn has_reverse(&self) -> bool {
        NyxusGraph::has_reverse(self)
    }
    fn neighbors_into(
        &mut self,
        vertex: u64,
        direction: Direction,
        relation: Option<u32>,
        after: Option<EdgeKey>,
        output: &mut [GraphEdge],
    ) -> Result<NeighborPage> {
        NyxusGraph::neighbors_into(self, vertex, direction, relation, after, output)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeChange {
    pub source: u64,
    pub edge: GraphEdge,
    pub remove: bool,
}

// Transient batch preparation only; deliberately not admitted retained Data.
struct Update {
    source: u64,
    key: EdgeKey,
    weight: Option<u32>,
    present: bool,
}
