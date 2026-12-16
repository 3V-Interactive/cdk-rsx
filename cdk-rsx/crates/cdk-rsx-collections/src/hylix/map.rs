//! An ordered B-tree with bounded initialized nodes and packed live records.
//!
//! Nodes are ordinary allocations from the shared stable arena, not Store
//! objects. The initialized prefix holds a header, contiguous live keys, live
//! values, then branch-only child identities. One scoped read obtains a node;
//! mutations move packed planes without decoding unchanged owners. Retirement
//! and bulk conversion decode the owners they consume. Spare allocation bytes
//! never contain live owners and are neither decoded nor rewritten.
use super::{Edit, Read, must};
use cdk_rsx_engine_hylix::{
    Block, Codec, Error, HylixValue, Result, Storage, with_storage, with_storage_read,
};
use core::{
    cmp::Ordering,
    marker::PhantomData,
    ops::{Bound, RangeBounds},
};

#[path = "map_build.rs"]
pub(super) mod build;

#[cfg(test)]
#[path = "map_decode_tests.rs"]
mod decode_tests;

const NODE_HEADER: usize = 8;
// Leave room for the arena's 16-byte allocation header in a single initialized
// 4KiB combined read. Very large row codecs still use a three-key minimum.
const TARGET_NODE: usize = 4096 - 16;

/// Key ordering may read an immutable stable payload through the already
/// borrowed provider. It must not reenter the scoped storage context.
pub trait Key<Q: ?Sized = Self>: HylixValue {
    fn compare(&self, other: &Q, storage: &dyn Storage) -> Ordering;
}
impl<T: HylixValue + Ord> Key<T> for T {
    fn compare(&self, other: &T, _: &dyn Storage) -> Ordering {
        self.cmp(other)
    }
}

/// Bounds that a read-only iterator can discard without losing a stable owner.
/// Standard ranges accept borrowed keys, copied keys or no endpoints. For a
/// custom `RangeBounds<K>`, pass `(bounds.start_bound(), bounds.end_bound())`
/// to borrow its endpoints, or implement this trait if it owns no resources.
pub trait KeyRangeBounds<K>: RangeBounds<K> {}

impl<K> KeyRangeBounds<K> for core::ops::RangeFull {}
impl<'a, K> KeyRangeBounds<K> for (Bound<&'a K>, Bound<&'a K>) {}
impl<K: Copy> KeyRangeBounds<K> for (Bound<K>, Bound<K>) {}

macro_rules! key_ranges {
    ($($module:ident::$range:ident),* $(,)?) => {$(
        impl<K> KeyRangeBounds<K> for core::$module::$range<&K> {}
        impl<K: Copy> KeyRangeBounds<K> for core::$module::$range<K> {}
    )*};
}
key_ranges!(
    ops::Range,
    ops::RangeInclusive,
    ops::RangeFrom,
    ops::RangeTo,
    ops::RangeToInclusive,
    range::Range,
    range::RangeInclusive,
    range::RangeFrom,
    range::RangeToInclusive,
);

/// A unique owning B-tree carrier. Its root and count are part of its owner's
/// fixed record and change through that owner's write guard.
pub struct Map<K: HylixValue, V: HylixValue> {
    root: Block,
    len: u64,
    marker: PhantomData<fn() -> (K, V)>,
}
struct EncodedNode {
    bytes: std::vec::Vec<u8>,
    count: usize,
    leaf: bool,
}
struct Insertion {
    block: Block,
    node: EncodedNode,
    index: usize,
}
struct Promotion {
    entry: std::vec::Vec<u8>,
    right: Block,
}
struct Node<K, V> {
    entries: std::vec::Vec<(K, V)>,
    children: std::vec::Vec<Block>,
}
impl<K, V> Node<K, V> {
    fn leaf() -> Self {
        Self {
            entries: std::vec::Vec::new(),
            children: std::vec::Vec::new(),
        }
    }
    fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

impl<K: HylixValue, V: HylixValue> Default for Map<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: HylixValue, V: HylixValue> Map<K, V> {
    const CAPACITY: usize = {
        let entry = K::SIZE
            .checked_add(V::SIZE)
            .expect("stable map record overflow")
            .checked_add(Block::SIZE)
            .expect("stable map record overflow");
        let ideal = (TARGET_NODE - NODE_HEADER - Block::SIZE) / entry;
        let bounded = if ideal < 3 {
            3
        } else if ideal > 31 {
            31
        } else {
            ideal
        };
        if bounded % 2 == 0 {
            bounded - 1
        } else {
            bounded
        }
    };
    const DEGREE: usize = (Self::CAPACITY + 1) / 2;
    const NODE_SIZE: usize =
        NODE_HEADER + Self::CAPACITY * (K::SIZE + V::SIZE) + (Self::CAPACITY + 1) * Block::SIZE;

