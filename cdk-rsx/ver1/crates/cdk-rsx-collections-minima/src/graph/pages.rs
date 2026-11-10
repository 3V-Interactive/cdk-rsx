//! Degree-aware exact adjacency storage: inline edges, shared slabs, then B+ pages.
//!
//! This borrows degree-sensitive allocation from LiveGraph and blocked adjacency
//! from STINGER, rather than implementing either system's concurrency or logs.
//! Small vertices share graph-owned pages; a hub's search never walks its list.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("pages.rs", "mod.rs");

use super::{Direction, EdgeKey, GraphEdge, GraphMut, GraphRead, NeighborPage};
use crate::{
    BLOCK_BYTES, Collection, CollectionId, Error, Fixed, NODE_BYTES, Result, Storage, Workspace,
};

const NONE: u64 = u64::MAX;
const DIRECTORY_WIDTH: usize = 32;
const DIRECTORY_SHIFT: u32 = 7;
const RADIX_SHIFT: u32 = 9;
const TAG_MASK: u64 = 63;
const TREE_TAG: u64 = 7;
const CLASSES: usize = 6;
const HEADER: usize = 32;
const LEAF: u64 = 1;
const BRANCH: u64 = 2;
const CHILD_WIDTH: usize = 20;
const LEAF_CAPACITY: usize = (NODE_BYTES - HEADER) / GraphEdge::WIDTH;
const BRANCH_CAPACITY: usize = (NODE_BYTES - HEADER) / CHILD_WIDTH;
const DEMOTE: usize = 96;
const MAX_HEIGHT: usize = 64;

/// Complete graph representation and interpretation, including nested sources.
pub const CONTRACT: [u8; 32] = crate::contract(
    "minima-degree-paged-graph-v1",
    &[
        "directory32-radix128x512-inline1;slabs64..2048;header32-leaf254-child20x203;numeric-relation-target;quarter-merge-demote96",
    ],
    &[
        cdk_rsx_graph::GRAPH_POLICY,
        crate::MINIMA_POLICY,
        SOURCE_POLICY,
        GraphEdge::CONTRACT,
    ],
);

#[repr(C)]
#[derive(Clone, Copy)]
struct Slab {
    free: u64,
    bump: u64,
    end: u64,
}
impl Slab {
    const EMPTY: Self = Self {
        free: NONE,
        bump: 0,
        end: 0,
    };
}

#[derive(Clone, Copy, Default)]
struct Directory {
    root: u64,
    len: u64,
    inline: GraphEdge,
    address: Option<u64>,
}

#[derive(Clone, Copy, Default)]
struct Path(u64);
impl Path {
    // Addresses came from read_tree's checked 4 KiB alignment. The branch index
    // fits 8 bits; all saved-count consumers need only these two predicates.
    const MULTIPLE: u64 = 1 << 8;
    const FULL: u64 = 1 << 9;
    const fn new(at: u64, index: usize, len: usize) -> Self {
        Self(
            at | index as u64
                | if len >= 2 { Self::MULTIPLE } else { 0 }
                | if len == BRANCH_CAPACITY {
                    Self::FULL
                } else {
                    0
                },
        )
    }
    const fn at(self) -> u64 {
        self.0 & !(NODE_BYTES as u64 - 1)
    }
    const fn index(self) -> usize {
        (self.0 & 255) as usize
    }
    const fn multiple(self) -> bool {
        self.0 & Self::MULTIPLE != 0
    }
    const fn full(self) -> bool {
        self.0 & Self::FULL != 0
    }
}

struct Cursor {
    directory: Directory,
    leaf: u64,
    index: usize,
    found: Option<u32>,
    depth: usize,
}

#[derive(Clone, Copy)]
struct Child {
    maximum: EdgeKey,
    at: u64,
}

#[derive(Clone, Copy)]
enum Edit {
    Replace {
        index: usize,
        maximum: EdgeKey,
        drop_next: bool,
    },
    Delete {
        index: usize,
    },
}

/// Mutable directed labelled weighted graph over a growable dense vertex domain.
///
/// One Collection owns both radix directory pages and edge payloads. Each stable
/// 32-byte directory entry stores one edge inline; degrees 2–128 occupy the
/// smallest fitting 64–2048-byte slab slot. Slots of one size share 4 KiB pages.
/// Larger adjacencies use sorted 254-edge leaves and 203-child upper-fence pages.
/// Hysteresis avoids rebuilding at every degree boundary. Sparse directory paths
/// are created on demand, so growing the vertex domain moves no existing bytes.
///
/// Retained state contains only the Collection authority and scalar allocation
/// metadata. Payloads, directory entries, tree fences and free-list links are
/// stable bytes. Removed slots/pages are reused; physical blocks stay owned until
/// graph retirement. Pagination uses logical exclusive keys and is weakly
/// consistent across mutations. An incoming edge's target is its predecessor.
///
/// Queries use one caller-owned 4 KiB Workspace and a small scalar cursor.
/// Mutations add a fixed 64-entry tree path. Promotion/splits reuse the Workspace.
/// Demotion additionally uses a fixed
/// 96-edge (1536-byte) array and visits only that bounded adjacency's pages.
/// Expected argument, count and revision rejections precede writes. A backend
/// mutation failure requires the host to abort; Err is not a rollback facility.
#[repr(C)]
pub struct PagedGraph {
    collection: Collection,
    vertices: u64,
    edges: u64,
    revision: u64,
    next_node: u64,
    free_node: u64,
    directory_roots: [u64; 2],
    directory_heights: [u64; 2],
    slabs: [Slab; CLASSES],
    reverse: bool,
}

// SAFETY: unique Collection owns all stable payload. Remaining fields are inline
// scalars, including six free/bump/end triples; no workspace, decoded edge,
// allocator-external pointer, native container, service or provider is retained.
unsafe impl cdk_rsx_engine_nyxus::NyxusData for PagedGraph {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl PagedGraph {
    pub const CONTRACT: [u8; 32] = CONTRACT;

    /// Empty graphs allocate no payload blocks, even with a large vertex domain.
    pub fn new(storage: &mut dyn Storage, vertices: u64, reverse: bool) -> Result<Self> {
        Ok(Self {
            collection: Collection::new(storage)?,
            vertices,
            edges: 0,
            revision: 0,
            next_node: 0,
            free_node: NONE,
            directory_roots: [0; 2],
            directory_heights: [0; 2],
            slabs: [Slab::EMPTY; CLASSES],
            reverse,
        })
    }

