//! Private, sorted construction for a frozen source's key-preserving upgrade.
//!
//! Source cardinality plans the ordinary sorted-insertion leaf sizes. A turn holds one leaf and
//! the right branch spine; completed leaves are written once, without searches
//! or per-entry rebalancing. Each flush saves a resumable private prefix; the
//! completed target satisfies the ordinary Map occupancy invariants.
use super::*;

/// A capability for the exact payload already located by the frozen scan.
pub(crate) struct SourceEntry(Payload);

pub(crate) struct FrozenScan<K, V>(MapCursor<K, V>);
impl<K: Codec + Ord, V: Codec> FrozenScan<K, V> {
    pub(crate) fn resume(map: Map<K, V>, read: &dyn StoreRead, after: Option<&K>) -> Result<Self> {
        Ok(Self(map.cursor(
            read,
            after.map_or(Bound::Unbounded, Bound::Excluded),
        )?))
    }

    pub(crate) fn next(&mut self, read: &dyn StoreRead) -> Result<Option<(K, SourceEntry)>> {
        self.0.prepare_leaf(read)?;
        Ok(self.0.entries.pop_front().map(|entry| {
            (
                entry.key,
                SourceEntry(Payload::Stored {
                    block: self.0.slab,
                    offset: entry.offset,
                    len: entry.len,
                    refs: 0,
                }),
            )
        }))
    }

    pub(crate) fn read(
        map: Map<K, V>,
        read: &dyn StoreRead,
        cursor: &K,
        entry: Option<SourceEntry>,
    ) -> Result<V> {
        match entry {
            Some(entry) => map.read_value(read, &entry.0),
            None => map
                .get(read, cursor)?
                .ok_or(Error::Corrupt("upgrade source entry disappeared")),
        }
    }
}

struct RightBranch {
    id: NodeId,
    branch: Branch,
    dirty: bool,
}

pub(crate) struct SortedBuilder<K, V> {
    map: Map<K, V>,
    meta: ResourceMeta,
    layout: Layout,
    expected: u64,
    leaf: Option<NodeId>,
    entries: Vec<Entry<K>>,
    slab: Option<Slab>,
    spine: Vec<RightBranch>,
    dirty: bool,
}

impl<K: Codec + Ord, V: Codec> SortedBuilder<K, V> {
    pub(crate) fn resume(
        map: Map<K, V>,
        store: &mut dyn StoreWrite,
        expected: u64,
    ) -> Result<Self> {
        let meta = map.meta(store)?;
        if meta.len > expected {
            return Err(Error::Corrupt("sorted map cardinality"));
        }
        let layout = map.layout(&meta)?;
        let mut builder = Self {
            map,
            meta,
            layout,
            expected,
            leaf: None,
            entries: Vec::new(),
            slab: None,
            spine: Vec::new(),
            dirty: false,
        };
        if let Some(root) = builder.meta.root {
            let mut id = NodeId::root(root);
            for _ in 0..MAX_HEIGHT {
                match map.load(store, id, layout)? {
                    Node::Leaf { entries, next } => {
                        if next.is_some() || entries.is_empty() {
                            return Err(Error::Corrupt("sorted map right leaf"));
                        }
                        builder.leaf = Some(id);
                        builder.entries = entries;
                        builder.slab = map.slab(store, id)?;
                        return Ok(builder);
                    }
                    Node::Branch(branch) => {
                        let next = branch.child(branch.count())?;
                        builder.spine.push(RightBranch {
                            id,
                            branch,
                            dirty: false,
                        });
                        id = next;
                    }
                }
            }
            return Err(Error::Corrupt("map height"));
        }
        Ok(builder)
    }

    fn allocate_leaf(&self, store: &mut dyn StoreWrite) -> Result<NodeId> {
        let compact = self.expected <= self.layout.compact_cap as u64;
        let capacity = if compact {
            self.layout.compact_bytes
        } else {
            self.layout.leaf_bytes
        };
        let block = match self.layout.index_group {
            Some(group) => store.alloc_in(self.map.id, group, capacity as u64)?,
            None => store.alloc(self.map.id, capacity as u64)?,
        };
        // This allocation remains private until flush initializes its bytes.
        Ok(NodeId(BlockId {
            offset: block.offset | if compact { 1 } else { 2 },
            ..block
        }))
    }

