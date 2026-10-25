//! Independent adaptive B+ trees allocated from the store's shared pool.
//!
//! Searchable keys live in index nodes; values and reference ledgers live in
//! separate bounded leaf slabs. Key-only operations never read value payloads.
use cdk_rsx_store::codec::{Codec, EncodedBytes, FixedCodec, combine_schema};
use cdk_rsx_store::storage::{
    AllocationGroup, AllocationRole, BlockId, PrivateWrite, ResourceId, ResourceMeta, StoreRead,
    StoreWrite, allocation_capacity, mutation,
};
use cdk_rsx_store::{Error, Result};
use core::{marker::PhantomData, ops::Bound};
use std::collections::VecDeque;

mod branch;
use branch::Branch;
mod bulk;
mod navigation;
mod packed_leaf;
use packed_leaf::InsertionNode;
mod slots;
#[cfg(test)]
mod tests;
pub use bulk::{BulkProgress, RetainProgress};
pub use navigation::MapReverseCursor;

const KIND: u32 = 1;
const MAP_SCHEMA: u64 = 0x4d41_505f_5350_0005;
const MAGIC: u32 = 0x534d_5042;
const HEADER: usize = 48;
const MAX_KEY_BYTES: usize = 512;
const MAX_VALUE_BYTES: usize = 4096;
const TARGET_NODE_BYTES: usize = 4096;
const COMPACT_ENTRIES: usize = 8;
const MAX_HEIGHT: usize = 64;
// Cursor prefetch is byte bounded even when a leaf holds large values.
const CURSOR_WINDOW_BYTES: usize = 4096;
const _: () = assert!(MAX_VALUE_BYTES <= CURSOR_WINDOW_BYTES);
const _: () = assert!(cdk_rsx_store::storage::ALLOCATION_ALIGNMENT.is_multiple_of(4));
const _: () = assert!(cdk_rsx_store::storage::MAX_ALLOCATION <= u32::MAX as u64);

