//! A page-packed, exact mutable adjacency index inspired by PCSR/PMA locality.
//!
//! This is deliberately a cache-aware B+ tree, not a packed-memory array: gaps
//! are free suffixes of 4 KiB leaves and rebalancing is local to siblings. A
//! global `(source, relation, target)` order lets small vertices share leaves.
//! Unlike a PMA it never redistributes the whole graph after a point mutation.
//! See the dated experiment notes for the paper and the rejected global design.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("pma.rs", "mod.rs");

use super::{Direction, EdgeKey, GraphEdge, GraphMut, GraphRead, NeighborPage, VertexId};
use crate::{Collection, CollectionId, Error, NODE_BYTES, NodeBuffer, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;

const HEADER: usize = 24;
const LEAF_WIDTH: usize = 24;
const DIRECTORY_WIDTH: usize = 32;
const LEAF_CAPACITY: usize = (NODE_BYTES - HEADER) / LEAF_WIDTH;
const DIRECTORY_CAPACITY: usize = (NODE_BYTES - HEADER) / DIRECTORY_WIDTH;
const BULK_LEAF_FILL: usize = LEAF_CAPACITY * 3 / 4;
const MAX_HEIGHT: usize = 16;
const NONE: u64 = u64::MAX;

/// A move-only stable graph. Only ownership, roots and scalar control fields
/// are retained; every edge, directory and reusable-node link is stable data.
#[repr(C)]
pub struct PackedGraph {
    collection: Collection,
    vertices: u64,
    edges: u64,
    revision: u64,
    roots: [u64; 2],
    heights: [u8; 2],
    reverse: bool,
    nodes: u64,
    live_nodes: u64,
    free: u64,
}

// SAFETY: Collection is the sole owning carrier. All other fields are scalars
// or fixed scalar arrays; there is no retained workspace or decoded edge cache.
unsafe impl NyxusData for PackedGraph {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    source: u64,
    relation: u32,
    target: u64,
}
impl Key {
    fn new(source: u64, edge: EdgeKey) -> Self {
        Self {
            source,
            relation: edge.relation,
            target: edge.target,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Frame {
    node: u64,
    slot: u8,
    last: bool,
    maximum: Key,
}
impl Frame {
    fn slot(self) -> usize {
        self.slot as usize
    }
}

struct Search<const PATH: usize> {
    node: u64,
    slot: usize,
    previous: Option<u32>,
    path: [Frame; PATH],
    depth: usize,
}
impl<const PATH: usize> Search<PATH> {
    fn empty() -> Self {
        Self {
            node: NONE,
            slot: 0,
            previous: None,
            path: [Frame::default(); PATH],
            depth: 0,
        }
    }
}

/// A transient, balanced bottom-up layout. Input offsets derive maxima without
/// rereading newly written stable nodes or keeping one heap key per child.
struct BulkLayout {
    counts: [u64; MAX_HEIGHT],
    starts: [u64; MAX_HEIGHT],
    height: usize,
    nodes: u64,
}
impl BulkLayout {
    fn new(entries: usize) -> Result<Self> {
        let mut layout = Self {
            counts: [0; MAX_HEIGHT],
            starts: [0; MAX_HEIGHT],
            height: 0,
            nodes: 0,
        };
        if entries == 0 {
            return Ok(layout);
        }
        let leaves = (entries as u64).div_ceil(BULK_LEAF_FILL as u64);
        layout.counts[0] = leaves;
        layout.height = 1;
        layout.nodes = leaves;
        while layout.counts[layout.height - 1] > 1 {
            if layout.height == MAX_HEIGHT {
                return Err(Error::Capacity);
            }
            let count = layout.counts[layout.height - 1].div_ceil(DIRECTORY_CAPACITY as u64);
            layout.starts[layout.height] = layout.nodes;
            layout.counts[layout.height] = count;
            layout.nodes = layout.nodes.checked_add(count).ok_or(Error::Capacity)?;
            layout.height += 1;
        }
        Ok(layout)
    }

    /// Exclusive input offset after this subtree. Every grouping is balanced:
    /// group j receives floor(n/groups) plus one iff j < n%groups.
    fn end(&self, level: usize, ordinal: u64, entries: usize) -> usize {
        let mut end = ordinal + 1;
        for step in (1..=level).rev() {
            let lower = self.counts[step - 1];
            let upper = self.counts[step];
            end = end * (lower / upper) + end.min(lower % upper);
        }
        let leaves = self.counts[0];
        (end * (entries as u64 / leaves) + end.min(entries as u64 % leaves)) as usize
    }
}

impl PackedGraph {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "minima-packed-graph-v1",
        &[
            "directed labelled weighted graph; identity=(source,relation,target); zero fields valid",
            "one Collection; global source/relation/target B+ order; optional exact reversed tree",
            "4096-byte nodes; 24-byte header=count:u32,level:u8,reserved3,next:u64,prev:u64 little endian",
            "169 leaf records:source:u64,target:u64,relation:u32,weight:u32 little endian",
            "127 directory records:source:u64,target:u64,relation:u32,reserved:u32,child:u64; child maxima",
            "leaf links doubly linked; u64::MAX means absent; stable free node stores next:u64 at zero",
            "balanced splits; one-third underflow; sibling merge or equal redistribution; root collapse",
            "exclusive logical anchors; weak pagination; equal upsert and absent removal do not revise",
            "append-only vertex domain; growth revises; no shrink; backend mutation errors need host abort",
            "sorted bulk construction starts revision zero; balanced leaves at most126 records; caller reverse permutation",
        ],
        &[
            cdk_rsx_graph::GRAPH_POLICY,
            crate::MINIMA_POLICY,
            SOURCE_POLICY,
            <GraphEdge as crate::Fixed>::CONTRACT,
        ],
    );

    pub fn new(storage: &mut dyn Storage, vertices: u64, reverse: bool) -> Result<Self> {
        Ok(Self {
            collection: Collection::new(storage)?,
            vertices,
            edges: 0,
            revision: 0,
            roots: [NONE; 2],
            heights: [0; 2],
            reverse,
            nodes: 0,
            live_nodes: 0,
            free: NONE,
        })
    }

    /// Builds a fully mutable graph from strictly increasing
    /// `(source, relation, target)` input, leaving approximately 25% leaf slack.
    ///
    /// `reverse_order` is caller-owned preparation scratch: exactly one usize
    /// per edge when reverse indexing is enabled, otherwise empty. Filling and
    /// sorting that permutation are part of this operation's cost. No edge map
    /// or graph-sized internal allocation is created. All input/order/domain/
    /// scratch rejections precede stable allocation. Construction starts at
    /// revision zero; subsequent ordinary mutations have the normal semantics.
    pub fn from_sorted(
        storage: &mut dyn Storage,
        vertices: u64,
        reverse: bool,
        entries: &[(VertexId, GraphEdge)],
        reverse_order: &mut [usize],
        workspace: &mut Workspace<'_>,
    ) -> Result<Self> {
        if reverse_order.len() != if reverse { entries.len() } else { 0 } {
            return Err(Error::InvalidInput(
                "packed graph reverse permutation length",
            ));
        }
        let mut previous = None;
        for &(source, edge) in entries {
            if source >= vertices || edge.target >= vertices {
                return Err(Error::Bounds);
            }
            let key = Key::new(source, edge.key());
            if previous.is_some_and(|old| old >= key) {
                return Err(Error::InvalidInput("packed graph bulk keys must increase"));
            }
            previous = Some(key);
        }
        let layout = BulkLayout::new(entries.len())?;
        let nodes = layout
            .nodes
            .checked_mul(if reverse { 2 } else { 1 })
            .ok_or(Error::Capacity)?;
        nodes
            .checked_mul(NODE_BYTES as u64)
            .ok_or(Error::Capacity)?;
        if reverse {
            for (index, slot) in reverse_order.iter_mut().enumerate() {
                *slot = index;
            }
            reverse_order.sort_unstable_by_key(|&index| {
                let (source, edge) = entries[index];
                Key {
                    source: edge.target,
                    relation: edge.relation,
                    target: source,
                }
            });
        }
        let mut graph = Self::new(storage, vertices, reverse)?;
        graph.collection.ensure_nodes(storage, nodes)?;
        graph.nodes = nodes;
        graph.live_nodes = nodes;
        graph.edges = entries.len() as u64;
        if entries.is_empty() {
            return Ok(graph);
        }
        graph.build_tree(
            storage,
            0,
            0,
            entries.len(),
            &layout,
            |index| {
                let (source, edge) = entries[index];
                (Key::new(source, edge.key()), edge.weight)
            },
            workspace,
        )?;
        if reverse {
            graph.build_tree(
                storage,
                1,
                layout.nodes,
                entries.len(),
                &layout,
                |index| {
                    let (source, edge) = entries[reverse_order[index]];
                    (
                        Key {
                            source: edge.target,
                            relation: edge.relation,
                            target: source,
                        },
                        edge.weight,
                    )
                },
                workspace,
            )?;
        }
        Ok(graph)
    }

    fn build_tree(
        &mut self,
        storage: &mut dyn Storage,
        tree: usize,
        base: u64,
        entries: usize,
        layout: &BulkLayout,
        mut record: impl FnMut(usize) -> (Key, u32),
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let leaves = layout.counts[0];
        let mut begin = 0;
        for ordinal in 0..leaves {
            let end = layout.end(0, ordinal, entries);
            let node = base + ordinal;
            let next = if ordinal + 1 == leaves {
                NONE
            } else {
                node + 1
            };
            let previous = if ordinal == 0 { NONE } else { node - 1 };
            init_header(workspace.bytes_mut(), 0, end - begin, next, previous);
            for (slot, index) in (begin..end).enumerate() {
                let (key, weight) = record(index);
                let at = HEADER + slot * LEAF_WIDTH;
                encode_leaf(key, weight, &mut workspace.bytes_mut()[at..at + LEAF_WIDTH]);
            }
            self.write_prefix(storage, node, workspace.bytes())?;
            begin = end;
        }
        for level in 1..layout.height {
            let lower = layout.counts[level - 1];
            let upper = layout.counts[level];
            for ordinal in 0..upper {
                let first = ordinal * (lower / upper) + ordinal.min(lower % upper);
                let count = lower / upper + u64::from(ordinal < lower % upper);
                init_header(workspace.bytes_mut(), level, count as usize, NONE, NONE);
                for slot in 0..count {
                    let child_ordinal = first + slot;
                    let (key, _) = record(layout.end(level - 1, child_ordinal, entries) - 1);
                    let child = base + layout.starts[level - 1] + child_ordinal;
                    let at = HEADER + slot as usize * DIRECTORY_WIDTH;
                    encode_directory(
                        key,
                        child,
                        &mut workspace.bytes_mut()[at..at + DIRECTORY_WIDTH],
                    );
                }
                self.write_prefix(
                    storage,
                    base + layout.starts[level] + ordinal,
                    workspace.bytes(),
                )?;
            }
        }
        self.roots[tree] = base + layout.nodes - 1;
        self.heights[tree] = layout.height as u8;
        Ok(())
    }

    /// Extends the dense logical ID domain without allocating per-vertex data.
    pub fn grow_vertices(
        &mut self,
        storage: &mut dyn Storage,
        vertices: u64,
        _workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if vertices < self.vertices {
            return Err(Error::InvalidInput("graph vertex domain cannot shrink"));
        }
        self.collection.validate(storage)?;
        if vertices != self.vertices {
            let revision = self.revision.checked_add(1).ok_or(Error::Capacity)?;
            self.vertices = vertices;
            self.revision = revision;
        }
        Ok(())
    }

    /// Includes holes reusable by subsequent inserts; blocks shrink at empty.
    pub fn high_water_nodes(&self) -> u64 {
        self.nodes
    }
    pub fn live_nodes(&self) -> u64 {
        self.live_nodes
    }

    fn vertex(&self, vertex: u64) -> Result<()> {
        if vertex >= self.vertices {
            Err(Error::Bounds)
        } else {
            Ok(())
        }
    }

    fn check_node(&self, node: u64) -> Result<()> {
        if node >= self.nodes {
            Err(Error::Corrupt("packed graph node address"))
        } else {
            Ok(())
        }
    }

    /// Fetches each directory once and leaves the selected leaf in workspace.
    /// Readers use a zero-length path: no fence frames or child maxima are
    /// constructed unless a subsequent mutation can use them.
    fn seek<const PATH: usize>(
        &self,
        storage: &dyn Storage,
        tree: usize,
        key: Key,
        insert: bool,
        workspace: &mut Workspace<'_>,
    ) -> Result<Search<PATH>> {
        const { assert!(PATH == 0 || PATH == MAX_HEIGHT) };
        let mut result = Search::empty();
        let mut node = self.roots[tree];
        if node == NONE {
            self.collection.validate(storage)?;
            return Ok(result);
        }
        let height = self.heights[tree] as usize;
        if height == 0 || height > MAX_HEIGHT {
            return Err(Error::Corrupt("packed graph height"));
        }
        for level in (0..height).rev() {
            self.check_node(node)?;
            let bytes = self.collection.read_node(storage, node, workspace)?;
            let count = node_count(bytes, level)?;
            let mut slot = lower_bound(bytes, level, count, key);
            if level == 0 {
                result.node = node;
                result.slot = slot;
                if slot < count && record_key(bytes, LEAF_WIDTH, slot) == key {
                    result.previous = Some(u32_at(bytes, HEADER + slot * LEAF_WIDTH + 20));
                }
                return Ok(result);
            }
            if slot == count {
                if !insert {
                    return Ok(Search::empty());
                }
                slot -= 1;
            }
            if PATH != 0 {
                result.path[result.depth] = Frame {
                    node,
                    slot: slot as u8,
                    last: slot + 1 == count,
                    maximum: record_key(bytes, DIRECTORY_WIDTH, slot),
                };
                result.depth += 1;
            }
            node = child(bytes, slot);
        }
        Err(Error::Corrupt("packed graph missing leaf"))
    }

    fn allocate(&mut self, storage: &mut dyn Storage) -> Result<u64> {
        let node;
        if self.free == NONE {
            node = self.nodes;
            let count = node.checked_add(1).ok_or(Error::Capacity)?;
            self.collection.ensure_nodes(storage, count)?;
            self.nodes = count;
        } else {
            node = self.free;
            self.check_node(node)?;
            let mut next = [0; 8];
            self.collection
                .read_at(storage, node * NODE_BYTES as u64, &mut next)?;
            self.free = u64::from_le_bytes(next);
            if self.free != NONE {
                self.check_node(self.free)?;
            }
        }
        self.live_nodes = self.live_nodes.checked_add(1).ok_or(Error::Capacity)?;
        Ok(node)
    }

    fn release(&mut self, storage: &mut dyn Storage, node: u64) -> Result<()> {
        self.check_node(node)?;
        self.collection
            .write_at(storage, node * NODE_BYTES as u64, &self.free.to_le_bytes())?;
        self.free = node;
        self.live_nodes -= 1;
        Ok(())
    }

    fn write_prefix(&self, storage: &mut dyn Storage, node: u64, bytes: &[u8]) -> Result<()> {
        let level = bytes[4] as usize;
        let count = u32_at(bytes, 0) as usize;
        self.collection.write_at(
            storage,
            node * NODE_BYTES as u64,
            &bytes[..HEADER + count * width(level)],
        )
    }

    /// Preserve an unchanged leaf prefix. An end deletion changes only count;
    /// suffix edits trade a second small write for at least 192 uncopied bytes.
    fn write_leaf_edit(
        &self,
        storage: &mut dyn Storage,
        node: u64,
        bytes: &[u8],
        first: usize,
    ) -> Result<()> {
        let count = u32_at(bytes, 0) as usize;
        let base = node * NODE_BYTES as u64;
        if first == count {
            return self.collection.write_at(storage, base, &bytes[..4]);
        }
        if first < 8 {
            return self.write_prefix(storage, node, bytes);
        }
        let at = HEADER + first * LEAF_WIDTH;
        self.collection.write_at(
            storage,
            base + at as u64,
            &bytes[at..HEADER + count * LEAF_WIDTH],
        )?;
        self.collection.write_at(storage, base, &bytes[..4])
    }

    fn link(&self, storage: &mut dyn Storage, node: u64, at: usize, value: u64) -> Result<()> {
        if node != NONE {
            self.check_node(node)?;
            self.collection.write_at(
                storage,
                node * NODE_BYTES as u64 + at as u64,
                &value.to_le_bytes(),
            )?;
        }
        Ok(())
    }

    /// The exclusive graph borrow keeps the descended path valid. Its saved
    /// child maxima and last-child flags prove exactly which fences change;
    /// rereading those stable directory granules would add no information.
    fn fences(&self, storage: &mut dyn Storage, path: &[Frame], key: Key) -> Result<()> {
        let mut encoded = [0; 20];
        encode_key(key, &mut encoded);
        for frame in path.iter().rev() {
            if frame.maximum == key {
                return Ok(());
            }
            let at = HEADER + frame.slot() * DIRECTORY_WIDTH;
            self.collection.write_at(
                storage,
                frame.node * NODE_BYTES as u64 + at as u64,
                &encoded,
            )?;
            if !frame.last {
                return Ok(());
            }
        }
        Ok(())
    }

    fn insert_prepared(
        &mut self,
        storage: &mut dyn Storage,
        tree: usize,
        key: Key,
        weight: u32,
        found: Search<MAX_HEIGHT>,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if found.node == NONE {
            let node = self.allocate(storage)?;
            init_header(workspace.bytes_mut(), 0, 1, NONE, NONE);
            encode_leaf(
                key,
                weight,
                &mut workspace.bytes_mut()[HEADER..HEADER + LEAF_WIDTH],
            );
            self.write_prefix(storage, node, workspace.bytes())?;
            self.roots[tree] = node;
            self.heights[tree] = 1;
            return Ok(());
        }
        if found.previous.is_some() {
            let at =
                found.node * NODE_BYTES as u64 + (HEADER + found.slot * LEAF_WIDTH + 20) as u64;
            return self.collection.write_at(storage, at, &weight.to_le_bytes());
        }
        let count = node_count(workspace.bytes(), 0)?;
        if count < LEAF_CAPACITY {
            let bytes = workspace.bytes_mut();
            let at = HEADER + found.slot * LEAF_WIDTH;
            bytes.copy_within(at..HEADER + count * LEAF_WIDTH, at + LEAF_WIDTH);
            encode_leaf(key, weight, &mut bytes[at..at + LEAF_WIDTH]);
            set_count(bytes, count + 1);
            self.write_leaf_edit(storage, found.node, bytes, found.slot)?;
            if found.slot == count {
                self.fences(storage, &found.path[..found.depth], key)?;
            }
            return Ok(());
        }
        self.split_insert(storage, tree, key, weight, found, workspace)
    }

    /// Overflow scratch is bounded to one node plus one directory record.
    /// Normal insert, lookup, update and no-op paths never create this image.
    #[inline(never)]
    fn split_insert(
        &mut self,
        storage: &mut dyn Storage,
        tree: usize,
        key: Key,
        weight: u32,
        found: Search<MAX_HEIGHT>,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let mut image = [0u8; NODE_BYTES + DIRECTORY_WIDTH];
        image[..NODE_BYTES].copy_from_slice(workspace.bytes());
        let at = HEADER + found.slot * LEAF_WIDTH;
        image.copy_within(at..HEADER + LEAF_CAPACITY * LEAF_WIDTH, at + LEAF_WIDTH);
        encode_leaf(key, weight, &mut image[at..at + LEAF_WIDTH]);
        set_count(&mut image, LEAF_CAPACITY + 1);
        let mut left = found.node;
        let mut depth = found.depth;
        loop {
            let level = image[4] as usize;
            let stride = width(level);
            let count = u32_at(&image, 0) as usize;
            let left_count = count / 2;
            let right_count = count - left_count;
            let left_max = record_key(&image, stride, left_count - 1);
            let right_max = record_key(&image, stride, count - 1);
            let right = self.allocate(storage)?;
            let next = if level == 0 { u64_at(&image, 8) } else { NONE };
            init_header(
                workspace.bytes_mut(),
                level,
                right_count,
                next,
                if level == 0 { left } else { NONE },
            );
            workspace.bytes_mut()[HEADER..HEADER + right_count * stride]
                .copy_from_slice(&image[HEADER + left_count * stride..HEADER + count * stride]);
            self.write_prefix(storage, right, workspace.bytes())?;
            set_count(&mut image, left_count);
            if level == 0 {
                set_u64(&mut image, 8, right);
            }
            self.write_prefix(storage, left, &image)?;
            if level == 0 {
                self.link(storage, next, 16, right)?;
            }

            if depth == 0 {
                if self.heights[tree] as usize == MAX_HEIGHT {
                    return Err(Error::Capacity);
                }
                let root = self.allocate(storage)?;
                init_header(workspace.bytes_mut(), level + 1, 2, NONE, NONE);
                encode_directory(
                    left_max,
                    left,
                    &mut workspace.bytes_mut()[HEADER..HEADER + DIRECTORY_WIDTH],
                );
                encode_directory(
                    right_max,
                    right,
                    &mut workspace.bytes_mut()
                        [HEADER + DIRECTORY_WIDTH..HEADER + 2 * DIRECTORY_WIDTH],
                );
                self.write_prefix(storage, root, workspace.bytes())?;
                self.roots[tree] = root;
                self.heights[tree] += 1;
                return Ok(());
            }
            depth -= 1;
            let frame = found.path[depth];
            let bytes = self.collection.read_node(storage, frame.node, workspace)?;
            let parent_level = level + 1;
            let count = node_count(bytes, parent_level)?;
            if frame.slot() >= count || child(bytes, frame.slot()) != left {
                return Err(Error::Corrupt("packed graph split path"));
            }
            let old_max = record_key(bytes, DIRECTORY_WIDTH, count - 1);
            image[..NODE_BYTES].copy_from_slice(bytes);
            let at = HEADER + frame.slot() * DIRECTORY_WIDTH;
            encode_directory(left_max, left, &mut image[at..at + DIRECTORY_WIDTH]);
            image.copy_within(
                at + DIRECTORY_WIDTH..HEADER + count * DIRECTORY_WIDTH,
                at + 2 * DIRECTORY_WIDTH,
            );
            encode_directory(
                right_max,
                right,
                &mut image[at + DIRECTORY_WIDTH..at + 2 * DIRECTORY_WIDTH],
            );
            set_count(&mut image, count + 1);
            if count < DIRECTORY_CAPACITY {
                self.write_prefix(storage, frame.node, &image)?;
                let new_max = record_key(&image, DIRECTORY_WIDTH, count);
                if new_max != old_max {
                    self.fences(storage, &found.path[..depth], new_max)?;
                }
                return Ok(());
            }
            left = frame.node;
        }
    }

    fn remove_prepared(
        &mut self,
        storage: &mut dyn Storage,
        tree: usize,
        found: Search<MAX_HEIGHT>,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let count = node_count(workspace.bytes(), 0)?;
        let at = HEADER + found.slot * LEAF_WIDTH;
        let bytes = workspace.bytes_mut();
        bytes.copy_within(at + LEAF_WIDTH..HEADER + count * LEAF_WIDTH, at);
        set_count(bytes, count - 1);
        if found.depth == 0 || count - 1 >= LEAF_CAPACITY / 3 {
            if count == 1 {
                self.release(storage, found.node)?;
                self.roots[tree] = NONE;
                self.heights[tree] = 0;
            } else {
                self.write_leaf_edit(storage, found.node, bytes, found.slot)?;
                if found.slot + 1 == count {
                    let key = record_key(bytes, LEAF_WIDTH, count - 2);
                    self.fences(storage, &found.path[..found.depth], key)?;
                }
            }
            return Ok(());
        }
        self.rebalance_delete(storage, tree, found, workspace)
    }

    /// At most two sibling images and the caller's workspace, independent of
    /// graph size. Merges can propagate up one root path; no global compaction.
    #[inline(never)]
    fn rebalance_delete(
        &mut self,
        storage: &mut dyn Storage,
        tree: usize,
        found: Search<MAX_HEIGHT>,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let mut current = NodeBuffer::new();
        current.0.copy_from_slice(workspace.bytes());
        let mut parent = NodeBuffer::new();
        let mut node = found.node;
        let mut depth = found.depth;
        let mut level = 0;
        loop {
            let count = u32_at(&current.0, 0) as usize;
            let stride = width(level);
            if depth == 0 {
                if count == 0 {
                    self.release(storage, node)?;
                    self.roots[tree] = NONE;
                    self.heights[tree] = 0;
                } else if level > 0 && count == 1 {
                    self.roots[tree] = child(&current.0, 0);
                    self.heights[tree] -= 1;
                    self.release(storage, node)?;
                } else {
                    self.write_prefix(storage, node, &current.0)?;
                }
                return Ok(());
            }
            if count >= capacity(level) / 3 {
                self.write_prefix(storage, node, &current.0)?;
                let key = record_key(&current.0, stride, count - 1);
                self.fences(storage, &found.path[..depth], key)?;
                return Ok(());
            }
            let frame = found.path[depth - 1];
            self.collection
                .read_node(storage, frame.node, &mut parent.workspace())?;
            let parent_count = node_count(&parent.0, level + 1)?;
            if frame.slot() >= parent_count
                || child(&parent.0, frame.slot()) != node
                || parent_count < 2
            {
                return Err(Error::Corrupt("packed graph merge path"));
            }
            let old_max = record_key(&parent.0, DIRECTORY_WIDTH, parent_count - 1);
            let sibling_left = frame.slot() > 0;
            let sibling_slot = if sibling_left {
                frame.slot() - 1
            } else {
                frame.slot() + 1
            };
            let sibling = child(&parent.0, sibling_slot);
            self.check_node(sibling)?;
            let sibling_bytes = self.collection.read_node(storage, sibling, workspace)?;
            let sibling_count = node_count(sibling_bytes, level)?;
            let total = count + sibling_count;
            let remove_slot;
            let survivor_slot;
            let survivor_max;
            if total <= capacity(level) {
                if sibling_left {
                    let bytes = workspace.bytes_mut();
                    bytes[HEADER + sibling_count * stride..HEADER + total * stride]
                        .copy_from_slice(&current.0[HEADER..HEADER + count * stride]);
                    set_count(bytes, total);
                    if level == 0 {
                        let next = u64_at(&current.0, 8);
                        set_u64(bytes, 8, next);
                        self.link(storage, next, 16, sibling)?;
                    }
                    survivor_max = record_key(bytes, stride, total - 1);
                    self.write_prefix(storage, sibling, bytes)?;
                    self.release(storage, node)?;
                    remove_slot = frame.slot();
                    survivor_slot = sibling_slot;
                } else {
                    current.0[HEADER + count * stride..HEADER + total * stride].copy_from_slice(
                        &workspace.bytes()[HEADER..HEADER + sibling_count * stride],
                    );
                    set_count(&mut current.0, total);
                    if level == 0 {
                        let next = u64_at(workspace.bytes(), 8);
                        set_u64(&mut current.0, 8, next);
                        self.link(storage, next, 16, node)?;
                    }
                    survivor_max = record_key(&current.0, stride, total - 1);
                    self.write_prefix(storage, node, &current.0)?;
                    self.release(storage, sibling)?;
                    remove_slot = sibling_slot;
                    survivor_slot = frame.slot();
                }
                let at = HEADER + survivor_slot * DIRECTORY_WIDTH;
                encode_key(survivor_max, &mut parent.0[at..at + 20]);
                let at = HEADER + remove_slot * DIRECTORY_WIDTH;
                parent.0.copy_within(
                    at + DIRECTORY_WIDTH..HEADER + parent_count * DIRECTORY_WIDTH,
                    at,
                );
                set_count(&mut parent.0, parent_count - 1);
                core::mem::swap(&mut current, &mut parent);
                node = frame.node;
                depth -= 1;
                level += 1;
            } else {
                // A large sibling lends enough records to leave both nodes
                // balanced, rather than repeatedly lending a single record.
                let left_count = total / 2;
                let right_count = total - left_count;
                if sibling_left {
                    let moved = sibling_count - left_count;
                    current
                        .0
                        .copy_within(HEADER..HEADER + count * stride, HEADER + moved * stride);
                    current.0[HEADER..HEADER + moved * stride].copy_from_slice(
                        &workspace.bytes()
                            [HEADER + left_count * stride..HEADER + sibling_count * stride],
                    );
                    set_count(workspace.bytes_mut(), left_count);
                    set_count(&mut current.0, right_count);
                } else {
                    let moved = left_count - count;
                    current.0[HEADER + count * stride..HEADER + left_count * stride]
                        .copy_from_slice(&workspace.bytes()[HEADER..HEADER + moved * stride]);
                    workspace.bytes_mut().copy_within(
                        HEADER + moved * stride..HEADER + sibling_count * stride,
                        HEADER,
                    );
                    set_count(&mut current.0, left_count);
                    set_count(workspace.bytes_mut(), right_count);
                }
                let current_count = u32_at(&current.0, 0) as usize;
                let sibling_count = u32_at(workspace.bytes(), 0) as usize;
                let at = HEADER + frame.slot() * DIRECTORY_WIDTH;
                encode_key(
                    record_key(&current.0, stride, current_count - 1),
                    &mut parent.0[at..at + 20],
                );
                let at = HEADER + sibling_slot * DIRECTORY_WIDTH;
                encode_key(
                    record_key(workspace.bytes(), stride, sibling_count - 1),
                    &mut parent.0[at..at + 20],
                );
                self.write_prefix(storage, node, &current.0)?;
                self.write_prefix(storage, sibling, workspace.bytes())?;
                self.write_prefix(storage, frame.node, &parent.0)?;
                let new_max = record_key(&parent.0, DIRECTORY_WIDTH, parent_count - 1);
                if new_max != old_max {
                    self.fences(storage, &found.path[..depth - 1], new_max)?;
                }
                return Ok(());
            }
        }
    }
}

impl GraphRead for PackedGraph {
    fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    fn revision(&self) -> u64 {
        self.revision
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
        self.collection.block_count()
    }

    fn edge(
        &self,
        storage: &dyn Storage,
        source: VertexId,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.vertex(source)?;
        self.vertex(key.target)?;
        Ok(self
            .seek::<0>(storage, 0, Key::new(source, key), false, workspace)?
            .previous)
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
        self.vertex(vertex)?;
        let tree = match direction {
            Direction::Outgoing => 0,
            Direction::Incoming if self.reverse => 1,
            Direction::Incoming => return Err(Error::InvalidInput("graph has no reverse index")),
        };
        self.collection.validate(storage)?;
        let base = EdgeKey {
            relation: relation.unwrap_or(0),
            target: 0,
        };
        if relation.is_some_and(|r| after.is_some_and(|a| a.relation > r)) {
            return Ok(NeighborPage::default());
        }
        let start = after.map_or(base, |a| a.max(base));
        let exclusive = after == Some(start);
        let found = self.seek::<0>(storage, tree, Key::new(vertex, start), false, workspace)?;
        if found.node == NONE {
            return Ok(NeighborPage::default());
        }
        let mut page = NeighborPage::default();
        let mut node = found.node;
        let mut begin = found.slot + usize::from(exclusive && found.previous.is_some());
        let mut hops = 0;
        loop {
            let bytes = workspace.bytes();
            let count = node_count(bytes, 0)?;
            for slot in begin..count {
                let key = record_key(bytes, LEAF_WIDTH, slot);
                if key.source != vertex || relation.is_some_and(|r| key.relation != r) {
                    return Ok(page);
                }
                if page.written == output.len() {
                    page.has_more = true;
                    return Ok(page);
                }
                output[page.written] = GraphEdge {
                    target: key.target,
                    relation: key.relation,
                    weight: u32_at(bytes, HEADER + slot * LEAF_WIDTH + 20),
                };
                page.written += 1;
            }
            node = u64_at(bytes, 8);
            if node == NONE {
                return Ok(page);
            }
            self.check_node(node)?;
            hops += 1;
            if hops > self.nodes {
                return Err(Error::Corrupt("packed graph leaf cycle"));
            }
            self.collection.read_node(storage, node, workspace)?;
            begin = 0;
        }
    }
}

impl GraphMut for PackedGraph {
    fn grow_vertices(
        &mut self,
        storage: &mut dyn Storage,
        vertices: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        PackedGraph::grow_vertices(self, storage, vertices, workspace)
    }

    fn upsert(
        &mut self,
        storage: &mut dyn Storage,
        source: VertexId,
        edge: GraphEdge,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.vertex(source)?;
        self.vertex(edge.target)?;
        let key = Key::new(source, edge.key());
        let found = self.seek::<MAX_HEIGHT>(storage, 0, key, true, workspace)?;
        let previous = found.previous;
        if previous == Some(edge.weight) {
            return Ok(previous);
        }
        let revision = self.revision.checked_add(1).ok_or(Error::Capacity)?;
        let edges = if previous.is_none() {
            self.edges.checked_add(1).ok_or(Error::Capacity)?
        } else {
            self.edges
        };
        self.insert_prepared(storage, 0, key, edge.weight, found, workspace)?;
        if self.reverse {
            let key = Key {
                source: edge.target,
                relation: edge.relation,
                target: source,
            };
            let found = self.seek::<MAX_HEIGHT>(storage, 1, key, true, workspace)?;
            if found.previous != previous {
                return Err(Error::Corrupt("packed graph reverse weight"));
            }
            self.insert_prepared(storage, 1, key, edge.weight, found, workspace)?;
        }
        self.edges = edges;
        self.revision = revision;
        Ok(previous)
    }

    fn remove(
        &mut self,
        storage: &mut dyn Storage,
        source: VertexId,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.vertex(source)?;
        self.vertex(key.target)?;
        let found = self.seek::<MAX_HEIGHT>(storage, 0, Key::new(source, key), false, workspace)?;
        let Some(previous) = found.previous else {
            return Ok(None);
        };
        let revision = self.revision.checked_add(1).ok_or(Error::Capacity)?;
        self.remove_prepared(storage, 0, found, workspace)?;
        if self.reverse {
            let reverse = Key {
                source: key.target,
                relation: key.relation,
                target: source,
            };
            let found = self.seek::<MAX_HEIGHT>(storage, 1, reverse, false, workspace)?;
            if found.previous != Some(previous) {
                return Err(Error::Corrupt("packed graph reverse removal"));
            }
            self.remove_prepared(storage, 1, found, workspace)?;
        }
        self.edges -= 1;
        self.revision = revision;
        if self.edges == 0 {
            self.collection.truncate_nodes(storage, 0)?;
            self.nodes = 0;
            self.live_nodes = 0;
            self.free = NONE;
        }
        Ok(Some(previous))
    }
}

fn width(level: usize) -> usize {
    if level == 0 {
        LEAF_WIDTH
    } else {
        DIRECTORY_WIDTH
    }
}
fn capacity(level: usize) -> usize {
    if level == 0 {
        LEAF_CAPACITY
    } else {
        DIRECTORY_CAPACITY
    }
}
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn set_u64(bytes: &mut [u8], at: usize, value: u64) {
    bytes[at..at + 8].copy_from_slice(&value.to_le_bytes());
}
fn set_count(bytes: &mut [u8], count: usize) {
    bytes[..4].copy_from_slice(&(count as u32).to_le_bytes());
}
fn node_count(bytes: &[u8], level: usize) -> Result<usize> {
    let count = u32_at(bytes, 0) as usize;
    if bytes[4] as usize != level || count == 0 || count > capacity(level) {
        Err(Error::Corrupt("packed graph node geometry"))
    } else {
        Ok(count)
    }
}
fn record_key(bytes: &[u8], stride: usize, slot: usize) -> Key {
    let at = HEADER + slot * stride;
    Key {
        source: u64_at(bytes, at),
        relation: u32_at(bytes, at + 16),
        target: u64_at(bytes, at + 8),
    }
}
fn child(bytes: &[u8], slot: usize) -> u64 {
    u64_at(bytes, HEADER + slot * DIRECTORY_WIDTH + 24)
}
fn encode_key(key: Key, bytes: &mut [u8]) {
    bytes[..8].copy_from_slice(&key.source.to_le_bytes());
    bytes[8..16].copy_from_slice(&key.target.to_le_bytes());
    bytes[16..20].copy_from_slice(&key.relation.to_le_bytes());
}
fn encode_leaf(key: Key, weight: u32, bytes: &mut [u8]) {
    encode_key(key, bytes);
    bytes[20..24].copy_from_slice(&weight.to_le_bytes());
}
fn encode_directory(key: Key, child: u64, bytes: &mut [u8]) {
    encode_key(key, bytes);
    bytes[20..24].fill(0);
    bytes[24..32].copy_from_slice(&child.to_le_bytes());
}
fn init_header(bytes: &mut [u8], level: usize, count: usize, next: u64, previous: u64) {
    set_count(bytes, count);
    bytes[4] = level as u8;
    bytes[5..8].fill(0);
    set_u64(bytes, 8, next);
    set_u64(bytes, 16, previous);
}
fn lower_bound(bytes: &[u8], level: usize, count: usize, key: Key) -> usize {
    let mut lower = 0;
    let mut upper = count;
    while lower < upper {
        let middle = lower + (upper - lower) / 2;
        if record_key(bytes, width(level), middle) < key {
            lower = middle + 1;
        } else {
            upper = middle;
        }
    }
    lower
}

const _: () = assert!(NODE_BYTES == 4096 && LEAF_CAPACITY == 169 && DIRECTORY_CAPACITY == 127);
const _: () = assert!(DIRECTORY_CAPACITY <= u8::MAX as usize);
// A non-root directory has at least floor(127/3)=42 children. Even ignoring
// leaf multiplicity, sixteen levels would need more node addresses than u64
// stable byte addressing permits. The path therefore covers all realizable
// trees under this contract, without a dynamically allocated descent stack.
const _: () =
    assert!(((DIRECTORY_CAPACITY / 3) as u128).pow((MAX_HEIGHT - 2) as u32) > u64::MAX as u128);