    pub const fn new() -> Self {
        Self {
            root: Block::NULL,
            len: 0,
            marker: PhantomData,
        }
    }
    pub fn len(&self) -> usize {
        usize::try_from(self.len).expect("stable map length exceeds usize")
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// Compiled node geometry for workload/source receipts.
    pub const fn node_bytes() -> usize {
        Self::NODE_SIZE
    }
    pub const fn node_keys() -> usize {
        Self::CAPACITY
    }

    fn read_encoded(storage: &dyn Storage, block: Block) -> Result<EncodedNode> {
        let mut encoded = None;
        storage.read_with(block, 0, Self::NODE_SIZE, &mut |bytes| {
            let (count, leaf) = Self::header(bytes)?;
            encoded = Some(EncodedNode {
                bytes: bytes[..Self::encoded_size(count, leaf)].to_vec(),
                count,
                leaf,
            });
            Ok(())
        })?;
        Ok(encoded.expect("Storage::read_with must call its visitor"))
    }
    fn header(bytes: &[u8]) -> Result<(usize, bool)> {
        let count = u16::from_le_bytes(bytes[..2].try_into().unwrap()) as usize;
        if count > Self::CAPACITY || bytes[2] > 1 {
            return Err(Error::Corrupt("stable map node"));
        }
        Ok((count, bytes[2] == 1))
    }
    fn encoded_size(count: usize, leaf: bool) -> usize {
        Self::children_at(count) + if leaf { 0 } else { (count + 1) * Block::SIZE }
    }
    fn key_offset(index: usize) -> usize {
        NODE_HEADER + index * K::SIZE
    }
    fn value_offset(count: usize, index: usize) -> usize {
        NODE_HEADER + count * K::SIZE + index * V::SIZE
    }
    fn children_at(count: usize) -> usize {
        NODE_HEADER + count * (K::SIZE + V::SIZE)
    }
    fn key_in(bytes: &[u8], index: usize) -> Result<K> {
        let at = Self::key_offset(index);
        K::decode(&bytes[at..at + K::SIZE])
    }
    fn key_at(node: &EncodedNode, index: usize) -> Result<K> {
        Self::key_in(&node.bytes, index)
    }
    fn value_in(bytes: &[u8], count: usize, index: usize) -> Result<V> {
        let at = Self::value_offset(count, index);
        V::decode(&bytes[at..at + V::SIZE])
    }
    fn value_at(node: &EncodedNode, index: usize) -> Result<V> {
        Self::value_in(&node.bytes, node.count, index)
    }
    fn child_in(bytes: &[u8], count: usize, leaf: bool, index: usize) -> Result<Option<Block>> {
        if leaf {
            return Ok(None);
        }
        let at = Self::children_at(count) + index * Block::SIZE;
        let child = Block::decode(&bytes[at..at + Block::SIZE])?;
        if child.is_null() {
            return Err(Error::Corrupt("stable map child"));
        }
        Ok(Some(child))
    }
    fn child_at(node: &EncodedNode, index: usize) -> Result<Option<Block>> {
        Self::child_in(&node.bytes, node.count, node.leaf, index)
    }
    fn search_in(
        bytes: &[u8],
        count: usize,
        compare: &impl Fn(&K) -> Ordering,
    ) -> Result<core::result::Result<usize, usize>> {
        let (mut low, mut high) = (0, count);
        while low < high {
            let middle = low + (high - low) / 2;
            match compare(&Self::key_in(bytes, middle)?) {
                Ordering::Less => low = middle + 1,
                Ordering::Greater => high = middle,
                Ordering::Equal => return Ok(Ok(middle)),
            }
        }
        Ok(Err(low))
    }
    fn search(
        node: &EncodedNode,
        compare: &impl Fn(&K) -> Ordering,
    ) -> Result<core::result::Result<usize, usize>> {
        Self::search_in(&node.bytes, node.count, compare)
    }
    fn read_node(storage: &dyn Storage, block: Block) -> Result<Node<K, V>> {
        let mut node = None;
        storage.read_with(block, 0, Self::NODE_SIZE, &mut |bytes| {
            let (count, leaf) = Self::header(bytes)?;
            node = Some(Self::decode_node(bytes, count, leaf)?);
            Ok(())
        })?;
        Ok(node.expect("Storage::read_with must call its visitor"))
    }
    fn decode_node(bytes: &[u8], count: usize, leaf: bool) -> Result<Node<K, V>> {
        let mut node = Node {
            entries: std::vec::Vec::with_capacity(count),
            children: std::vec::Vec::with_capacity(if leaf { 0 } else { count + 1 }),
        };
        if !leaf {
            for index in 0..=count {
                node.children
                    .push(Self::child_in(bytes, count, leaf, index)?.unwrap());
            }
        }
        for index in 0..count {
            node.entries.push((
                Self::key_in(bytes, index)?,
                Self::value_in(bytes, count, index)?,
            ));
        }
        Ok(node)
    }
    fn write_node(storage: &mut dyn Storage, block: Block, node: &Node<K, V>) -> Result<()> {
        assert!(node.entries.len() <= Self::CAPACITY);
        assert!(node.is_leaf() || node.children.len() == node.entries.len() + 1);
        let count = node.entries.len();
        let mut bytes = std::vec![0; Self::encoded_size(count, node.is_leaf())];
        bytes[..2].copy_from_slice(&(count as u16).to_le_bytes());
        bytes[2] = u8::from(node.is_leaf());
        for (i, child) in node.children.iter().enumerate() {
            let at = Self::children_at(count) + i * Block::SIZE;
            child.encode(&mut bytes[at..at + Block::SIZE]);
        }
        for (i, (key, value)) in node.entries.iter().enumerate() {
            let key_at = Self::key_offset(i);
            let value_at = Self::value_offset(count, i);
            key.encode(&mut bytes[key_at..key_at + K::SIZE]);
            value.encode(&mut bytes[value_at..value_at + V::SIZE]);
        }
        storage.write(block, 0, &bytes)
    }
    fn allocate_node(storage: &mut dyn Storage, node: &Node<K, V>) -> Result<Block> {
        let block = storage.allocate(Self::NODE_SIZE as u64)?;
        Self::write_node(storage, block, node)?;
        Ok(block)
    }
    fn empty_encoded(leaf: bool) -> EncodedNode {
        let mut node = EncodedNode {
            bytes: std::vec![0; Self::encoded_size(0, leaf)],
            count: 0,
            leaf,
        };
        node.bytes[2] = u8::from(leaf);
        node
    }
    fn write_encoded(storage: &mut dyn Storage, block: Block, node: &EncodedNode) -> Result<()> {
        debug_assert!(node.count <= Self::CAPACITY);
        debug_assert_eq!(node.bytes.len(), Self::encoded_size(node.count, node.leaf));
        storage.write(block, 0, &node.bytes)
    }
    fn allocate_encoded(storage: &mut dyn Storage, node: &EncodedNode) -> Result<Block> {
        let block = storage.allocate(Self::NODE_SIZE as u64)?;
        Self::write_encoded(storage, block, node)?;
        Ok(block)
    }
    /// Open one entry and, for branches, its right-child slot. Move the later
    /// planes first: their count-dependent destinations overlap the old planes.
    /// Encoded copies transfer existing owners without retain/retire or decoding.
    fn open_entry(node: &mut EncodedNode, index: usize) {
        let old = node.count;
        // One extra entry exists only in the transient workspace, immediately
        // before bottom-up splitting. Persisted nodes never exceed CAPACITY.
        assert!(old <= Self::CAPACITY && index <= old);
        let count = old + 1;
        node.bytes.resize(Self::encoded_size(count, node.leaf), 0);
        if !node.leaf {
            let from = Self::children_at(old);
            let to = Self::children_at(count);
            node.bytes.copy_within(
                from + (index + 1) * Block::SIZE..from + (old + 1) * Block::SIZE,
                to + (index + 2) * Block::SIZE,
            );
            node.bytes
                .copy_within(from..from + (index + 1) * Block::SIZE, to);
        }
        let from = Self::value_offset(old, 0);
        let to = Self::value_offset(count, 0);
        node.bytes.copy_within(
            from + index * V::SIZE..from + old * V::SIZE,
            to + (index + 1) * V::SIZE,
        );
        node.bytes.copy_within(from..from + index * V::SIZE, to);
        node.bytes.copy_within(
            Self::key_offset(index)..Self::key_offset(old),
            Self::key_offset(index + 1),
        );
        node.count = count;
        node.bytes[..2].copy_from_slice(&(count as u16).to_le_bytes());
    }
    fn encode_entry(node: &mut EncodedNode, index: usize, key: &K, value: &V) {
        let at = Self::key_offset(index);
        node.bytes[at..at + K::SIZE].fill(0);
        key.encode(&mut node.bytes[at..at + K::SIZE]);
        let at = Self::value_offset(node.count, index);
        node.bytes[at..at + V::SIZE].fill(0);
        value.encode(&mut node.bytes[at..at + V::SIZE]);
    }
    /// Keep an initialized prefix of entries after a split. Removed bytes no
    /// longer represent owners; their exact encodings already moved elsewhere.
    fn truncate_encoded(node: &mut EncodedNode, count: usize) {
        assert!(count <= node.count);
        let from = Self::value_offset(node.count, 0);
        let to = Self::value_offset(count, 0);
        node.bytes.copy_within(from..from + count * V::SIZE, to);
        if !node.leaf {
            let from = Self::children_at(node.count);
            let to = Self::children_at(count);
            node.bytes
                .copy_within(from..from + (count + 1) * Block::SIZE, to);
        }
        node.count = count;
        node.bytes.truncate(Self::encoded_size(count, node.leaf));
        node.bytes[..2].copy_from_slice(&(count as u16).to_le_bytes());
    }
    /// Removal used to decode every child identity with its owners. Preserve
    /// that validation before moving a branch, without materializing its rows.
    fn read_remove_node(storage: &dyn Storage, block: Block) -> Result<EncodedNode> {
        let node = Self::read_encoded(storage, block)?;
        if !node.leaf {
            for index in 0..=node.count {
                Self::child_at(&node, index)?;
            }
        }
        Ok(node)
    }
    fn copy_entry(source: &EncodedNode, from: usize, target: &mut EncodedNode, to: usize) {
        let source_at = Self::key_offset(from);
        let target_at = Self::key_offset(to);
        target.bytes[target_at..target_at + K::SIZE]
            .copy_from_slice(&source.bytes[source_at..source_at + K::SIZE]);
        let source_at = Self::value_offset(source.count, from);
        let target_at = Self::value_offset(target.count, to);
        target.bytes[target_at..target_at + V::SIZE]
            .copy_from_slice(&source.bytes[source_at..source_at + V::SIZE]);
    }
    fn copy_child(source: &EncodedNode, from: usize, target: &mut EncodedNode, to: usize) {
        let source_at = Self::children_at(source.count) + from * Block::SIZE;
        let target_at = Self::children_at(target.count) + to * Block::SIZE;
        target.bytes[target_at..target_at + Block::SIZE]
            .copy_from_slice(&source.bytes[source_at..source_at + Block::SIZE]);
    }
    /// Close an entry and one branch child. Shrinking moves the earlier planes
    /// first, so their old source bytes cannot be overwritten by the next plane.
    /// The removed owner has already moved to its destination or return value.
    fn close_entry(node: &mut EncodedNode, index: usize, child: usize) {
        let old = node.count;
        assert!(index < old && (node.leaf || child <= old));
        let count = old - 1;
        node.bytes.copy_within(
            Self::key_offset(index + 1)..Self::key_offset(old),
            Self::key_offset(index),
        );
        let from = Self::value_offset(old, 0);
        let to = Self::value_offset(count, 0);
        node.bytes.copy_within(from..from + index * V::SIZE, to);
        node.bytes.copy_within(
            from + (index + 1) * V::SIZE..from + old * V::SIZE,
            to + index * V::SIZE,
        );
        if !node.leaf {
            let from = Self::children_at(old);
            let to = Self::children_at(count);
            node.bytes.copy_within(from..from + child * Block::SIZE, to);
            node.bytes.copy_within(
                from + (child + 1) * Block::SIZE..from + (old + 1) * Block::SIZE,
                to + child * Block::SIZE,
            );
        }
        node.count = count;
        node.bytes.truncate(Self::encoded_size(count, node.leaf));
        node.bytes[..2].copy_from_slice(&(count as u16).to_le_bytes());
    }
    /// Append a separator and its right sibling to a left node. The children
    /// and values move outward before extending keys into their former bytes.
    fn merge_encoded(
        left: &mut EncodedNode,
        parent: &EncodedNode,
        index: usize,
        right: &EncodedNode,
    ) {
        let old = left.count;
        let count = old + 1 + right.count;
        assert!(count <= Self::CAPACITY && left.leaf == right.leaf);
        left.bytes.resize(Self::encoded_size(count, left.leaf), 0);
        if !left.leaf {
            let from = Self::children_at(old);
            let to = Self::children_at(count);
            left.bytes
                .copy_within(from..from + (old + 1) * Block::SIZE, to);
            let from = Self::children_at(right.count);
            let to = to + (old + 1) * Block::SIZE;
            left.bytes[to..to + (right.count + 1) * Block::SIZE]
                .copy_from_slice(&right.bytes[from..]);
        }
        let from = Self::value_offset(old, 0);
        let to = Self::value_offset(count, 0);
        left.bytes.copy_within(from..from + old * V::SIZE, to);
        let from = Self::value_offset(right.count, 0);
        let to = Self::value_offset(count, old + 1);
        left.bytes[to..to + right.count * V::SIZE]
            .copy_from_slice(&right.bytes[from..from + right.count * V::SIZE]);
        let to = Self::key_offset(old + 1);
        left.bytes[to..to + right.count * K::SIZE]
            .copy_from_slice(&right.bytes[NODE_HEADER..Self::key_offset(right.count)]);
        left.count = count;
        left.bytes[..2].copy_from_slice(&(count as u16).to_le_bytes());
        Self::copy_entry(parent, index, left, old);
    }
    fn locate_by(
        &self,
        storage: &dyn Storage,
        compare: &impl Fn(&K) -> Ordering,
    ) -> Result<Option<(V, Block, u64)>> {
        Self::locate_from(storage, self.root, compare)
    }
    fn locate_from(
        storage: &dyn Storage,
        mut block: Block,
        compare: &impl Fn(&K) -> Ordering,
    ) -> Result<Option<(V, Block, u64)>> {
        while !block.is_null() {
            let mut found = None;
            let mut next = Block::NULL;
            storage.read_with(block, 0, Self::NODE_SIZE, &mut |bytes| {
                let (count, leaf) = Self::header(bytes)?;
                match Self::search_in(bytes, count, compare)? {
                    Ok(index) => {
                        found = Some((
                            Self::value_in(bytes, count, index)?,
                            block,
                            Self::value_offset(count, index) as u64,
                        ))
                    }
                    Err(index) => {
                        next = Self::child_in(bytes, count, leaf, index)?.unwrap_or(Block::NULL)
                    }
                }
                Ok(())
            })?;
            if found.is_some() {
                return Ok(found);
            }
            block = next;
        }
        Ok(None)
    }
    fn contains_from(
        storage: &dyn Storage,
        mut block: Block,
        compare: &impl Fn(&K) -> Ordering,
    ) -> Result<bool> {
        // Keep the normal value-read path independent of presence specialization.
        // Header, key search and child validation still use the same primitives.
        while !block.is_null() {
            let mut found = false;
            let mut next = Block::NULL;
            storage.read_with(block, 0, Self::NODE_SIZE, &mut |bytes| {
                let (count, leaf) = Self::header(bytes)?;
                match Self::search_in(bytes, count, compare)? {
                    Ok(_) => found = true,
                    Err(index) => {
                        next = Self::child_in(bytes, count, leaf, index)?.unwrap_or(Block::NULL)
                    }
                }
                Ok(())
            })?;
            if found {
                return Ok(true);
            }
            block = next;
        }
        Ok(false)
    }
    /// Test primary identity with a comparison, without decoding the value.
    /// Node headers, search keys and child identities are still validated.
    /// An explicit value read is required to validate value codec bytes.
    pub fn contains_by(&self, compare: impl Fn(&K) -> Ordering) -> bool {
        must(with_storage_read(|storage| {
            Self::contains_from(storage, self.root, &compare)
        }))
    }
    pub fn get_by(&self, compare: impl Fn(&K) -> Ordering) -> Option<Read<'_, V>> {
        must(with_storage_read(|storage| {
            self.locate_by(storage, &compare)
        }))
        .map(|(value, _, _)| Read::new(value))
    }
    pub fn get_mut_by(&mut self, compare: impl Fn(&K) -> Ordering) -> Option<Edit<'_, V>> {
        must(with_storage_read(|storage| {
            self.locate_by(storage, &compare)
        }))
        .map(|(value, block, at)| Edit::new(value, block, at))
    }
    pub fn clear(&mut self) {
        must(with_storage(|storage| {
            Self::retire_tree(storage, self.root)
        }));
        self.root = Block::NULL;
        self.len = 0;
    }
    fn retire_tree(storage: &mut dyn Storage, block: Block) -> Result<()> {
        if block.is_null() {
            return Ok(());
        }
        let node = Self::read_node(storage, block)?;
        for child in node.children {
            Self::retire_tree(storage, child)?;
        }
        for (key, value) in node.entries {
            key.retire(storage)?;
            value.retire(storage)?;
        }
        storage.deallocate(block)
    }
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter::new(self)
    }
    pub fn keys(&self) -> impl Iterator<Item = Read<'_, K>> {
        self.iter().map(|(key, _)| key)
    }
    pub fn values(&self) -> impl Iterator<Item = Read<'_, V>> {
        self.iter().map(|(_, value)| value)
    }
}