/// Internal links retain the allocation identity for freeing, and use its
/// aligned low bits to describe the exact initialized index extent. Only the
/// root from an admitted ResourceMeta has no shape and needs block admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct NodeId(BlockId);
impl NodeId {
    fn root(block: BlockId) -> Self {
        Self(block)
    }
    fn allocation(self) -> BlockId {
        BlockId {
            offset: self.0.offset & !3,
            ..self.0
        }
    }
    fn capacity(self, layout: Layout) -> Option<usize> {
        match self.0.offset & 3 {
            1 => Some(layout.compact_bytes),
            2 => Some(layout.leaf_bytes),
            3 => Some(layout.branch_bytes),
            _ => None,
        }
    }
    fn with_shape(self, sibling: Self) -> Self {
        debug_assert_ne!(sibling.0.offset & 3, 0);
        Self(BlockId {
            offset: self.allocation().offset | (sibling.0.offset & 3),
            ..self.0
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Slab {
    block: BlockId,
    capacity: u32,
}

/// A copyable durable identity, not a private allocator or an in-memory map.
///
/// The key/value codec profile is checked during compilation. Large payloads
/// belong behind a Cell or Blob handle so index operations stay bounded.
///
/// ```compile_fail
/// use cdk_rsx_store::{Codec, codec::BoundedString};
/// use cdk_rsx_collections::Map;
/// const _: () = <Map<BoundedString<513>, u64> as Codec>::VALIDATE;
/// ```
/// ```compile_fail
/// use cdk_rsx_store::{Codec, codec::BoundedString};
/// use cdk_rsx_collections::Map;
/// const _: () = <Map<u64, BoundedString<4097>> as Codec>::VALIDATE;
/// ```
pub struct Map<K, V> {
    id: ResourceId,
    marker: PhantomData<fn() -> (K, V)>,
}
impl<K, V> Copy for Map<K, V> {}
impl<K, V> Clone for Map<K, V> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K, V> core::fmt::Debug for Map<K, V> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Map").field(&self.id).finish()
    }
}
impl<K, V> Map<K, V> {
    pub const fn from_id(id: ResourceId) -> Self {
        Self {
            id,
            marker: PhantomData,
        }
    }
    pub const fn id(&self) -> ResourceId {
        self.id
    }
}
impl<K: Codec + Ord, V: Codec> Codec for Map<K, V> {
    const CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::ContractHash::codec(
        "map",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .u64(MAP_SCHEMA)
    .child(ResourceId::CONTRACT)
    .child(K::CONTRACT)
    .u64(Profile::<K, V>::VALUE_PROFILE)
    .child(Profile::<K, V>::VALUE_CONTRACT)
    .finish();
    const SCHEMA: u64 = combine_schema(
        combine_schema(MAP_SCHEMA, ResourceId::SCHEMA),
        combine_schema(K::SCHEMA, Profile::<K, V>::VALUE_SCHEMA),
    );
    const MAX_SIZE: usize = ResourceId::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(ResourceId::ENCODED_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    // Keys keep their canonical wire/Ord contract; values select a fixed object
    // ABI when reference-free, otherwise the canonical wire representation.
    // The handle contract includes the actual selected private payload format.
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId =
        cdk_rsx_store::codec::object::hash("map-handle", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
            .child(Self::CONTRACT)
            .child(ResourceId::OBJECT_CONTRACT)
            .finish();
    const REFERENCE_DEPTH: Option<u32> = cdk_rsx_store::codec::reference_depth_next(
        cdk_rsx_store::codec::reference_depth_max(K::REFERENCE_DEPTH, V::REFERENCE_DEPTH),
    );
    const VALIDATE: () = {
        let _ = Profile::<K, V>::LAYOUT;
    };
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        self.id.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        Ok(Self::from_id(ResourceId::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        let () = Self::VALIDATE;
        self.id.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.encode_fixed(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        visitor(self.id);
    }
}

#[derive(Clone, Copy)]
struct Layout {
    leaf_cap: usize,
    branch_cap: usize,
    compact_cap: usize,
    leaf_bytes: usize,
    branch_bytes: usize,
    compact_bytes: usize,
    refs: usize,
    index_group: Option<AllocationGroup>,
    payload_group: Option<AllocationGroup>,
}
impl Layout {
    fn of<K: Codec, V: Codec>() -> Self {
        Profile::<K, V>::LAYOUT
    }
}

/// Static geometry is computed once by const evaluation for each codec pair.
/// Runtime layout fields contain only persisted placement-group identities.
struct Profile<K, V>(PhantomData<fn() -> (K, V)>);
impl<K: Codec, V: Codec> Profile<K, V> {
    const VALUE_OBJECT: bool = matches!(
        (V::REFERENCE_DEPTH, V::OBJECT_SIZE),
        (Some(0), Some(size)) if size <= MAX_VALUE_BYTES
    );
    const VALUE_FIXED: Option<usize> = if Self::VALUE_OBJECT {
        V::OBJECT_SIZE
    } else {
        V::FIXED_SIZE
    };
    const VALUE_MAX: usize = match (Self::VALUE_OBJECT, V::OBJECT_SIZE) {
        (true, Some(size)) => size,
        _ => V::MAX_SIZE,
    };
    const VALUE_SCHEMA: u64 = if Self::VALUE_OBJECT {
        cdk_rsx_store::codec::object::schema::<V>()
    } else {
        V::SCHEMA
    };
    const VALUE_CONTRACT: cdk_rsx_store::codec::ContractId = if Self::VALUE_OBJECT {
        V::OBJECT_CONTRACT
    } else {
        V::CONTRACT
    };
    const VALUE_PROFILE: u64 = if Self::VALUE_OBJECT {
        1 | ((Self::VALUE_MAX as u64) << 8)
    } else {
        0
    };
    fn encode_value(value: &V) -> Result<Vec<u8>> {
        if Self::VALUE_OBJECT {
            let mut out = vec![0; Self::VALUE_MAX];
            Self::encode_slot_value(value, &mut out)?;
            Ok(out)
        } else {
            let mut out = Vec::new();
            value.encode(&mut out)?;
            Ok(out)
        }
    }
    fn encode_slot_value(value: &V, out: &mut [u8]) -> Result<()> {
        if Self::VALUE_OBJECT {
            value.encode_object(out)
        } else {
            value.encode_fixed(out)
        }
    }
    fn decode_value(bytes: &[u8]) -> Result<V> {
        if Self::VALUE_OBJECT {
            V::decode_object(bytes)
        } else {
            V::decode(bytes)
        }
    }
    // A fixed reference-free value occupies one reusable slab slot. The index
    // keeps key order; payload slots need not move when that order changes.
    const SLOT_SIZE: Option<usize> =
        match (K::REFERENCE_DEPTH, V::REFERENCE_DEPTH, Self::VALUE_FIXED) {
            (Some(0), Some(0), Some(size)) if size != 0 => Some(size),
            _ => None,
        };
    // Small fixed values reserve enough slots for a whole leaf. Compact roots
    // keep their smaller reserve; large payloads continue to grow on demand.
    const SLAB_RESERVE: Option<(usize, usize)> = match Self::SLOT_SIZE {
        Some(width)
            if Self::LAYOUT.leaf_cap * width
                <= cdk_rsx_store::storage::MAX_PRIVATE_SLOT as usize =>
        {
            Some((
                Self::LAYOUT.compact_cap * width,
                Self::LAYOUT.leaf_cap * width,
            ))
        }
        _ => None,
    };
    const LAYOUT: Layout = {
        let () = K::VALIDATE;
        let () = V::VALIDATE;
        if Self::VALUE_OBJECT {
            cdk_rsx_store::codec::object::validate::<V>();
        }
        if let Some(size) = K::FIXED_SIZE {
            assert!(size <= K::MAX_SIZE, "Map fixed key width exceeds its bound");
        }
        if let Some(size) = V::FIXED_SIZE {
            assert!(
                size <= V::MAX_SIZE,
                "Map fixed value width exceeds its bound"
            );
        }
        assert!(
            K::MAX_SIZE <= MAX_KEY_BYTES,
            "Map key codec exceeds 512 bytes; use a bounded key representation"
        );
        assert!(
            Self::VALUE_MAX <= MAX_VALUE_BYTES,
            "Map value codec exceeds 4096 bytes; store a Cell or Blob handle"
        );
        // The payload ledger duplicates encoded identities for decoder-free release.
        let refs = (K::MAX_SIZE + Self::VALUE_MAX) / ResourceId::MAX_SIZE;
        let entry = 12 + K::MAX_SIZE;
        let leaf_cap = Self::fanout((TARGET_NODE_BYTES - HEADER) / entry, 32);
        // Fixed separators are binary-searched, so wider branches can remove
        // whole tree levels. Variable separators retain a bounded linear scan.
        let (branch_width, branch_limit) = match K::FIXED_SIZE {
            Some(width) => (width, 128),
            None => (K::MAX_SIZE, 32),
        };
        // Map nodes use ordinary allocations; their private links carry exact
        // compiled extents instead of repeating allocator admission on descent.
        let branch_budget = if TARGET_NODE_BYTES < cdk_rsx_store::storage::MAX_PRIVATE_SLOT as usize
        {
            TARGET_NODE_BYTES
        } else {
            cdk_rsx_store::storage::MAX_PRIVATE_SLOT as usize
        };
        let branch_entry = 18 + branch_width;
        let branch_cap = Self::fanout((branch_budget - HEADER - 16) / branch_entry, branch_limit);
        let branch_bytes = HEADER + 16 + branch_cap * branch_entry;
        assert!(
            branch_bytes <= branch_budget,
            "Map branch exceeds its byte budget"
        );
        let compact_cap = if COMPACT_ENTRIES < leaf_cap {
            COMPACT_ENTRIES
        } else {
            leaf_cap
        };
        Layout {
            leaf_cap,
            branch_cap,
            compact_cap,
            leaf_bytes: HEADER + leaf_cap * entry,
            branch_bytes,
            compact_bytes: HEADER + compact_cap * entry,
            refs,
            index_group: None,
            payload_group: None,
        }
    };

    const fn fanout(capacity: usize, limit: usize) -> usize {
        if capacity < 4 {
            4
        } else if capacity > limit {
            limit
        } else {
            capacity
        }
    }
}
struct Key<K> {
    value: K,
    bytes: EncodedBytes,
}
struct Entry<K> {
    key: Key<K>,
    payload: Payload,
}
enum Payload {
    New {
        value: Vec<u8>,
        refs: Vec<ResourceId>,
    },
    Stored {
        block: Option<BlockId>,
        offset: u32,
        len: u32,
        refs: u16,
    },
}
impl Payload {
    fn is_empty(&self) -> bool {
        match self {
            Self::New { value, refs } => value.is_empty() && refs.is_empty(),
            Self::Stored { len, refs, .. } => *len == 0 && *refs == 0,
        }
    }
}
enum Node<K> {
    Leaf {
        entries: Vec<Entry<K>>,
        next: Option<NodeId>,
    },
    Branch(Branch),
}
enum RoutedNode<K> {
    Leaf {
        entries: Vec<Entry<K>>,
        next: Option<NodeId>,
        slab: Option<Slab>,
    },
    Branch {
        index: usize,
        child: NodeId,
        count: usize,
    },
}
impl<K> Node<K> {
    fn count(&self) -> usize {
        match self {
            Self::Leaf { entries, .. } => entries.len(),
            Self::Branch(branch) => branch.count(),
        }
    }
}
struct Split {
    separator: EncodedBytes,
    right: NodeId,
}
struct Removed {
    count: usize,
    minimum: Option<EncodedBytes>,
    underflow: bool,
    root_child: Option<NodeId>,
}
struct LeafLocation<K> {
    meta: ResourceMeta,
    layout: Layout,
    block: NodeId,
    entries: Vec<Entry<K>>,
    next: Option<NodeId>,
    slab: Option<Slab>,
    position: core::result::Result<usize, usize>,
}

// Selectors are statically dispatched. Endpoint pops reuse deletion's descent,
// reference handling and rebalancing without a preliminary key lookup.
trait DeletePosition<K> {
    fn leaf(&self, entries: &[Entry<K>]) -> Option<usize>;
    fn branch(&self) -> BranchPosition<'_, K>;
    fn count(&self, _entries: usize, _minimum: usize) -> usize {
        1
    }
    fn borrow_right_leaf(
        &self,
        target: &mut Vec<Entry<K>>,
        source: &mut Vec<Entry<K>>,
        _minimum: usize,
        _removed: usize,
    ) {
        target.push(source.remove(0));
    }
}
enum BranchPosition<'a, K> {
    Key(&'a K),
    First,
    Last,
}
impl<K: Ord> DeletePosition<K> for K {
    fn leaf(&self, entries: &[Entry<K>]) -> Option<usize> {
        entries
            .binary_search_by(|entry| entry.key.value.cmp(self))
            .ok()
    }
    fn branch(&self) -> BranchPosition<'_, K> {
        BranchPosition::Key(self)
    }
}
struct First;
struct FirstBatch(usize);
struct Last;
impl<K> DeletePosition<K> for First {
    fn leaf(&self, entries: &[Entry<K>]) -> Option<usize> {
        (!entries.is_empty()).then_some(0)
    }
    fn branch(&self) -> BranchPosition<'_, K> {
        BranchPosition::First
    }
}
impl<K> DeletePosition<K> for FirstBatch {
    fn leaf(&self, entries: &[Entry<K>]) -> Option<usize> {
        (!entries.is_empty()).then_some(0)
    }
    fn branch(&self) -> BranchPosition<'_, K> {
        BranchPosition::First
    }
    fn count(&self, entries: usize, minimum: usize) -> usize {
        // A nonroot leaf is at most one entry below its occupancy minimum,
        // exactly the deficit ordinary single-entry rebalancing repairs.
        // A root leaf has no minimum and may lose its entire prefix.
        self.0.min(entries - minimum.saturating_sub(1))
    }
    fn borrow_right_leaf(
        &self,
        target: &mut Vec<Entry<K>>,
        source: &mut Vec<Entry<K>>,
        minimum: usize,
        removed: usize,
    ) {
        // Repair the one-entry deficit and supply the next bounded deletion.
        // An exhausted budget keeps the ordinary single-entry repair. Moving
        // the useful surplus together avoids repeatedly rewriting both leaves.
        let count = (source.len() - minimum).min(self.0 - removed + 1);
        target.extend(source.drain(..count));
    }
}
impl<K> DeletePosition<K> for Last {
    fn leaf(&self, entries: &[Entry<K>]) -> Option<usize> {
        entries.len().checked_sub(1)
    }
    fn branch(&self) -> BranchPosition<'_, K> {
        BranchPosition::Last
    }
}
/// One borrowed index step, with no stored slice retained across traversal.
enum Lookup {
    Found(Option<Payload>),
    Child(NodeId),
}

impl<K: Codec + Ord, V: Codec> Map<K, V> {
    pub fn new<S: StoreWrite + ?Sized>(store: &mut S) -> Result<Self> {
        mutation(store, |store| {
            let () = Self::VALIDATE;
            let resource = match Self::REFERENCE_DEPTH {
                Some(depth) => store.create_ranked(KIND, Self::SCHEMA, depth)?,
                None => store.create(KIND, Self::SCHEMA)?,
            };
            Ok(Self::from_id(resource))
        })
    }
    fn meta<S: StoreRead + ?Sized>(&self, store: &S) -> Result<ResourceMeta> {
        let () = Self::VALIDATE;
        let meta = store.meta(self.id)?;
        if meta.kind != KIND {
            return Err(Error::WrongKind);
        }
        if meta.schema != Self::SCHEMA {
            return Err(Error::SchemaMismatch);
        }
        if (meta.len == 0) != meta.root.is_none() {
            return Err(Error::Corrupt("map descriptor"));
        }
        Ok(meta)
    }
    pub fn len<S: StoreRead + ?Sized>(&self, store: &S) -> Result<u64> {
        Ok(self.meta(store)?.len)
    }
    pub fn is_empty<S: StoreRead + ?Sized>(&self, store: &S) -> Result<bool> {
        Ok(self.len(store)? == 0)
    }
    /// Request bounded disposal of this map and its referenced descendants.
    /// Shared objects remain usable while pinned; their final release honors
    /// the disposal request. Drive `reclaim_step` to perform the actual cleanup.
    pub fn dispose<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<()> {
        mutation(store, |store| {
            self.meta(store)?;
            store.dispose(self.id)
        })
    }
    pub fn contains_key<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<bool> {
        Ok(self.lookup(store, key)?.is_some())
    }
    pub fn get<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<Option<V>> {
        self.lookup(store, key)?
            .map(|payload| self.read_value(store, &payload))
            .transpose()
    }
    // The entire traversal contains keys and payload addresses only. The selected
    // value is requested separately after search; misses never touch the slab.
    fn lookup<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<Option<Payload>> {
        let Some(mut block) = self.meta(store)?.root.map(NodeId::root) else {
            return Ok(None);
        };
        let layout = Layout::of::<K, V>();
        for _ in 0..MAX_HEIGHT {
            let next = self.with_node_bytes(store, block, |bytes| match bytes[4] {
                0 => Ok(Lookup::Found(
                    Self::lookup_leaf(bytes, key, layout)?.map(|(_, payload)| payload),
                )),
                1 => Ok(Lookup::Child(
                    Self::route_branch(bytes, BranchPosition::Key(key), layout)?.1,
                )),
                _ => Err(Error::Corrupt("map node kind")),
            })?;
            match next {
                Lookup::Found(payload) => return Ok(payload),
                Lookup::Child(child) => block = child,
            }
        }
        Err(Error::Corrupt("map height"))
    }
    /// Insert or replace without decoding or returning the previous value.
    pub fn put<S: StoreWrite + ?Sized>(&self, store: &mut S, key: K, value: V) -> Result<()> {
        mutation(store, |store| {
            self.put_inner(store, key, value, &mut |_, _| Ok(()))
                .map(|_| ())
        })
    }
    /// Insert or overwrite, returning whether the key was absent. The old value
    /// is neither decoded nor returned; use `swap` when it is needed.
    pub fn insert<S: StoreWrite + ?Sized>(&self, store: &mut S, key: K, value: V) -> Result<bool> {
        mutation(store, |store| {
            self.put_inner(store, key, value, &mut |_, _| Ok(()))
        })
    }
    fn put_inner<S: StoreWrite + ?Sized, F>(
        &self,
        store: &mut S,
        key: K,
        value: V,
        observe: &mut F,
    ) -> Result<bool>
    where
        F: FnMut(&S, &Payload) -> Result<()>,
    {
        let mut meta = self.meta(store)?;
        let mut layout = self.layout(&meta)?;
        let entry = Self::entry(key, value, layout)?;
        let inserted;
        if layout.index_group.is_some() && !entry.payload.is_empty() {
            self.ensure_payload_group(store, &mut meta, &mut layout)?;
        }
        if meta.root.is_none() {
            for r in &self.read_refs(store, &entry.payload)? {
                store.retain(self.id, *r)?;
            }
            let node = Node::Leaf {
                entries: vec![entry],
                next: None,
            };
            meta.root = Some(
                self.allocate(store, &node, layout.compact_bytes, layout)?
                    .allocation(),
            );
            meta.len = 1;
            inserted = true;
        } else {
            let mut root = NodeId::root(meta.root.unwrap());
            // Small roots reserve up to eight entries. Only a completely cleared
            // map starts compact again; nonempty trees never shrink this reserve.
            if meta.len <= layout.compact_cap as u64
                && (layout.index_group.is_none() || layout.compact_bytes < layout.leaf_bytes)
                && store.block_len(self.id, root.allocation())? == layout.compact_bytes as u64
            {
                let node = self.load(store, root, layout)?;
                if node.count() == layout.compact_cap {
                    let present = match &node {
                        Node::Leaf { entries, .. } => entries
                            .binary_search_by(|e| e.key.value.cmp(&entry.key.value))
                            .is_ok(),
                        _ => return Err(Error::Corrupt("compact map is not a leaf")),
                    };
                    if !present {
                        // Compact maps share the ordinary pool. Promotion copies
                        // their bounded index and slab into dedicated groups,
                        // then frees the shared blocks in this same command.
                        if layout.index_group.is_none() {
                            let group = store.new_group(self.id, AllocationRole::Index)?;
                            meta.aux[..2].copy_from_slice(&group.to_words());
                            layout.index_group = Some(group);
                        }
                        let has_payload = !entry.payload.is_empty()
                            || match &node {
                                Node::Leaf { entries, .. } => {
                                    entries.iter().any(|entry| !entry.payload.is_empty())
                                }
                                Node::Branch(..) => false,
                            };
                        if has_payload {
                            self.ensure_payload_group(store, &mut meta, &mut layout)?;
                        }
                        let new_root = self.allocate(store, &node, layout.leaf_bytes, layout)?;
                        self.free_node(store, root)?;
                        root = new_root;
                        meta.root = Some(root.allocation());
                    }
                }
            }
            let (was_inserted, split) =
                self.insert_entry(store, root, entry, layout, 0, observe)?;
            inserted = was_inserted;
            if let Some(split) = split {
                let mut branch = Branch::new(K::FIXED_SIZE, root.with_shape(split.right));
                branch.insert(0, split.separator, split.right);
                let node = Node::Branch(branch);
                meta.root = Some(
                    self.allocate(store, &node, layout.branch_bytes, layout)?
                        .allocation(),
                );
            }
            if inserted {
                meta.len = meta.len.checked_add(1).ok_or(Error::Overflow)?;
            }
        }
        store.set_meta(self.id, meta)?;
        Ok(inserted)
    }
    fn ensure_payload_group<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        meta: &mut ResourceMeta,
        layout: &mut Layout,
    ) -> Result<()> {
        if layout.payload_group.is_none() {
            let group = store.new_group(self.id, AllocationRole::Payload)?;
            meta.aux[2..].copy_from_slice(&group.to_words());
            layout.payload_group = Some(group);
        }
        Ok(())
    }
    fn layout(&self, meta: &ResourceMeta) -> Result<Layout> {
        let mut layout = Layout::of::<K, V>();
        if meta.aux[..2] != [0, 0] {
            layout.index_group = Some(AllocationGroup::from_words(
                self.id,
                [meta.aux[0], meta.aux[1]],
            )?);
        }
        if meta.aux[2..] != [0, 0] {
            layout.payload_group = Some(AllocationGroup::from_words(
                self.id,
                [meta.aux[2], meta.aux[3]],
            )?);
        }
        Ok(layout)
    }
    /// Insert or overwrite and return the old value in the same tree traversal.
    pub fn swap<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: K,
        value: V,
    ) -> Result<Option<V>> {
        mutation(store, |store| {
            let mut old = None;
            self.put_inner(store, key, value, &mut |store, payload| {
                old = Some(self.read_value(store, payload)?);
                Ok(())
            })?;
            Ok(old)
        })
    }
    /// Replace an existing entry and return its old value. A missing key is not
    /// inserted. Ordering-equivalent keys use the supplied key, as with `put`.
    pub fn replace<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: K,
        value: V,
    ) -> Result<Option<V>> {
        if Self::PACKED_LEAF.is_some() {
            let Some(slot) = self.locate_packed_slot(store, &key)? else {
                return Ok(None);
            };
            let old = self.read_value(store, &slot.payload)?;
            self.rewrite_packed_slot(store, slot, Some(key), value)?;
            return Ok(Some(old));
        }
        let Some(leaf) = self.locate_leaf(store, &key)? else {
            return Ok(None);
        };
        let Ok(index) = leaf.position else {
            return Ok(None);
        };
        let old = self.read_value(store, &leaf.entries[index].payload)?;
        self.rewrite_leaf(store, leaf, index, Some(key), value)?;
        Ok(Some(old))
    }
    /// Edit an existing detached value and save it only if the callback succeeds.
    /// A missing key does not call the callback. The stored key is preserved.
    /// The callback must be pure: bound operations cannot reenter this exclusive
    /// access scope. Rejection performs no writes; writeback failure traps.
    pub fn edit<S: StoreWrite + ?Sized, R>(
        &self,
        store: &mut S,
        key: &K,
        edit: impl FnOnce(&mut V) -> Result<R>,
    ) -> Result<Option<R>> {
        if Self::PACKED_LEAF.is_some() {
            let Some(slot) = self.locate_packed_slot(store, key)? else {
                return Ok(None);
            };
            let mut value = self.read_value(store, &slot.payload)?;
            let result = edit(&mut value)?;
            self.rewrite_packed_slot(store, slot, None, value)?;
            return Ok(Some(result));
        }
        let Some(leaf) = self.locate_leaf(store, key)? else {
            return Ok(None);
        };
        let Ok(index) = leaf.position else {
            return Ok(None);
        };
        let mut value = self.read_value(store, &leaf.entries[index].payload)?;
        let result = edit(&mut value)?;
        self.rewrite_leaf(store, leaf, index, None, value)?;
        Ok(Some(result))
    }
    /// Compute a replacement from an optional old value, returning whether this
    /// inserted a new key. Existing entries are located and changed in one descent;
    /// absent entries use the insertion path after the pure callback succeeds.
    /// As with `edit`, callback rejection performs no persistent writes.
    pub fn upsert<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: K,
        update: impl FnOnce(Option<V>) -> Result<V>,
    ) -> Result<bool> {
        if Self::PACKED_LEAF.is_some() {
            if let Some(slot) = self.locate_packed_slot(store, &key)? {
                let old = self.read_value(store, &slot.payload)?;
                let value = update(Some(old))?;
                self.rewrite_packed_slot(store, slot, Some(key), value)?;
                return Ok(false);
            }
            let value = update(None)?;
            return self.insert(store, key, value);
        }
        if let Some(leaf) = self.locate_leaf(store, &key)?
            && let Ok(index) = leaf.position
        {
            let old = self.read_value(store, &leaf.entries[index].payload)?;
            let value = update(Some(old))?;
            self.rewrite_leaf(store, leaf, index, Some(key), value)?;
            return Ok(false);
        }
        let value = update(None)?;
        self.insert(store, key, value)
    }
    fn locate_leaf<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        key: &K,
    ) -> Result<Option<LeafLocation<K>>> {
        let meta = self.meta(store)?;
        let Some(mut block) = meta.root.map(NodeId::root) else {
            return Ok(None);
        };
        let layout = self.layout(&meta)?;
        for _ in 0..MAX_HEIGHT {
            match self.load_for_position(store, block, key, layout)? {
                RoutedNode::Leaf {
                    entries,
                    next,
                    slab,
                } => {
                    let position = entries.binary_search_by(|entry| entry.key.value.cmp(key));
                    return Ok(Some(LeafLocation {
                        meta,
                        layout,
                        block,
                        entries,
                        next,
                        slab,
                        position,
                    }));
                }
                RoutedNode::Branch { child, .. } => block = child,
            }
        }
        Err(Error::Corrupt("map height"))
    }
    fn rewrite_leaf<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        mut leaf: LeafLocation<K>,
        index: usize,
        key: Option<K>,
        value: V,
    ) -> Result<()> {
        mutation(store, |store| {
            let old = leaf.entries.remove(index);
            let entry = Self::entry(key.unwrap_or(old.key.value), value, leaf.layout)?;
            if leaf.layout.index_group.is_some() && !entry.payload.is_empty() {
                self.ensure_payload_group(store, &mut leaf.meta, &mut leaf.layout)?;
            }
            for target in self.read_refs(store, &entry.payload)? {
                store.retain(self.id, target)?;
            }
            for target in self.read_refs(store, &old.payload)? {
                store.release(self.id, target)?;
            }
            leaf.entries.insert(index, entry);
            self.save_with_slab(
                store,
                leaf.block,
                &Node::Leaf {
                    entries: leaf.entries,
                    next: leaf.next,
                },
                leaf.slab,
                leaf.layout,
            )?;
            store.set_meta(self.id, leaf.meta)
        })
    }
    /// Remove without decoding or returning the previous value.
    pub fn remove<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &K) -> Result<bool> {
        mutation(store, |store| {
            Ok(self.remove_entries(store, key, &mut |_, _| Ok(()))? != 0)
        })
    }
    /// Remove and return the old value with one tree traversal.
    pub fn take<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &K) -> Result<Option<V>> {
        mutation(store, |store| {
            let mut value = None;
            self.remove_entries(store, key, &mut |store, entry| {
                value = Some(self.read_value(store, &entry.payload)?);
                Ok(())
            })?;
            Ok(value)
        })
    }
    /// Remove and return the stored key and value. The stored key may differ
    /// from an ordering-equivalent lookup key.
    pub fn take_entry<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        key: &K,
    ) -> Result<Option<(K, V)>> {
        mutation(store, |store| {
            let mut value = None;
            self.remove_entries(store, key, &mut |store, entry| {
                value = Some((
                    K::decode(entry.key.bytes.as_slice())?,
                    self.read_value(store, &entry.payload)?,
                ));
                Ok(())
            })?;
            Ok(value)
        })
    }
    fn remove_entries<S: StoreWrite + ?Sized, F, Q: DeletePosition<K>>(
        &self,
        store: &mut S,
        key: &Q,
        observe: &mut F,
    ) -> Result<usize>
    where
        F: FnMut(&S, &Entry<K>) -> Result<()>,
    {
        let mut meta = self.meta(store)?;
        let Some(root) = meta.root.map(NodeId::root) else {
            return Ok(0);
        };
        let layout = self.layout(&meta)?;
        let Some(removed) = self.delete(store, root, key, layout, 0, observe)? else {
            return Ok(0);
        };
        meta.len -= removed.count as u64;
        if meta.len == 0 {
            self.free_node(store, root)?;
            meta.root = None;
        } else if let Some(child) = removed.root_child {
            meta.root = Some(child.allocation());
            self.free_node(store, root)?;
        }
        store.set_meta(self.id, meta)?;
        Ok(removed.count)
    }
    /// Remove the minimum entry in one tree descent.
    pub fn pop_first<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<Option<(K, V)>> {
        self.pop_endpoint(store, &First)
    }
    /// Remove the maximum entry in one tree descent.
    pub fn pop_last<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<Option<(K, V)>> {
        self.pop_endpoint(store, &Last)
    }
    fn pop_endpoint<S: StoreWrite + ?Sized, Q: DeletePosition<K>>(
        &self,
        store: &mut S,
        endpoint: &Q,
    ) -> Result<Option<(K, V)>> {
        mutation(store, |store| {
            let mut entry = None;
            self.remove_entries(store, endpoint, &mut |store, old| {
                entry = Some((
                    K::decode(old.key.bytes.as_slice())?,
                    self.read_value(store, &old.payload)?,
                ));
                Ok(())
            })?;
            Ok(entry)
        })
    }
    pub fn first<S: StoreRead + ?Sized>(&self, store: &S) -> Result<Option<(K, V)>> {
        self.cursor(store, Bound::Unbounded)?.next(store)
    }
    pub fn last<S: StoreRead + ?Sized>(&self, store: &S) -> Result<Option<(K, V)>> {
        let Some(mut block) = self.meta(store)?.root.map(NodeId::root) else {
            return Ok(None);
        };
        let layout = Layout::of::<K, V>();
        for _ in 0..MAX_HEIGHT {
            match self.load(store, block, layout)? {
                Node::Leaf { mut entries, .. } => {
                    return entries
                        .pop()
                        .map(|entry| Ok((entry.key.value, self.read_value(store, &entry.payload)?)))
                        .transpose();
                }
                Node::Branch(branch) => block = branch.child(branch.count())?,
            }
        }
        Err(Error::Corrupt("map height"))
    }
    pub fn cursor<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&K>,
    ) -> Result<MapCursor<K, V>> {
        let meta = self.meta(store)?;
        let mut cursor = MapCursor {
            map: *self,
            revision: meta.revision,
            next: None,
            slab: None,
            entries: VecDeque::new(),
            window: Vec::new(),
            window_offset: 0,
        };
        let Some(mut block) = meta.root.map(NodeId::root) else {
            return Ok(cursor);
        };
        let layout = Layout::of::<K, V>();
        for _ in 0..MAX_HEIGHT {
            let child = self.with_node_bytes(store, block, |bytes| {
                if bytes[4] == 0 {
                    let (slab, next) =
                        Self::decode_cursor_leaf(bytes, layout, &mut cursor.entries)?;
                    cursor.slab = slab;
                    cursor.next = next;
                    while cursor.entries.front().is_some_and(|entry| match lower {
                        Bound::Included(key) => &entry.key < key,
                        Bound::Excluded(key) => &entry.key <= key,
                        Bound::Unbounded => false,
                    }) {
                        cursor.entries.pop_front();
                    }
                    Ok(None)
                } else {
                    let key = match lower {
                        Bound::Included(key) | Bound::Excluded(key) => BranchPosition::Key(key),
                        Bound::Unbounded => BranchPosition::First,
                    };
                    Ok(Some(Self::route_branch(bytes, key, layout)?.1))
                }
            })?;
            match child {
                Some(child) => block = child,
                None => return Ok(cursor),
            }
        }
        Err(Error::Corrupt("map height"))
    }
    pub fn range<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<(K, V)>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let mut cursor = self.cursor(store, lower)?;
        let mut out = Vec::with_capacity(limit.min(32));
        while out.len() < limit {
            cursor.prepare_leaf(store)?;
            let Some(entry) = cursor.entries.front() else {
                break;
            };
            let beyond = match upper {
                Bound::Included(end) => &entry.key > end,
                Bound::Excluded(end) => &entry.key >= end,
                Bound::Unbounded => false,
            };
            if beyond {
                break;
            }
            out.push(
                cursor
                    .take_entry(store, false)?
                    .ok_or(Error::Corrupt("missing cursor entry"))?,
            );
        }
        Ok(out)
    }
    /// Read ordered keys without requesting any value or reference-ledger bytes.
    pub fn keys<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<K>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let mut cursor = self.cursor(store, lower)?;
        let mut out = Vec::with_capacity(limit.min(32));
        while out.len() < limit {
            let Some(key) = cursor.next_key_admitted(store)? else {
                break;
            };
            let beyond = match upper {
                Bound::Included(end) => &key > end,
                Bound::Excluded(end) => &key >= end,
                Bound::Unbounded => false,
            };
            if beyond {
                break;
            }
            out.push(key);
        }
        Ok(out)
    }
    fn entry(key: K, value: V, layout: Layout) -> Result<Entry<K>> {
        let key_bytes = EncodedBytes::from_value(&key)?;
        let value_bytes = Profile::<K, V>::encode_value(&value)?;
        if key_bytes.len() > K::MAX_SIZE || value_bytes.len() > Profile::<K, V>::VALUE_MAX {
            return Err(Error::Codec("encoded map entry exceeds codec bound"));
        }
        let mut refs = Vec::new();
        key.visit_references(&mut |r| refs.push(r));
        value.visit_references(&mut |r| refs.push(r));
        if refs.len() > layout.refs {
            return Err(Error::Codec(
                "reference identities must fit the declared encoded bound",
            ));
        }
        Ok(Entry {
            key: Key {
                value: key,
                bytes: key_bytes,
            },
            payload: Payload::New {
                value: value_bytes,
                refs,
            },
        })
    }
    fn insert_entry<S: StoreWrite + ?Sized, F>(
        &self,
        store: &mut S,
        block: NodeId,
        entry: Entry<K>,
        layout: Layout,
        height: usize,
        observe: &mut F,
    ) -> Result<(bool, Option<Split>)>
    where
        F: FnMut(&S, &Payload) -> Result<()>,
    {
        if height >= MAX_HEIGHT {
            return Err(Error::Corrupt("map height"));
        }
        let node = match self.load_for_insert(store, block, &entry.key.value, layout)? {
            InsertionNode::Packed(leaf) => {
                let inserted = self.insert_packed_leaf(store, block, leaf, entry, observe)?;
                return Ok((inserted, None));
            }
            InsertionNode::Generic(node) => node,
        };
        match node {
            RoutedNode::Leaf {
                mut entries,
                next,
                slab,
            } => {
                let inserted = match entries.binary_search_by(|e| e.key.value.cmp(&entry.key.value))
                {
                    Ok(index) => {
                        observe(store, &entries[index].payload)?;
                        // Retain before release, including aliases to the same target.
                        for r in &self.read_refs(store, &entry.payload)? {
                            store.retain(self.id, *r)?;
                        }
                        for r in &self.read_refs(store, &entries[index].payload)? {
                            store.release(self.id, *r)?;
                        }
                        entries[index] = entry;
                        false
                    }
                    Err(index) => {
                        for r in &self.read_refs(store, &entry.payload)? {
                            store.retain(self.id, *r)?;
                        }
                        entries.insert(index, entry);
                        true
                    }
                };
                if entries.len() <= layout.leaf_cap {
                    self.save_with_slab(store, block, &Node::Leaf { entries, next }, slab, layout)?;
                    return Ok((inserted, None));
                }
                let right_entries = entries.split_off(entries.len() / 2);
                let separator = right_entries[0].key.bytes.clone();
                let right = self.allocate(
                    store,
                    &Node::Leaf {
                        entries: right_entries,
                        next,
                    },
                    layout.leaf_bytes,
                    layout,
                )?;
                self.save_with_slab(
                    store,
                    block,
                    &Node::Leaf {
                        entries,
                        next: Some(right),
                    },
                    slab,
                    layout,
                )?;
                Ok((inserted, Some(Split { separator, right })))
            }
            RoutedNode::Branch { index, child, .. } => {
                let (inserted, split) =
                    self.insert_entry(store, child, entry, layout, height + 1, observe)?;
                let Some(split) = split else {
                    return Ok((inserted, None));
                };
                // Most insertions leave ancestors unchanged. Materialize one
                // encoded branch only when a child actually splits.
                let Node::Branch(mut branch) = self.load(store, block, layout)? else {
                    return Err(Error::Corrupt("map branch changed during insertion"));
                };
                branch.insert(index, split.separator, split.right);
                if branch.count() <= layout.branch_cap {
                    self.save_branch(store, block, &branch)?;
                    return Ok((inserted, None));
                }
                let (separator, right_branch) = branch.split();
                let right = self.allocate(
                    store,
                    &Node::Branch(right_branch),
                    layout.branch_bytes,
                    layout,
                )?;
                self.save_branch(store, block, &branch)?;
                Ok((inserted, Some(Split { separator, right })))
            }
        }
    }
    fn delete<S: StoreWrite + ?Sized, F, Q: DeletePosition<K>>(
        &self,
        store: &mut S,
        block: NodeId,
        key: &Q,
        layout: Layout,
        height: usize,
        observe: &mut F,
    ) -> Result<Option<Removed>>
    where
        F: FnMut(&S, &Entry<K>) -> Result<()>,
    {
        if height >= MAX_HEIGHT {
            return Err(Error::Corrupt("map height"));
        }
        match self.load_for_position(store, block, key, layout)? {
            RoutedNode::Leaf {
                mut entries,
                next,
                slab,
            } => {
                let Some(index) = key.leaf(&entries) else {
                    return Ok(None);
                };
                let count = key.count(
                    entries.len(),
                    if height == 0 { 0 } else { layout.leaf_cap / 2 },
                );
                for removed in entries.drain(index..index + count) {
                    observe(store, &removed)?;
                    for r in &self.read_refs(store, &removed.payload)? {
                        store.release(self.id, *r)?;
                    }
                }
                let minimum = if index == 0 {
                    entries.first().map(|e| e.key.bytes.clone())
                } else {
                    None
                };
                let underflow = entries.len() < layout.leaf_cap / 2;
                self.save_with_slab(store, block, &Node::Leaf { entries, next }, slab, layout)?;
                Ok(Some(Removed {
                    count,
                    minimum,
                    underflow,
                    root_child: None,
                }))
            }
            RoutedNode::Branch {
                index,
                child,
                count,
            } => {
                let Some(mut removed) =
                    self.delete(store, child, key, layout, height + 1, observe)?
                else {
                    return Ok(None);
                };
                let separator_changed = index > 0 && removed.minimum.is_some();
                if !removed.underflow && !separator_changed {
                    // A changed subtree minimum belongs to this node's parent
                    // when we descended through child zero, not its separators.
                    removed.underflow = count < layout.branch_cap / 2;
                    return Ok(Some(removed));
                }
                let Node::Branch(mut branch) = self.load(store, block, layout)? else {
                    return Err(Error::Corrupt("map branch changed during deletion"));
                };
                if index > 0
                    && let Some(bytes) = removed.minimum.take()
                {
                    branch.replace_key(index - 1, bytes);
                }
                if removed.underflow {
                    // Generic leaf repacking may change payload offsets. The
                    // rare rebalance path reloads that saved child as before.
                    let child = self.load(store, child, layout)?;
                    self.rebalance(store, &mut branch, index, child, layout, key, removed.count)?;
                }
                removed.underflow = branch.count() < layout.branch_cap / 2;
                removed.root_child = if height == 0 && branch.count() == 0 {
                    Some(branch.child(0)?)
                } else {
                    None
                };
                self.save_branch(store, block, &branch)?;
                Ok(Some(removed))
            }
        }
    }
    fn rebalance<S: StoreWrite + ?Sized, Q: DeletePosition<K>>(
        &self,
        store: &mut S,
        parent: &mut Branch,
        index: usize,
        mut child: Node<K>,
        layout: Layout,
        position: &Q,
        removed: usize,
    ) -> Result<()> {
        if parent.count() == 0 {
            return Ok(());
        }
        let min = match &child {
            Node::Leaf { .. } => layout.leaf_cap / 2,
            Node::Branch(..) => layout.branch_cap / 2,
        };
        if index > 0 {
            let left_id = parent.child(index - 1)?;
            let mut left = self.load(store, left_id, layout)?;
            if left.count() > min {
                match (&mut left, &mut child) {
                    (Node::Leaf { entries: l, .. }, Node::Leaf { entries: c, .. }) => {
                        c.insert(0, l.pop().unwrap());
                        parent.replace_key(index - 1, c[0].key.bytes.clone());
                    }
                    (Node::Branch(l), Node::Branch(c)) => {
                        let (key, link) = l.pop_back();
                        let separator = parent.replace_key(index - 1, key);
                        c.prepend(link, separator);
                    }
                    _ => return Err(Error::Corrupt("map sibling levels")),
                }
                // Gather moved leaf data before rewriting its source slab.
                self.save(store, parent.child(index)?, &child, layout)?;
                self.save(store, left_id, &left, layout)?;
                return Ok(());
            }
        }
        if index < parent.count() {
            let right_id = parent.child(index + 1)?;
            let mut right = self.load(store, right_id, layout)?;
            if right.count() > min {
                match (&mut child, &mut right) {
                    (Node::Leaf { entries: c, .. }, Node::Leaf { entries: r, .. }) => {
                        position.borrow_right_leaf(c, r, min, removed);
                        parent.replace_key(index, r[0].key.bytes.clone());
                    }
                    (Node::Branch(c), Node::Branch(r)) => {
                        let (link, key) = r.pop_front();
                        let separator = parent.replace_key(index, key);
                        c.insert(c.count(), separator, link);
                    }
                    _ => return Err(Error::Corrupt("map sibling levels")),
                }
                self.save(store, parent.child(index)?, &child, layout)?;
                self.save(store, right_id, &right, layout)?;
                return Ok(());
            }
        }
        let (left_index, mut left, right) = if index > 0 {
            (
                index - 1,
                self.load(store, parent.child(index - 1)?, layout)?,
                child,
            )
        } else {
            (
                index,
                child,
                self.load(store, parent.child(index + 1)?, layout)?,
            )
        };
        let (separator, removed) = parent.remove(left_index);
        match (&mut left, right) {
            (
                Node::Leaf { entries: l, next },
                Node::Leaf {
                    entries: r,
                    next: right_next,
                },
            ) => {
                l.extend(r);
                *next = right_next;
            }
            (Node::Branch(l), Node::Branch(r)) => l.append(separator, r),
            _ => return Err(Error::Corrupt("map sibling levels")),
        }
        // The left node always survives; the right node is freed only after
        // gathering its payload. Root collapse consequently keeps child zero.
        self.save(store, parent.child(left_index)?, &left, layout)?;
        self.free_node(store, removed)
    }
    fn key_from_bytes(bytes: EncodedBytes) -> Result<Key<K>> {
        Ok(Key {
            value: K::decode(&bytes)?,
            bytes,
        })
    }
    fn allocate<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        node: &Node<K>,
        capacity: usize,
        layout: Layout,
    ) -> Result<NodeId> {
        let block = match layout.index_group {
            Some(group) => store.alloc_in(self.id, group, capacity as u64)?,
            None => store.alloc(self.id, capacity as u64)?,
        };
        let shape = match node {
            Node::Branch(..) => 3,
            Node::Leaf { .. } if capacity == layout.compact_bytes => 1,
            Node::Leaf { .. } => 2,
        };
        let block = NodeId(BlockId {
            offset: block.offset | shape,
            ..block
        });
        self.save_with_slab(store, block, node, None, layout)?;
        Ok(block)
    }
    fn slab<S: StoreRead + ?Sized>(&self, store: &S, block: NodeId) -> Result<Option<Slab>> {
        let mut header = [0; HEADER];
        // SAFETY: this is a live node of the admitted map. Every compiled node
        // allocation contains HEADER bytes; no link survives a free or revision.
        unsafe {
            store.read_private_block(
                self.id,
                block.allocation().payload_address()?,
                0,
                &mut header,
            )?;
        }
        if u32::from_le_bytes(header[..4].try_into().unwrap()) != MAGIC {
            return Err(Error::Corrupt("map node magic"));
        }
        Ok(decode_slab(&header))
    }
    fn free_node<S: StoreWrite + ?Sized>(&self, store: &mut S, block: NodeId) -> Result<()> {
        if let Some(slab) = self.slab(store, block)? {
            store.free(self.id, slab.block)?;
        }
        store.free(self.id, block.allocation())
    }
    fn save<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        block: NodeId,
        node: &Node<K>,
        layout: Layout,
    ) -> Result<()> {
        if let Node::Branch(branch) = node {
            return self.save_branch(store, block, branch);
        }
        let slab = self.slab(store, block)?;
        self.save_with_slab(store, block, node, slab, layout)
    }
    fn save_branch<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        block: NodeId,
        branch: &Branch,
    ) -> Result<()> {
        branch.with_bytes(|bytes| {
            // SAFETY: the admitted branch uses this map's compiled branch
            // extent. Split/rebalance maintain its capacity before publication.
            unsafe {
                store.write_private_blocks(
                    self.id,
                    &[PrivateWrite {
                        address: block.allocation().payload_address()?,
                        offset: 0,
                        data: bytes,
                    }],
                    None,
                )
            }
        })
    }
    fn read_payload_range<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        block: Option<BlockId>,
        offset: u64,
        len: usize,
    ) -> Result<Vec<u8>> {
        if len == 0 {
            return Ok(Vec::new());
        }
        let block = block.ok_or(Error::Corrupt("missing map payload slab"))?;
        let mut bytes = Vec::new();
        self.read_payload_into(store, block, offset, len, &mut bytes)?;
        Ok(bytes)
    }
    /// Payload ranges originate in this admitted map's live leaf records. Split
    /// and merge gather before replacing source slabs; cursors admit revision
    /// before using any saved range. No borrowed backing bytes leave a callback.
    fn read_payload_with<S: StoreRead + ?Sized, T>(
        &self,
        store: &S,
        block: BlockId,
        offset: u64,
        len: usize,
        decode: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        // SAFETY: the private leaf record proves live ownership and its exact
        // initialized range under the operation/cursor admission above.
        unsafe {
            cdk_rsx_store::storage::read_private_block_with(
                store,
                self.id,
                block.payload_address()?,
                offset,
                len,
                decode,
            )
        }
    }
    fn read_payload_into<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        block: BlockId,
        offset: u64,
        len: usize,
        output: &mut Vec<u8>,
    ) -> Result<()> {
        output.clear();
        output.try_reserve_exact(len).map_err(|_| Error::Capacity)?;
        output.resize(len, 0);
        // SAFETY: same live-leaf range proof as read_payload_with. Cursor callers
        // compute at most CURSOR_WINDOW_BYTES; gather callers stay within a slab.
        if let Err(error) =
            unsafe { store.read_private_block(self.id, block.payload_address()?, offset, output) }
        {
            output.clear();
            return Err(error);
        }
        Ok(())
    }
    fn read_value<S: StoreRead + ?Sized>(&self, store: &S, payload: &Payload) -> Result<V> {
        match payload {
            Payload::New { value, .. } => Profile::<K, V>::decode_value(value),
            Payload::Stored { len: 0, .. } => Profile::<K, V>::decode_value(&[]),
            Payload::Stored {
                block, offset, len, ..
            } => self.read_payload_with(
                store,
                block.ok_or(Error::Corrupt("missing map payload slab"))?,
                u64::from(*offset),
                *len as usize,
                Profile::<K, V>::decode_value,
            ),
        }
    }
    fn read_refs<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        payload: &Payload,
    ) -> Result<Vec<ResourceId>> {
        match payload {
            Payload::New { refs, .. } => Ok(refs.clone()),
            Payload::Stored {
                block,
                offset,
                len,
                refs,
            } => {
                if *refs == 0 {
                    return Ok(Vec::new());
                }
                self.read_payload_with(
                    store,
                    block.ok_or(Error::Corrupt("missing map payload slab"))?,
                    u64::from(*offset) + u64::from(*len),
                    *refs as usize * ResourceId::MAX_SIZE,
                    |bytes| {
                        bytes
                            .as_chunks::<{ ResourceId::MAX_SIZE }>()
                            .0
                            .iter()
                            .map(|bytes| ResourceId::decode(bytes))
                            .collect()
                    },
                )
            }
        }
    }
    fn save_with_slab<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        block: NodeId,
        node: &Node<K>,
        old_slab: Option<Slab>,
        layout: Layout,
    ) -> Result<()> {
        if let Node::Branch(branch) = node {
            return self.save_branch(store, block, branch);
        }
        if let Node::Leaf { entries, next } = node
            && let Some(slab) = old_slab
            && self.save_slots(store, block, entries, *next, slab, layout)?
        {
            return Ok(());
        }
        let index_capacity = match block.capacity(layout) {
            Some(capacity) => capacity,
            None => store.block_len(self.id, block.allocation())? as usize,
        };
        let mut bytes = vec![0; HEADER];
        bytes[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        bytes[5..7].copy_from_slice(&(node.count() as u16).to_le_bytes());
        let mut new_slab = None;
        let mut payload_bytes = Vec::new();
        match node {
            Node::Leaf { entries, next } => {
                bytes[4] = 0;
                if let Some(next) = next {
                    put_block_at(&mut bytes[8..24], next.0);
                }
                // Gather before overwriting: split/merge entries may still point
                // into either old slab. Repacking never decodes their values.
                // At most two source leaves participate in one save. Read one
                // contiguous source range per slab instead of issuing a backend
                // read for every unchanged value during a leaf rewrite.
                let mut sources: Vec<(BlockId, u64, u64, Vec<u8>)> = Vec::new();
                for entry in entries {
                    if let Payload::Stored {
                        block,
                        offset,
                        len,
                        refs,
                    } = &entry.payload
                    {
                        let record_len = *len as u64 + *refs as u64 * ResourceId::MAX_SIZE as u64;
                        if record_len == 0 {
                            continue;
                        }
                        let block = block.ok_or(Error::Corrupt("missing map payload slab"))?;
                        let start = u64::from(*offset);
                        let end = start + record_len;
                        if let Some(source) = sources.iter_mut().find(|source| source.0 == block) {
                            source.1 = source.1.min(start);
                            source.2 = source.2.max(end);
                        } else {
                            sources.push((block, start, end, Vec::new()));
                        }
                    }
                }
                for source in &mut sources {
                    source.3 = self.read_payload_range(
                        store,
                        Some(source.0),
                        source.1,
                        (source.2 - source.1) as usize,
                    )?;
                }
                for entry in entries {
                    let offset = payload_bytes.len();
                    let (len, refs) = match &entry.payload {
                        Payload::New { value, refs } => {
                            payload_bytes.extend_from_slice(value);
                            for reference in refs {
                                reference.encode(&mut payload_bytes)?;
                            }
                            (value.len(), refs.len())
                        }
                        Payload::Stored {
                            block,
                            offset,
                            len,
                            refs,
                        } => {
                            let record_len = *len as usize + *refs as usize * ResourceId::MAX_SIZE;
                            if record_len != 0 {
                                let source = sources
                                    .iter()
                                    .find(|source| Some(source.0) == *block)
                                    .ok_or(Error::Corrupt("missing map source slab"))?;
                                let start = (u64::from(*offset) - source.1) as usize;
                                payload_bytes
                                    .extend_from_slice(&source.3[start..start + record_len]);
                            }
                            (*len as usize, *refs as usize)
                        }
                    };
                    bytes.extend_from_slice(&(entry.key.bytes.len() as u16).to_le_bytes());
                    bytes.extend_from_slice(&(offset as u32).to_le_bytes());
                    bytes.extend_from_slice(&(len as u32).to_le_bytes());
                    bytes.extend_from_slice(&(refs as u16).to_le_bytes());
                    bytes.extend_from_slice(&entry.key.bytes);
                }
                if !payload_bytes.is_empty() {
                    let slab = match old_slab {
                        Some(slab) if slab.capacity as usize >= payload_bytes.len() => slab,
                        _ => {
                            let reserve = match Profile::<K, V>::SLAB_RESERVE {
                                Some((compact, _)) if index_capacity == layout.compact_bytes => {
                                    compact
                                }
                                Some((_, full)) => full,
                                None => 0,
                            };
                            let capacity =
                                allocation_capacity(payload_bytes.len().max(reserve) as u64)?;
                            let block = match layout.payload_group {
                                Some(group) => store.alloc_in(self.id, group, capacity)?,
                                None => store.alloc(self.id, capacity)?,
                            };
                            Slab {
                                block,
                                capacity: capacity as u32,
                            }
                        }
                    };
                    bytes[28..32].copy_from_slice(&slab.capacity.to_le_bytes());
                    put_block_at(&mut bytes[32..48], slab.block);
                    new_slab = Some(slab);
                }
            }
            Node::Branch(..) => unreachable!(),
        }
        let size = bytes.len();
        bytes[24..28].copy_from_slice(&(size as u32).to_le_bytes());
        if size > index_capacity {
            return Err(Error::Corrupt("map node capacity"));
        }
        let index_write = PrivateWrite {
            address: block.allocation().payload_address()?,
            offset: 0,
            data: &bytes,
        };
        // SAFETY: the index extent is compiled or admitted above. The slab
        // capacity is its exact allocation length, retained in the leaf header;
        // its replacement was allocated before gathering/writing. No borrowed
        // bytes remain. Store still publishes the resource revision.
        unsafe {
            if let Some(slab) = new_slab {
                store.write_private_blocks(
                    self.id,
                    &[
                        PrivateWrite {
                            address: slab.block.payload_address()?,
                            offset: 0,
                            data: &payload_bytes,
                        },
                        index_write,
                    ],
                    None,
                )?;
            } else {
                store.write_private_blocks(self.id, &[index_write], None)?;
            }
        }
        if let Some(old) = old_slab.filter(|old| Some(*old) != new_slab) {
            store.free(self.id, old.block)?;
        }
        Ok(())
    }
    /// Admit the public root once; private links carry compiled node extents.
    /// Retained memory lends the node directly; stable memory reuses the Store
    /// scope's scratch. Only owned results may leave the callback.
    fn with_node_bytes<S: StoreRead + ?Sized, T>(
        &self,
        store: &S,
        block: NodeId,
        decode: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        let layout = Layout::of::<K, V>();
        let decode = |bytes: &[u8]| {
            if u32::from_le_bytes(bytes[..4].try_into().unwrap()) != MAGIC {
                return Err(Error::Corrupt("map node magic"));
            }
            let size = u32::from_le_bytes(bytes[24..28].try_into().unwrap()) as usize;
            if !(HEADER..=bytes.len()).contains(&size) {
                return Err(Error::Corrupt("map node length"));
            }
            decode(&bytes[..size])
        };
        match block.capacity(layout) {
            None => cdk_rsx_store::storage::read_bounded_block_with(
                store,
                self.id,
                block.allocation(),
                HEADER as u64,
                layout.leaf_bytes.max(layout.branch_bytes) as u64,
                decode,
            ),
            Some(capacity) => {
                // SAFETY: admitted Map metadata owns this live private link.
                // Its tag was written at allocation and proves the initialized
                // extent. Descendants never escape; saved cursor links require
                // revision admission before this callback. No borrow survives.
                unsafe {
                    cdk_rsx_store::storage::read_private_block_with(
                        store,
                        self.id,
                        block.allocation().payload_address()?,
                        0,
                        capacity,
                        decode,
                    )
                }
            }
        }
    }
    fn load<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        block: NodeId,
        layout: Layout,
    ) -> Result<Node<K>> {
        self.with_node_bytes(store, block, |bytes| Self::decode_node(bytes, layout))
    }
    fn load_for_position<S: StoreRead + ?Sized, Q: DeletePosition<K>>(
        &self,
        store: &S,
        block: NodeId,
        position: &Q,
        layout: Layout,
    ) -> Result<RoutedNode<K>> {
        self.with_node_bytes(store, block, |bytes| {
            Self::decode_for_position(bytes, position, layout)
        })
    }
    fn decode_for_position<Q: DeletePosition<K>>(
        bytes: &[u8],
        position: &Q,
        layout: Layout,
    ) -> Result<RoutedNode<K>> {
        if bytes[4] == 0 {
            let Node::Leaf { entries, next } = Self::decode_node(bytes, layout)? else {
                unreachable!()
            };
            Ok(RoutedNode::Leaf {
                entries,
                next,
                slab: decode_slab(bytes),
            })
        } else {
            let (index, child) = Self::route_branch(bytes, position.branch(), layout)?;
            let count = u16::from_le_bytes(bytes[5..7].try_into().unwrap()) as usize;
            Ok(RoutedNode::Branch {
                index,
                child,
                count,
            })
        }
    }
    /// Search the encoded separators without allocating owned keys or children.
    /// Fixed codecs give a direct binary-search stride at compile time.
    fn route_branch(
        bytes: &[u8],
        position: BranchPosition<'_, K>,
        layout: Layout,
    ) -> Result<(usize, NodeId)> {
        if bytes[4] != 1 {
            return Err(Error::Corrupt("map node kind"));
        }
        let count = u16::from_le_bytes(bytes[5..7].try_into().unwrap()) as usize;
        if count > layout.branch_cap {
            return Err(Error::Corrupt("map branch count"));
        }
        let mut decoder = Decoder {
            bytes: &bytes[HEADER..],
        };
        let mut child = decoder.block()?;
        let key = match position {
            BranchPosition::Key(key) => key,
            BranchPosition::First => return Ok((0, child)),
            BranchPosition::Last => {
                let child = decode_link(&bytes[bytes.len() - 16..])?
                    .ok_or(Error::Corrupt("null map child"))?;
                return Ok((count, child));
            }
        };
        if let Some(width) = K::FIXED_SIZE {
            let stride = 18 + width;
            if decoder.bytes.len() != count * stride {
                return Err(Error::Corrupt("map branch length"));
            }
            let mut lo = 0;
            let mut hi = count;
            while lo < hi {
                let mid = lo + (hi - lo) / 2;
                let start = mid * stride + 2;
                if K::compare_encoded(&decoder.bytes[start..start + width], key)?.is_gt() {
                    hi = mid;
                } else {
                    lo = mid + 1;
                }
            }
            if lo != 0 {
                let start = (lo - 1) * stride + 2 + width;
                child = decode_link(&decoder.bytes[start..start + 16])?
                    .ok_or(Error::Corrupt("null map child"))?;
            }
            return Ok((lo, child));
        }
        for index in 0..count {
            let len = decoder.u16()? as usize;
            if len > K::MAX_SIZE {
                return Err(Error::Corrupt("map separator bounds"));
            }
            let ordering = K::compare_encoded(decoder.take(len)?, key)?;
            let right = decoder.block()?;
            if ordering.is_gt() {
                return Ok((index, child));
            }
            child = right;
        }
        Ok((count, child))
    }
    // Reading needs owned keys and value locations, not the encoded key copies
    // and replacement/reference bookkeeping used by the mutation node model.
    // Reuse the cursor's allocation when following a leaf link.
    fn decode_cursor_leaf(
        bytes: &[u8],
        layout: Layout,
        entries: &mut VecDeque<CursorEntry<K>>,
    ) -> Result<(Option<BlockId>, Option<NodeId>)> {
        if bytes[4] != 0 {
            return Err(Error::Corrupt("leaf link points to branch"));
        }
        let count = u16::from_le_bytes(bytes[5..7].try_into().unwrap()) as usize;
        if count > layout.leaf_cap {
            return Err(Error::Corrupt("map leaf count"));
        }
        let slab = decode_block(&bytes[32..48]);
        let mut decoder = Decoder {
            bytes: &bytes[HEADER..],
        };
        entries.clear();
        entries.reserve(count);
        let mut expected_offset = 0usize;
        for _ in 0..count {
            let kl = decoder.u16()? as usize;
            let offset = decoder.u32()?;
            let len = decoder.u32()?;
            let refs = decoder.u16()?;
            if kl > K::MAX_SIZE
                || len as usize > Profile::<K, V>::VALUE_MAX
                || refs as usize > layout.refs
                || (Profile::<K, V>::SLOT_SIZE.is_none() && offset as usize != expected_offset)
            {
                return Err(Error::Corrupt("map leaf entry bounds"));
            }
            expected_offset += len as usize + refs as usize * ResourceId::MAX_SIZE;
            let key = K::decode(decoder.take(kl)?)?;
            if entries.back().is_some_and(|previous| previous.key >= key) {
                return Err(Error::Corrupt("map leaf order"));
            }
            entries.push_back(CursorEntry { key, offset, len });
        }
        if (expected_offset == 0) != slab.is_none() {
            return Err(Error::Corrupt("map payload slab presence"));
        }
        if !decoder.bytes.is_empty() {
            return Err(Error::Corrupt("map trailing bytes"));
        }
        Ok((slab, decode_link(&bytes[8..24])?))
    }
    fn decode_node(bytes: &[u8], layout: Layout) -> Result<Node<K>> {
        let size = bytes.len();
        let count = u16::from_le_bytes(bytes[5..7].try_into().unwrap()) as usize;
        let mut decoder = Decoder {
            bytes: &bytes[HEADER..size],
        };
        match bytes[4] {
            0 => {
                if count > layout.leaf_cap {
                    return Err(Error::Corrupt("map leaf count"));
                }
                let next = decode_link(&bytes[8..24])?;
                let slab = decode_block(&bytes[32..48]);
                let mut entries = Vec::with_capacity(count);
                let mut expected_offset = 0usize;
                for _ in 0..count {
                    let kl = decoder.u16()? as usize;
                    let offset = decoder.u32()?;
                    let len = decoder.u32()?;
                    let refs = decoder.u16()?;
                    if kl > K::MAX_SIZE
                        || len as usize > Profile::<K, V>::VALUE_MAX
                        || refs as usize > layout.refs
                        || (Profile::<K, V>::SLOT_SIZE.is_none()
                            && offset as usize != expected_offset)
                    {
                        return Err(Error::Corrupt("map leaf entry bounds"));
                    }
                    expected_offset += len as usize + refs as usize * ResourceId::MAX_SIZE;
                    let key = Self::key_from_bytes(EncodedBytes::from_slice(decoder.take(kl)?))?;
                    if entries
                        .last()
                        .is_some_and(|previous: &Entry<K>| previous.key.value >= key.value)
                    {
                        return Err(Error::Corrupt("map leaf order"));
                    }
                    entries.push(Entry {
                        key,
                        payload: Payload::Stored {
                            block: slab,
                            offset,
                            len,
                            refs,
                        },
                    });
                }
                if (expected_offset == 0) != slab.is_none() {
                    return Err(Error::Corrupt("map payload slab presence"));
                }
                if !decoder.bytes.is_empty() {
                    return Err(Error::Corrupt("map trailing bytes"));
                }
                Ok(Node::Leaf { entries, next })
            }
            1 => Ok(Node::Branch(Branch::decode::<K>(bytes, layout)?)),
            _ => Err(Error::Corrupt("map node kind")),
        }
    }
}
fn put_block_at(bytes: &mut [u8], block: BlockId) {
    bytes[..8].copy_from_slice(&block.offset.to_le_bytes());
    bytes[8..16].copy_from_slice(&block.incarnation.to_le_bytes());
}
fn append_block(bytes: &mut Vec<u8>, block: BlockId) {
    bytes.extend_from_slice(&block.offset.to_le_bytes());
    bytes.extend_from_slice(&block.incarnation.to_le_bytes());
}
fn decode_block(bytes: &[u8]) -> Option<BlockId> {
    let offset = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let incarnation = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
    if offset == 0 && incarnation == 0 {
        None
    } else {
        Some(BlockId {
            offset,
            incarnation,
        })
    }
}
fn decode_link(bytes: &[u8]) -> Result<Option<NodeId>> {
    decode_block(bytes)
        .map(|block| {
            // Only ResourceMeta.root is untagged; persisted child links always have
            // a compiled extent. There is no old-format traversal fallback.
            if block.offset & 3 == 0 {
                return Err(Error::Corrupt("map private node shape"));
            }
            Ok(NodeId(block))
        })
        .transpose()
}
fn decode_slab(bytes: &[u8]) -> Option<Slab> {
    decode_block(&bytes[32..48]).map(|block| Slab {
        block,
        capacity: u32::from_le_bytes(bytes[28..32].try_into().unwrap()),
    })
}
struct Decoder<'a> {
    bytes: &'a [u8],
}
impl<'a> Decoder<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if n > self.bytes.len() {
            return Err(Error::Corrupt("truncated map node"));
        }
        let (part, rest) = self.bytes.split_at(n);
        self.bytes = rest;
        Ok(part)
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn block(&mut self) -> Result<NodeId> {
        decode_link(self.take(16)?)?.ok_or(Error::Corrupt("null map child"))
    }
}