    fn leaf_limit(&self) -> usize {
        let capacity = self.layout.leaf_cap as u64;
        if self.expected <= capacity {
            return self.expected as usize;
        }
        // Match ordinary sorted insertion: an overflowing c-entry leaf splits
        // c+1 entries at (c+1)/2. Each completed left leaf has that size, while
        // the final right leaf keeps the remaining entries up to capacity.
        // Keeping this topology preserves the ordinary-operation growth room.
        let left = (capacity + 1) / 2;
        let leaves = 2 + (self.expected - capacity - 1) / left;
        let completed = self.meta.len - self.entries.len() as u64;
        if completed < (leaves - 1) * left {
            left as usize
        } else {
            (self.expected - completed) as usize
        }
    }

    pub(crate) fn push(&mut self, store: &mut dyn StoreWrite, key: K, value: V) -> Result<()> {
        if self.meta.len == self.expected
            || self
                .entries
                .last()
                .is_some_and(|entry| entry.key.value >= key)
        {
            return Err(Error::Corrupt("sorted map entry order"));
        }
        let entry = Map::<K, V>::entry(key, value, self.layout)?;
        if self.expected > self.layout.compact_cap as u64 && self.layout.index_group.is_none() {
            let group = store.new_group(self.map.id, AllocationRole::Index)?;
            self.meta.aux[..2].copy_from_slice(&group.to_words());
            self.layout.index_group = Some(group);
        }
        if self.layout.index_group.is_some() && !entry.payload.is_empty() {
            self.map
                .ensure_payload_group(store, &mut self.meta, &mut self.layout)?;
        }
        for reference in &self.map.read_refs(store, &entry.payload)? {
            store.retain(self.map.id, *reference)?;
        }
        if self.leaf.is_none() {
            let leaf = self.allocate_leaf(store)?;
            self.leaf = Some(leaf);
            self.meta.root = Some(leaf.allocation());
        } else if self.entries.len() == self.leaf_limit() {
            let previous = self.leaf.unwrap();
            let next = self.allocate_leaf(store)?;
            let separator = entry.key.bytes.clone();
            self.save_leaf(store, Some(next))?;
            self.append_child(store, previous, separator, next)?;
            self.leaf = Some(next);
        }
        self.entries.push(entry);
        self.meta.len += 1;
        self.dirty = true;
        Ok(())
    }

    fn append_child(
        &mut self,
        store: &mut dyn StoreWrite,
        mut left: NodeId,
        mut separator: EncodedBytes,
        mut right: NodeId,
    ) -> Result<()> {
        for level in (0..self.spine.len()).rev() {
            let branch = &mut self.spine[level];
            branch
                .branch
                .insert(branch.branch.count(), separator, right);
            if branch.branch.count() <= self.layout.branch_cap {
                branch.dirty = true;
                return Ok(());
            }
            let (promoted, new_right) = branch.branch.split();
            self.map.save_branch(store, branch.id, &branch.branch)?;
            let node = Node::Branch(new_right);
            let id = self
                .map
                .allocate(store, &node, self.layout.branch_bytes, self.layout)?;
            left = branch.id;
            separator = promoted;
            right = id;
            let Node::Branch(new_right) = node else {
                unreachable!()
            };
            *branch = RightBranch {
                id,
                branch: new_right,
                dirty: false,
            };
        }
        if self.spine.len() + 1 >= MAX_HEIGHT {
            return Err(Error::Corrupt("map height"));
        }
        let mut branch = Branch::new(K::FIXED_SIZE, left.with_shape(right));
        branch.insert(0, separator, right);
        let node = Node::Branch(branch);
        let id = self
            .map
            .allocate(store, &node, self.layout.branch_bytes, self.layout)?;
        let Node::Branch(branch) = node else {
            unreachable!()
        };
        self.meta.root = Some(id.allocation());
        self.spine.insert(
            0,
            RightBranch {
                id,
                branch,
                dirty: false,
            },
        );
        Ok(())
    }

