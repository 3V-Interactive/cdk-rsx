//! An independently allocated persistent two-dimensional R-tree.
//!
//! Nodes contain up to eight rectangles and either values or durable child-block
//! identities. No map collection or process-local pointer is used as storage.
use cdk_rsx_store::storage::mutation;
use cdk_rsx_store::{
    BlockId, Codec, Error, FixedCodec, ResourceId, ResourceMeta, Result, StoreRead, StoreWrite,
};

const KIND: u32 = 30;
const SCHEMA: u64 = 0x5254_5245_4500_0001;
const FANOUT: usize = 8;
const MIN_FILL: usize = 4;
const NODE_BYTES: usize = 16 + FANOUT * 48;
const MAX_DEPTH: usize = 64;
const DEFAULT_REMOVE_BUDGET: usize = 65_536;
const _: () = assert!(FANOUT <= u8::MAX as usize && MAX_DEPTH <= u8::MAX as usize);

/// Closed, axis-aligned bounds. Zero-area rectangles (points) are valid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rect {
    min_x: i64,
    min_y: i64,
    max_x: i64,
    max_y: i64,
}

impl Rect {
    pub fn new(min_x: i64, min_y: i64, max_x: i64, max_y: i64) -> Result<Self> {
        if min_x > max_x || min_y > max_y {
            return Err(Error::InvalidInput("reversed rectangle bounds"));
        }
        Ok(Self {
            min_x,
            min_y,
            max_x,
            max_y,
        })
    }
    pub fn point(x: i64, y: i64) -> Self {
        Self {
            min_x: x,
            min_y: y,
            max_x: x,
            max_y: y,
        }
    }
    pub fn bounds(self) -> (i64, i64, i64, i64) {
        (self.min_x, self.min_y, self.max_x, self.max_y)
    }
    pub fn intersects(self, other: Self) -> bool {
        self.min_x <= other.max_x
            && other.min_x <= self.max_x
            && self.min_y <= other.max_y
            && other.min_y <= self.max_y
    }
    pub fn contains(self, other: Self) -> bool {
        self.min_x <= other.min_x
            && self.min_y <= other.min_y
            && self.max_x >= other.max_x
            && self.max_y >= other.max_y
    }
    fn union(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }
    fn area(self) -> u128 {
        let w = (i128::from(self.max_x) - i128::from(self.min_x)) as u128;
        let h = (i128::from(self.max_y) - i128::from(self.min_y)) as u128;
        // Each difference is at most 2^64 - 1, so the product fits u128.
        w * h
    }
    fn enlargement(self, other: Self) -> u128 {
        self.union(other).area() - self.area()
    }
    // Half-perimeter distinguishes collinear bounds when area cannot. The sum
    // is at most 2 * u64::MAX, including the full i64 coordinate domain.
    fn margin(self) -> u128 {
        let width = (i128::from(self.max_x) - i128::from(self.min_x)) as u128;
        let height = (i128::from(self.max_y) - i128::from(self.min_y)) as u128;
        width + height
    }
    fn margin_enlargement(self, other: Self) -> u128 {
        self.union(other).margin() - self.margin()
    }
}

/// One result. Equal `(rect, value)` pairs may occur more than once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpatialEntry {
    pub rect: Rect,
    pub value: u64,
}

/// Durable identity of one R-tree. Persist this handle inside a module record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RTree {
    id: ResourceId,
}

/// A continuation containing a bounded-depth traversal stack, never Rust borrows.
/// Any mutation of this tree invalidates its cursors, including unsuccessful
/// structural changes committed by an independently implemented writer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchCursor {
    tree: ResourceId,
    revision: u64,
    query: Rect,
    stack: Vec<Frame>,
}

#[derive(Clone, Copy, Debug)]
struct Frame {
    node: BlockId,
    next: u8,
    depth: u8,
    // Transient proof: this link came from an admitted node of this revision.
    // Codec decoding never restores it from application-supplied bytes.
    admitted: bool,
}
impl PartialEq for Frame {
    fn eq(&self, other: &Self) -> bool {
        self.node == other.node && self.next == other.next && self.depth == other.depth
    }
}
impl Eq for Frame {}

#[derive(Clone, Debug)]
pub struct SearchPage {
    pub entries: Vec<SpatialEntry>,
    pub next: Option<SearchCursor>,
    /// Actual node loads this call, including reloading a suspended parent.
    pub visited_nodes: usize,
}