struct CursorEntry<K> {
    key: K,
    offset: u32,
    len: u32,
}

/// A bounded transient leaf cache. Raw steps reject a changed map revision.
/// It contains no persistent borrow and may be retained across a message, but a
/// mutation requires obtaining a fresh cursor (or resuming by a saved key).
/// Entry steps may prefetch up to 4 KiB of neighboring payload bytes from the
/// same leaf. Key-only steps never request payload bytes.
pub struct MapCursor<K, V> {
    map: Map<K, V>,
    revision: u64,
    entries: VecDeque<CursorEntry<K>>,
    next: Option<NodeId>,
    slab: Option<BlockId>,
    window: Vec<u8>,
    window_offset: u32,
}
impl<K: Codec + Ord, V: Codec> MapCursor<K, V> {
    fn check_revision<S: StoreRead + ?Sized>(&self, store: &S) -> Result<()> {
        if self.map.meta(store)?.revision != self.revision {
            return Err(Error::StaleCursor);
        }
        Ok(())
    }
    fn prepare_leaf<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<()> {
        if self.entries.is_empty()
            && let Some(next) = self.next
        {
            let decoded = self.map.with_node_bytes(store, next, |bytes| {
                Map::<K, V>::decode_cursor_leaf(bytes, Layout::of::<K, V>(), &mut self.entries)
            });
            let (slab, next) = match decoded {
                Ok(leaf) => leaf,
                Err(error) => {
                    // Decoding may have appended some keys before finding
                    // malformed framing. Never pair those with the old slab
                    // if the caller catches the error and retries this cursor.
                    self.entries.clear();
                    self.window.clear();
                    return Err(error);
                }
            };
            self.slab = slab;
            self.next = next;
            self.window.clear();
        }
        Ok(())
    }
    fn take_entry<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
        prefetch: bool,
    ) -> Result<Option<(K, V)>> {
        let Some(entry) = self.entries.front() else {
            return Ok(None);
        };
        let value = if entry.len == 0 {
            Profile::<K, V>::decode_value(&[])?
        } else {
            let block = self
                .slab
                .ok_or(Error::Corrupt("missing map payload slab"))?;
            if !prefetch {
                // Bounded ranges promise not to fetch a value beyond the upper
                // bound. Exact reads also avoid materializing a one-entry page.
                self.map.read_payload_with(
                    store,
                    block,
                    u64::from(entry.offset),
                    entry.len as usize,
                    Profile::<K, V>::decode_value,
                )?
            } else {
                let end = entry.offset as usize + entry.len as usize;
                if entry.offset < self.window_offset
                    || end > self.window_offset as usize + self.window.len()
                {
                    let mut start = entry.offset;
                    let mut window_end = end;
                    for following in self.entries.iter().skip(1) {
                        let following_end = following.offset as usize + following.len as usize;
                        let next_start = start.min(following.offset);
                        let next_end = window_end.max(following_end);
                        if next_end - next_start as usize > CURSOR_WINDOW_BYTES {
                            break;
                        }
                        start = next_start;
                        window_end = next_end;
                    }
                    let len = window_end - start as usize;
                    self.map.read_payload_into(
                        store,
                        block,
                        u64::from(start),
                        len,
                        &mut self.window,
                    )?;
                    self.window_offset = start;
                }
                let offset = (entry.offset - self.window_offset) as usize;
                Profile::<K, V>::decode_value(&self.window[offset..offset + entry.len as usize])?
            }
        };
        let entry = self.entries.pop_front().unwrap();
        Ok(Some((entry.key, value)))
    }
    pub fn next<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<(K, V)>> {
        self.check_revision(store)?;
        self.next_admitted(store)
    }
    /// Advance only when the next key is within `upper`. No out-of-range
    /// payload bytes are read. This exact-read path does not prefetch neighbors.
    pub fn next_bounded<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
        upper: Bound<&K>,
    ) -> Result<Option<(K, V)>> {
        self.check_revision(store)?;
        self.next_bounded_admitted(store, upper)
    }
    pub(crate) fn next_bounded_admitted<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
        upper: Bound<&K>,
    ) -> Result<Option<(K, V)>> {
        self.prepare_leaf(store)?;
        if self.entries.front().is_some_and(|entry| match upper {
            Bound::Included(end) => &entry.key > end,
            Bound::Excluded(end) => &entry.key >= end,
            Bound::Unbounded => false,
        }) {
            return Ok(None);
        }
        self.take_entry(store, false)
    }
    /// Only binding's captured immutable query capability or an uninterrupted
    /// collection read may reuse the admission made when creating the cursor.
    pub(crate) fn next_admitted<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
    ) -> Result<Option<(K, V)>> {
        self.prepare_leaf(store)?;
        self.take_entry(store, true)
    }
    /// Advance without requesting the entry's value or reference ledger.
    pub fn next_key<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<K>> {
        self.check_revision(store)?;
        self.next_key_admitted(store)
    }
    pub(crate) fn next_key_admitted<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
    ) -> Result<Option<K>> {
        self.prepare_leaf(store)?;
        Ok(self.entries.pop_front().map(|entry| entry.key))
    }
}

