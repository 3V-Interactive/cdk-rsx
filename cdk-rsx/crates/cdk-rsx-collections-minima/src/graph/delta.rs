//! Mutable segmented adjacency: a packed sorted base and a bounded delta layer.
//!
//! Each 512-byte segment holds 27 base records and at most four distinct update
//! records. Tombstones have an explicit bitmap, so every edge/weight bit pattern
//! remains available. An AVL separator directory routes directly to one segment;
//! reads never scan a growing update log. Consolidation touches one segment, not
//! an entire vertex or graph. This borrows the base/update separation of LLAMA,
//! LSMGraph and GraphOne; it is not an implementation of their snapshot systems.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("delta.rs", "mod.rs");

use super::{
    Direction, EdgeKey, GraphEdge, GraphMut, GraphRead, NeighborPage, RelationId, VertexId,
};
use crate::{Collection, CollectionId, Error, Fixed, NODE_BYTES, Result, Storage, Workspace};
use core::mem::MaybeUninit;

const SEGMENT_BYTES: usize = 512;
const HEADER_BYTES: usize = 16;
const BASE_CAPACITY: usize = 27;
const DELTA_CAPACITY: usize = 4;
const DELTA_AT: usize = HEADER_BYTES + BASE_CAPACITY * GraphEdge::WIDTH;
const MERGE_CAPACITY: usize = BASE_CAPACITY + DELTA_CAPACITY + 1;
const BRANCH_BYTES: usize = 32;
// An AVL with u64-addressed leaves has height < 96. This also bounds malformed
// directory traversal without allocating scratch proportional to the graph.
const MAX_HEIGHT: usize = 96;
const LEAF_TAG: u64 = 1;
const BRANCH_TAG: u64 = 2;

const _: () = {
    assert!(GraphEdge::WIDTH == 16);
    assert!(HEADER_BYTES + (BASE_CAPACITY + DELTA_CAPACITY) * GraphEdge::WIDTH == SEGMENT_BYTES);
    assert!(NODE_BYTES % SEGMENT_BYTES == 0);
    assert!(NODE_BYTES % BRANCH_BYTES == 0);
    assert!(BASE_CAPACITY >= 2);
    assert!(DELTA_CAPACITY <= u8::BITS as usize);
};

/// Complete persisted physical and interpretation contract of this layout.
pub const CONTRACT: [u8; 32] = crate::contract(
    "minima-graph-segmented-base-delta-v1",
    &[
        "u64 dense logical vertices; directed labelled weighted edges; identity relation,target",
        "separate appendable vertex root Collection; 16-byte out,in rows, zero is absent",
        "512-byte leaf: 16-byte header, 27 sorted fixed16 base, 4 unique fixed16 delta",
        "header u16 base,u8 delta,u8 tombstones,u16 live,u16 zero,u64 free; little endian",
        "32-byte AVL separator: u64 left,right,target,u32 relation,height; relation,target order",
        "leaf pointer offset|1; branch pointer offset|2; private page pools and reusable free lists",
        "exact optional reverse; no-op mutations preserve revision; physical compaction preserves revision",
        "compaction cursors bind CollectionId, logical revision, vertex and direction",
    ],
    &[
        cdk_rsx_graph::GRAPH_POLICY,
        crate::MINIMA_POLICY,
        SOURCE_POLICY,
        GraphEdge::CONTRACT,
    ],
);

/// Move-only descriptor. All edges, root rows and directory nodes live in its
/// two Minima Collections. Small vertices share payload pages and blocks.
///
/// Roots cost 16 bytes per vertex. Eight segments share an aligned 4 KiB page;
/// 128 AVL branches share another. Pool pages remain owned until graph retirement
/// and freed slots are reused. A populated graph normally has two 64 KiB block
/// minima, rather than one Collection/block per vertex.
#[repr(C)]
pub struct DeltaGraph {
    roots: Collection,
    payload: Collection,
    vertices: u64,
    edges: u64,
    revision: u64,
    next_node: u64,
    leaf_page: u64,
    branch_page: u64,
    free_leaf: u64,
    free_branch: u64,
    segments: u64,
    leaf_used: u16,
    branch_used: u16,
    reverse: bool,
}