impl<K: HylixValue, V: HylixValue> Map<K, V> {
    pub fn get<Q: ?Sized>(&self, key: &Q) -> Option<Read<'_, V>>
    where
        K: Key<Q>,
    {
        must(with_storage_read(|storage| {
            self.locate_by(storage, &|saved| saved.compare(key, storage))
        }))
        .map(|(value, _, _)| Read::new(value))
    }
    pub fn get_mut<Q: ?Sized>(&mut self, key: &Q) -> Option<Edit<'_, V>>
    where
        K: Key<Q>,
    {
        must(with_storage_read(|storage| {
            self.locate_by(storage, &|saved| saved.compare(key, storage))
        }))
        .map(|(value, block, at)| Edit::new(value, block, at))
    }
    pub fn contains_key<Q: ?Sized>(&self, key: &Q) -> bool
    where
        K: Key<Q>,
    {
        self.get(key).is_some()
    }
}
impl<K: Key<K>, V: HylixValue> Map<K, V> {
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        must(with_storage(|storage| self.insert_in(storage, key, value)))
    }
    fn insert_in(&mut self, storage: &mut dyn Storage, key: K, value: V) -> Result<Option<V>> {
        if self.root.is_null() {
            let mut node = Self::empty_encoded(true);
            Self::open_entry(&mut node, 0);
            Self::encode_entry(&mut node, 0, &key, &value);
            self.root = Self::allocate_encoded(storage, &node)?;
            self.len = 1;
            return Ok(None);
        }
        let mut path = std::vec::Vec::new();
        let mut existing = None;
        Self::insertion_path(storage, self.root, &key, &mut path, &mut existing)?;
        if let Some((old, block, at)) = existing {
            key.retire(storage)?;
            cdk_rsx_engine_hylix::write_value(storage, block, at, &value)?;
            return Ok(Some(old));
        }
        let len = self.len.checked_add(1).ok_or(Error::Overflow)?;
        let mut promotion: Option<Promotion> = None;
        // The read-only search retained the leaf and only the ancestors that
        // must receive a split. Every provider loan has ended before mutation.
        for Insertion {
            block,
            mut node,
            index,
        } in path
        {
            Self::open_entry(&mut node, index);
            if let Some(promoted) = promotion.take() {
                Self::place_promotion(&mut node, index, &promoted);
            } else {
                debug_assert!(node.leaf);
                Self::encode_entry(&mut node, index, &key, &value);
            }
            if node.count <= Self::CAPACITY {
                Self::write_encoded(storage, block, &node)?;
                self.len = len;
                return Ok(None);
            }
            promotion = Some(Self::split_overflow(storage, block, node)?);
        }
        let promoted = promotion.expect("a split above the original root needs a new root");
        let mut root = Self::empty_encoded(false);
        self.root
            .encode(&mut root.bytes[NODE_HEADER..NODE_HEADER + Block::SIZE]);
        Self::open_entry(&mut root, 0);
        Self::place_promotion(&mut root, 0, &promoted);
        self.root = Self::allocate_encoded(storage, &root)?;
        self.len = len;
        Ok(None)
    }

    /// Search each node once. On a miss, copy the leaf and then the necessary
    /// split suffix while unwinding still-valid immutable provider loans. A
    /// nonfull node absorbs its child's split, so higher ancestors need no copy.
    /// A replacement copies no node and leaves `path` allocation-free.
    fn insertion_path(
        storage: &dyn Storage,
        block: Block,
        key: &K,
        path: &mut std::vec::Vec<Insertion>,
        existing: &mut Option<(V, Block, u64)>,
    ) -> Result<()> {
        // The displaced value has one caller-owned slot, even for a very wide
        // codec; recursive search frames carry only its mutable reference.
        storage.read_with(block, 0, Self::NODE_SIZE, &mut |bytes| {
            let (count, leaf) = Self::header(bytes)?;
            let index = match Self::search_in(bytes, count, &|saved| saved.compare(key, storage))? {
                Ok(index) => {
                    *existing = Some((
                        Self::value_in(bytes, count, index)?,
                        block,
                        Self::value_offset(count, index) as u64,
                    ));
                    return Ok(());
                }
                Err(index) => index,
            };
            if let Some(child) = Self::child_in(bytes, count, leaf, index)? {
                Self::insertion_path(storage, child, key, path, existing)?;
            }
            if existing.is_none()
                && path
                    .last()
                    .is_none_or(|entry| entry.node.count == Self::CAPACITY)
            {
                path.push(Insertion {
                    block,
                    index,
                    node: EncodedNode {
                        bytes: bytes[..Self::encoded_size(count, leaf)].to_vec(),
                        count,
                        leaf,
                    },
                });
            }
            Ok(())
        })
    }

    fn place_promotion(node: &mut EncodedNode, index: usize, promoted: &Promotion) {
        let at = Self::key_offset(index);
        node.bytes[at..at + K::SIZE].copy_from_slice(&promoted.entry[..K::SIZE]);
        let at = Self::value_offset(node.count, index);
        node.bytes[at..at + V::SIZE].copy_from_slice(&promoted.entry[K::SIZE..]);
        let at = Self::children_at(node.count) + (index + 1) * Block::SIZE;
        promoted.right.encode(&mut node.bytes[at..at + Block::SIZE]);
    }

    fn split_overflow(
        storage: &mut dyn Storage,
        block: Block,
        mut left: EncodedNode,
    ) -> Result<Promotion> {
        debug_assert_eq!(left.count, Self::CAPACITY + 1);
        let middle = Self::DEGREE;
        let right_count = left.count - middle - 1;
        let mut right = Self::empty_encoded(left.leaf);
        right
            .bytes
            .resize(Self::encoded_size(right_count, left.leaf), 0);
        right.count = right_count;
        right.bytes[..2].copy_from_slice(&(right_count as u16).to_le_bytes());
        right.bytes[NODE_HEADER..Self::key_offset(right_count)].copy_from_slice(
            &left.bytes[Self::key_offset(middle + 1)..Self::key_offset(left.count)],
        );
        let from = Self::value_offset(left.count, middle + 1);
        let to = Self::value_offset(right_count, 0);
        right.bytes[to..to + right_count * V::SIZE]
            .copy_from_slice(&left.bytes[from..from + right_count * V::SIZE]);
        if !left.leaf {
            let from = Self::children_at(left.count) + (middle + 1) * Block::SIZE;
            let to = Self::children_at(right_count);
            right.bytes[to..].copy_from_slice(&left.bytes[from..]);
        }
        let mut entry = std::vec![0; K::SIZE + V::SIZE];
        let from = Self::key_offset(middle);
        entry[..K::SIZE].copy_from_slice(&left.bytes[from..from + K::SIZE]);
        let from = Self::value_offset(left.count, middle);
        entry[K::SIZE..].copy_from_slice(&left.bytes[from..from + V::SIZE]);
        let right = Self::allocate_encoded(storage, &right)?;
        Self::truncate_encoded(&mut left, middle);
        Self::write_encoded(storage, block, &left)?;
        Ok(Promotion { entry, right })
    }
    pub fn remove<Q: ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Key<Q>,
    {
        self.remove_entry(key).map(|(key, value)| {
            must(with_storage(|storage| key.retire(storage)));
            value
        })
    }
    pub fn remove_entry<Q: ?Sized>(&mut self, key: &Q) -> Option<(K, V)>
    where
        K: Key<Q>,
    {
        must(with_storage(|storage| {
            if self.root.is_null() {
                return Ok(None);
            }
            let mut root = Self::read_remove_node(storage, self.root)?;
            let removed = Self::remove_from(storage, self.root, &mut root, key)?;
            self.collapse_root(storage, &root)?;
            if removed.is_some() {
                self.len -= 1;
            }
            Ok(removed)
        }))
    }
    fn collapse_root(&mut self, storage: &mut dyn Storage, root: &EncodedNode) -> Result<()> {
        if root.count == 0 {
            let old = self.root;
            self.root = Self::child_at(root, 0)?.unwrap_or(Block::NULL);
            storage.deallocate(old)?;
        }
        Ok(())
    }
    fn remove_from<Q: ?Sized>(
        storage: &mut dyn Storage,
        block: Block,
        node: &mut EncodedNode,
        key: &Q,
    ) -> Result<Option<(K, V)>>
    where
        K: Key<Q>,
    {
        match Self::search(node, &|saved| saved.compare(key, storage))? {
            Ok(index) if node.leaf => {
                let removed = (Self::key_at(node, index)?, Self::value_at(node, index)?);
                Self::close_entry(node, index, index + 1);
                Self::write_encoded(storage, block, node)?;
                Ok(Some(removed))
            }
            Ok(index) => {
                let left_block = Self::child_at(node, index)?.unwrap();
                let mut left = Self::read_remove_node(storage, left_block)?;
                if left.count >= Self::DEGREE {
                    let removed = (Self::key_at(node, index)?, Self::value_at(node, index)?);
                    Self::take_edge(storage, left_block, &mut left, false, &mut |edge, at| {
                        Self::copy_entry(edge, at, node, index);
                        Ok(())
                    })?;
                    Self::write_encoded(storage, block, node)?;
                    return Ok(Some(removed));
                }
                let right_block = Self::child_at(node, index + 1)?.unwrap();
                let mut right = Self::read_remove_node(storage, right_block)?;
                if right.count >= Self::DEGREE {
                    let removed = (Self::key_at(node, index)?, Self::value_at(node, index)?);
                    Self::take_edge(storage, right_block, &mut right, true, &mut |edge, at| {
                        Self::copy_entry(edge, at, node, index);
                        Ok(())
                    })?;
                    Self::write_encoded(storage, block, node)?;
                    return Ok(Some(removed));
                }
                Self::merge_encoded(&mut left, node, index, &right);
                Self::close_entry(node, index, index + 1);
                Self::write_encoded(storage, left_block, &left)?;
                Self::write_encoded(storage, block, node)?;
                storage.deallocate(right_block)?;
                Self::remove_from(storage, left_block, &mut left, key)
            }
            Err(_) if node.leaf => Ok(None),
            Err(index) => {
                let child = Self::read_remove_node(storage, Self::child_at(node, index)?.unwrap())?;
                let (child_block, mut child) =
                    Self::strengthen_child(storage, block, node, index, child)?;
                Self::remove_from(storage, child_block, &mut child, key)
            }
        }
    }
    /// Before descent, give a minimum-sized child an extra entry by rotation or
    /// merging. Exact encodings move between the already initialized workspaces.
    fn strengthen_child(
        storage: &mut dyn Storage,
        parent_block: Block,
        parent: &mut EncodedNode,
        index: usize,
        mut child: EncodedNode,
    ) -> Result<(Block, EncodedNode)> {
        let child_block = Self::child_at(parent, index)?.unwrap();
        if child.count >= Self::DEGREE {
            return Ok((child_block, child));
        }
        let left = if index > 0 {
            let left_block = Self::child_at(parent, index - 1)?.unwrap();
            let mut left = Self::read_remove_node(storage, left_block)?;
            if left.count >= Self::DEGREE {
                Self::open_entry(&mut child, 0);
                Self::copy_entry(parent, index - 1, &mut child, 0);
                Self::copy_entry(&left, left.count - 1, parent, index - 1);
                if !left.leaf {
                    // open_entry leaves child zero in place and opens child
                    // one; a left rotation instead prepends the moved child.
                    let at = Self::children_at(child.count);
                    child
                        .bytes
                        .copy_within(at..at + Block::SIZE, at + Block::SIZE);
                    Self::copy_child(&left, left.count, &mut child, 0);
                }
                let last = left.count - 1;
                Self::close_entry(&mut left, last, last + 1);
                Self::write_encoded(storage, left_block, &left)?;
                Self::write_encoded(storage, child_block, &child)?;
                Self::write_encoded(storage, parent_block, parent)?;
                return Ok((child_block, child));
            }
            Some((left_block, left))
        } else {
            None
        };
        let right = if index < parent.count {
            let right_block = Self::child_at(parent, index + 1)?.unwrap();
            let mut right = Self::read_remove_node(storage, right_block)?;
            if right.count >= Self::DEGREE {
                let last = child.count;
                Self::open_entry(&mut child, last);
                Self::copy_entry(parent, index, &mut child, last);
                Self::copy_entry(&right, 0, parent, index);
                if !right.leaf {
                    Self::copy_child(&right, 0, &mut child, last + 1);
                }
                Self::close_entry(&mut right, 0, 0);
                Self::write_encoded(storage, right_block, &right)?;
                Self::write_encoded(storage, child_block, &child)?;
                Self::write_encoded(storage, parent_block, parent)?;
                return Ok((child_block, child));
            }
            Some((right_block, right))
        } else {
            None
        };
        if let Some((left_block, mut left)) = left {
            Self::merge_encoded(&mut left, parent, index - 1, &child);
            Self::close_entry(parent, index - 1, index);
            Self::write_encoded(storage, left_block, &left)?;
            Self::write_encoded(storage, parent_block, parent)?;
            storage.deallocate(child_block)?;
            Ok((left_block, left))
        } else {
            let (right_block, right) = right.expect("minimum child has a sibling");
            Self::merge_encoded(&mut child, parent, index, &right);
            Self::close_entry(parent, index, index + 1);
            Self::write_encoded(storage, child_block, &child)?;
            Self::write_encoded(storage, parent_block, parent)?;
            storage.deallocate(right_block)?;
            Ok((child_block, child))
        }
    }
    /// The leaf visitor transfers one encoding to its final destination before
    /// the slot closes. Replacement separators do not materialize another owner.
    fn take_edge(
        storage: &mut dyn Storage,
        block: Block,
        node: &mut EncodedNode,
        first: bool,
        visit: &mut impl FnMut(&EncodedNode, usize) -> Result<()>,
    ) -> Result<()> {
        if node.leaf {
            let index = if first { 0 } else { node.count - 1 };
            visit(node, index)?;
            Self::close_entry(node, index, index + 1);
            return Self::write_encoded(storage, block, node);
        }
        let index = if first { 0 } else { node.count };
        let child = Self::read_remove_node(storage, Self::child_at(node, index)?.unwrap())?;
        let (child_block, mut child) = Self::strengthen_child(storage, block, node, index, child)?;
        Self::take_edge(storage, child_block, &mut child, first, visit)
    }
    pub fn first_key_value(&self) -> Option<(Read<'_, K>, Read<'_, V>)> {
        self.iter().next()
    }
    pub fn pop_first(&mut self) -> Option<(K, V)> {
        must(with_storage(|storage| {
            if self.root.is_null() {
                return Ok(None);
            }
            let mut root = Self::read_remove_node(storage, self.root)?;
            let mut removed = None;
            Self::take_edge(storage, self.root, &mut root, true, &mut |node, index| {
                removed = Some((Self::key_at(node, index)?, Self::value_at(node, index)?));
                Ok(())
            })?;
            self.collapse_root(storage, &root)?;
            self.len -= 1;
            Ok(removed)
        }))
    }
    /// Iterate over entries in order. Borrow owning endpoints with `&low..&high`.
    ///
    /// ```compile_fail,E0277
    /// use cdk_rsx_collections::hylix::{Map, String};
    /// fn scan(map: &Map<String, u64>, low: String, high: String) {
    ///     map.range(low..high).count();
    /// }
    /// ```
    pub fn range<R: KeyRangeBounds<K>>(&self, bounds: R) -> Range<'_, K, V, R> {
        Range {
            inner: Iter::seek(self, bounds.start_bound()),
            bounds,
            finished: false,
        }
    }
    /// Traverse selected keys without decoding or validating their values.
    /// Node headers, search keys and child identities retain the ordinary
    /// range checks. Explicit value reads validate value codec bytes.
    /// Borrow owning endpoints as in [`Map::range`].
    ///
    /// ```compile_fail,E0277
    /// use cdk_rsx_collections::hylix::{Map, String};
    /// use core::ops::Bound::{Included, Unbounded};
    /// fn scan(map: &Map<String, u64>, low: String) {
    ///     map.range_keys((Included(low), Unbounded)).count();
    /// }
    /// ```
    pub fn range_keys<R: KeyRangeBounds<K>>(&self, bounds: R) -> impl Iterator<Item = Read<'_, K>> {
        KeyRange {
            inner: KeyIter::seek(self, bounds.start_bound()),
            bounds,
            finished: false,
        }
    }
}

