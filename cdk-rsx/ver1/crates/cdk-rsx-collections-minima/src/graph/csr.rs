//! Frozen CSR/CSC reference: packed offset directories and sorted edge arrays.
//!
//! This borrows the offset-plus-adjacency organization documented by GraphAr;
//! it is not GraphAr's file format. One Minima owner packs all vertices and both
//! directions. Bulk construction costs O(V + E log E), including reverse sort.
//! Sorted construction avoids the outgoing sort, but still sorts the reverse.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("csr.rs", "mod.rs");

use super::{Direction, EdgeKey, GraphEdge, GraphRead, NeighborPage, VertexId};
use crate::{Collection, CollectionId, Error, Fixed, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;

const EDGES_PER_NODE: u64 = (NODE_BYTES / GraphEdge::WIDTH) as u64;
const OFFSETS_PER_NODE: u64 = (NODE_BYTES / 8) as u64;

#[derive(Clone, Copy, Debug)]
pub struct FrozenGraphBuildConfig {
    pub max_vertices: u64,
    pub max_edges: usize,
}

impl Default for FrozenGraphBuildConfig {
    fn default() -> Self {
        Self {
            max_vertices: 16_777_216,
            max_edges: 16_777_216,
        }
    }
}

/// Move-only retained descriptor. All edge/offset bytes belong to `collection`.
#[repr(C)]
pub struct FrozenGraph {
    collection: Collection,
    vertices: u64,
    edges: u64,
    offset_nodes: u64,
    edge_nodes: u64,
    reverse: bool,
}

// SAFETY: Collection is the only owning field; the rest is inline configuration.
// No Global vector, workspace, node view or provider is retained.
unsafe impl NyxusData for FrozenGraph {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl FrozenGraph {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "minima-frozen-csr-csc-v1",
        &[
            "one owner; node-aligned u64 vertex offsets and packed 16-byte edges",
            "dense vertex IDs; unique sorted (relation,target) edge identity",
            "outgoing CSR; optional exact reverse CSC; empty offsets implicit",
        ],
        &[
            cdk_rsx_graph::GRAPH_POLICY,
            crate::MINIMA_POLICY,
            SOURCE_POLICY,
            GraphEdge::CONTRACT,
        ],
    );

    /// Sort unique `(source, relation, target)` identities before allocating.
    /// Weight is payload; even equal-weight duplicate identities reject.
    pub fn build(
        storage: &mut dyn Storage,
        vertices: u64,
        reverse: bool,
        mut entries: Vec<(VertexId, GraphEdge)>,
        config: FrozenGraphBuildConfig,
        workspace: &mut Workspace<'_>,
    ) -> Result<Self> {
        Self::validate_input(vertices, &entries, config)?;
        entries.sort_unstable_by_key(|&(source, edge)| (source, edge.key()));
        Self::from_sorted(storage, vertices, reverse, entries, config, workspace)
    }

    /// Input must increase strictly by `(source, relation, target)`.
    /// Known bounds, ordering and arithmetic errors reject before allocation.
    pub fn from_sorted(
        storage: &mut dyn Storage,
        vertices: u64,
        reverse: bool,
        mut entries: Vec<(VertexId, GraphEdge)>,
        config: FrozenGraphBuildConfig,
        workspace: &mut Workspace<'_>,
    ) -> Result<Self> {
        Self::validate_input(vertices, &entries, config)?;
        if entries
            .windows(2)
            .any(|pair| (pair[0].0, pair[0].1.key()) >= (pair[1].0, pair[1].1.key()))
        {
            return Err(Error::InvalidInput("frozen graph identities must increase"));
        }
        let edges = entries.len() as u64;
        // An edgeless graph has implicit all-zero directories and no payload.
        let offset_nodes = if edges == 0 {
            0
        } else {
            vertices
                .checked_add(1)
                .ok_or(Error::Capacity)?
                .div_ceil(OFFSETS_PER_NODE)
        };
        let edge_nodes = edges.div_ceil(EDGES_PER_NODE);
        let direction_nodes = offset_nodes
            .checked_add(edge_nodes)
            .ok_or(Error::Capacity)?;
        let nodes = direction_nodes
            .checked_mul(if reverse { 2 } else { 1 })
            .ok_or(Error::Capacity)?;
        nodes
            .checked_mul(NODE_BYTES as u64)
            .ok_or(Error::Capacity)?;
        let mut graph = Self {
            collection: Collection::new(storage)?,
            vertices,
            edges,
            offset_nodes,
            edge_nodes,
            reverse,
        };
        graph.collection.ensure_nodes(storage, nodes)?;
        if edges != 0 {
            graph.write_direction(storage, 0, &entries, workspace)?;
            if reverse {
                // Reuse caller-owned build input, never retain a second edge map.
                for (source, edge) in &mut entries {
                    core::mem::swap(source, &mut edge.target);
                }
                entries.sort_unstable_by_key(|&(source, edge)| (source, edge.key()));
                graph.write_direction(storage, direction_nodes, &entries, workspace)?;
            }
        }
        Ok(graph)
    }

    fn validate_input(
        vertices: u64,
        entries: &[(VertexId, GraphEdge)],
        config: FrozenGraphBuildConfig,
    ) -> Result<()> {
        if vertices > config.max_vertices || entries.len() > config.max_edges {
            return Err(Error::Capacity);
        }
        if entries
            .iter()
            .any(|&(source, edge)| source >= vertices || edge.target >= vertices)
        {
            return Err(Error::Bounds);
        }
        Ok(())
    }

    fn write_direction(
        &self,
        storage: &mut dyn Storage,
        base: u64,
        entries: &[(VertexId, GraphEdge)],
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let mut edge_at = 0;
        let mut vertex = 0;
        while vertex <= self.vertices {
            let take = (self.vertices - vertex + 1).min(OFFSETS_PER_NODE) as usize;
            let bytes = &mut workspace.bytes_mut()[..take * 8];
            for (slot, encoded) in bytes.chunks_exact_mut(8).enumerate() {
                let owner = vertex + slot as u64;
                while edge_at < entries.len() && entries[edge_at].0 < owner {
                    edge_at += 1;
                }
                encoded.copy_from_slice(&(edge_at as u64).to_le_bytes());
            }
            self.collection.write_at(
                storage,
                (base + vertex / OFFSETS_PER_NODE) * NODE_BYTES as u64,
                bytes,
            )?;
            vertex += take as u64;
        }
        for (node, chunk) in entries.chunks(EDGES_PER_NODE as usize).enumerate() {
            let bytes = &mut workspace.bytes_mut()[..chunk.len() * GraphEdge::WIDTH];
            for ((_, edge), encoded) in chunk.iter().zip(bytes.chunks_exact_mut(GraphEdge::WIDTH)) {
                edge.encode(encoded);
            }
            self.collection.write_at(
                storage,
                (base + self.offset_nodes + node as u64) * NODE_BYTES as u64,
                bytes,
            )?;
        }
        Ok(())
    }

    pub fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub fn vertex_count(&self) -> u64 {
        self.vertices
    }
    pub fn edge_count(&self) -> u64 {
        self.edges
    }
    pub fn has_reverse(&self) -> bool {
        self.reverse
    }
    pub fn block_count(&self) -> usize {
        self.collection.block_count()
    }
    /// Frozen graphs never change; identity separates distinct frozen builds.
    pub fn revision(&self) -> u64 {
        0
    }
    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.retire(storage)
    }

    fn range(
        &self,
        storage: &dyn Storage,
        vertex: VertexId,
        direction: Direction,
        workspace: &mut Workspace<'_>,
    ) -> Result<(u64, u64, u64)> {
        self.collection.validate(storage)?;
        if vertex >= self.vertices {
            return Err(Error::Bounds);
        }
        if direction == Direction::Incoming && !self.reverse {
            return Err(Error::InvalidInput("graph has no reverse index"));
        }
        if self.edges == 0 {
            return Ok((0, 0, 0));
        }
        let base = if direction == Direction::Incoming {
            self.offset_nodes + self.edge_nodes
        } else {
            0
        };
        self.collection.read_at(
            storage,
            base * NODE_BYTES as u64 + vertex * 8,
            &mut workspace.bytes_mut()[..16],
        )?;
        let bytes = workspace.bytes();
        let start = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let end = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
        if start > end || end > self.edges {
            return Err(Error::Corrupt("graph offset range"));
        }
        Ok((base + self.offset_nodes, start, end))
    }

    /// Search node maxima, then the selected in-node interval. Each search
    /// fetches a whole edge node rather than scalar records per comparison.
    /// The final workspace node is returned as a nonowning numeric cache tag.
    fn seek(
        &self,
        storage: &dyn Storage,
        base: u64,
        start: u64,
        end: u64,
        key: EdgeKey,
        strict: bool,
        workspace: &mut Workspace<'_>,
    ) -> Result<(u64, Option<u64>)> {
        if start == end {
            return Ok((end, None));
        }
        let mut left = start / EDGES_PER_NODE;
        let last = (end - 1) / EDGES_PER_NODE;
        let mut right = last + 1;
        let mut cached = None;
        while left < right {
            let middle = left + (right - left) / 2;
            let node = self
                .collection
                .read_node(storage, base + middle, workspace)?;
            cached = Some(middle);
            let last_index = end.min((middle + 1) * EDGES_PER_NODE) - 1;
            let at = (last_index % EDGES_PER_NODE) as usize * GraphEdge::WIDTH;
            let maximum = GraphEdge::decode(&node[at..at + GraphEdge::WIDTH])?.key();
            if maximum < key || (strict && maximum == key) {
                left = middle + 1;
            } else {
                right = middle;
            }
        }
        if left > last {
            return Ok((end, cached));
        }
        if cached != Some(left) {
            self.collection.read_node(storage, base + left, workspace)?;
            cached = Some(left);
        }
        let mut lo = start.max(left * EDGES_PER_NODE);
        let mut hi = end.min((left + 1) * EDGES_PER_NODE);
        let node = workspace.bytes();
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let at = (mid % EDGES_PER_NODE) as usize * GraphEdge::WIDTH;
            let candidate = GraphEdge::decode(&node[at..at + GraphEdge::WIDTH])?.key();
            if candidate < key || (strict && candidate == key) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        Ok((lo, cached))
    }
}