    fn save_leaf(&mut self, store: &mut dyn StoreWrite, next: Option<NodeId>) -> Result<()> {
        let leaf = self.leaf.ok_or(Error::Corrupt("sorted map leaf"))?;
        let completed = self.meta.len - self.entries.len() as u64;
        let reserve = if Profile::<K, V>::SLAB_RESERVE.is_none()
            && self.expected - completed > self.layout.leaf_cap as u64
            && self.entries.len() == (self.layout.leaf_cap + 1) / 2
        {
            // Ordinary sorted insertion keeps its old full-leaf payload slab
            // after splitting. Give a completed left leaf equivalent growth
            // room for uniform values without inspecting unconverted entries.
            // For heterogeneous values this is headroom from actual bytes,
            // not a claim to reproduce a future full leaf's exact capacity.
            let bytes = self.entries.iter().try_fold(0u64, |total, entry| {
                let bytes = match &entry.payload {
                    Payload::New { value, refs } => {
                        value.len() as u64 + refs.len() as u64 * ResourceId::MAX_SIZE as u64
                    }
                    Payload::Stored { len, refs, .. } => {
                        u64::from(*len) + u64::from(*refs) * ResourceId::MAX_SIZE as u64
                    }
                };
                total.checked_add(bytes).ok_or(Error::Capacity)
            })?;
            bytes
                .checked_mul(self.layout.leaf_cap as u64)
                .ok_or(Error::Capacity)?
                .div_ceil(self.entries.len() as u64)
        } else {
            0
        };
        let old = self.slab.take();
        let slab = match old {
            Some(slab) if u64::from(slab.capacity) >= reserve => Some(slab),
            _ if reserve != 0 => {
                let capacity = allocation_capacity(reserve)?;
                let block = match self.layout.payload_group {
                    Some(group) => store.alloc_in(self.map.id, group, capacity)?,
                    None => store.alloc(self.map.id, capacity)?,
                };
                Some(Slab {
                    block,
                    capacity: capacity as u32,
                })
            }
            _ => old,
        };
        let entries = core::mem::take(&mut self.entries);
        self.map.save_with_slab(
            store,
            leaf,
            &Node::Leaf { entries, next },
            slab,
            self.layout,
        )?;
        // Stored entries may point into the replaced slab. Gather/write them
        // before freeing it; save_with_slab only owns the slab passed above.
        if let Some(old) = old.filter(|old| Some(*old) != slab) {
            store.free(self.map.id, old.block)?;
        }
        Ok(())
    }

    pub(crate) fn finish(mut self, store: &mut dyn StoreWrite) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        self.save_leaf(store, None)?;
        for branch in &mut self.spine {
            if branch.dirty {
                self.map.save_branch(store, branch.id, &branch.branch)?;
                branch.dirty = false;
            }
        }
        store.set_meta(self.map.id, self.meta)?;
        self.dirty = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_store::{HybridMemory, OwnerId, Storage, Store, VecMemory, codec::BoundedString};
    use std::collections::BTreeSet;
    const OWNER: OwnerId = OwnerId(749);

    #[test]
    fn empty_session_does_not_allocate_or_publish_a_prefix() -> Result<()> {
        let mut store = Store::format(VecMemory::new())?;
        let map = store.write(OWNER, |write| Map::<u64, u64>::new(write))?;
        let before = store.stats()?;
        let revision = store.read(OWNER, |read| Ok(map.meta(read)?.revision))?;
        store.write(OWNER, |write| {
            SortedBuilder::resume(map, write, 100_000)?.finish(write)
        })?;
        assert_eq!(store.stats()?, before);
        store.read(OWNER, |read| {
            let meta = map.meta(read)?;
            assert_eq!(meta.revision, revision);
            assert_eq!(meta.aux, [0; 4]);
            assert_eq!(meta.len, 0);
            assert!(meta.root.is_none());
            Ok(())
        })
    }

    fn topology<K: Codec + Ord, V: Codec>(
        map: Map<K, V>,
        read: &dyn StoreRead,
        id: NodeId,
        root: bool,
        seen: &mut BTreeSet<BlockId>,
    ) -> Result<(usize, usize, EncodedBytes)> {
        assert!(seen.insert(id.allocation()));
        let layout = Layout::of::<K, V>();
        match map.load(read, id, layout)? {
            Node::Leaf { entries, .. } => {
                assert!(!entries.is_empty() && entries.len() <= layout.leaf_cap);
                if !root {
                    assert!(entries.len() >= layout.leaf_cap / 2);
                }
                assert!(
                    entries
                        .windows(2)
                        .all(|pair| pair[0].key.value < pair[1].key.value)
                );
                Ok((entries.len(), 1, entries[0].key.bytes.clone()))
            }
            Node::Branch(branch) => {
                assert!(branch.count() > 0 && branch.count() <= layout.branch_cap);
                if !root {
                    assert!(branch.count() >= layout.branch_cap / 2);
                }
                let mut count = 0;
                let mut height = None;
                let mut minimum = None;
                for index in 0..=branch.count() {
                    let (n, depth, key) = topology(map, read, branch.child(index)?, false, seen)?;
                    assert!(height.is_none_or(|previous| previous == depth));
                    height = Some(depth);
                    if index == 0 {
                        minimum = Some(key);
                    } else {
                        assert_eq!(branch.key(index - 1).as_slice(), key.as_slice());
                    }
                    count += n;
                }
                Ok((count, height.unwrap() + 1, minimum.unwrap()))
            }
        }
    }