// SAFETY: ownership is exactly two move-only Collection descriptors and scalar
// metadata. No decoded adjacency, heap collection, workspace or provider persists.
unsafe impl cdk_rsx_engine_nyxus::NyxusData for DeltaGraph {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

/// A resumable maintenance position. Logical mutations invalidate it; physical
/// consolidation does not. Its private fields cannot grant graph authority.
#[derive(Clone, Copy, Debug)]
pub struct CompactionCursor {
    collection: CollectionId,
    revision: u64,
    vertex: VertexId,
    direction: Direction,
    after: Option<EdgeKey>,
    done: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactionProgress {
    /// Number of segments examined, bounded by the supplied budget.
    pub examined: usize,
    /// Number of segments whose bounded delta was consolidated.
    pub consolidated: usize,
    pub done: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Branch {
    left: u64,
    right: u64,
    target: u64,
    relation: u32,
    height: u32,
}

impl Branch {
    fn pivot(self) -> EdgeKey {
        EdgeKey {
            target: self.target,
            relation: self.relation,
        }
    }
}

// A private path frame uses an otherwise-zero alignment bit for its direction;
// stable branch pointers still contain only their original two-bit type tag.
#[repr(C)]
#[derive(Clone, Copy)]
struct Frame {
    pointer_and_direction: u64,
}

impl Frame {
    fn new(pointer: u64, right: bool) -> Self {
        Self {
            pointer_and_direction: pointer | if right { 4 } else { 0 },
        }
    }
    fn pointer(self) -> u64 {
        self.pointer_and_direction & !4
    }
    fn right(self) -> bool {
        self.pointer_and_direction & 4 != 0
    }
}

struct Path<T: Copy> {
    frames: [MaybeUninit<T>; MAX_HEIGHT],
    len: usize,
}

impl<T: Copy> Path<T> {
    fn new() -> Self {
        Self {
            frames: [MaybeUninit::uninit(); MAX_HEIGHT],
            len: 0,
        }
    }
    fn push(&mut self, frame: T) -> Result<()> {
        if self.len == MAX_HEIGHT {
            return Err(Error::Corrupt("delta graph directory height"));
        }
        self.frames[self.len].write(frame);
        self.len += 1;
        Ok(())
    }
    fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?;
        // SAFETY: push initializes exactly the occupied prefix and checks its
        // bound. pop removes only its final initialized Copy frame. No unused
        // frame is read/dropped and every later push initializes its slot anew.
        Some(unsafe { self.frames[self.len].assume_init_read() })
    }
}

const _: () = assert!(core::mem::size_of::<Branch>() == BRANCH_BYTES);
const _: () = assert!(core::mem::size_of::<Frame>() == core::mem::size_of::<u64>());
const _: () = assert!(core::mem::size_of::<Path<Frame>>() < 1024);
const _: () = assert!(core::mem::size_of::<Path<u64>>() < 1024);

struct Search {
    root: u64,
    leaf: u64,
    path: Path<Frame>,
}

impl Search {
    fn new() -> Self {
        Self {
            root: 0,
            leaf: 0,
            path: Path::new(),
        }
    }
}

struct Leaf {
    bytes: [u8; SEGMENT_BYTES],
}

impl Leaf {
    fn empty() -> Self {
        Self {
            bytes: [0; SEGMENT_BYTES],
        }
    }
    fn base_len(&self) -> usize {
        u16::from_le_bytes(self.bytes[..2].try_into().unwrap()) as usize
    }
    fn delta_len(&self) -> usize {
        self.bytes[2] as usize
    }
    fn tombstones(&self) -> u8 {
        self.bytes[3]
    }
    fn live_len(&self) -> usize {
        u16::from_le_bytes(self.bytes[4..6].try_into().unwrap()) as usize
    }
    fn validate(&self) -> Result<()> {
        if self.base_len() > BASE_CAPACITY
            || self.delta_len() > DELTA_CAPACITY
            || self.live_len() == 0
            || self.live_len() > BASE_CAPACITY
            || self.tombstones() >> self.delta_len() != 0
        {
            return Err(Error::Corrupt("delta graph segment header"));
        }
        Ok(())
    }
    fn base(&self, slot: usize) -> Result<GraphEdge> {
        let at = HEADER_BYTES + slot * GraphEdge::WIDTH;
        GraphEdge::decode(&self.bytes[at..at + GraphEdge::WIDTH])
    }
    fn delta(&self, slot: usize) -> Result<GraphEdge> {
        let at = DELTA_AT + slot * GraphEdge::WIDTH;
        GraphEdge::decode(&self.bytes[at..at + GraphEdge::WIDTH])
    }
    fn delta_slot(&self, key: EdgeKey) -> Result<Option<usize>> {
        for slot in 0..self.delta_len() {
            if self.delta(slot)?.key() == key {
                return Ok(Some(slot));
            }
        }
        Ok(None)
    }
    fn lookup(&self, key: EdgeKey) -> Result<Option<u32>> {
        if let Some(slot) = self.delta_slot(key)? {
            return Ok(if self.tombstones() & (1 << slot) != 0 {
                None
            } else {
                Some(self.delta(slot)?.weight)
            });
        }
        let mut left = 0;
        let mut right = self.base_len();
        while left < right {
            let middle = left + (right - left) / 2;
            let edge = self.base(middle)?;
            match edge.key().cmp(&key) {
                core::cmp::Ordering::Less => left = middle + 1,
                core::cmp::Ordering::Greater => right = middle,
                core::cmp::Ordering::Equal => return Ok(Some(edge.weight)),
            }
        }
        Ok(None)
    }
    fn materialize(&self) -> Result<([GraphEdge; MERGE_CAPACITY], usize)> {
        let mut edges = [GraphEdge::default(); MERGE_CAPACITY];
        let mut len = self.base_len();
        for (slot, edge) in edges[..len].iter_mut().enumerate() {
            *edge = self.base(slot)?;
        }
        if self.delta_len() == 0 {
            if len != self.live_len() {
                return Err(Error::Corrupt("delta graph live count"));
            }
            return Ok((edges, len));
        }
        for slot in 0..self.delta_len() {
            let edge = self.delta(slot)?;
            let value = if self.tombstones() & (1 << slot) == 0 {
                Some(edge.weight)
            } else {
                None
            };
            edit_array(&mut edges, &mut len, edge.key(), value);
        }
        edges[..len].sort_unstable_by_key(|edge| edge.key());
        if len != self.live_len() {
            return Err(Error::Corrupt("delta graph live count"));
        }
        Ok((edges, len))
    }
    fn from_sorted(edges: &[GraphEdge]) -> Self {
        let mut leaf = Self::empty();
        leaf.bytes[..2].copy_from_slice(&(edges.len() as u16).to_le_bytes());
        leaf.bytes[4..6].copy_from_slice(&(edges.len() as u16).to_le_bytes());
        for (slot, edge) in edges.iter().enumerate() {
            let at = HEADER_BYTES + slot * GraphEdge::WIDTH;
            edge.encode(&mut leaf.bytes[at..at + GraphEdge::WIDTH]);
        }
        leaf
    }
}

fn edit_array(
    edges: &mut [GraphEdge; MERGE_CAPACITY],
    len: &mut usize,
    key: EdgeKey,
    value: Option<u32>,
) {
    if let Some(slot) = edges[..*len].iter().position(|edge| edge.key() == key) {
        if let Some(weight) = value {
            edges[slot].weight = weight;
        } else {
            edges.copy_within(slot + 1..*len, slot);
            *len -= 1;
        }
    } else if let Some(weight) = value {
        edges[*len] = GraphEdge {
            target: key.target,
            relation: key.relation,
            weight,
        };
        *len += 1;
    }
}

impl DeltaGraph {
    pub const CONTRACT: [u8; 32] = CONTRACT;
    pub const BASE_CAPACITY: usize = BASE_CAPACITY;
    pub const DELTA_CAPACITY: usize = DELTA_CAPACITY;
    pub const SEGMENT_BYTES: usize = SEGMENT_BYTES;
    /// Maximum transient directory path. Only occupied words are initialized;
    /// reverse mutations keep two paths, and scans keep one pending-subtree path.
    pub const PATH_SCRATCH_BYTES: usize = core::mem::size_of::<Path<Frame>>();
    pub const MERGE_SCRATCH_BYTES: usize = core::mem::size_of::<[GraphEdge; MERGE_CAPACITY]>();