impl<K: HylixValue, V: HylixValue> Codec for Map<K, V> {
    const __CODEC_POLICY: [u8; 32] =
        cdk_rsx_source_policy::source_policy!("mod.rs", "map.rs", "map_build.rs");
    const SIZE: usize = Block::SIZE + u64::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.root.encode(&mut out[..Block::SIZE]);
        self.len.encode(&mut out[Block::SIZE..]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(Error::Bounds);
        }
        let root = Block::decode(&bytes[..Block::SIZE])?;
        let len = u64::decode(&bytes[Block::SIZE..])?;
        if root.is_null() != (len == 0) {
            return Err(Error::Corrupt("stable map root"));
        }
        Ok(Self {
            root,
            len,
            marker: PhantomData,
        })
    }
}
// SAFETY: every initialized key/value is retired exactly once with its owning
// tree; the decoded carrier has no implicit Rust destructor.
unsafe impl<K: HylixValue, V: HylixValue> HylixValue for Map<K, V> {
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        Self::retire_tree(storage, self.root)
    }
}
impl<K: Key<K>, V: HylixValue> Extend<(K, V)> for Map<K, V> {
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, values: I) {
        for (key, value) in values {
            if let Some(displaced) = self.insert(key, value) {
                super::retire(displaced);
            }
        }
    }
}
impl<K: Key<K>, V: HylixValue> FromIterator<(K, V)> for Map<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(values: I) -> Self {
        let mut map = Self::new();
        map.extend(values);
        map
    }
}