#[derive(Clone, Copy, Debug)]
struct Entry {
    rect: Rect,
    a: u64,
    b: u64,
}
impl Entry {
    fn leaf(rect: Rect, value: u64) -> Self {
        Self {
            rect,
            a: value,
            b: 0,
        }
    }
    fn branch(rect: Rect, block: BlockId) -> Self {
        Self {
            rect,
            a: block.offset,
            b: block.incarnation,
        }
    }
    fn block(self) -> BlockId {
        BlockId {
            offset: self.a,
            incarnation: self.b,
        }
    }
}
#[derive(Clone, Debug)]
struct Node {
    leaf: bool,
    // The ninth entry exists only while an insertion is about to split a node.
    // Keeping this bounded working set inline avoids allocation on every load.
    entries: [Entry; FANOUT + 1],
    len: usize,
}

/// An entry belongs in a node at this level: leaves have level zero. Condensing
/// an internal node preserves its children and reinserts their branch entries,
/// rather than walking or flattening the subtrees beneath them.
#[derive(Clone, Copy)]
struct Reinsert {
    entry: Entry,
    level: usize,
}

fn charge_node(remaining: &mut Option<usize>) -> Result<()> {
    if let Some(left) = remaining {
        *left = left.checked_sub(1).ok_or(Error::BudgetExceeded)?;
    }
    Ok(())
}
impl Node {
    fn new(leaf: bool) -> Self {
        Self {
            leaf,
            entries: [Entry::leaf(Rect::point(0, 0), 0); FANOUT + 1],
            len: 0,
        }
    }

    fn entries(&self) -> &[Entry] {
        &self.entries[..self.len]
    }

    fn push(&mut self, entry: Entry) {
        self.entries[self.len] = entry;
        self.len += 1;
    }

    fn swap_remove(&mut self, index: usize) -> Entry {
        assert!(index < self.len);
        let entry = self.entries[index];
        self.len -= 1;
        self.entries[index] = self.entries[self.len];
        entry
    }

    fn remove(&mut self, index: usize) -> Entry {
        assert!(index < self.len);
        let entry = self.entries[index];
        self.entries.copy_within(index + 1..self.len, index);
        self.len -= 1;
        entry
    }

    fn append(&mut self, other: &mut Self) {
        self.entries[self.len..self.len + other.len].copy_from_slice(other.entries());
        self.len += other.len;
        other.len = 0;
    }

    fn bounds(&self) -> Result<Rect> {
        self.entries()
            .iter()
            .map(|e| e.rect)
            .reduce(Rect::union)
            .ok_or(Error::Corrupt("empty R-tree node"))
    }
}

impl RTree {
    pub fn create<W: StoreWrite>(store: &mut W) -> Result<Self> {
        mutation(store, |store| {
            Ok(Self {
                id: store.create_ranked(KIND, SCHEMA, 1)?,
            })
        })
    }
    /// Construct a handle; every operation still checks kind, schema and owner.
    pub fn from_id(id: ResourceId) -> Self {
        Self { id }
    }
    pub fn id(self) -> ResourceId {
        self.id
    }
    pub fn open<R: StoreRead>(store: &R, id: ResourceId) -> Result<Self> {
        let tree = Self::from_id(id);
        tree.meta(store)?;
        Ok(tree)
    }
    pub fn retire<W: StoreWrite>(&self, store: &mut W) -> Result<()> {
        mutation(store, |store| {
            self.meta(store)?;
            store.retire(self.id)
        })
    }
    /// Request bounded disposal after the final retained tree alias is released.
    pub fn dispose<W: StoreWrite>(&self, store: &mut W) -> Result<()> {
        mutation(store, |store| {
            self.meta(store)?;
            store.dispose(self.id)
        })
    }
    pub fn len<R: StoreRead>(&self, store: &R) -> Result<u64> {
        Ok(self.meta(store)?.len)
    }
    pub fn is_empty<R: StoreRead>(&self, store: &R) -> Result<bool> {
        Ok(self.len(store)? == 0)
    }
    fn meta<R: StoreRead>(&self, store: &R) -> Result<ResourceMeta> {
        let meta = store.meta(self.id)?;
        if meta.kind != KIND {
            return Err(Error::WrongKind);
        }
        if meta.schema != SCHEMA {
            return Err(Error::SchemaMismatch);
        }
        if (meta.len == 0) != meta.root.is_none() {
            return Err(Error::Corrupt("R-tree root/length mismatch"));
        }
        if (meta.len == 0 && meta.aux[0] != 0)
            || (meta.len != 0 && !(1..=MAX_DEPTH as u64).contains(&meta.aux[0]))
        {
            return Err(Error::Corrupt("R-tree height out of range"));
        }
        Ok(meta)
    }