    /// Allocate an appendable zeroed root directory. Empty adjacency payloads
    /// claim no blocks. Backend failures during mutation require host abort.
    pub fn new(storage: &mut dyn Storage, vertices: u64, reverse: bool) -> Result<Self> {
        let nodes = root_nodes(vertices)?;
        let mut roots = Collection::new(storage)?;
        let payload = Collection::new(storage)?;
        roots.ensure_nodes(storage, nodes)?;
        Ok(Self {
            roots,
            payload,
            vertices,
            edges: 0,
            revision: 0,
            next_node: 0,
            leaf_page: 0,
            branch_page: 0,
            free_leaf: 0,
            free_branch: 0,
            segments: 0,
            leaf_used: (NODE_BYTES / SEGMENT_BYTES) as u16,
            branch_used: (NODE_BYTES / BRANCH_BYTES) as u16,
            reverse,
        })
    }

    /// Append dense vertex IDs without relocating payloads or existing roots.
    /// Existing roots live in a separately growable Collection; unassigned root
    /// bytes are zero from block initialization. Equal size is a logical no-op.
    pub fn grow_vertices(
        &mut self,
        storage: &mut dyn Storage,
        new_count: u64,
        _workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if new_count < self.vertices {
            return Err(Error::InvalidInput("delta graph vertex shrink"));
        }
        let nodes = root_nodes(new_count)?;
        self.validate_storage(storage)?;
        if new_count == self.vertices {
            return Ok(());
        }
        let revision = self.revision.checked_add(1).ok_or(Error::Capacity)?;
        self.roots.ensure_nodes(storage, nodes)?;
        self.vertices = new_count;
        self.revision = revision;
        Ok(())
    }

    pub fn segment_count(&self) -> u64 {
        self.segments
    }

    pub fn begin_compaction(
        &self,
        vertex: VertexId,
        direction: Direction,
    ) -> Result<CompactionCursor> {
        self.check_direction(vertex, direction)?;
        Ok(CompactionCursor {
            collection: self.identity(),
            revision: self.revision,
            vertex,
            direction,
            after: None,
            done: false,
        })
    }