struct Frame {
    node: EncodedNode,
    next: usize,
}
/// Streaming traversal retains bounded encoded bytes per tree level. Values
/// are decoded only when yielded, including early-stop and lower-bound ranges.
pub struct Iter<'a, K: HylixValue, V: HylixValue> {
    frames: std::vec::Vec<Frame>,
    remaining: usize,
    borrowed: PhantomData<&'a Map<K, V>>,
}
impl<'a, K: HylixValue, V: HylixValue> Iter<'a, K, V> {
    fn new(map: &'a Map<K, V>) -> Self {
        let mut result = Self {
            frames: std::vec::Vec::new(),
            remaining: map.len(),
            borrowed: PhantomData,
        };
        if !map.root.is_null() {
            result.descend(map.root);
        }
        result
    }
    fn descend(&mut self, mut block: Block) {
        loop {
            let node = must(with_storage_read(|storage| {
                Map::<K, V>::read_encoded(storage, block)
            }));
            let next = must(Map::<K, V>::child_at(&node, 0));
            self.frames.push(Frame { node, next: 0 });
            match next {
                Some(child) => block = child,
                None => return,
            }
        }
    }
}
impl<'a, K: Key<K>, V: HylixValue> Iter<'a, K, V> {
    fn seek(map: &'a Map<K, V>, start: Bound<&K>) -> Self {
        if matches!(start, Bound::Unbounded) {
            return Self::new(map);
        }
        let mut result = Self {
            frames: std::vec::Vec::new(),
            remaining: map.len(),
            borrowed: PhantomData,
        };
        let mut block = map.root;
        while !block.is_null() {
            let (node, index) = must(with_storage_read(|storage| {
                let node = Map::<K, V>::read_encoded(storage, block)?;
                let (Bound::Included(start_key) | Bound::Excluded(start_key)) = start else {
                    unreachable!()
                };
                let index =
                    match Map::<K, V>::search(&node, &|key| key.compare(start_key, storage))? {
                        Ok(index) => index + usize::from(matches!(start, Bound::Excluded(_))),
                        Err(index) => index,
                    };
                Ok((node, index))
            }));
            let next = must(Map::<K, V>::child_at(&node, index));
            result.frames.push(Frame { node, next: index });
            block = next.unwrap_or(Block::NULL);
        }
        result
    }
}
impl<'a, K: HylixValue, V: HylixValue> Iterator for Iter<'a, K, V> {
    type Item = (Read<'a, K>, Read<'a, V>);
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let top = self.frames.last_mut()?;
            if top.next < top.node.count {
                let index = top.next;
                let key = must(Map::<K, V>::key_at(&top.node, index));
                let value = must(Map::<K, V>::value_at(&top.node, index));
                top.next += 1;
                let child = must(Map::<K, V>::child_at(&top.node, top.next));
                if let Some(child) = child {
                    self.descend(child);
                }
                self.remaining -= 1;
                return Some((Read::new(key), Read::new(value)));
            }
            self.frames.pop();
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}
impl<K: HylixValue, V: HylixValue> ExactSizeIterator for Iter<'_, K, V> {}