    /// Add a rectangle/value pair. Duplicate pairs are retained as distinct entries.
    /// Call inside a store write scope; structural writes participate in rollback.
    pub fn insert<W: StoreWrite>(&self, store: &mut W, rect: Rect, value: u64) -> Result<()> {
        mutation(store, |store| self.insert_impl(store, rect, value))
    }
    fn insert_impl<W: StoreWrite>(&self, store: &mut W, rect: Rect, value: u64) -> Result<()> {
        let mut meta = self.meta(store)?;
        let len = meta.len.checked_add(1).ok_or(Error::Overflow)?;
        self.insert_entry(
            store,
            &mut meta,
            Reinsert {
                entry: Entry::leaf(rect, value),
                level: 0,
            },
            &mut None,
        )?;
        meta.len = len;
        store.set_meta(self.id, meta)
    }

    fn insert_entry<W: StoreWrite>(
        &self,
        store: &mut W,
        meta: &mut ResourceMeta,
        pending: Reinsert,
        remaining: &mut Option<usize>,
    ) -> Result<()> {
        if let Some(root) = meta.root {
            let level = meta.aux[0]
                .checked_sub(1)
                .ok_or(Error::Corrupt("R-tree height underflow"))? as usize;
            let (bounds, split) = self.insert_at(store, root, false, pending, level, remaining)?;
            if let Some((other, other_bounds)) = split {
                if meta.aux[0] >= MAX_DEPTH as u64 {
                    return Err(Error::Capacity);
                }
                let mut node = Node::new(false);
                node.push(Entry::branch(bounds, root));
                node.push(Entry::branch(other_bounds, other));
                meta.root = Some(self.allocate_node(store, &node)?);
                meta.aux[0] = meta.aux[0].checked_add(1).ok_or(Error::Overflow)?;
            }
        } else {
            let mut node = Node::new(pending.level == 0);
            node.push(pending.entry);
            meta.root = Some(self.allocate_node(store, &node)?);
            meta.aux[0] = pending.level as u64 + 1;
        }
        Ok(())
    }

    fn insert_at<W: StoreWrite>(
        &self,
        store: &mut W,
        block: BlockId,
        admitted: bool,
        pending: Reinsert,
        level: usize,
        remaining: &mut Option<usize>,
    ) -> Result<(Rect, Option<(BlockId, Rect)>)> {
        if level >= MAX_DEPTH || pending.level > level {
            return Err(Error::Corrupt("R-tree depth limit"));
        }
        charge_node(remaining)?;
        let mut node = Node::new(false);
        self.load_node(store, block, admitted, &mut node)?;
        if node.leaf != (level == 0) {
            return Err(Error::Corrupt("R-tree node level mismatch"));
        }
        if level == pending.level {
            node.push(pending.entry);
        } else {
            let index = node
                .entries()
                .iter()
                .enumerate()
                .min_by_key(|(i, e)| {
                    (
                        e.rect.enlargement(pending.entry.rect),
                        e.rect.area(),
                        e.rect.margin_enlargement(pending.entry.rect),
                        e.rect.margin(),
                        *i,
                    )
                })
                .map(|(i, _)| i)
                .ok_or(Error::Corrupt("empty R-tree branch"))?;
            let child = node.entries[index].block();
            let (bounds, split) =
                self.insert_at(store, child, true, pending, level - 1, remaining)?;
            node.entries[index].rect = bounds;
            if let Some((other, other_bounds)) = split {
                node.push(Entry::branch(other_bounds, other));
            }
        }
        if node.len <= FANOUT {
            self.save_node(store, block, &node)?;
            Ok((node.bounds()?, None))
        } else {
            let (left, right) = split_node(node);
            let left_bounds = left.bounds()?;
            let right_bounds = right.bounds()?;
            self.save_node(store, block, &left)?;
            let sibling = self.allocate_node(store, &right)?;
            Ok((left_bounds, Some((sibling, right_bounds))))
        }
    }