/// An ordered set sharing the same tree implementation and resource identity.
pub struct Set<K>(Map<K, ()>);
impl<K> Copy for Set<K> {}
impl<K> Clone for Set<K> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<K> core::fmt::Debug for Set<K> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Set").field(&self.0.id).finish()
    }
}
impl<K> Set<K> {
    pub const fn from_id(id: ResourceId) -> Self {
        Self(Map::from_id(id))
    }
    pub const fn id(&self) -> ResourceId {
        self.0.id
    }
}
impl<K: Codec + Ord> Set<K> {
    pub fn new<S: StoreWrite + ?Sized>(store: &mut S) -> Result<Self> {
        Ok(Self(Map::new(store)?))
    }
    pub fn insert<S: StoreWrite + ?Sized>(&self, store: &mut S, key: K) -> Result<bool> {
        self.0.insert(store, key, ())
    }
    /// Return the stored ordering-equivalent key, if present.
    pub fn get<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<Option<K>> {
        Ok(self.0.get_key_value(store, key)?.map(|(key, ())| key))
    }
    pub fn take<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &K) -> Result<Option<K>> {
        Ok(self.0.take_entry(store, key)?.map(|(key, ())| key))
    }
    pub fn first<S: StoreRead + ?Sized>(&self, store: &S) -> Result<Option<K>> {
        self.0.cursor(store, Bound::Unbounded)?.next_key(store)
    }
    pub fn last<S: StoreRead + ?Sized>(&self, store: &S) -> Result<Option<K>> {
        self.0
            .reverse_cursor(store, Bound::Unbounded)?
            .next_key(store)
    }
    pub fn pop_first<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<Option<K>> {
        Ok(self.0.pop_first(store)?.map(|(key, ())| key))
    }
    pub fn pop_last<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<Option<K>> {
        Ok(self.0.pop_last(store)?.map(|(key, ())| key))
    }
    pub fn cursor<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&K>,
    ) -> Result<MapCursor<K, ()>> {
        self.0.cursor(store, lower)
    }
    pub fn reverse_cursor<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        upper: Bound<&K>,
    ) -> Result<MapReverseCursor<K, ()>> {
        self.0.reverse_cursor(store, upper)
    }
    pub fn reverse_range<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<K>> {
        self.0.reverse_keys(store, lower, upper, limit)
    }
    pub fn remove<S: StoreWrite + ?Sized>(&self, store: &mut S, key: &K) -> Result<bool> {
        self.0.remove(store, key)
    }
    pub fn contains<S: StoreRead + ?Sized>(&self, store: &S, key: &K) -> Result<bool> {
        self.0.contains_key(store, key)
    }
    pub fn len<S: StoreRead + ?Sized>(&self, store: &S) -> Result<u64> {
        self.0.len(store)
    }
    pub fn is_empty<S: StoreRead + ?Sized>(&self, store: &S) -> Result<bool> {
        self.0.is_empty(store)
    }
    /// Request bounded disposal, preserving any still-pinned descendants.
    pub fn dispose<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<()> {
        self.0.dispose(store)
    }
    pub fn range<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<K>> {
        self.0.keys(store, lower, upper, limit)
    }
}
impl<K: Codec + Ord> Codec for Set<K> {
    const CONTRACT: cdk_rsx_store::codec::ContractId = <Map<K, ()> as Codec>::CONTRACT;
    const SCHEMA: u64 = <Map<K, ()> as Codec>::SCHEMA;
    const MAX_SIZE: usize = ResourceId::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = <Map<K, ()> as Codec>::FIXED_SIZE;
    const OBJECT_ALIGN: usize = <Map<K, ()> as Codec>::OBJECT_ALIGN;
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId =
        <Map<K, ()> as Codec>::OBJECT_CONTRACT;
    const REFERENCE_DEPTH: Option<u32> = <Map<K, ()> as Codec>::REFERENCE_DEPTH;
    const VALIDATE: () = <Map<K, ()> as Codec>::VALIDATE;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(Map::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_object(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Ok(Self(Map::decode_object(bytes)?))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        self.0.visit_references(visitor);
    }
}

impl<K: Codec + Ord, V: Codec> FixedCodec for Map<K, V> {
    const SIZE: usize = ResourceId::MAX_SIZE;
}
impl<K: Codec + Ord> FixedCodec for Set<K> {
    const SIZE: usize = ResourceId::MAX_SIZE;
}