impl GraphRead for FrozenGraph {
    fn identity(&self) -> CollectionId {
        self.identity()
    }
    fn revision(&self) -> u64 {
        self.revision()
    }
    fn vertex_count(&self) -> u64 {
        self.vertices
    }
    fn edge_count(&self) -> u64 {
        self.edges
    }
    fn has_reverse(&self) -> bool {
        self.reverse
    }
    fn block_count(&self) -> usize {
        self.block_count()
    }

    fn edge(
        &self,
        storage: &dyn Storage,
        source: VertexId,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        // The target is an external argument even when the graph is empty.
        if key.target >= self.vertices {
            self.collection.validate(storage)?;
            return Err(Error::Bounds);
        }
        let (base, start, end) = self.range(storage, source, Direction::Outgoing, workspace)?;
        let (index, _) = self.seek(storage, base, start, end, key, false, workspace)?;
        if index == end {
            return Ok(None);
        }
        let at = (index % EDGES_PER_NODE) as usize * GraphEdge::WIDTH;
        let edge = GraphEdge::decode(&workspace.bytes()[at..at + GraphEdge::WIDTH])?;
        Ok((edge.key() == key).then_some(edge.weight))
    }

    fn neighbors_into(
        &self,
        storage: &dyn Storage,
        vertex: VertexId,
        direction: Direction,
        relation: Option<u32>,
        after: Option<EdgeKey>,
        output: &mut [GraphEdge],
        workspace: &mut Workspace<'_>,
    ) -> Result<NeighborPage> {
        let (base, start, end) = self.range(storage, vertex, direction, workspace)?;
        let (mut index, mut cached) = match (relation, after) {
            (Some(r), Some(anchor)) if anchor.relation > r => return Ok(NeighborPage::default()),
            (Some(r), Some(anchor)) if anchor.relation == r => {
                self.seek(storage, base, start, end, anchor, true, workspace)?
            }
            (Some(r), _) => self.seek(
                storage,
                base,
                start,
                end,
                EdgeKey {
                    relation: r,
                    target: 0,
                },
                false,
                workspace,
            )?,
            (None, Some(anchor)) => {
                self.seek(storage, base, start, end, anchor, true, workspace)?
            }
            (None, None) => (start, None),
        };
        // With no label filter, the directory/seek already proves whether a
        // qualifying edge remains. An empty output needs no payload lookahead.
        if relation.is_none() && output.is_empty() {
            return Ok(NeighborPage {
                written: 0,
                has_more: index < end,
            });
        }
        let mut written = 0;
        while index < end {
            let node = index / EDGES_PER_NODE;
            if cached != Some(node) {
                self.collection.read_node(storage, base + node, workspace)?;
                cached = Some(node);
            }
            let node_end = end.min((node + 1) * EDGES_PER_NODE);
            while index < node_end {
                let at = (index % EDGES_PER_NODE) as usize * GraphEdge::WIDTH;
                let edge = GraphEdge::decode(&workspace.bytes()[at..at + GraphEdge::WIDTH])?;
                if relation.is_some_and(|r| edge.relation != r) {
                    return Ok(NeighborPage {
                        written,
                        has_more: false,
                    });
                }
                // A filtered page needs one qualifying lookahead, even for an
                // empty output. No raw offset is exposed as a public cursor.
                if written == output.len() {
                    return Ok(NeighborPage {
                        written,
                        has_more: true,
                    });
                }
                output[written] = edge;
                written += 1;
                index += 1;
                // Every remaining edge qualifies. In particular, do not fetch
                // a new node just to look beyond an exactly filled page.
                if written == output.len() && relation.is_none() {
                    return Ok(NeighborPage {
                        written,
                        has_more: index < end,
                    });
                }
            }
        }
        Ok(NeighborPage {
            written,
            has_more: false,
        })
    }
}
