//! Exact directed relationships over fixed-width logical vertex IDs.
use crate::{CollectionId, Error, Fixed, Result, Storage, Workspace};
pub use cdk_rsx_graph::{AdjacencyRead, Direction, Neighbor, NeighborPage, merge_neighbors};
pub type VertexId = u64;
pub type RelationId = u32;
/// Exclusive, logical pagination anchor. Ordering excludes the edge weight.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EdgeKey {
    pub relation: RelationId,
    pub target: VertexId,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
impl Fixed for GraphEdge {
    const WIDTH: usize = 16;
    const CONTRACT: [u8; 32] = crate::width_contract(
        "minima-graph-edge-le-v1",
        16,
        &[
            cdk_rsx_source_policy::source_policy!(),
            crate::MINIMA_POLICY,
            cdk_rsx_graph::GRAPH_POLICY,
        ],
    );
    fn encode(&self, out: &mut [u8]) {
        out[..8].copy_from_slice(&self.target.to_le_bytes());
        out[8..12].copy_from_slice(&self.relation.to_le_bytes());
        out[12..16].copy_from_slice(&self.weight.to_le_bytes());
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 16 {
            return Err(Error::Bounds);
        }
        Ok(Self {
            target: u64::from_le_bytes(bytes[..8].try_into().unwrap()),
            relation: u32::from_le_bytes(bytes[8..12].try_into().unwrap()),
            weight: u32::from_le_bytes(bytes[12..16].try_into().unwrap()),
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
/// Statically dispatched shared query surface. Payload remains owned by each graph.
pub trait GraphRead {
    fn adjacency<'a, 'w>(
        &'a self,
        storage: &'a dyn Storage,
        workspace: &'a mut Workspace<'w>,
    ) -> Adjacency<'a, 'w, Self>
    where
        Self: Sized,
    {
        Adjacency::new(self, storage, workspace)
    }
    fn identity(&self) -> CollectionId;
    fn revision(&self) -> u64;
    fn vertex_count(&self) -> u64;
    fn edge_count(&self) -> u64;
    fn has_reverse(&self) -> bool;
    fn block_count(&self) -> usize;
    fn edge(
        &self,
        storage: &dyn Storage,
        source: VertexId,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>>;
    fn neighbors_into(
        &self,
        storage: &dyn Storage,
        vertex: VertexId,
        direction: Direction,
        relation: Option<RelationId>,
        after: Option<EdgeKey>,
        output: &mut [GraphEdge],
        workspace: &mut Workspace<'_>,
    ) -> Result<NeighborPage>;
}

/// Borrowed logical adjacency. Workspace and storage remain inside this
/// synchronous adapter; the owning graph and saved cursors keep their identity.
pub struct Adjacency<'a, 'w, G: GraphRead + ?Sized> {
    graph: &'a G,
    storage: &'a dyn Storage,
    workspace: &'a mut Workspace<'w>,
}

impl<'a, 'w, G: GraphRead + ?Sized> Adjacency<'a, 'w, G> {
    pub fn new(graph: &'a G, storage: &'a dyn Storage, workspace: &'a mut Workspace<'w>) -> Self {
        Self {
            graph,
            storage,
            workspace,
        }
    }
}

impl<G: GraphRead + ?Sized> AdjacencyRead for Adjacency<'_, '_, G> {
    type Edge = GraphEdge;
    type Error = Error;
    fn vertex_count(&self) -> u64 {
        self.graph.vertex_count()
    }
    fn revision(&self) -> u64 {
        self.graph.revision()
    }
    fn has_reverse(&self) -> bool {
        self.graph.has_reverse()
    }
    fn neighbors_into(
        &mut self,
        vertex: u64,
        direction: Direction,
        relation: Option<u32>,
        after: Option<EdgeKey>,
        output: &mut [GraphEdge],
    ) -> Result<NeighborPage> {
        self.graph.neighbors_into(
            self.storage,
            vertex,
            direction,
            relation,
            after,
            output,
            self.workspace,
        )
    }
}
/// Expected rejections precede mutation; backend mutation failures require host abort.
pub trait GraphMut: GraphRead {
    /// Append logical vertex IDs up to this count. Shrinking is rejected;
    /// equality is a no-op. Existing edges and IDs retain their meaning.
    fn grow_vertices(
        &mut self,
        storage: &mut dyn Storage,
        new_count: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<()>;
    fn upsert(
        &mut self,
        storage: &mut dyn Storage,
        source: VertexId,
        edge: GraphEdge,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>>;
    fn remove(
        &mut self,
        storage: &mut dyn Storage,
        source: VertexId,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>>;
}

pub mod pma;
pub use pma::PackedGraph;
pub mod pages;
pub use pages::PagedGraph;
pub mod delta;
pub use delta::DeltaGraph;
pub mod csr;
pub use csr::{FrozenGraph, FrozenGraphBuildConfig};
pub mod algorithms;