    pub fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub fn revision(&self) -> u64 {
        self.revision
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
    pub fn allocated_bytes(&self) -> u64 {
        self.block_count() as u64 * BLOCK_BYTES
    }

    /// Append logical vertices; equal counts are a no-op and shrinking rejects.
    /// No directory/payload relocation or temporary edge materialization occurs.
    pub fn grow_vertices(
        &mut self,
        storage: &mut dyn Storage,
        vertices: u64,
        _workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        self.collection.validate(storage)?;
        if vertices < self.vertices {
            return Err(Error::InvalidInput("graph vertex domain cannot shrink"));
        }
        if vertices != self.vertices {
            let revision = self.revision.checked_add(1).ok_or(Error::Overflow)?;
            self.vertices = vertices;
            self.revision = revision;
        }
        Ok(())
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.retire(storage)
    }

    fn vertex(&self, vertex: u64) -> Result<()> {
        if vertex >= self.vertices {
            return Err(Error::InvalidInput("graph vertex outside domain"));
        }
        Ok(())
    }

    fn direction(&self, direction: Direction) -> Result<usize> {
        match direction {
            Direction::Outgoing => Ok(0),
            Direction::Incoming if self.reverse => Ok(1),
            Direction::Incoming => Err(Error::InvalidInput("graph reverse index disabled")),
        }
    }

    fn address(&self, at: u64, alignment: usize) -> Result<()> {
        if at % alignment as u64 != 0 || at / NODE_BYTES as u64 >= self.next_node {
            return Err(Error::Corrupt("paged graph internal address"));
        }
        Ok(())
    }

    fn preflight_growth(&self) -> Result<()> {
        // An insert can split one node per level, add a root, and create at most
        // eight radix pages per direction. Reserve arithmetic, not stable bytes.
        self.next_node
            .checked_add((2 * MAX_HEIGHT + 20) as u64)
            .and_then(|n| n.checked_mul(NODE_BYTES as u64))
            .ok_or(Error::Capacity)?;
        Ok(())
    }

    fn preflight_height(
        cursor: &Cursor,
        path: &[Path; MAX_HEIGHT],
        workspace: &Workspace<'_>,
    ) -> Result<()> {
        if cursor.found.is_none()
            && cursor.directory.root & TAG_MASK == TREE_TAG
            && cursor.depth == MAX_HEIGHT
            && path.iter().all(|parent| parent.full())
            && tree_header(workspace.bytes())?.1 == LEAF_CAPACITY
        {
            return Err(Error::Capacity);
        }
        Ok(())
    }

    fn allocate_node(&mut self, storage: &mut dyn Storage) -> Result<u64> {
        if self.free_node != NONE {
            let at = self.free_node;
            self.address(at, NODE_BYTES)?;
            let mut bytes = [0; 8];
            self.collection.read_at(storage, at, &mut bytes)?;
            let next = u64::from_le_bytes(bytes);
            if next != NONE {
                self.address(next, NODE_BYTES)?;
            }
            self.free_node = next;
            return Ok(at);
        }
        let next = self.next_node.checked_add(1).ok_or(Error::Capacity)?;
        let at = self
            .next_node
            .checked_mul(NODE_BYTES as u64)
            .ok_or(Error::Capacity)?;
        self.collection.ensure_nodes(storage, next)?;
        self.next_node = next;
        Ok(at)
    }

    fn free_node(&mut self, storage: &mut dyn Storage, at: u64) -> Result<()> {
        self.address(at, NODE_BYTES)?;
        self.collection
            .write_at(storage, at, &self.free_node.to_le_bytes())?;
        self.free_node = at;
        Ok(())
    }

    fn zero_node(
        &mut self,
        storage: &mut dyn Storage,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        let at = self.allocate_node(storage)?;
        workspace.bytes_mut().fill(0);
        self.collection
            .write_node(storage, at / NODE_BYTES as u64, workspace.bytes())?;
        Ok(at)
    }

    fn allocate_slab(&mut self, storage: &mut dyn Storage, class: usize) -> Result<u64> {
        let size = slab_bytes(class);
        if self.slabs[class].free != NONE {
            let at = self.slabs[class].free;
            self.address(at, size)?;
            let mut bytes = [0; 8];
            self.collection.read_at(storage, at, &mut bytes)?;
            let next = u64::from_le_bytes(bytes);
            if next != NONE {
                self.address(next, size)?;
            }
            self.slabs[class].free = next;
            return Ok(at);
        }
        if self.slabs[class].bump == self.slabs[class].end {
            let at = self.allocate_node(storage)?;
            self.slabs[class].bump = at;
            self.slabs[class].end = at + NODE_BYTES as u64;
        }
        let at = self.slabs[class].bump;
        self.slabs[class].bump += size as u64;
        Ok(at)
    }

    fn free_slab(&mut self, storage: &mut dyn Storage, at: u64, class: usize) -> Result<()> {
        self.collection
            .write_at(storage, at, &self.slabs[class].free.to_le_bytes())?;
        self.slabs[class].free = at;
        Ok(())
    }

    fn read_directory(
        &self,
        storage: &dyn Storage,
        vertex: u64,
        direction: usize,
    ) -> Result<Directory> {
        let mut handle = self.directory_roots[direction];
        let height = self.directory_heights[direction] as u32;
        if handle == 0 || directory_height(vertex) > height {
            self.collection.validate(storage)?;
            return Ok(Directory::default());
        }
        for level in (1..=height).rev() {
            let at = directory_address(handle)?;
            self.address(at, NODE_BYTES)?;
            let mut bytes = [0; 8];
            self.collection.read_at(
                storage,
                at + directory_digit(vertex, level) * 8,
                &mut bytes,
            )?;
            handle = u64::from_le_bytes(bytes);
            if handle == 0 {
                return Ok(Directory::default());
            }
        }
        let at = directory_address(handle)?;
        self.address(at, NODE_BYTES)?;
        let at = at + (vertex & 127) * DIRECTORY_WIDTH as u64;
        let mut bytes = [0; DIRECTORY_WIDTH];
        self.collection.read_at(storage, at, &mut bytes)?;
        let entry = Directory {
            root: read_u64(&bytes, 0),
            len: read_u64(&bytes, 8),
            inline: edge_at(&bytes, 1),
            address: Some(at),
        };
        let tag = entry.root & TAG_MASK;
        if entry.root == 0 {
            if entry.len > 1 {
                return Err(Error::Corrupt("paged graph inline degree"));
            }
        } else if (1..=CLASSES as u64).contains(&tag) {
            let class = (tag - 1) as usize;
            if entry.len < 2 || entry.len > slab_capacity(class) as u64 {
                return Err(Error::Corrupt("paged graph slab degree"));
            }
            self.address(entry.root & !TAG_MASK, slab_bytes(class))?;
        } else if tag == TREE_TAG {
            if entry.len == 0 {
                return Err(Error::Corrupt("paged graph empty tree"));
            }
            self.address(entry.root & !TAG_MASK, NODE_BYTES)?;
        } else {
            return Err(Error::Corrupt("paged graph directory tag"));
        }
        Ok(entry)
    }

    fn write_directory(
        &mut self,
        storage: &mut dyn Storage,
        vertex: u64,
        direction: usize,
        entry: Directory,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if let Some(at) = entry.address {
            return self.write_directory_record(storage, at, entry);
        }
        let required = directory_height(vertex);
        if self.directory_roots[direction] == 0 {
            let at = self.zero_node(storage, workspace)?;
            self.directory_roots[direction] = at / NODE_BYTES as u64 + 1;
            self.directory_heights[direction] = required as u64;
        }
        while self.directory_heights[direction] < required as u64 {
            let old = self.directory_roots[direction];
            let at = self.zero_node(storage, workspace)?;
            self.collection.write_at(storage, at, &old.to_le_bytes())?;
            self.directory_roots[direction] = at / NODE_BYTES as u64 + 1;
            self.directory_heights[direction] += 1;
        }
        let mut handle = self.directory_roots[direction];
        for level in (1..=self.directory_heights[direction] as u32).rev() {
            let at = directory_address(handle)?;
            self.address(at, NODE_BYTES)?;
            let pointer = at + directory_digit(vertex, level) * 8;
            let mut bytes = [0; 8];
            self.collection.read_at(storage, pointer, &mut bytes)?;
            let mut child = u64::from_le_bytes(bytes);
            if child == 0 {
                let child_at = self.zero_node(storage, workspace)?;
                child = child_at / NODE_BYTES as u64 + 1;
                self.collection
                    .write_at(storage, pointer, &child.to_le_bytes())?;
            }
            handle = child;
        }
        let at = directory_address(handle)?;
        self.address(at, NODE_BYTES)?;
        self.write_directory_record(storage, at + (vertex & 127) * DIRECTORY_WIDTH as u64, entry)
    }

    fn write_directory_record(
        &self,
        storage: &mut dyn Storage,
        at: u64,
        entry: Directory,
    ) -> Result<()> {
        let mut bytes = [0; DIRECTORY_WIDTH];
        bytes[..8].copy_from_slice(&entry.root.to_le_bytes());
        bytes[8..16].copy_from_slice(&entry.len.to_le_bytes());
        entry.inline.encode(&mut bytes[16..]);
        self.collection.write_at(storage, at, &bytes)
    }

    fn read_tree(
        &self,
        storage: &dyn Storage,
        at: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<(u64, usize)> {
        self.address(at, NODE_BYTES)?;
        self.collection
            .read_node(storage, at / NODE_BYTES as u64, workspace)?;
        tree_header(workspace.bytes())
    }

    fn find<const N: usize>(
        &self,
        storage: &dyn Storage,
        vertex: u64,
        direction: usize,
        key: EdgeKey,
        path: &mut [Path; N],
        workspace: &mut Workspace<'_>,
    ) -> Result<Cursor> {
        const {
            assert!(N == 0 || N == MAX_HEIGHT);
        }
        let directory = self.read_directory(storage, vertex, direction)?;
        let mut cursor = Cursor {
            directory,
            leaf: 0,
            index: 0,
            found: None,
            depth: 0,
        };
        if directory.root == 0 {
            if directory.len != 0 {
                cursor.index = usize::from(directory.inline.key() < key);
                if directory.inline.key() == key {
                    cursor.found = Some(directory.inline.weight);
                }
            }
            return Ok(cursor);
        }
        let at = directory.root & !TAG_MASK;
        if directory.root & TAG_MASK != TREE_TAG {
            let len = directory.len as usize;
            self.collection.read_at(
                storage,
                at,
                &mut workspace.bytes_mut()[..len * GraphEdge::WIDTH],
            )?;
            cursor.leaf = at;
            cursor.index = lower_edge(workspace.bytes(), 0, len, key, false);
            if cursor.index < len && edge_at(workspace.bytes(), cursor.index).key() == key {
                cursor.found = Some(edge_at(workspace.bytes(), cursor.index).weight);
            }
            return Ok(cursor);
        }
        let mut at = at;
        loop {
            let (kind, len) = self.read_tree(storage, at, workspace)?;
            if kind == LEAF {
                cursor.leaf = at;
                cursor.index = lower_edge(workspace.bytes(), HEADER, len, key, false);
                if cursor.index < len
                    && edge_at_offset(workspace.bytes(), HEADER, cursor.index).key() == key
                {
                    cursor.found =
                        Some(edge_at_offset(workspace.bytes(), HEADER, cursor.index).weight);
                }
                return Ok(cursor);
            }
            if cursor.depth == MAX_HEIGHT {
                return Err(Error::Corrupt("paged graph tree height"));
            }
            let index = lower_child(workspace.bytes(), len, key).min(len - 1);
            // N=0 specializes read search without a path allocation or stores.
            if N != 0 {
                path[cursor.depth] = Path::new(at, index, len);
            }
            cursor.depth += 1;
            at = child_at(workspace.bytes(), index).at;
        }
    }

    fn apply_upsert(
        &mut self,
        storage: &mut dyn Storage,
        vertex: u64,
        direction: usize,
        edge: GraphEdge,
        mut cursor: Cursor,
        path: &[Path; MAX_HEIGHT],
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let mut entry = cursor.directory;
        if cursor.found.is_some() {
            if entry.root == 0 {
                // A found inline edge came from a populated stable entry;
                // count/root/key stay fixed, so replace only its weight.
                let at = entry
                    .address
                    .ok_or(Error::Corrupt("paged graph inline address"))?;
                return self
                    .collection
                    .write_at(storage, at + 28, &edge.weight.to_le_bytes());
            }
            let base = if entry.root & TAG_MASK == TREE_TAG {
                HEADER
            } else {
                0
            };
            return self.collection.write_at(
                storage,
                cursor.leaf + (base + cursor.index * GraphEdge::WIDTH + 12) as u64,
                &edge.weight.to_le_bytes(),
            );
        }
        let old_len = entry.len as usize;
        entry.len += 1;
        if entry.root == 0 && old_len == 0 {
            entry.inline = edge;
            return self.write_directory(storage, vertex, direction, entry, workspace);
        }
        if entry.root == 0 {
            let at = self.allocate_slab(storage, 0)?;
            let (first, second) = if cursor.index == 0 {
                (edge, entry.inline)
            } else {
                (entry.inline, edge)
            };
            first.encode(&mut workspace.bytes_mut()[..16]);
            second.encode(&mut workspace.bytes_mut()[16..32]);
            self.collection
                .write_at(storage, at, &workspace.bytes()[..32])?;
            entry.root = at | 1;
            entry.inline = GraphEdge::default();
        } else if entry.root & TAG_MASK != TREE_TAG {
            let class = (entry.root & TAG_MASK) as usize - 1;
            let old_at = entry.root & !TAG_MASK;
            let start = cursor.index * GraphEdge::WIDTH;
            workspace
                .bytes_mut()
                .copy_within(start..old_len * GraphEdge::WIDTH, start + GraphEdge::WIDTH);
            edge.encode(&mut workspace.bytes_mut()[start..start + GraphEdge::WIDTH]);
            if entry.len <= slab_capacity(CLASSES - 1) as u64 {
                let new_class = fitting_class(entry.len as usize);
                if new_class == class {
                    self.collection.write_at(
                        storage,
                        old_at + start as u64,
                        &workspace.bytes()[start..entry.len as usize * GraphEdge::WIDTH],
                    )?;
                } else {
                    let at = self.allocate_slab(storage, new_class)?;
                    self.collection.write_at(
                        storage,
                        at,
                        &workspace.bytes()[..entry.len as usize * GraphEdge::WIDTH],
                    )?;
                    self.free_slab(storage, old_at, class)?;
                    entry.root = at | (new_class + 1) as u64;
                }
            } else {
                let at = self.allocate_node(storage)?;
                workspace
                    .bytes_mut()
                    .copy_within(0..entry.len as usize * GraphEdge::WIDTH, HEADER);
                initialize_header(workspace.bytes_mut(), LEAF, entry.len as usize, NONE, NONE);
                self.collection.write_at(
                    storage,
                    at,
                    &workspace.bytes()[..HEADER + entry.len as usize * GraphEdge::WIDTH],
                )?;
                self.free_slab(storage, old_at, class)?;
                entry.root = at | TREE_TAG;
            }
        } else {
            let (_, len) = tree_header(workspace.bytes())?;
            let old_max = edge_at_offset(workspace.bytes(), HEADER, len - 1).key();
            let (maximum, split) = if len < LEAF_CAPACITY {
                let start = HEADER + cursor.index * GraphEdge::WIDTH;
                workspace.bytes_mut().copy_within(
                    start..HEADER + len * GraphEdge::WIDTH,
                    start + GraphEdge::WIDTH,
                );
                edge.encode(&mut workspace.bytes_mut()[start..start + GraphEdge::WIDTH]);
                put_u64(workspace.bytes_mut(), 8, (len + 1) as u64);
                self.collection.write_at(
                    storage,
                    cursor.leaf + start as u64,
                    &workspace.bytes()[start..HEADER + (len + 1) * GraphEdge::WIDTH],
                )?;
                self.collection.write_at(
                    storage,
                    cursor.leaf + 8,
                    &((len + 1) as u64).to_le_bytes(),
                )?;
                (edge_at_offset(workspace.bytes(), HEADER, len).key(), None)
            } else {
                let mut encoded = [0; CHILD_WIDTH];
                edge.encode(&mut encoded[..GraphEdge::WIDTH]);
                let (maximum, right) = self.split_insert(
                    storage,
                    cursor.leaf,
                    LEAF,
                    len,
                    cursor.index,
                    &encoded,
                    workspace,
                )?;
                (maximum, Some(right))
            };
            if split.is_some() || maximum != old_max {
                if let Some(root) = self.propagate_insert(
                    storage,
                    entry.root & !TAG_MASK,
                    path,
                    &mut cursor.depth,
                    maximum,
                    split,
                    workspace,
                )? {
                    entry.root = root | TREE_TAG;
                }
            }
        }
        self.write_directory(storage, vertex, direction, entry, workspace)
    }

    /// Split one full node without a second page buffer. The extra last record
    /// lives in twenty stack bytes; each half is written from the original page.
    #[inline(never)]
    fn split_insert(
        &mut self,
        storage: &mut dyn Storage,
        at: u64,
        kind: u64,
        len: usize,
        index: usize,
        encoded: &[u8; CHILD_WIDTH],
        workspace: &mut Workspace<'_>,
    ) -> Result<(EdgeKey, Child)> {
        let width = if kind == LEAF {
            GraphEdge::WIDTH
        } else {
            CHILD_WIDTH
        };
        let mut overflow = [0; CHILD_WIDTH];
        if index == len {
            overflow[..width].copy_from_slice(&encoded[..width]);
        } else {
            overflow[..width].copy_from_slice(
                &workspace.bytes()[HEADER + (len - 1) * width..HEADER + len * width],
            );
            let start = HEADER + index * width;
            workspace
                .bytes_mut()
                .copy_within(start..HEADER + (len - 1) * width, start + width);
            workspace.bytes_mut()[start..start + width].copy_from_slice(&encoded[..width]);
        }
        let left_len = (len + 1) / 2;
        let right_len = len + 1 - left_len;
        let left_max = node_maximum(workspace.bytes(), kind, left_len);
        let right_max = EdgeKey {
            target: read_u64(&overflow, 0),
            relation: read_u32(&overflow, 8),
        };
        let next = read_u64(workspace.bytes(), 16);
        let prev = read_u64(workspace.bytes(), 24);
        let right_at = self.allocate_node(storage)?;
        initialize_header(
            workspace.bytes_mut(),
            kind,
            left_len,
            if kind == LEAF { right_at } else { NONE },
            prev,
        );
        self.collection
            .write_at(storage, at, &workspace.bytes()[..HEADER + left_len * width])?;
        let mut header = [0; HEADER];
        initialize_header(
            &mut header,
            kind,
            right_len,
            next,
            if kind == LEAF { at } else { NONE },
        );
        self.collection.write_at(storage, right_at, &header)?;
        self.collection.write_at(
            storage,
            right_at + HEADER as u64,
            &workspace.bytes()[HEADER + left_len * width..HEADER + len * width],
        )?;
        self.collection.write_at(
            storage,
            right_at + (HEADER + (right_len - 1) * width) as u64,
            &overflow[..width],
        )?;
        if kind == LEAF && next != NONE {
            self.address(next, NODE_BYTES)?;
            self.collection
                .write_at(storage, next + 24, &right_at.to_le_bytes())?;
        }
        Ok((
            left_max,
            Child {
                maximum: right_max,
                at: right_at,
            },
        ))
    }

    fn propagate_insert(
        &mut self,
        storage: &mut dyn Storage,
        root: u64,
        path: &[Path; MAX_HEIGHT],
        depth: &mut usize,
        mut maximum: EdgeKey,
        mut split: Option<Child>,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u64>> {
        while *depth != 0 {
            *depth -= 1;
            let parent = path[*depth];
            let (kind, len) = self.read_tree(storage, parent.at(), workspace)?;
            let index = parent.index();
            if kind != BRANCH || index >= len {
                return Err(Error::Corrupt("paged graph insert path"));
            }
            let old_max = child_at(workspace.bytes(), len - 1).maximum;
            let old = child_at(workspace.bytes(), index);
            if split.is_none() {
                if old.maximum == maximum {
                    return Ok(None);
                }
                put_child(
                    workspace.bytes_mut(),
                    index,
                    Child {
                        maximum,
                        at: old.at,
                    },
                );
                let start = HEADER + index * CHILD_WIDTH;
                self.collection.write_at(
                    storage,
                    parent.at() + start as u64,
                    &workspace.bytes()[start..start + 12],
                )?;
                if index != len - 1 {
                    return Ok(None);
                }
                continue;
            }
            put_child(
                workspace.bytes_mut(),
                index,
                Child {
                    maximum,
                    at: old.at,
                },
            );
            let right = split.take().unwrap();
            if len < BRANCH_CAPACITY {
                let start = HEADER + (index + 1) * CHILD_WIDTH;
                workspace
                    .bytes_mut()
                    .copy_within(start..HEADER + len * CHILD_WIDTH, start + CHILD_WIDTH);
                put_child(workspace.bytes_mut(), index + 1, right);
                put_u64(workspace.bytes_mut(), 8, (len + 1) as u64);
                let start = HEADER + index * CHILD_WIDTH;
                self.collection.write_at(
                    storage,
                    parent.at() + start as u64,
                    &workspace.bytes()[start..HEADER + (len + 1) * CHILD_WIDTH],
                )?;
                self.collection.write_at(
                    storage,
                    parent.at() + 8,
                    &((len + 1) as u64).to_le_bytes(),
                )?;
                maximum = child_at(workspace.bytes(), len).maximum;
                if maximum == old_max {
                    return Ok(None);
                }
            } else {
                let mut encoded = [0; CHILD_WIDTH];
                put_child_record(&mut encoded, right);
                let (left_max, right) = self.split_insert(
                    storage,
                    parent.at(),
                    BRANCH,
                    len,
                    index + 1,
                    &encoded,
                    workspace,
                )?;
                maximum = left_max;
                split = Some(right);
            }
        }
        if let Some(right) = split {
            let new_root = self.allocate_node(storage)?;
            initialize_header(workspace.bytes_mut(), BRANCH, 2, NONE, NONE);
            put_child(workspace.bytes_mut(), 0, Child { maximum, at: root });
            put_child(workspace.bytes_mut(), 1, right);
            self.collection.write_at(
                storage,
                new_root,
                &workspace.bytes()[..HEADER + 2 * CHILD_WIDTH],
            )?;
            return Ok(Some(new_root));
        }
        Ok(None)
    }

    fn apply_remove(
        &mut self,
        storage: &mut dyn Storage,
        vertex: u64,
        direction: usize,
        key: EdgeKey,
        mut cursor: Cursor,
        path: &[Path; MAX_HEIGHT],
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let mut entry = cursor.directory;
        entry.len -= 1;
        if entry.root == 0 {
            entry.inline = GraphEdge::default();
        } else if entry.root & TAG_MASK != TREE_TAG {
            let class = (entry.root & TAG_MASK) as usize - 1;
            let at = entry.root & !TAG_MASK;
            let old_len = entry.len as usize + 1;
            let start = cursor.index * GraphEdge::WIDTH;
            workspace
                .bytes_mut()
                .copy_within(start + GraphEdge::WIDTH..old_len * GraphEdge::WIDTH, start);
            if entry.len == 1 {
                entry.inline = edge_at(workspace.bytes(), 0);
                entry.root = 0;
                self.free_slab(storage, at, class)?;
            } else if entry.len as usize <= slab_capacity(class) / 4 {
                let new_class = fitting_class(entry.len as usize);
                let new_at = self.allocate_slab(storage, new_class)?;
                self.collection.write_at(
                    storage,
                    new_at,
                    &workspace.bytes()[..entry.len as usize * GraphEdge::WIDTH],
                )?;
                self.free_slab(storage, at, class)?;
                entry.root = new_at | (new_class + 1) as u64;
            } else if start < entry.len as usize * GraphEdge::WIDTH {
                self.collection.write_at(
                    storage,
                    at + start as u64,
                    &workspace.bytes()[start..entry.len as usize * GraphEdge::WIDTH],
                )?;
            }
        } else if entry.len <= DEMOTE as u64 {
            self.demote(storage, key, &mut entry, workspace)?;
        } else {
            let (_, old_len) = tree_header(workspace.bytes())?;
            let old_maximum = node_maximum(workspace.bytes(), LEAF, old_len);
            let len = old_len - 1;
            let start = HEADER + cursor.index * GraphEdge::WIDTH;
            workspace.bytes_mut().copy_within(
                start + GraphEdge::WIDTH..HEADER + old_len * GraphEdge::WIDTH,
                start,
            );
            let edit = if len == 0 {
                let next = read_u64(workspace.bytes(), 16);
                let prev = read_u64(workspace.bytes(), 24);
                if next != NONE {
                    self.address(next, NODE_BYTES)?;
                    self.collection
                        .write_at(storage, next + 24, &prev.to_le_bytes())?;
                }
                if prev != NONE {
                    self.address(prev, NODE_BYTES)?;
                    self.collection
                        .write_at(storage, prev + 16, &next.to_le_bytes())?;
                }
                self.free_node(storage, cursor.leaf)?;
                Edit::Delete {
                    index: path[cursor.depth - 1].index(),
                }
            } else {
                put_u64(workspace.bytes_mut(), 8, len as u64);
                if start < HEADER + len * GraphEdge::WIDTH {
                    self.collection.write_at(
                        storage,
                        cursor.leaf + start as u64,
                        &workspace.bytes()[start..HEADER + len * GraphEdge::WIDTH],
                    )?;
                }
                self.collection
                    .write_at(storage, cursor.leaf + 8, &(len as u64).to_le_bytes())?;
                if cursor.depth == 0 {
                    return self.write_directory(storage, vertex, direction, entry, workspace);
                }
                let parent = path[cursor.depth - 1];
                let maximum = node_maximum(workspace.bytes(), LEAF, len);
                let merged = if len <= LEAF_CAPACITY / 4 {
                    self.try_merge(storage, cursor.leaf, LEAF, len, parent, workspace)?
                } else {
                    None
                };
                if let Some(merged) = merged {
                    merged
                } else {
                    if maximum == old_maximum {
                        return self.write_directory(storage, vertex, direction, entry, workspace);
                    }
                    Edit::Replace {
                        index: parent.index(),
                        maximum,
                        drop_next: false,
                    }
                }
            };
            let root = self.propagate_remove(
                storage,
                entry.root & !TAG_MASK,
                path,
                &mut cursor.depth,
                edit,
                workspace,
            )?;
            entry.root = root | TREE_TAG;
        }
        self.write_directory(storage, vertex, direction, entry, workspace)
    }

    /// Merge only one under-quarter-full node with a fitting sibling. Reading a
    /// sibling into the current page's free suffix avoids a second page buffer.
    #[inline(never)]
    fn try_merge(
        &mut self,
        storage: &mut dyn Storage,
        at: u64,
        kind: u64,
        len: usize,
        parent: Path,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<Edit>> {
        if !parent.multiple() {
            return Ok(None);
        }
        let index = parent.index();
        let left = index != 0;
        let sibling_index = if left { index - 1 } else { index + 1 };
        let mut pointer = [0; 8];
        self.collection.read_at(
            storage,
            parent.at() + (HEADER + sibling_index * CHILD_WIDTH + 12) as u64,
            &mut pointer,
        )?;
        let sibling_at = u64::from_le_bytes(pointer);
        self.address(sibling_at, NODE_BYTES)?;
        let mut sibling_header = [0; HEADER];
        self.collection
            .read_at(storage, sibling_at, &mut sibling_header)?;
        let (sibling_kind, sibling_len) = tree_header(&sibling_header)?;
        if sibling_kind != kind || sibling_at == at {
            return Err(Error::Corrupt("paged graph sibling"));
        }
        let capacity = if kind == LEAF {
            LEAF_CAPACITY
        } else {
            BRANCH_CAPACITY
        };
        if len + sibling_len > capacity {
            return Ok(None);
        }
        let width = if kind == LEAF {
            GraphEdge::WIDTH
        } else {
            CHILD_WIDTH
        };
        let old_next = read_u64(workspace.bytes(), 16);
        let old_prev = read_u64(workspace.bytes(), 24);
        let sibling_next = read_u64(&sibling_header, 16);
        let sibling_prev = read_u64(&sibling_header, 24);
        if kind == LEAF
            && ((left && (old_prev != sibling_at || sibling_next != at))
                || (!left && (old_next != sibling_at || sibling_prev != at)))
        {
            return Err(Error::Corrupt("paged graph sibling leaf links"));
        }
        let (keep, remove, next, prev, parent_index) = if left {
            workspace
                .bytes_mut()
                .copy_within(HEADER..HEADER + len * width, HEADER + sibling_len * width);
            self.collection.read_at(
                storage,
                sibling_at + HEADER as u64,
                &mut workspace.bytes_mut()[HEADER..HEADER + sibling_len * width],
            )?;
            (sibling_at, at, old_next, sibling_prev, index - 1)
        } else {
            self.collection.read_at(
                storage,
                sibling_at + HEADER as u64,
                &mut workspace.bytes_mut()
                    [HEADER + len * width..HEADER + (len + sibling_len) * width],
            )?;
            (at, sibling_at, sibling_next, old_prev, index)
        };
        let len = len + sibling_len;
        initialize_header(workspace.bytes_mut(), kind, len, next, prev);
        let maximum = node_maximum(workspace.bytes(), kind, len);
        self.collection
            .write_at(storage, keep, &workspace.bytes()[..HEADER + len * width])?;
        if kind == LEAF && next != NONE {
            self.address(next, NODE_BYTES)?;
            self.collection
                .write_at(storage, next + 24, &keep.to_le_bytes())?;
        }
        self.free_node(storage, remove)?;
        Ok(Some(Edit::Replace {
            index: parent_index,
            maximum,
            drop_next: true,
        }))
    }

    fn propagate_remove(
        &mut self,
        storage: &mut dyn Storage,
        root: u64,
        path: &[Path; MAX_HEIGHT],
        depth: &mut usize,
        mut edit: Edit,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        while *depth != 0 {
            *depth -= 1;
            let parent = path[*depth];
            let (kind, old_len) = self.read_tree(storage, parent.at(), workspace)?;
            if kind != BRANCH {
                return Err(Error::Corrupt("paged graph remove path"));
            }
            let old_max = child_at(workspace.bytes(), old_len - 1).maximum;
            let (start_index, len, structural, changed) = match edit {
                Edit::Delete { index } => {
                    if index >= old_len {
                        return Err(Error::Corrupt("paged graph child deletion"));
                    }
                    let start = HEADER + index * CHILD_WIDTH;
                    workspace
                        .bytes_mut()
                        .copy_within(start + CHILD_WIDTH..HEADER + old_len * CHILD_WIDTH, start);
                    (index, old_len - 1, true, true)
                }
                Edit::Replace {
                    index,
                    maximum,
                    drop_next,
                } => {
                    if index >= old_len || (drop_next && index + 1 >= old_len) {
                        return Err(Error::Corrupt("paged graph child replacement"));
                    }
                    let child = child_at(workspace.bytes(), index);
                    let changed = child.maximum != maximum;
                    put_child(
                        workspace.bytes_mut(),
                        index,
                        Child {
                            maximum,
                            at: child.at,
                        },
                    );
                    if drop_next {
                        let start = HEADER + (index + 1) * CHILD_WIDTH;
                        workspace.bytes_mut().copy_within(
                            start + CHILD_WIDTH..HEADER + old_len * CHILD_WIDTH,
                            start,
                        );
                    }
                    (index, old_len - usize::from(drop_next), drop_next, changed)
                }
            };
            if len == 0 {
                self.free_node(storage, parent.at())?;
                if *depth == 0 {
                    return Err(Error::Corrupt("paged graph unexpected empty root"));
                }
                edit = Edit::Delete {
                    index: path[*depth - 1].index(),
                };
                continue;
            }
            let maximum = node_maximum(workspace.bytes(), BRANCH, len);
            if structural {
                put_u64(workspace.bytes_mut(), 8, len as u64);
                let start = HEADER + start_index * CHILD_WIDTH;
                if start < HEADER + len * CHILD_WIDTH {
                    self.collection.write_at(
                        storage,
                        parent.at() + start as u64,
                        &workspace.bytes()[start..HEADER + len * CHILD_WIDTH],
                    )?;
                }
                self.collection
                    .write_at(storage, parent.at() + 8, &(len as u64).to_le_bytes())?;
            } else if changed {
                let start = HEADER + start_index * CHILD_WIDTH;
                self.collection.write_at(
                    storage,
                    parent.at() + start as u64,
                    &workspace.bytes()[start..start + 12],
                )?;
            }
            if *depth == 0 {
                if len == 1 {
                    return self.collapse_root(storage, parent.at(), workspace);
                }
                return Ok(root);
            }
            let higher = path[*depth - 1];
            if structural && len <= BRANCH_CAPACITY / 4 {
                if let Some(merged) =
                    self.try_merge(storage, parent.at(), BRANCH, len, higher, workspace)?
                {
                    edit = merged;
                    continue;
                }
            }
            if maximum == old_max {
                return Ok(root);
            }
            edit = Edit::Replace {
                index: higher.index(),
                maximum,
                drop_next: false,
            };
        }
        Ok(root)
    }

    fn collapse_root(
        &mut self,
        storage: &mut dyn Storage,
        mut root: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<u64> {
        for _ in 0..=MAX_HEIGHT {
            let (kind, len) = self.read_tree(storage, root, workspace)?;
            if kind != BRANCH || len != 1 {
                return Ok(root);
            }
            let child = child_at(workspace.bytes(), 0).at;
            self.free_node(storage, root)?;
            root = child;
        }
        Err(Error::Corrupt("paged graph root collapse height"))
    }

    #[inline(never)]
    fn demote(
        &mut self,
        storage: &mut dyn Storage,
        removed: EdgeKey,
        entry: &mut Directory,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let old_root = entry.root & !TAG_MASK;
        let mut edges = [GraphEdge::default(); DEMOTE];
        let mut written = 0;
        let mut at = old_root;
        for height in 0..=MAX_HEIGHT {
            let (kind, _) = self.read_tree(storage, at, workspace)?;
            if kind == LEAF {
                break;
            }
            if height == MAX_HEIGHT {
                return Err(Error::Corrupt("paged graph demotion height"));
            }
            at = child_at(workspace.bytes(), 0).at;
        }
        loop {
            let (kind, len) = tree_header(workspace.bytes())?;
            if kind != LEAF {
                return Err(Error::Corrupt("paged graph demotion leaf"));
            }
            for index in 0..len {
                let edge = edge_at_offset(workspace.bytes(), HEADER, index);
                if edge.key() == removed {
                    continue;
                }
                if written == edges.len() {
                    return Err(Error::Corrupt("paged graph demotion degree"));
                }
                edges[written] = edge;
                written += 1;
            }
            let next = read_u64(workspace.bytes(), 16);
            if next == NONE {
                break;
            }
            at = next;
            self.read_tree(storage, at, workspace)?;
        }
        if written as u64 != entry.len {
            return Err(Error::Corrupt("paged graph demotion edge count"));
        }
        if written <= 1 {
            entry.root = 0;
            entry.inline = edges[0];
        } else {
            let class = fitting_class(written);
            let at = self.allocate_slab(storage, class)?;
            for (index, edge) in edges[..written].iter().enumerate() {
                edge.encode(
                    &mut workspace.bytes_mut()
                        [index * GraphEdge::WIDTH..(index + 1) * GraphEdge::WIDTH],
                );
            }
            self.collection.write_at(
                storage,
                at,
                &workspace.bytes()[..written * GraphEdge::WIDTH],
            )?;
            entry.root = at | (class + 1) as u64;
        }
        self.retire_tree(storage, old_root, 0)
    }

    /// Bounded-depth postorder retirement. Only this adjacency's pages are read;
    /// no retained node directory or temporary adjacency-sized Vec is built.
    fn retire_tree(&mut self, storage: &mut dyn Storage, at: u64, height: usize) -> Result<()> {
        if height > MAX_HEIGHT {
            return Err(Error::Corrupt("paged graph retirement height"));
        }
        self.address(at, NODE_BYTES)?;
        let mut header = [0; 16];
        self.collection.read_at(storage, at, &mut header)?;
        let (kind, len) = tree_header(&header)?;
        if kind == BRANCH {
            for index in 0..len {
                let mut pointer = [0; 8];
                self.collection.read_at(
                    storage,
                    at + (HEADER + index * CHILD_WIDTH + 12) as u64,
                    &mut pointer,
                )?;
                self.retire_tree(storage, u64::from_le_bytes(pointer), height + 1)?;
            }
        }
        self.free_node(storage, at)
    }
}

impl GraphRead for PagedGraph {
    fn identity(&self) -> CollectionId {
        self.identity()
    }
    fn revision(&self) -> u64 {
        self.revision()
    }
    fn vertex_count(&self) -> u64 {
        self.vertex_count()
    }
    fn edge_count(&self) -> u64 {
        self.edge_count()
    }
    fn has_reverse(&self) -> bool {
        self.has_reverse()
    }
    fn block_count(&self) -> usize {
        self.block_count()
    }

    fn edge(
        &self,
        storage: &dyn Storage,
        source: u64,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.vertex(source)?;
        self.vertex(key.target)?;
        self.collection.validate(storage)?;
        Ok(self
            .find(storage, source, 0, key, &mut [], workspace)?
            .found)
    }

    fn neighbors_into(
        &self,
        storage: &dyn Storage,
        vertex: u64,
        direction: Direction,
        relation: Option<u32>,
        after: Option<EdgeKey>,
        output: &mut [GraphEdge],
        workspace: &mut Workspace<'_>,
    ) -> Result<NeighborPage> {
        self.vertex(vertex)?;
        let direction = self.direction(direction)?;
        self.collection.validate(storage)?;
        if let (Some(relation), Some(after)) = (relation, after) {
            if after.relation > relation {
                return Ok(NeighborPage::default());
            }
        }
        let minimum = EdgeKey {
            relation: relation.unwrap_or(0),
            target: 0,
        };
        let (key, exclusive) = match after {
            Some(after) if after >= minimum => (after, true),
            _ => (minimum, false),
        };
        let cursor = self.find(storage, vertex, direction, key, &mut [], workspace)?;
        let entry = cursor.directory;
        if entry.len == 0 {
            return Ok(NeighborPage::default());
        }
        if entry.root == 0 {
            let edge = entry.inline;
            if edge.key() < key
                || (exclusive && edge.key() == key)
                || relation.is_some_and(|r| edge.relation != r)
            {
                return Ok(NeighborPage::default());
            }
            if output.is_empty() {
                return Ok(NeighborPage {
                    written: 0,
                    has_more: true,
                });
            }
            output[0] = edge;
            return Ok(NeighborPage {
                written: 1,
                has_more: false,
            });
        }
        let tree = entry.root & TAG_MASK == TREE_TAG;
        let base = if tree { HEADER } else { 0 };
        let mut at = cursor.leaf;
        let mut len = if tree {
            tree_header(workspace.bytes())?.1
        } else {
            entry.len as usize
        };
        let mut index = cursor.index;
        if exclusive && index < len && edge_at_offset(workspace.bytes(), base, index).key() == key {
            index += 1;
        }
        let mut written = 0;
        loop {
            while index < len {
                let edge = edge_at_offset(workspace.bytes(), base, index);
                if relation.is_some_and(|r| edge.relation != r) {
                    return Ok(NeighborPage {
                        written,
                        has_more: false,
                    });
                }
                if written == output.len() {
                    return Ok(NeighborPage {
                        written,
                        has_more: true,
                    });
                }
                output[written] = edge;
                written += 1;
                index += 1;
            }
            if !tree {
                return Ok(NeighborPage {
                    written,
                    has_more: false,
                });
            }
            let next = read_u64(workspace.bytes(), 16);
            if next == NONE {
                return Ok(NeighborPage {
                    written,
                    has_more: false,
                });
            }
            if next == at {
                return Err(Error::Corrupt("paged graph self-linked leaf"));
            }
            at = next;
            let (kind, count) = self.read_tree(storage, at, workspace)?;
            if kind != LEAF {
                return Err(Error::Corrupt("paged graph leaf link"));
            }
            len = count;
            index = 0;
        }
    }
}

impl GraphMut for PagedGraph {
    fn grow_vertices(
        &mut self,
        storage: &mut dyn Storage,
        vertices: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        PagedGraph::grow_vertices(self, storage, vertices, workspace)
    }

    fn upsert(
        &mut self,
        storage: &mut dyn Storage,
        source: u64,
        edge: GraphEdge,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.vertex(source)?;
        self.vertex(edge.target)?;
        self.collection.validate(storage)?;
        let mut path = [Path::default(); MAX_HEIGHT];
        let cursor = self.find(storage, source, 0, edge.key(), &mut path, workspace)?;
        let previous = cursor.found;
        if previous == Some(edge.weight) {
            return Ok(previous);
        }
        Self::preflight_height(&cursor, &path, workspace)?;
        let revision = self.revision.checked_add(1).ok_or(Error::Overflow)?;
        let edges = if previous.is_none() {
            self.edges.checked_add(1).ok_or(Error::Capacity)?
        } else {
            self.edges
        };
        self.preflight_growth()?;
        self.apply_upsert(storage, source, 0, edge, cursor, &path, workspace)?;
        if self.reverse {
            let incoming = GraphEdge {
                target: source,
                ..edge
            };
            let cursor = self.find(
                storage,
                edge.target,
                1,
                incoming.key(),
                &mut path,
                workspace,
            )?;
            if cursor.found != previous {
                return Err(Error::Corrupt("paged graph reverse upsert mismatch"));
            }
            Self::preflight_height(&cursor, &path, workspace)?;
            self.apply_upsert(storage, edge.target, 1, incoming, cursor, &path, workspace)?;
        }
        self.edges = edges;
        self.revision = revision;
        Ok(previous)
    }

    fn remove(
        &mut self,
        storage: &mut dyn Storage,
        source: u64,
        key: EdgeKey,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.vertex(source)?;
        self.vertex(key.target)?;
        self.collection.validate(storage)?;
        let mut path = [Path::default(); MAX_HEIGHT];
        let cursor = self.find(storage, source, 0, key, &mut path, workspace)?;
        let Some(previous) = cursor.found else {
            return Ok(None);
        };
        let revision = self.revision.checked_add(1).ok_or(Error::Overflow)?;
        let edges = self
            .edges
            .checked_sub(1)
            .ok_or(Error::Corrupt("paged graph edge count"))?;
        self.preflight_growth()?;
        self.apply_remove(storage, source, 0, key, cursor, &path, workspace)?;
        if self.reverse {
            let incoming = EdgeKey {
                relation: key.relation,
                target: source,
            };
            let cursor = self.find(storage, key.target, 1, incoming, &mut path, workspace)?;
            if cursor.found != Some(previous) {
                return Err(Error::Corrupt("paged graph reverse remove mismatch"));
            }
            self.apply_remove(storage, key.target, 1, incoming, cursor, &path, workspace)?;
        }
        self.edges = edges;
        self.revision = revision;
        Ok(Some(previous))
    }
}

fn slab_bytes(class: usize) -> usize {
    64 << class
}
fn slab_capacity(class: usize) -> usize {
    slab_bytes(class) / GraphEdge::WIDTH
}
fn fitting_class(len: usize) -> usize {
    let mut class = 0;
    while len > slab_capacity(class) {
        class += 1;
    }
    class
}
fn directory_height(vertex: u64) -> u32 {
    let mut rest = vertex >> DIRECTORY_SHIFT;
    let mut height = 0;
    while rest != 0 {
        rest >>= RADIX_SHIFT;
        height += 1;
    }
    height
}
fn directory_address(handle: u64) -> Result<u64> {
    handle
        .checked_sub(1)
        .and_then(|n| n.checked_mul(NODE_BYTES as u64))
        .ok_or(Error::Corrupt("paged graph directory address"))
}
fn directory_digit(vertex: u64, level: u32) -> u64 {
    (vertex >> (DIRECTORY_SHIFT + (level - 1) * RADIX_SHIFT)) & 511
}
fn read_u64(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn read_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
fn put_u64(bytes: &mut [u8], at: usize, value: u64) {
    bytes[at..at + 8].copy_from_slice(&value.to_le_bytes());
}
fn edge_at(bytes: &[u8], index: usize) -> GraphEdge {
    edge_at_offset(bytes, 0, index)
}
fn edge_at_offset(bytes: &[u8], base: usize, index: usize) -> GraphEdge {
    let at = base + index * GraphEdge::WIDTH;
    GraphEdge {
        target: read_u64(bytes, at),
        relation: read_u32(bytes, at + 8),
        weight: read_u32(bytes, at + 12),
    }
}
fn lower_edge(bytes: &[u8], base: usize, len: usize, key: EdgeKey, exclusive: bool) -> usize {
    let mut lo = 0;
    let mut hi = len;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let found = edge_at_offset(bytes, base, mid).key();
        if found < key || (exclusive && found == key) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}
fn child_at(bytes: &[u8], index: usize) -> Child {
    let at = HEADER + index * CHILD_WIDTH;
    Child {
        maximum: EdgeKey {
            target: read_u64(bytes, at),
            relation: read_u32(bytes, at + 8),
        },
        at: read_u64(bytes, at + 12),
    }
}
fn put_child(bytes: &mut [u8], index: usize, child: Child) {
    let at = HEADER + index * CHILD_WIDTH;
    put_u64(bytes, at, child.maximum.target);
    bytes[at + 8..at + 12].copy_from_slice(&child.maximum.relation.to_le_bytes());
    put_u64(bytes, at + 12, child.at);
}
fn put_child_record(bytes: &mut [u8], child: Child) {
    put_u64(bytes, 0, child.maximum.target);
    bytes[8..12].copy_from_slice(&child.maximum.relation.to_le_bytes());
    put_u64(bytes, 12, child.at);
}
fn node_maximum(bytes: &[u8], kind: u64, len: usize) -> EdgeKey {
    if kind == LEAF {
        edge_at_offset(bytes, HEADER, len - 1).key()
    } else {
        child_at(bytes, len - 1).maximum
    }
}
fn lower_child(bytes: &[u8], len: usize, key: EdgeKey) -> usize {
    let mut lo = 0;
    let mut hi = len;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if child_at(bytes, mid).maximum < key {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}
fn tree_header(bytes: &[u8]) -> Result<(u64, usize)> {
    let kind = read_u64(bytes, 0);
    let len = usize::try_from(read_u64(bytes, 8))
        .map_err(|_| Error::Corrupt("paged graph tree count"))?;
    let capacity = match kind {
        LEAF => LEAF_CAPACITY,
        BRANCH => BRANCH_CAPACITY,
        _ => return Err(Error::Corrupt("paged graph tree kind")),
    };
    if len == 0 || len > capacity {
        return Err(Error::Corrupt("paged graph tree count"));
    }
    Ok((kind, len))
}
fn initialize_header(bytes: &mut [u8], kind: u64, len: usize, next: u64, prev: u64) {
    put_u64(bytes, 0, kind);
    put_u64(bytes, 8, len as u64);
    put_u64(bytes, 16, next);
    put_u64(bytes, 24, prev);
}

const _: () = assert!(GraphEdge::WIDTH == 16 && LEAF_CAPACITY == 254 && BRANCH_CAPACITY == 203);
const _: () = assert!(DIRECTORY_WIDTH * (1 << DIRECTORY_SHIFT) == NODE_BYTES);
const _: () = assert!(core::mem::size_of::<Path>() == 8 && BRANCH_CAPACITY <= 256);
const _: () = assert!(Path::FULL < NODE_BYTES as u64 && NODE_BYTES.is_power_of_two());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_path_preserves_high_addresses_indices_and_count_predicates() {
        for at in [
            0,
            4096,
            1 << 32,
            1 << 60,
            u64::MAX & !(NODE_BYTES as u64 - 1),
        ] {
            for len in 1..=BRANCH_CAPACITY {
                for index in 0..len {
                    let path = Path::new(at, index, len);
                    assert_eq!(path.at(), at);
                    assert_eq!(path.index(), index);
                    assert_eq!(path.multiple(), len >= 2);
                    assert_eq!(path.full(), len == BRANCH_CAPACITY);
                }
            }
        }
    }
}