    /// Resume an intersection query. Both limits must be positive. Traversal work
    /// is bounded by `node_budget * FANOUT`; result limits alone would not bound it.
    /// Results are unordered and boundary-touching rectangles intersect.
    pub fn search_page<R: StoreRead>(
        &self,
        store: &R,
        query: Rect,
        result_limit: usize,
        node_budget: usize,
        cursor: Option<SearchCursor>,
    ) -> Result<SearchPage> {
        if result_limit == 0 || node_budget == 0 {
            return Err(Error::InvalidInput(
                "R-tree search budgets must be positive",
            ));
        }
        let meta = self.meta(store)?;
        let mut state = match cursor {
            Some(cursor) => {
                if cursor.tree != self.id || cursor.revision != meta.revision {
                    return Err(Error::StaleCursor);
                }
                if cursor.query != query {
                    return Err(Error::InvalidInput("cursor query changed"));
                }
                cursor
            }
            None => SearchCursor {
                tree: self.id,
                revision: meta.revision,
                query,
                stack: meta
                    .root
                    .map(|node| {
                        vec![Frame {
                            node,
                            next: 0,
                            depth: 0,
                            admitted: false,
                        }]
                    })
                    .unwrap_or_default(),
            },
        };
        let mut entries = Vec::new();
        let mut visited_nodes = 0;
        let mut node = Node::new(false);
        'walk: while visited_nodes < node_budget && entries.len() < result_limit {
            let Some(mut frame) = state.stack.pop() else {
                break;
            };
            self.load_node(store, frame.node, frame.admitted, &mut node)?;
            frame.admitted = true;
            visited_nodes += 1;
            while usize::from(frame.next) < node.len {
                let entry = node.entries[usize::from(frame.next)];
                frame.next += 1;
                if !entry.rect.intersects(query) {
                    continue;
                }
                if node.leaf {
                    entries.push(SpatialEntry {
                        rect: entry.rect,
                        value: entry.a,
                    });
                    if entries.len() == result_limit {
                        if usize::from(frame.next) < node.len {
                            state.stack.push(frame);
                        }
                        break 'walk;
                    }
                } else {
                    if usize::from(frame.next) < node.len {
                        state.stack.push(frame);
                    }
                    let depth = frame.depth + 1;
                    if usize::from(depth) >= MAX_DEPTH {
                        return Err(Error::Corrupt("R-tree depth limit"));
                    }
                    state.stack.push(Frame {
                        node: entry.block(),
                        next: 0,
                        depth,
                        admitted: true,
                    });
                    continue 'walk;
                }
            }
        }
        let next = if state.stack.is_empty() {
            None
        } else {
            Some(state)
        };
        Ok(SearchPage {
            entries,
            next,
            visited_nodes,
        })
    }

    /// Remove one exact rectangle/value pair, if present. The default work
    /// budget is finite; use `remove_with_budget` to select another bound.
    pub fn remove<W: StoreWrite>(&self, store: &mut W, rect: Rect, value: u64) -> Result<bool> {
        self.remove_with_budget(store, rect, value, DEFAULT_REMOVE_BUDGET)
    }
    /// Remove and condense underfilled nodes. `node_budget` covers every node
    /// load during search, reinsertion and root collapse. An underfilled node's
    /// entries are reinserted at their original level, so healthy subtrees are
    /// neither scanned nor flattened. Apart from the search, condensing keeps at
    /// most `(MIN_FILL - 1) * height` entries and costs `O(height²)` node loads
    /// with this collection's fixed node fanout.
    ///
    /// `BudgetExceeded` aborts the host execution, including all earlier
    /// changes in that execution; retry it with a larger explicit bound.
    pub fn remove_with_budget<W: StoreWrite>(
        &self,
        store: &mut W,
        rect: Rect,
        value: u64,
        node_budget: usize,
    ) -> Result<bool> {
        mutation(store, |store| {
            self.remove_impl(store, rect, value, node_budget)
        })
    }
    fn remove_impl<W: StoreWrite>(
        &self,
        store: &mut W,
        rect: Rect,
        value: u64,
        node_budget: usize,
    ) -> Result<bool> {
        if node_budget == 0 {
            return Err(Error::InvalidInput(
                "R-tree removal budget must be positive",
            ));
        }
        let mut meta = self.meta(store)?;
        let Some(root) = meta.root else {
            return Ok(false);
        };
        let mut remaining = Some(node_budget);
        let mut reinsert = Vec::new();
        let level = meta.aux[0] as usize - 1;
        let mut node = Node::new(false);
        if !self.remove_at(
            store,
            root,
            false,
            SpatialEntry { rect, value },
            &mut remaining,
            level,
            &mut reinsert,
            &mut node,
        )? {
            return Ok(false);
        }
        meta.len = meta
            .len
            .checked_sub(1)
            .ok_or(Error::Corrupt("R-tree length underflow"))?;
        if node.len == 0 {
            store.free(self.id, root)?;
            meta.root = None;
            meta.aux[0] = 0;
        } else {
            self.save_node(store, root, &node)?;
        }
        // Deletion accumulates entries from leaf level upwards. Reverse order
        // restores the highest levels first and preserves the tree's balance.
        for pending in reinsert.into_iter().rev() {
            self.insert_entry(store, &mut meta, pending, &mut remaining)?;
        }
        // Delay root collapse until reinsertion: pending branch entries still
        // require nodes at their original level.
        while meta.aux[0] > 1 {
            let root = meta.root.ok_or(Error::Corrupt("missing R-tree root"))?;
            charge_node(&mut remaining)?;
            self.load_node(store, root, false, &mut node)?;
            if node.leaf || node.len != 1 {
                break;
            }
            meta.root = Some(node.entries[0].block());
            meta.aux[0] -= 1;
            store.free(self.id, root)?;
        }
        store.set_meta(self.id, meta)?;
        Ok(true)
    }

    fn remove_at<W: StoreWrite>(
        &self,
        store: &mut W,
        block: BlockId,
        admitted: bool,
        target: SpatialEntry,
        remaining: &mut Option<usize>,
        level: usize,
        reinsert: &mut Vec<Reinsert>,
        node: &mut Node,
    ) -> Result<bool> {
        if level >= MAX_DEPTH {
            return Err(Error::Corrupt("R-tree depth limit"));
        }
        charge_node(remaining)?;
        self.load_node(store, block, admitted, node)?;
        if node.leaf != (level == 0) {
            return Err(Error::Corrupt("R-tree node level mismatch"));
        }
        if node.leaf {
            let Some(index) = node
                .entries()
                .iter()
                .position(|e| e.rect == target.rect && e.a == target.value)
            else {
                return Ok(false);
            };
            node.swap_remove(index);
        } else {
            let mut removed = false;
            let mut child_node = Node::new(false);
            for index in 0..node.len {
                if !node.entries[index].rect.contains(target.rect) {
                    continue;
                }
                let child = node.entries[index].block();
                if self.remove_at(
                    store,
                    child,
                    true,
                    target,
                    remaining,
                    level - 1,
                    reinsert,
                    &mut child_node,
                )? {
                    if child_node.len >= MIN_FILL {
                        node.entries[index].rect = child_node.bounds()?;
                        self.save_node(store, child, &child_node)?;
                    } else {
                        reinsert.extend(child_node.entries().iter().copied().map(|entry| {
                            Reinsert {
                                entry,
                                level: level - 1,
                            }
                        }));
                        store.free(self.id, child)?;
                        node.swap_remove(index);
                    }
                    removed = true;
                    break;
                }
            }
            if !removed {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn allocate_node<W: StoreWrite>(&self, store: &mut W, node: &Node) -> Result<BlockId> {
        let bytes = Self::encode_node(node)?;
        store.alloc_initialized(self.id, NODE_BYTES as u64, &bytes[..16 + node.len * 48])
    }
    fn save_node<W: StoreWrite>(&self, store: &mut W, block: BlockId, node: &Node) -> Result<()> {
        let bytes = Self::encode_node(node)?;
        // SAFETY: each caller loaded this node through root admission or a
        // live descendant link in the same mutation, or just allocated it.
        // All R-tree nodes own NODE_BYTES initialized bytes. No backing borrow
        // survives the load; publication still advances the resource revision.
        unsafe {
            store.write_private_blocks(
                self.id,
                &[cdk_rsx_store::storage::PrivateWrite {
                    address: block.payload_address()?,
                    offset: 0,
                    data: &bytes[..16 + node.len * 48],
                }],
                None,
            )
        }
    }
    fn encode_node(node: &Node) -> Result<[u8; NODE_BYTES]> {
        if node.len == 0 || node.len > FANOUT {
            return Err(Error::Corrupt("invalid R-tree node occupancy"));
        }
        let mut bytes = [0u8; NODE_BYTES];
        bytes[..4].copy_from_slice(b"RTN1");
        bytes[4] = u8::from(node.leaf);
        bytes[5] = node.len as u8;
        for (i, entry) in node.entries().iter().enumerate() {
            let start = 16 + i * 48;
            encode_rect(entry.rect, &mut bytes[start..start + 32]);
            bytes[start + 32..start + 40].copy_from_slice(&entry.a.to_le_bytes());
            bytes[start + 40..start + 48].copy_from_slice(&entry.b.to_le_bytes());
        }
        Ok(bytes)
    }
    fn load_node<R: StoreRead>(
        &self,
        store: &R,
        block: BlockId,
        admitted: bool,
        node: &mut Node,
    ) -> Result<()> {
        if admitted {
            // SAFETY: the operation admitted the live tree resource. This link
            // came from one of its nodes, or a cursor created by this module
            // whose tree/revision was rechecked before traversal. Codec-decoded
            // frames always take checked admission below. Every node allocation
            // initializes exactly NODE_BYTES; no free/reuse occurs while read.
            return unsafe {
                cdk_rsx_store::storage::read_private_block_with(
                    store,
                    self.id,
                    block.payload_address()?,
                    0,
                    NODE_BYTES,
                    |bytes| Self::decode_node(bytes, node),
                )
            };
        }
        cdk_rsx_store::storage::read_bounded_block_with(
            store,
            self.id,
            block,
            NODE_BYTES as u64,
            NODE_BYTES as u64,
            |bytes| Self::decode_node(bytes, node),
        )
    }
    fn decode_node(bytes: &[u8], node: &mut Node) -> Result<()> {
        if &bytes[..4] != b"RTN1" || bytes[4] > 1 || bytes[5] == 0 || bytes[5] as usize > FANOUT {
            return Err(Error::Corrupt("invalid R-tree node header"));
        }
        let leaf = bytes[4] == 1;
        node.leaf = leaf;
        node.len = 0;
        for i in 0..bytes[5] as usize {
            let start = 16 + i * 48;
            let rect = decode_rect(&bytes[start..start + 32])
                .map_err(|_| Error::Corrupt("invalid R-tree rectangle"))?;
            let a = u64::from_le_bytes(bytes[start + 32..start + 40].try_into().unwrap());
            let b = u64::from_le_bytes(bytes[start + 40..start + 48].try_into().unwrap());
            if leaf && b != 0 {
                return Err(Error::Corrupt("invalid R-tree leaf payload"));
            }
            node.push(Entry { rect, a, b });
        }
        Ok(())
    }
}

impl Codec for Rect {
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    const SCHEMA: u64 = 0x5254_5245_4354_0001;
    const MAX_SIZE: usize = 32;
    const FIXED_SIZE: Option<usize> = Some(32);
    const OBJECT_ALIGN: usize = i64::OBJECT_ALIGN;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let mut bytes = [0; 32];
        encode_rect(*self, &mut bytes);
        out.extend_from_slice(&bytes);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        decode_rect(bytes)
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        if out.len() != 32 {
            return Err(Error::Codec("rectangle length"));
        }
        encode_rect(*self, out);
        Ok(())
    }
}
impl FixedCodec for Rect {
    const SIZE: usize = 32;
}
impl Codec for RTree {
    const REFERENCE_DEPTH: Option<u32> = Some(1);
    const SCHEMA: u64 = cdk_rsx_store::codec::combine_schema(SCHEMA, ResourceId::SCHEMA);
    const MAX_SIZE: usize = ResourceId::ENCODED_SIZE;
    const FIXED_SIZE: Option<usize> = Some(ResourceId::ENCODED_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    const CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::ContractHash::codec(
        "r-tree-handle",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .u64(SCHEMA)
    .child(ResourceId::CONTRACT)
    .child(Rect::CONTRACT)
    .finish();
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId =
        cdk_rsx_store::codec::object::hash("r-tree-handle", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
            .child(Self::CONTRACT)
            .child(ResourceId::OBJECT_CONTRACT)
            .finish();
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.id.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self::from_id(ResourceId::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.id.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.id.encode_object(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Ok(Self::from_id(ResourceId::decode_object(bytes)?))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        visitor(self.id);
    }
}
impl FixedCodec for RTree {
    const SIZE: usize = ResourceId::ENCODED_SIZE;
}
impl Codec for SearchCursor {
    const REFERENCE_DEPTH: Option<u32> = Some(1);
    const SCHEMA: u64 =
        cdk_rsx_store::codec::combine_schema(0x5254_4355_5253_0001, ResourceId::SCHEMA);
    const MAX_SIZE: usize = ResourceId::ENCODED_SIZE + 8 + 32 + 1 + MAX_DEPTH * 18;
    const CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::ContractHash::codec(
        "r-tree-search-cursor",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .child(RTree::CONTRACT)
    .child(Rect::CONTRACT)
    .finish();
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        if self.stack.len() > MAX_DEPTH {
            return Err(Error::Codec("R-tree cursor too deep"));
        }
        self.tree.encode(out)?;
        self.revision.encode(out)?;
        self.query.encode(out)?;
        out.push(self.stack.len() as u8);
        for frame in &self.stack {
            frame.node.offset.encode(out)?;
            frame.node.incarnation.encode(out)?;
            out.push(frame.next);
            out.push(frame.depth);
        }
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        const ID_END: usize = ResourceId::ENCODED_SIZE;
        const REVISION_END: usize = ID_END + 8;
        const QUERY_END: usize = REVISION_END + 32;
        const HEADER_END: usize = QUERY_END + 1;
        if bytes.len() < HEADER_END {
            return Err(Error::Codec("R-tree cursor too short"));
        }
        let count = usize::from(bytes[QUERY_END]);
        if count > MAX_DEPTH || bytes.len() != HEADER_END + count * 18 {
            return Err(Error::Codec("R-tree cursor size mismatch"));
        }
        let mut stack = Vec::with_capacity(count);
        for bytes in bytes[HEADER_END..].as_chunks::<18>().0 {
            let next = bytes[16];
            let depth = bytes[17];
            if usize::from(depth) >= MAX_DEPTH {
                return Err(Error::Codec("R-tree cursor depth out of range"));
            }
            if usize::from(next) >= FANOUT {
                return Err(Error::Codec("R-tree cursor position out of range"));
            }
            stack.push(Frame {
                node: BlockId {
                    offset: u64::decode(&bytes[..8])?,
                    incarnation: u64::decode(&bytes[8..16])?,
                },
                next,
                depth,
                admitted: false,
            });
        }
        Ok(Self {
            tree: ResourceId::decode(&bytes[..ID_END])?,
            revision: u64::decode(&bytes[ID_END..REVISION_END])?,
            query: Rect::decode(&bytes[REVISION_END..QUERY_END])?,
            stack,
        })
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        visitor(self.tree);
    }
}

fn encode_rect(rect: Rect, out: &mut [u8]) {
    for (chunk, coordinate) in out
        .as_chunks_mut::<8>()
        .0
        .iter_mut()
        .zip([rect.min_x, rect.min_y, rect.max_x, rect.max_y])
    {
        chunk.copy_from_slice(&coordinate.to_le_bytes());
    }
}
fn decode_rect(bytes: &[u8]) -> Result<Rect> {
    if bytes.len() != 32 {
        return Err(Error::Codec("rectangle requires 32 bytes"));
    }
    let mut coordinates = [0i64; 4];
    for (coordinate, chunk) in coordinates.iter_mut().zip(bytes.as_chunks::<8>().0) {
        *coordinate = i64::from_le_bytes(*chunk);
    }
    Rect::new(
        coordinates[0],
        coordinates[1],
        coordinates[2],
        coordinates[3],
    )
}

/// Exact signed 129-bit difference, needed because two i64-coordinate areas can
/// sum to more than u128::MAX. It is only a split heuristic, never stored on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Waste {
    negative: bool,
    high: bool,
    low: u128,
}
impl Ord for Waste {
    fn cmp(&self, rhs: &Self) -> core::cmp::Ordering {
        use core::cmp::Ordering;
        match (self.negative, rhs.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => (self.high, self.low).cmp(&(rhs.high, rhs.low)),
            (true, true) => (rhs.high, rhs.low).cmp(&(self.high, self.low)),
        }
    }
}
impl PartialOrd for Waste {
    fn partial_cmp(&self, rhs: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(rhs))
    }
}
fn waste(a: Rect, b: Rect) -> Waste {
    let union = a.union(b).area();
    let (sum, carry) = a.area().overflowing_add(b.area());
    if carry || sum > union {
        let (low, borrow) = sum.overflowing_sub(union);
        Waste {
            negative: true,
            high: carry && !borrow,
            low,
        }
    } else {
        Waste {
            negative: false,
            high: false,
            low: union - sum,
        }
    }
}

fn margin_waste(a: Rect, b: Rect) -> i128 {
    a.union(b).margin() as i128 - a.margin() as i128 - b.margin() as i128
}

/// Quadratic area policy, with exact margin ties for points/lines and then
/// deterministic index/occupancy ties. Margin never overrides an area decision.
fn split_node(mut node: Node) -> (Node, Node) {
    debug_assert_eq!(node.len, FANOUT + 1);
    let mut seeds = (0, 1);
    let mut greatest_waste = (
        waste(node.entries[0].rect, node.entries[1].rect),
        margin_waste(node.entries[0].rect, node.entries[1].rect),
    );
    for i in 0..node.len {
        for j in i + 1..node.len {
            let candidate = (
                waste(node.entries[i].rect, node.entries[j].rect),
                margin_waste(node.entries[i].rect, node.entries[j].rect),
            );
            if candidate > greatest_waste {
                seeds = (i, j);
                greatest_waste = candidate;
            }
        }
    }
    let second = node.remove(seeds.1);
    let first = node.remove(seeds.0);
    let mut left = Node::new(node.leaf);
    left.push(first);
    let mut right = Node::new(node.leaf);
    right.push(second);
    let mut left_bounds = first.rect;
    let mut right_bounds = second.rect;
    while node.len != 0 {
        if left.len + node.len == MIN_FILL {
            left.append(&mut node);
            break;
        }
        if right.len + node.len == MIN_FILL {
            right.append(&mut node);
            break;
        }
        let index = node
            .entries()
            .iter()
            .enumerate()
            .max_by_key(|(i, entry)| {
                let a = left_bounds.enlargement(entry.rect);
                let b = right_bounds.enlargement(entry.rect);
                (
                    a.abs_diff(b),
                    left_bounds
                        .margin_enlargement(entry.rect)
                        .abs_diff(right_bounds.margin_enlargement(entry.rect)),
                    core::cmp::Reverse(*i),
                )
            })
            .map(|(i, _)| i)
            .unwrap();
        let entry = node.swap_remove(index);
        let left_key = (
            left_bounds.enlargement(entry.rect),
            left_bounds.area(),
            left_bounds.margin_enlargement(entry.rect),
            left_bounds.margin(),
            left.len,
        );
        let right_key = (
            right_bounds.enlargement(entry.rect),
            right_bounds.area(),
            right_bounds.margin_enlargement(entry.rect),
            right_bounds.margin(),
            right.len,
        );
        if left_key <= right_key {
            left_bounds = left_bounds.union(entry.rect);
            left.push(entry);
        } else {
            right_bounds = right_bounds.union(entry.rect);
            right.push(entry);
        }
    }
    (left, right)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_range_margin_and_signed_waste_are_exact() {
        let all = Rect::new(i64::MIN, i64::MIN, i64::MAX, i64::MAX).unwrap();
        assert_eq!(all.margin(), 2 * u128::from(u64::MAX));
        assert_eq!(margin_waste(all, all), -(all.margin() as i128));
        let left = Rect::point(i64::MIN, 0);
        let right = Rect::point(i64::MAX, 0);
        assert_eq!(left.margin_enlargement(right), u128::from(u64::MAX));
        assert_eq!(margin_waste(left, right), i128::from(u64::MAX));
    }
    #[test]
    fn exact_area_handles_extreme_coordinates() {
        let all = Rect::new(i64::MIN, i64::MIN, i64::MAX, i64::MAX).unwrap();
        assert_eq!(all.area(), u128::from(u64::MAX) * u128::from(u64::MAX));
        assert_eq!(
            waste(all, all),
            Waste {
                negative: true,
                high: false,
                low: all.area()
            }
        );
        assert!(
            waste(
                Rect::point(i64::MIN, i64::MIN),
                Rect::point(i64::MAX, i64::MAX)
            ) > waste(all, all)
        );
    }
}