/// A range starts by seeking one root-to-leaf path, without reading its prefix.
pub struct Range<'a, K: Key<K>, V: HylixValue, R: RangeBounds<K>> {
    inner: Iter<'a, K, V>,
    bounds: R,
    finished: bool,
}
impl<'a, K: Key<K>, V: HylixValue, R: RangeBounds<K>> Iterator for Range<'a, K, V, R> {
    type Item = (Read<'a, K>, Read<'a, V>);
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        let item = self.inner.next()?;
        let after = must(with_storage_read(|storage| {
            Ok(match self.bounds.end_bound() {
                Bound::Included(end) => item.0.compare(end, storage) == Ordering::Greater,
                Bound::Excluded(end) => item.0.compare(end, storage) != Ordering::Less,
                Bound::Unbounded => false,
            })
        }));
        if after {
            self.finished = true;
            None
        } else {
            Some(item)
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (
            0,
            Some(if self.finished {
                0
            } else {
                self.inner.remaining
            }),
        )
    }
}

struct KeyIter<'a, K: Key<K>, V: HylixValue> {
    frames: std::vec::Vec<Frame>,
    remaining: usize,
    borrowed: PhantomData<&'a Map<K, V>>,
}
impl<'a, K: Key<K>, V: HylixValue> KeyIter<'a, K, V> {
    fn seek(map: &'a Map<K, V>, start: Bound<&K>) -> Self {
        let mut result = Self {
            frames: std::vec::Vec::new(),
            remaining: map.len(),
            borrowed: PhantomData,
        };
        if !map.root.is_null() {
            result.descend(map.root, start);
        }
        result
    }
    fn read_encoded(storage: &dyn Storage, block: Block) -> Result<EncodedNode> {
        let mut encoded = None;
        // Retain the original single provider span and its allocation checks.
        // Only our transient copy omits values: it has Map<K,()> geometry and
        // is never written to stable storage or treated as an owning map.
        storage.read_with(block, 0, Map::<K, V>::NODE_SIZE, &mut |source| {
            let (count, leaf) = Map::<K, V>::header(source)?;
            let keys_end = Map::<K, V>::key_offset(count);
            let children_start = Map::<K, V>::children_at(count);
            let end = Map::<K, V>::encoded_size(count, leaf);
            let mut bytes = std::vec::Vec::with_capacity(keys_end + (end - children_start));
            bytes.extend_from_slice(&source[..keys_end]);
            bytes.extend_from_slice(&source[children_start..end]);
            encoded = Some(EncodedNode { bytes, count, leaf });
            Ok(())
        })?;
        Ok(encoded.expect("Storage::read_with must call its visitor"))
    }
    fn descend(&mut self, mut block: Block, start: Bound<&K>) {
        loop {
            let (node, index) = must(with_storage_read(|storage| {
                let node = Self::read_encoded(storage, block)?;
                let index = match start {
                    Bound::Unbounded => 0,
                    Bound::Included(key) | Bound::Excluded(key) => {
                        match Map::<K, ()>::search(&node, &|saved| saved.compare(key, storage))? {
                            Ok(index) => index + usize::from(matches!(start, Bound::Excluded(_))),
                            Err(index) => index,
                        }
                    }
                };
                Ok((node, index))
            }));
            let next = must(Map::<K, ()>::child_at(&node, index));
            self.frames.push(Frame { node, next: index });
            match next {
                Some(child) => block = child,
                None => return,
            }
        }
    }
    fn next_key(&mut self) -> Option<Read<'a, K>> {
        loop {
            let top = self.frames.last_mut()?;
            if top.next < top.node.count {
                let key = must(Map::<K, ()>::key_at(&top.node, top.next));
                top.next += 1;
                let child = must(Map::<K, ()>::child_at(&top.node, top.next));
                if let Some(child) = child {
                    self.descend(child, Bound::Unbounded);
                }
                self.remaining -= 1;
                return Some(Read::new(key));
            }
            self.frames.pop();
        }
    }
}