    /// Examine at most `segment_budget` segments. A rewrite merges no more than
    /// 27 base and four delta records. Logical identity/revision stay unchanged.
    /// A cursor from another graph or any older logical revision rejects before
    /// writes. Budget zero performs no payload work and leaves progress unchanged.
    pub fn compact_step(
        &mut self,
        storage: &mut dyn Storage,
        cursor: &mut CompactionCursor,
        segment_budget: usize,
        workspace: &mut Workspace<'_>,
    ) -> Result<CompactionProgress> {
        if cursor.collection != self.identity() || cursor.revision != self.revision {
            return Err(Error::InvalidInput(
                "stale or foreign delta graph compaction cursor",
            ));
        }
        self.check_direction(cursor.vertex, cursor.direction)?;
        self.validate_storage(storage)?;
        if cursor.done || segment_budget == 0 {
            return Ok(CompactionProgress {
                done: cursor.done,
                ..CompactionProgress::default()
            });
        }
        let mut pending = Path::new();
        let mut pointer = self.scan(
            storage,
            cursor.vertex,
            cursor.direction,
            cursor.after,
            &mut pending,
            workspace,
        )?;
        // With the same logical revision, the saved key is still the maximum
        // of the previously visited segment. Compaction never changes segment
        // boundaries, so advance without fetching that segment again.
        if cursor.after.is_some() && pointer != 0 {
            pointer = self.successor(storage, &mut pending, workspace)?;
        }
        let mut progress = CompactionProgress::default();
        while pointer != 0 {
            let leaf = self.read_leaf(storage, pointer, workspace)?;
            let (edges, len) = leaf.materialize()?;
            let last = edges[len - 1].key();
            if leaf.delta_len() != 0 {
                self.write_leaf(storage, pointer, &Leaf::from_sorted(&edges[..len]))?;
                progress.consolidated += 1;
            }
            cursor.after = Some(last);
            progress.examined += 1;
            pointer = self.successor(storage, &mut pending, workspace)?;
            if progress.examined == segment_budget {
                break;
            }
        }
        cursor.done = pointer == 0;
        progress.done = cursor.done;
        Ok(progress)
    }