    #[test]
    fn sorted_builder_balances_tail_and_branch_spine_across_reopens_and_mutations() -> Result<()> {
        for placement in [Storage::Retained, Storage::Stable] {
            for n in [
                0, 1, 7, 8, 9, 23, 24, 25, 31, 32, 33, 47, 48, 49, 63, 64, 65, 71, 72, 73, 95, 96,
                97, 127, 128, 129, 191, 192, 193, 4_095, 4_096, 4_097, 5_000,
            ] {
                let mut store =
                    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
                let map = store.write(OWNER, |write| {
                    write.with_storage(placement, Map::<u64, u64>::new)
                })?;
                let mut start = 0;
                while start < n {
                    let end = (start + if n < 100 { 1 } else { 71 }).min(n);
                    store.write(OWNER, |write| {
                        let mut build = SortedBuilder::resume(map, write, n)?;
                        for key in start..end {
                            build.push(write, key * 2, key + 100)?;
                        }
                        build.finish(write)
                    })?;
                    store = Store::open(store.into_memory())?;
                    start = end;
                }
                store.read(OWNER, |read| {
                    assert_eq!(map.len(read)?, n);
                    if let Some(root) = map.meta(read)?.root {
                        let (count, _, _) =
                            topology(map, read, NodeId::root(root), true, &mut BTreeSet::new())?;
                        assert_eq!(count as u64, n);
                    }
                    assert_eq!(
                        map.range(read, Bound::Unbounded, Bound::Unbounded, usize::MAX)?,
                        (0..n).map(|key| (key * 2, key + 100)).collect::<Vec<_>>()
                    );
                    Ok(())
                })?;
                // Insert through arbitrary paths, overwrite existing keys, and
                // exercise rebalancing/root collapse on the built representation.
                store.write(OWNER, |write| {
                    for key in (0..n).rev() {
                        map.put(write, key * 2 + 1, key + 200)?;
                    }
                    for key in (0..n).step_by(7) {
                        map.put(write, key * 2, key + 300)?;
                    }
                    for ordinal in 0..n * 2 {
                        let key = ordinal * 997 % (n * 2);
                        assert!(map.remove(write, &key)?);
                        let remaining = n * 2 - ordinal - 1;
                        if ordinal % 127 == 0 && remaining != 0 {
                            let (count, _, _) = topology(
                                map,
                                write,
                                NodeId::root(map.meta(write)?.root.unwrap()),
                                true,
                                &mut BTreeSet::new(),
                            )?;
                            assert_eq!(count as u64, remaining);
                        }
                    }
                    assert!(map.is_empty(write)?);
                    map.put(write, 42, 99)?;
                    assert_eq!(map.get(write, &42)?, Some(99));
                    Ok(())
                })?;
            }
        }
        Ok(())
    }

    fn shape<K: Codec + Ord, V: Codec>(
        map: Map<K, V>,
        read: &dyn StoreRead,
        id: NodeId,
        output: &mut Vec<(bool, usize)>,
    ) -> Result<()> {
        match map.load(read, id, Layout::of::<K, V>())? {
            Node::Leaf { entries, .. } => output.push((false, entries.len())),
            Node::Branch(branch) => {
                output.push((true, branch.count()));
                for child in branch.children()? {
                    shape(map, read, child, output)?;
                }
            }
        }
        Ok(())
    }