struct KeyRange<'a, K: Key<K>, V: HylixValue, R: RangeBounds<K>> {
    inner: KeyIter<'a, K, V>,
    bounds: R,
    finished: bool,
}
impl<'a, K: Key<K>, V: HylixValue, R: RangeBounds<K>> Iterator for KeyRange<'a, K, V, R> {
    type Item = Read<'a, K>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        let key = self.inner.next_key()?;
        let after = must(with_storage_read(|storage| {
            Ok(match self.bounds.end_bound() {
                Bound::Included(end) => key.compare(end, storage) == Ordering::Greater,
                Bound::Excluded(end) => key.compare(end, storage) != Ordering::Less,
                Bound::Unbounded => false,
            })
        }));
        if after {
            self.finished = true;
            None
        } else {
            Some(key)
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (
            0,
            Some(if self.finished {
                0
            } else {
                self.inner.remaining
            }),
        )
    }
}

pub struct Set<T: HylixValue> {
    values: Map<T, ()>,
}
impl<T: HylixValue> Default for Set<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T: HylixValue> Set<T> {
    pub const fn new() -> Self {
        Self { values: Map::new() }
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    pub fn clear(&mut self) {
        self.values.clear();
    }
    pub fn iter(&self) -> impl Iterator<Item = Read<'_, T>> {
        self.values.keys()
    }
}
impl<T: Key<T>> Set<T> {
    pub fn insert(&mut self, value: T) -> bool {
        self.values.insert(value, ()).is_none()
    }
    pub fn remove(&mut self, value: &T) -> bool {
        self.values.remove(value).is_some()
    }
    pub fn contains(&self, value: &T) -> bool {
        self.values.contains_key(value)
    }
    pub fn first(&self) -> Option<Read<'_, T>> {
        self.iter().next()
    }
    pub fn pop_first(&mut self) -> Option<T> {
        self.values.pop_first().map(|(key, ())| key)
    }
    /// Iterate over keys in order. Borrow owning endpoints as in [`Map::range`].
    ///
    /// ```compile_fail,E0277
    /// use cdk_rsx_collections::hylix::{Set, String};
    /// fn scan(set: &Set<String>, high: String) {
    ///     set.range(..=high).count();
    /// }
    /// ```
    pub fn range<R: KeyRangeBounds<T>>(&self, bounds: R) -> impl Iterator<Item = Read<'_, T>> {
        self.values.range(bounds).map(|(key, _)| key)
    }
}
impl<T: HylixValue> Codec for Set<T> {
    const __CODEC_POLICY: [u8; 32] =
        cdk_rsx_source_policy::source_policy!("mod.rs", "map.rs", "map_build.rs");
    const SIZE: usize = Map::<T, ()>::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.values.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self {
            values: Map::decode(bytes)?,
        })
    }
}
// SAFETY: ownership is exactly the owning map's key ownership.
unsafe impl<T: HylixValue> HylixValue for Set<T> {
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.values.retire(storage)
    }
}
impl<T: Key<T>> Extend<T> for Set<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        for value in values {
            self.insert(value);
        }
    }
}
impl<T: Key<T>> FromIterator<T> for Set<T> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        let mut set = Self::new();
        set.extend(values);
        set
    }
}