    fn validate_storage(&self, storage: &dyn Storage) -> Result<()> {
        self.payload.validate(storage)?;
        self.roots.validate(storage)
    }
    fn check_vertex(&self, vertex: VertexId) -> Result<()> {
        if vertex >= self.vertices {
            return Err(Error::Bounds);
        }
        Ok(())
    }
    fn check_direction(&self, vertex: VertexId, direction: Direction) -> Result<()> {
        self.check_vertex(vertex)?;
        if direction == Direction::Incoming && !self.reverse {
            return Err(Error::InvalidInput("delta graph reverse index disabled"));
        }
        Ok(())
    }
    fn root_at(vertex: VertexId, direction: Direction) -> u64 {
        vertex * 16
            + if direction == Direction::Incoming {
                8
            } else {
                0
            }
    }
    fn read_root(
        &self,
        storage: &dyn Storage,
        vertex: VertexId,
        direction: Direction,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        self.roots.read_at(
            storage,
            Self::root_at(vertex, direction),
            &mut workspace.bytes_mut()[..8],
        )?;
        Ok(u64::from_le_bytes(
            workspace.bytes()[..8].try_into().unwrap(),
        ))
    }
    fn write_root(
        &self,
        storage: &mut dyn Storage,
        vertex: VertexId,
        direction: Direction,
        pointer: u64,
    ) -> Result<()> {
        self.roots.write_at(
            storage,
            Self::root_at(vertex, direction),
            &pointer.to_le_bytes(),
        )
    }
    fn read_leaf(
        &self,
        storage: &dyn Storage,
        pointer: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<Leaf> {
        if pointer & (SEGMENT_BYTES as u64 - 1) != LEAF_TAG
            || pointer / NODE_BYTES as u64 >= self.next_node
        {
            return Err(Error::Corrupt("delta graph leaf pointer"));
        }
        self.payload.read_at(
            storage,
            pointer & !3,
            &mut workspace.bytes_mut()[..SEGMENT_BYTES],
        )?;
        let mut leaf = Leaf::empty();
        leaf.bytes
            .copy_from_slice(&workspace.bytes()[..SEGMENT_BYTES]);
        leaf.validate()?;
        Ok(leaf)
    }
    fn write_leaf(&self, storage: &mut dyn Storage, pointer: u64, leaf: &Leaf) -> Result<()> {
        self.payload.write_at(storage, pointer & !3, &leaf.bytes)
    }
    fn read_branch(
        &self,
        storage: &dyn Storage,
        pointer: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<Branch> {
        if pointer & (BRANCH_BYTES as u64 - 1) != BRANCH_TAG
            || pointer / NODE_BYTES as u64 >= self.next_node
        {
            return Err(Error::Corrupt("delta graph branch pointer"));
        }
        self.payload.read_at(
            storage,
            pointer & !3,
            &mut workspace.bytes_mut()[..BRANCH_BYTES],
        )?;
        let bytes = &workspace.bytes()[..BRANCH_BYTES];
        let height = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        let branch = Branch {
            left: u64::from_le_bytes(bytes[..8].try_into().unwrap()),
            right: u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
            target: u64::from_le_bytes(bytes[16..24].try_into().unwrap()),
            relation: u32::from_le_bytes(bytes[24..28].try_into().unwrap()),
            height,
        };
        if !(2..=MAX_HEIGHT as u32).contains(&height) || branch.left == 0 || branch.right == 0 {
            return Err(Error::Corrupt("delta graph branch header"));
        }
        Ok(branch)
    }
    fn write_branch(&self, storage: &mut dyn Storage, pointer: u64, branch: Branch) -> Result<()> {
        let mut bytes = [0; BRANCH_BYTES];
        bytes[..8].copy_from_slice(&branch.left.to_le_bytes());
        bytes[8..16].copy_from_slice(&branch.right.to_le_bytes());
        bytes[16..24].copy_from_slice(&branch.target.to_le_bytes());
        bytes[24..28].copy_from_slice(&branch.relation.to_le_bytes());
        bytes[28..32].copy_from_slice(&branch.height.to_le_bytes());
        self.payload.write_at(storage, pointer & !3, &bytes)
    }
    fn search(
        &self,
        storage: &dyn Storage,
        vertex: VertexId,
        direction: Direction,
        key: Option<EdgeKey>,
        search: &mut Search,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        search.root = self.read_root(storage, vertex, direction, workspace)?;
        let mut pointer = search.root;
        while pointer != 0 && pointer & 3 != LEAF_TAG {
            let branch = self.read_branch(storage, pointer, workspace)?;
            let right = key.is_some_and(|key| key >= branch.pivot());
            search.path.push(Frame::new(pointer, right))?;
            pointer = if right { branch.right } else { branch.left };
        }
        search.leaf = pointer;
        Ok(())
    }
    // A read traversal only needs roots of unvisited right subtrees. Save them
    // when taking a left edge, rather than keeping or rereading whole ancestors.
    fn scan(
        &self,
        storage: &dyn Storage,
        vertex: VertexId,
        direction: Direction,
        key: Option<EdgeKey>,
        pending: &mut Path<u64>,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        let mut pointer = self.read_root(storage, vertex, direction, workspace)?;
        for _ in 0..=MAX_HEIGHT {
            if pointer == 0 || pointer & 3 == LEAF_TAG {
                return Ok(pointer);
            }
            let branch = self.read_branch(storage, pointer, workspace)?;
            pointer = if key.is_some_and(|key| key >= branch.pivot()) {
                branch.right
            } else {
                pending.push(branch.right)?;
                branch.left
            };
        }
        Err(Error::Corrupt("delta graph directory height"))
    }
    // Scalar lookup does not need a successor or repair path. Keep its scratch
    // independent of the bounded paths used by scans and mutations.
    fn find_leaf(
        &self,
        storage: &dyn Storage,
        vertex: VertexId,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        let mut pointer = self.read_root(storage, vertex, Direction::Outgoing, workspace)?;
        for _ in 0..=MAX_HEIGHT {
            if pointer == 0 || pointer & 3 == LEAF_TAG {
                return Ok(pointer);
            }
            let branch = self.read_branch(storage, pointer, workspace)?;
            pointer = if key >= branch.pivot() {
                branch.right
            } else {
                branch.left
            };
        }
        Err(Error::Corrupt("delta graph directory height"))
    }
    fn successor(
        &self,
        storage: &dyn Storage,
        pending: &mut Path<u64>,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        if let Some(mut pointer) = pending.pop() {
            while pointer & 3 != LEAF_TAG {
                let branch = self.read_branch(storage, pointer, workspace)?;
                pending.push(branch.right)?;
                pointer = branch.left;
            }
            return Ok(pointer);
        }
        Ok(0)
    }
    fn height(
        &self,
        storage: &dyn Storage,
        pointer: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<u32> {
        if pointer & 3 == LEAF_TAG {
            Ok(1)
        } else {
            Ok(self.read_branch(storage, pointer, workspace)?.height)
        }
    }
    fn rotate_left(
        &self,
        storage: &mut dyn Storage,
        pointer: u64,
        mut branch: Branch,
        workspace: &mut Workspace<'_>,
    ) -> Result<(u64, u32)> {
        let top = branch.right;
        let mut right = self.read_branch(storage, top, workspace)?;
        branch.right = right.left;
        branch.height = 1 + self
            .height(storage, branch.left, workspace)?
            .max(self.height(storage, branch.right, workspace)?);
        self.write_branch(storage, pointer, branch)?;
        right.left = pointer;
        right.height = 1 + branch
            .height
            .max(self.height(storage, right.right, workspace)?);
        self.write_branch(storage, top, right)?;
        Ok((top, right.height))
    }
    fn rotate_right(
        &self,
        storage: &mut dyn Storage,
        pointer: u64,
        mut branch: Branch,
        workspace: &mut Workspace<'_>,
    ) -> Result<(u64, u32)> {
        let top = branch.left;
        let mut left = self.read_branch(storage, top, workspace)?;
        branch.left = left.right;
        branch.height = 1 + self
            .height(storage, branch.left, workspace)?
            .max(self.height(storage, branch.right, workspace)?);
        self.write_branch(storage, pointer, branch)?;
        left.right = pointer;
        left.height = 1 + self
            .height(storage, left.left, workspace)?
            .max(branch.height);
        self.write_branch(storage, top, left)?;
        Ok((top, left.height))
    }
    fn rebalance(
        &self,
        storage: &mut dyn Storage,
        pointer: u64,
        mut branch: Branch,
        workspace: &mut Workspace<'_>,
    ) -> Result<(u64, u32)> {
        let left = self.height(storage, branch.left, workspace)?;
        let right = self.height(storage, branch.right, workspace)?;
        branch.height = 1 + left.max(right);
        if left > right + 1 {
            let child = self.read_branch(storage, branch.left, workspace)?;
            if self.height(storage, child.left, workspace)?
                < self.height(storage, child.right, workspace)?
            {
                branch.left = self.rotate_left(storage, branch.left, child, workspace)?.0;
            }
            self.rotate_right(storage, pointer, branch, workspace)
        } else if right > left + 1 {
            let child = self.read_branch(storage, branch.right, workspace)?;
            if self.height(storage, child.right, workspace)?
                < self.height(storage, child.left, workspace)?
            {
                branch.right = self
                    .rotate_right(storage, branch.right, child, workspace)?
                    .0;
            }
            self.rotate_left(storage, pointer, branch, workspace)
        } else {
            self.write_branch(storage, pointer, branch)?;
            Ok((pointer, branch.height))
        }
    }
    fn repair_path(
        &self,
        storage: &mut dyn Storage,
        path: &mut Path<Frame>,
        original_root: u64,
        mut replacement: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        while let Some(frame) = path.pop() {
            let pointer = frame.pointer();
            let mut branch = self.read_branch(storage, pointer, workspace)?;
            let original_height = branch.height;
            if frame.right() {
                branch.right = replacement;
            } else {
                branch.left = replacement;
            }
            let (next, height) = self.rebalance(storage, pointer, branch, workspace)?;
            if next == pointer && height == original_height {
                // The parent still points to this same subtree with the same
                // height. Higher ancestors require neither rereads nor rewrites.
                return Ok(if path.len == 0 { next } else { original_root });
            }
            replacement = next;
        }
        Ok(replacement)
    }
    fn allocate_page(&mut self, storage: &mut dyn Storage) -> Result<u64> {
        let page = self.next_node;
        let next = page.checked_add(1).ok_or(Error::Capacity)?;
        next.checked_mul(NODE_BYTES as u64).ok_or(Error::Capacity)?;
        self.payload.ensure_nodes(storage, next)?;
        self.next_node = next;
        Ok(page)
    }
    fn allocate_leaf(
        &mut self,
        storage: &mut dyn Storage,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        let pointer = if self.free_leaf != 0 {
            let pointer = self.free_leaf;
            self.payload
                .read_at(storage, pointer & !3, &mut workspace.bytes_mut()[..8])?;
            self.free_leaf = u64::from_le_bytes(workspace.bytes()[..8].try_into().unwrap());
            pointer
        } else {
            if self.leaf_used as usize == NODE_BYTES / SEGMENT_BYTES {
                self.leaf_page = self.allocate_page(storage)?;
                self.leaf_used = 0;
            }
            let at =
                self.leaf_page * NODE_BYTES as u64 + self.leaf_used as u64 * SEGMENT_BYTES as u64;
            self.leaf_used += 1;
            at | LEAF_TAG
        };
        self.segments += 1;
        Ok(pointer)
    }
    fn allocate_branch(
        &mut self,
        storage: &mut dyn Storage,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        if self.free_branch != 0 {
            let pointer = self.free_branch;
            self.payload
                .read_at(storage, pointer & !3, &mut workspace.bytes_mut()[..8])?;
            self.free_branch = u64::from_le_bytes(workspace.bytes()[..8].try_into().unwrap());
            return Ok(pointer);
        }
        if self.branch_used as usize == NODE_BYTES / BRANCH_BYTES {
            self.branch_page = self.allocate_page(storage)?;
            self.branch_used = 0;
        }
        let at =
            self.branch_page * NODE_BYTES as u64 + self.branch_used as u64 * BRANCH_BYTES as u64;
        self.branch_used += 1;
        Ok(at | BRANCH_TAG)
    }
    fn free_leaf(&mut self, storage: &mut dyn Storage, pointer: u64) -> Result<()> {
        self.payload
            .write_at(storage, pointer & !3, &self.free_leaf.to_le_bytes())?;
        self.free_leaf = pointer;
        self.segments -= 1;
        Ok(())
    }
    fn free_branch(&mut self, storage: &mut dyn Storage, pointer: u64) -> Result<()> {
        self.payload
            .write_at(storage, pointer & !3, &self.free_branch.to_le_bytes())?;
        self.free_branch = pointer;
        Ok(())
    }
    fn apply_orientation(
        &mut self,
        storage: &mut dyn Storage,
        vertex: VertexId,
        direction: Direction,
        key: EdgeKey,
        value: Option<u32>,
        old: Option<u32>,
        search: &mut Search,
        leaf: Option<Leaf>,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let Some(mut leaf) = leaf else {
            let pointer = self.allocate_leaf(storage, workspace)?;
            let edge = GraphEdge {
                target: key.target,
                relation: key.relation,
                weight: value.unwrap(),
            };
            self.write_leaf(storage, pointer, &Leaf::from_sorted(&[edge]))?;
            return self.write_root(storage, vertex, direction, pointer);
        };
        let live = leaf.live_len() + usize::from(value.is_some() && old.is_none())
            - usize::from(value.is_none() && old.is_some());
        if live == 0 {
            let replacement = if let Some(frame) = search.path.pop() {
                let branch = self.read_branch(storage, frame.pointer(), workspace)?;
                let sibling = if frame.right() {
                    branch.left
                } else {
                    branch.right
                };
                self.free_leaf(storage, search.leaf)?;
                self.free_branch(storage, frame.pointer())?;
                self.repair_path(storage, &mut search.path, search.root, sibling, workspace)?
            } else {
                self.free_leaf(storage, search.leaf)?;
                0
            };
            return self.write_root(storage, vertex, direction, replacement);
        }
        let existing = leaf.delta_slot(key)?;
        if live <= BASE_CAPACITY && (existing.is_some() || leaf.delta_len() < DELTA_CAPACITY) {
            let slot = existing.unwrap_or(leaf.delta_len());
            if existing.is_none() {
                leaf.bytes[2] += 1;
            }
            if value.is_none() {
                leaf.bytes[3] |= 1 << slot;
            } else {
                leaf.bytes[3] &= !(1 << slot);
            }
            leaf.bytes[4..6].copy_from_slice(&(live as u16).to_le_bytes());
            let at = DELTA_AT + slot * GraphEdge::WIDTH;
            GraphEdge {
                target: key.target,
                relation: key.relation,
                weight: value.unwrap_or(0),
            }
            .encode(&mut leaf.bytes[at..at + GraphEdge::WIDTH]);
            self.payload.write_at(
                storage,
                (search.leaf & !3) + at as u64,
                &leaf.bytes[at..at + GraphEdge::WIDTH],
            )?;
            return self
                .payload
                .write_at(storage, search.leaf & !3, &leaf.bytes[..8]);
        }
        let (mut edges, mut len) = leaf.materialize()?;
        edit_array(&mut edges, &mut len, key, value);
        edges[..len].sort_unstable_by_key(|edge| edge.key());
        if len <= BASE_CAPACITY {
            return self.write_leaf(storage, search.leaf, &Leaf::from_sorted(&edges[..len]));
        }
        let right = self.allocate_leaf(storage, workspace)?;
        let parent = self.allocate_branch(storage, workspace)?;
        let middle = len / 2;
        self.write_leaf(storage, search.leaf, &Leaf::from_sorted(&edges[..middle]))?;
        self.write_leaf(storage, right, &Leaf::from_sorted(&edges[middle..len]))?;
        self.write_branch(
            storage,
            parent,
            Branch {
                left: search.leaf,
                right,
                target: edges[middle].target,
                relation: edges[middle].relation,
                height: 2,
            },
        )?;
        let replacement =
            self.repair_path(storage, &mut search.path, search.root, parent, workspace)?;
        if replacement != search.root {
            self.write_root(storage, vertex, direction, replacement)?;
        }
        Ok(())
    }
    fn mutate(
        &mut self,
        storage: &mut dyn Storage,
        source: VertexId,
        key: EdgeKey,
        value: Option<u32>,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.check_vertex(source)?;
        self.check_vertex(key.target)?;
        self.validate_storage(storage)?;
        let mut outgoing = Search::new();
        self.search(
            storage,
            source,
            Direction::Outgoing,
            Some(key),
            &mut outgoing,
            workspace,
        )?;
        let leaf = if outgoing.leaf == 0 {
            None
        } else {
            Some(self.read_leaf(storage, outgoing.leaf, workspace)?)
        };
        let old = match &leaf {
            None => None,
            Some(leaf) => leaf.lookup(key)?,
        };
        if old == value {
            return Ok(old);
        }
        let revision = self.revision.checked_add(1).ok_or(Error::Capacity)?;
        let edges = if old.is_none() {
            self.edges.checked_add(1).ok_or(Error::Capacity)?
        } else if value.is_none() {
            self.edges - 1
        } else {
            self.edges
        };
        // Reserve arithmetic headroom before any payload or metadata change.
        // One logical edit can allocate at most two leaves and two branches,
        // with at most four fresh pool pages when reverse indexing is enabled.
        self.next_node
            .checked_add(4)
            .and_then(|nodes| nodes.checked_mul(NODE_BYTES as u64))
            .ok_or(Error::Capacity)?;
        self.segments.checked_add(2).ok_or(Error::Capacity)?;
        let reverse_key = EdgeKey {
            relation: key.relation,
            target: source,
        };
        let mut incoming = Search::new();
        let incoming_leaf = if self.reverse {
            self.search(
                storage,
                key.target,
                Direction::Incoming,
                Some(reverse_key),
                &mut incoming,
                workspace,
            )?;
            let leaf = if incoming.leaf == 0 {
                None
            } else {
                Some(self.read_leaf(storage, incoming.leaf, workspace)?)
            };
            let previous = match &leaf {
                None => None,
                Some(leaf) => leaf.lookup(reverse_key)?,
            };
            if previous != old {
                return Err(Error::Corrupt("delta graph reverse mismatch"));
            }
            leaf
        } else {
            None
        };
        self.apply_orientation(
            storage,
            source,
            Direction::Outgoing,
            key,
            value,
            old,
            &mut outgoing,
            leaf,
            workspace,
        )?;
        if self.reverse {
            self.apply_orientation(
                storage,
                key.target,
                Direction::Incoming,
                reverse_key,
                value,
                old,
                &mut incoming,
                incoming_leaf,
                workspace,
            )?;
        }
        self.edges = edges;
        self.revision = revision;
        Ok(old)
    }
}

fn root_nodes(vertices: u64) -> Result<u64> {
    let bytes = vertices.checked_mul(16).ok_or(Error::Capacity)?;
    Ok(bytes.div_ceil(NODE_BYTES as u64))
}

impl GraphRead for DeltaGraph {
    fn identity(&self) -> CollectionId {
        self.payload.identity()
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
        self.roots.block_count() + self.payload.block_count()
    }
    fn edge(
        &self,
        storage: &dyn Storage,
        source: VertexId,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.check_vertex(source)?;
        self.check_vertex(key.target)?;
        let leaf = self.find_leaf(storage, source, key, workspace)?;
        if leaf == 0 {
            return Ok(None);
        }
        self.read_leaf(storage, leaf, workspace)?.lookup(key)
    }
    fn neighbors_into(
        &self,
        storage: &dyn Storage,
        vertex: VertexId,
        direction: Direction,
        relation: Option<RelationId>,
        after: Option<EdgeKey>,
        output: &mut [GraphEdge],
        workspace: &mut Workspace<'_>,
    ) -> Result<NeighborPage> {
        self.check_direction(vertex, direction)?;
        self.validate_storage(storage)?;
        if relation.is_some_and(|relation| after.is_some_and(|after| after.relation > relation)) {
            return Ok(NeighborPage::default());
        }
        let lower = match (relation, after) {
            (Some(relation), Some(after)) => Some(after.max(EdgeKey {
                relation,
                target: 0,
            })),
            (Some(relation), None) => Some(EdgeKey {
                relation,
                target: 0,
            }),
            (None, after) => after,
        };
        let mut pending = Path::new();
        let mut pointer = self.scan(storage, vertex, direction, lower, &mut pending, workspace)?;
        let mut written = 0;
        while pointer != 0 {
            let leaf = self.read_leaf(storage, pointer, workspace)?;
            let (edges, len) = leaf.materialize()?;
            for edge in &edges[..len] {
                if after.is_some_and(|after| edge.key() <= after) {
                    continue;
                }
                if let Some(relation) = relation {
                    if edge.relation < relation {
                        continue;
                    }
                    if edge.relation > relation {
                        return Ok(NeighborPage {
                            written,
                            has_more: false,
                        });
                    }
                }
                if written == output.len() {
                    return Ok(NeighborPage {
                        written,
                        has_more: true,
                    });
                }
                output[written] = *edge;
                written += 1;
            }
            pointer = self.successor(storage, &mut pending, workspace)?;
        }
        Ok(NeighborPage {
            written,
            has_more: false,
        })
    }
}

impl GraphMut for DeltaGraph {
    fn grow_vertices(
        &mut self,
        storage: &mut dyn Storage,
        new_count: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        DeltaGraph::grow_vertices(self, storage, new_count, workspace)
    }
    fn upsert(
        &mut self,
        storage: &mut dyn Storage,
        source: VertexId,
        edge: GraphEdge,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.mutate(storage, source, edge.key(), Some(edge.weight), workspace)
    }
    fn remove(
        &mut self,
        storage: &mut dyn Storage,
        source: VertexId,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.mutate(storage, source, key, None, workspace)
    }
}

#[cfg(test)]
mod path_tests {
    use super::*;

    #[test]
    fn compact_paths_bound_scratch_and_reuse_only_initialized_words() -> Result<()> {
        assert_eq!(core::mem::size_of::<Path<Frame>>(), 776);
        assert_eq!(core::mem::size_of::<Path<u64>>(), 776);
        assert_eq!(core::mem::size_of::<Search>(), 792);
        assert_eq!(2 * core::mem::size_of::<Path<Frame>>(), 1_552);

        let mut path = Path::new();
        assert!(path.pop().is_none());
        for round in 0..3 {
            for index in 0..MAX_HEIGHT {
                let pointer = (index as u64 + round * MAX_HEIGHT as u64) * 32 | BRANCH_TAG;
                path.push(Frame::new(pointer, index % 2 != 0))?;
            }
            assert!(path.push(Frame::new(BRANCH_TAG, false)).is_err());
            assert_eq!(path.len, MAX_HEIGHT);
            for index in (0..MAX_HEIGHT).rev() {
                let frame = path.pop().unwrap();
                assert_eq!(
                    frame.pointer(),
                    (index as u64 + round * MAX_HEIGHT as u64) * 32 | BRANCH_TAG
                );
                assert_eq!(frame.right(), index % 2 != 0);
            }
            assert!(path.pop().is_none());
        }
        Ok(())
    }
}