    fn compare_shapes<K: Codec + Ord>(
        placement: Storage,
        n: u64,
        key: impl Fn(u64) -> K,
    ) -> Result<()> {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (built, ordinary) = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                let built = Map::<K, u128>::new(write)?;
                let ordinary = Map::<K, u128>::new(write)?;
                let mut builder = SortedBuilder::resume(built, write, n)?;
                for index in 0..n {
                    builder.push(write, key(index), u128::from(index))?;
                    ordinary.put(write, key(index), u128::from(index))?;
                }
                builder.finish(write)?;
                Ok((built, ordinary))
            })
        })?;
        store.read(OWNER, |read| {
            let mut built_shape = Vec::new();
            let mut ordinary_shape = Vec::new();
            if n != 0 {
                topology(
                    built,
                    read,
                    NodeId::root(built.meta(read)?.root.unwrap()),
                    true,
                    &mut BTreeSet::new(),
                )?;
                shape(
                    built,
                    read,
                    NodeId::root(built.meta(read)?.root.unwrap()),
                    &mut built_shape,
                )?;
                shape(
                    ordinary,
                    read,
                    NodeId::root(ordinary.meta(read)?.root.unwrap()),
                    &mut ordinary_shape,
                )?;
            }
            assert_eq!(built_shape, ordinary_shape, "population {n}");
            Ok(())
        })
    }

    #[test]
    fn sorted_builder_reproduces_ordinary_sorted_put_leaf_and_branch_topology() -> Result<()> {
        for placement in [Storage::Retained, Storage::Stable] {
            for n in [
                0, 1, 7, 8, 9, 16, 17, 23, 24, 25, 31, 32, 33, 47, 48, 49, 63, 64, 65, 97, 127,
                128, 129, 191, 192, 193, 4_095, 4_096, 4_097, 5_000,
            ] {
                compare_shapes(placement, n, |key| key * 2)?;
            }
            for n in [
                0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 15, 16, 17, 35, 36, 37, 39, 40, 41, 63, 64,
                65, 127, 128, 129, 500,
            ] {
                compare_shapes(placement, n, |key| {
                    BoundedString::<512>::new(format!("key-{key:08}")).unwrap()
                })?;
            }
        }
        Ok(())
    }

    #[test]
    fn sorted_builder_handles_variable_keys_values_and_reference_ledgers() -> Result<()> {
        use crate::cell::Cell;
        type Key = BoundedString<512>;
        for placement in [Storage::Retained, Storage::Stable] {
            for n in [
                0, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15, 16, 499, 500, 501,
            ] {
                let mut store =
                    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
                let (names, refs, child) = store.write(OWNER, |write| {
                    write.with_storage(placement, |write| {
                        Ok((
                            Map::<Key, BoundedString<4096>>::new(write)?,
                            Map::<Key, Cell<u64>>::new(write)?,
                            Cell::new(write, 77)?,
                        ))
                    })
                })?;
                for start in (0..n).step_by(11) {
                    store.write(OWNER, |write| {
                        let mut a = SortedBuilder::resume(names, write, n)?;
                        let mut b = SortedBuilder::resume(refs, write, n)?;
                        for key in start..(start + 11).min(n) {
                            let key = Key::new(format!("key-{key:08}-{}", "k".repeat(400)))?;
                            a.push(
                                write,
                                key.clone(),
                                BoundedString::new("v".repeat(100 + start as usize % 300))?,
                            )?;
                            b.push(write, key, child)?;
                        }
                        a.finish(write)?;
                        b.finish(write)
                    })?;
                    store = Store::open(store.into_memory())?;
                }
                store.read(OWNER, |read| {
                    for map in [names.id(), refs.id()] {
                        assert_eq!(read.storage(map)?, placement);
                    }
                    if n != 0 {
                        topology(
                            names,
                            read,
                            NodeId::root(names.meta(read)?.root.unwrap()),
                            true,
                            &mut BTreeSet::new(),
                        )?;
                        topology(
                            refs,
                            read,
                            NodeId::root(refs.meta(read)?.root.unwrap()),
                            true,
                            &mut BTreeSet::new(),
                        )?;
                    }
                    assert_eq!(refs.len(read)?, n);
                    refs.for_each(read, |_, saved| {
                        assert_eq!(saved.resource(), child.resource());
                        assert_eq!(saved.get(read)?, 77);
                        Ok(())
                    })
                })?;
                store.write(OWNER, |write| {
                    assert_eq!(refs.clear(write, usize::MAX)?, n as usize);
                    assert_eq!(child.get(write)?, 77);
                    Ok(())
                })?;
            }
        }
        Ok(())
    }
    fn payload_shape<K: Codec + Ord, V: Codec>(
        map: Map<K, V>,
        read: &dyn StoreRead,
    ) -> Result<Vec<(usize, u32)>> {
        let Some(root) = map.meta(read)?.root else {
            return Ok(Vec::new());
        };
        let layout = map.layout(&map.meta(read)?)?;
        let mut id = NodeId::root(root);
        let mut output = Vec::new();
        loop {
            match map.load(read, id, layout)? {
                Node::Branch(branch) => id = branch.child(0)?,
                Node::Leaf { entries, next } => {
                    output.push((entries.len(), map.slab(read, id)?.unwrap().capacity));
                    let Some(next) = next else {
                        break;
                    };
                    id = next;
                }
            }
        }
        Ok(output)
    }

    #[test]
    fn sorted_builder_preserves_uniform_payload_growth_headroom() -> Result<()> {
        type Value = (u64, [u8; 2048]);
        assert_eq!(Value::FIXED_SIZE, None);
        assert_eq!(Value::MAX_SIZE, 2_064);
        for placement in [Storage::Retained, Storage::Stable] {
            for n in [
                0, 1, 7, 8, 9, 15, 16, 17, 31, 32, 33, 47, 48, 49, 63, 64, 65, 97,
            ] {
                let mut store =
                    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
                let (built, ordinary) = store.write(OWNER, |write| {
                    write.with_storage(placement, |write| {
                        Ok((
                            Map::<u64, Value>::new(write)?,
                            Map::<u64, Value>::new(write)?,
                        ))
                    })
                })?;
                for start in (0..n).step_by(8) {
                    store.write(OWNER, |write| {
                        let mut builder = SortedBuilder::resume(built, write, n)?;
                        for index in start..(start + 8).min(n) {
                            builder.push(write, index * 2, (index, [42; 2048]))?;
                            ordinary.put(write, index * 2, (index, [42; 2048]))?;
                        }
                        builder.finish(write)
                    })?;
                    store = Store::open(store.into_memory())?;
                }
                store.read(OWNER, |read| {
                    assert_eq!(
                        payload_shape(built, read)?,
                        payload_shape(ordinary, read)?,
                        "population {n}, {placement:?}"
                    );
                    Ok(())
                })?;
                if n == 64 {
                    // The old tight builder deferred a slab allocation to the
                    // sixteenth gap insertion (31 -> 32 entries). All sixteen
                    // inserts must retain the ordinary full payload capacity.
                    for index in 0..16 {
                        store.write(OWNER, |write| {
                            built.put(write, index * 2 + 1, (index, [7; 2048]))?;
                            ordinary.put(write, index * 2 + 1, (index, [7; 2048]))?;
                            Ok(())
                        })?;
                        store = Store::open(store.into_memory())?;
                        store.read(OWNER, |read| {
                            let shape = payload_shape(built, read)?;
                            assert_eq!(shape, payload_shape(ordinary, read)?);
                            assert_eq!(shape[0], ((17 + index) as usize, 131_008));
                            Ok(())
                        })?;
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn sorted_builder_preserves_uniform_payload_capacity_with_odd_leaf_fanout() -> Result<()> {
        type Key = BoundedString<512>;
        type Value = (u64, [u8; 2048]);
        assert_eq!(Profile::<Key, Value>::LAYOUT.leaf_cap, 7);
        for placement in [Storage::Retained, Storage::Stable] {
            for n in [
                0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 15, 16, 17, 35, 36, 37, 63, 64, 65,
            ] {
                let mut store =
                    Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
                let (built, ordinary) = store.write(OWNER, |write| {
                    write.with_storage(placement, |write| {
                        Ok((
                            Map::<Key, Value>::new(write)?,
                            Map::<Key, Value>::new(write)?,
                        ))
                    })
                })?;
                for start in (0..n).step_by(3) {
                    store.write(OWNER, |write| {
                        let mut builder = SortedBuilder::resume(built, write, n)?;
                        for index in start..(start + 3).min(n) {
                            let key = Key::new(format!("{index:08}"))?;
                            builder.push(write, key.clone(), (index, [42; 2048]))?;
                            ordinary.put(write, key, (index, [42; 2048]))?;
                        }
                        builder.finish(write)
                    })?;
                    store = Store::open(store.into_memory())?;
                }
                store.read(OWNER, |read| {
                    assert_eq!(
                        payload_shape(built, read)?,
                        payload_shape(ordinary, read)?,
                        "population {n}, {placement:?}"
                    );
                    Ok(())
                })?;
            }
        }
        Ok(())
    }
}
