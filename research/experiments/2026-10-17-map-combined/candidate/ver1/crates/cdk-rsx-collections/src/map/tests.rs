use super::*;
use cdk_rsx_store::{
    Memory, OwnerId, Store, VecMemory, codec::BoundedString, storage::MAX_PRIVATE_SLOT,
};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

const OWNER: OwnerId = OwnerId(747);
const COUNT: u64 = 100_000;
const _: () = {
    let profiles = [
        (Profile::<[u8; 2], u64>::LAYOUT, 128, 32),
        (Profile::<[u8; 16], u64>::LAYOUT, 114, 32),
        (Profile::<[u8; 32], u64>::LAYOUT, 78, 32),
        (Profile::<[u8; 512], u64>::LAYOUT, 7, 7),
        (Profile::<BoundedString<32>, u64>::LAYOUT, 32, 32),
    ];
    let mut index = 0;
    while index < profiles.len() {
        let (layout, branches, leaves) = profiles[index];
        assert!(layout.branch_cap == branches);
        assert!(layout.leaf_cap == leaves);
        assert!(layout.branch_bytes <= MAX_PRIVATE_SLOT as usize);
        index += 1;
    }
    assert!(Profile::<u64, u64>::LAYOUT.branch_cap == 128);
    assert!(Profile::<u64, u64>::LAYOUT.leaf_cap == 32);
};

struct Topology {
    entries: usize,
    height: usize,
    branches: usize,
    first: u64,
    last: u64,
}

fn walk<S: StoreRead>(
    map: Map<u64, u64>,
    read: &S,
    block: NodeId,
    root: bool,
    seen: &mut BTreeSet<BlockId>,
) -> Result<Topology> {
    assert!(seen.insert(block.allocation()), "duplicate node link");
    let layout = Layout::of::<u64, u64>();
    match map.load(read, block, layout)? {
        Node::Leaf { entries, .. } => {
            assert!(!entries.is_empty() && entries.len() <= layout.leaf_cap);
            if !root {
                assert!(entries.len() >= layout.leaf_cap / 2);
            }
            Ok(Topology {
                entries: entries.len(),
                height: 1,
                branches: 0,
                first: entries[0].key.value,
                last: entries.last().unwrap().key.value,
            })
        }
        Node::Branch(branch) => {
            let keys: Vec<u64> = (0..branch.count())
                .map(|index| u64::decode(&branch.key(index)).unwrap())
                .collect();
            let children = branch.children()?;
            assert!(!keys.is_empty() && keys.len() <= layout.branch_cap);
            if !root {
                assert!(keys.len() >= layout.branch_cap / 2);
            }
            assert_eq!(children.len(), keys.len() + 1);
            let mut tree = Topology {
                entries: 0,
                height: 0,
                branches: 1,
                first: 0,
                last: 0,
            };
            for (index, child) in children.into_iter().enumerate() {
                let child = walk(map, read, child, false, seen)?;
                if index == 0 {
                    tree.first = child.first;
                    tree.height = child.height + 1;
                } else {
                    assert_eq!(tree.height, child.height + 1);
                    assert_eq!(keys[index - 1], child.first);
                    assert!(tree.last < child.first);
                }
                tree.entries += child.entries;
                tree.branches += child.branches;
                tree.last = child.last;
            }
            Ok(tree)
        }
    }
}

fn verify(store: &Store<VecMemory>, map: Map<u64, u64>, expected: &BTreeMap<u64, u64>) -> Topology {
    use Bound::{Excluded, Included, Unbounded};
    store
        .read(OWNER, |read| {
            let tree = walk(
                map,
                read,
                NodeId::root(map.meta(read)?.root.unwrap()),
                true,
                &mut BTreeSet::new(),
            )?;
            assert_eq!(tree.height, 3);
            assert_eq!(tree.entries, expected.len());
            assert_eq!(map.len(read)?, expected.len() as u64);
            assert_eq!(
                map.range(read, Unbounded, Unbounded, usize::MAX)?,
                expected.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>()
            );
            assert_eq!(
                map.reverse_range(read, Unbounded, Unbounded, usize::MAX)?,
                expected
                    .iter()
                    .rev()
                    .map(|(&k, &v)| (k, v))
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                map.range(read, Included(&2_469), Excluded(&54_321), 129)?,
                expected
                    .range(2_469..54_321)
                    .take(129)
                    .map(|(&k, &v)| (k, v))
                    .collect::<Vec<_>>()
            );
            for rank in (0..COUNT).step_by(997) {
                assert_eq!(
                    map.get(read, &(rank * 2))?,
                    expected.get(&(rank * 2)).copied()
                );
                assert_eq!(map.get(read, &(rank * 2 + 1))?, None);
            }
            Ok(tree)
        })
        .unwrap()
}

#[test]
fn hundred_thousand_shuffled_entries_use_three_levels_and_rebalance() -> Result<()> {
    let mut order: Vec<_> = (0..COUNT).collect();
    let mut random = 0xa076_1d64_78bd_642fu64;
    for index in (1..order.len()).rev() {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        order.swap(index, random as usize % (index + 1));
    }
    let mut expected: BTreeMap<_, _> = (0..COUNT).map(|rank| (rank * 2, rank ^ 0x5a5a)).collect();
    let mut store = Store::format(VecMemory::new())?;
    let map = store.write(OWNER, |write| {
        let map = Map::new(write)?;
        for &rank in &order {
            map.put(write, rank * 2, rank ^ 0x5a5a)?;
        }
        Ok(map)
    })?;
    store = Store::open(store.into_memory())?;
    let original = verify(&store, map, &expected);
    store.write(OWNER, |write| {
        for &rank in order.iter().filter(|rank| **rank < 15_000) {
            assert_eq!(map.take(write, &(rank * 2))?, expected.remove(&(rank * 2)));
        }
        Ok(())
    })?;
    store = Store::open(store.into_memory())?;
    let reduced = verify(&store, map, &expected);
    assert!(
        reduced.branches < original.branches,
        "internal nodes must merge"
    );
    store.write(OWNER, |write| {
        for &rank in order.iter().rev().filter(|rank| **rank < 15_000) {
            assert!(map.insert(write, rank * 2, rank * 97)?);
            expected.insert(rank * 2, rank * 97);
        }
        Ok(())
    })?;
    store = Store::open(store.into_memory())?;
    verify(&store, map, &expected);
    Ok(())
}

#[derive(Default)]
struct WriteTrace {
    inner: VecMemory,
    enabled: Cell<bool>,
    reads: RefCell<Vec<Range<u64>>>,
    writes: Vec<Range<u64>>,
}

impl Memory for WriteTrace {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        if self.enabled.get() && !out.is_empty() {
            self.reads
                .borrow_mut()
                .push(offset..offset + out.len() as u64);
        }
        self.inner.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        if self.enabled.get() && !bytes.is_empty() {
            self.writes.push(offset..offset + bytes.len() as u64);
        }
        self.inner.write(offset, bytes)
    }
}

#[test]
fn private_descent_skips_allocation_headers_and_stays_inside_payloads() -> Result<()> {
    use Bound::Unbounded;
    for count in [3, 9, 5_000u64] {
        let mut store = Store::format(WriteTrace::default())?;
        let map = store.write(OWNER, |write| {
            Map::from_iter(write, (0..count).map(|key| (key * 2, key)))
        })?;
        // Collect initialized extents before tracing. Ordinary blocks use checked
        // Store lengths; private slots use their compiled requested size (the pool
        // initializes every claimed slot, independently tested by Store).
        let (root, allocations) = store.read(OWNER, |read| {
            let root = map.meta(read)?.root.unwrap();
            let mut pending = vec![NodeId::root(root)];
            let mut allocations = Vec::new();
            while let Some(node) = pending.pop() {
                let block = node.allocation();
                let start = node.payload_address()?;
                let capacity = if node.is_pooled() {
                    assert_eq!(node.0.offset & 3, 2);
                    Layout::of::<u64, u64>().leaf_bytes as u64
                } else {
                    read.block_len(map.id, block)?
                };
                if let Some(compiled) = node.capacity(Layout::of::<u64, u64>()) {
                    assert_eq!(compiled as u64, capacity);
                }
                allocations.push((
                    (!node.is_pooled()).then_some(block),
                    start..start + capacity,
                ));
                match map.load(read, node, Layout::of::<u64, u64>())? {
                    Node::Branch(branch) => pending.extend(branch.children()?),
                    Node::Leaf { .. } => {
                        if let Some(slab) = map.slab(read, node)? {
                            let start = slab.block.payload_address()?;
                            let capacity = read.block_len(map.id, slab.block)?;
                            assert_eq!(u64::from(slab.capacity), capacity);
                            allocations.push((Some(slab.block), start..start + capacity));
                        }
                    }
                }
            }
            Ok((root, allocations))
        })?;
        store.memory().enabled.set(true);
        store.read(OWNER, |read| {
            assert_eq!(map.get(read, &(2 * (count - 1)))?, Some(count - 1));
            assert!(!map.contains_key(read, &(count * 2 + 1))?);
            assert_eq!(
                map.range(read, Unbounded, Unbounded, usize::MAX)?.len(),
                count as usize
            );
            assert_eq!(
                map.reverse_range(read, Unbounded, Unbounded, usize::MAX)?
                    .len(),
                count as usize
            );
            Ok(())
        })?;
        // Replacement performs no allocation/free, so its private writes should
        // need neither child allocation admission nor a slab length lookup.
        store.write(OWNER, |write| map.put(write, 0, 42))?;
        store.memory().enabled.set(false);
        for access in store
            .memory()
            .reads
            .borrow()
            .iter()
            .chain(&store.memory().writes)
        {
            for (block, payload) in &allocations {
                let overlaps_payload = access.start < payload.end && payload.start < access.end;
                if overlaps_payload {
                    assert!(
                        access.start >= payload.start && access.end <= payload.end,
                        "access {access:?} exceeds initialized payload {payload:?}"
                    );
                }
                if let Some(block) = block.filter(|block| *block != root) {
                    assert!(
                        access.end <= block.offset || access.start >= payload.start,
                        "private access reread/wrote allocation header at {}: {access:?}",
                        block.offset
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn root_collapse_reexpansion_and_reuse_invalidate_saved_private_links() -> Result<()> {
    use Bound::Unbounded;
    use cdk_rsx_store::{HybridMemory, Storage};
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let map = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                Map::from_iter(write, (0..5_000u64).map(|key| (key, key)))
            })
        })?;
        let mut forward = store.read(OWNER, |read| map.cursor(read, Unbounded))?;
        let mut reverse = store.read(OWNER, |read| map.reverse_cursor(read, Unbounded))?;
        store.read(OWNER, |read| {
            assert_eq!(forward.next(read)?, Some((0, 0)));
            assert_eq!(reverse.next(read)?, Some((4_999, 4_999)));
            Ok(())
        })?;
        store.write(OWNER, |write| {
            assert_eq!(map.clear(write, 4_997)?, 4_997);
            // The former branch root is now a full leaf; re-expansion must tag
            // that root before publishing it as a descendant again.
            for key in 0..4_997 {
                map.put(write, key, key)?;
            }
            Ok(())
        })?;
        assert_eq!(
            store.read(OWNER, |read| forward.next(read)),
            Err(Error::StaleCursor)
        );
        assert_eq!(
            store.read(OWNER, |read| reverse.next(read)),
            Err(Error::StaleCursor)
        );
        store.write(OWNER, |write| {
            assert_eq!(map.clear(write, usize::MAX)?, 5_000);
            for key in 0..40 {
                map.put(write, key, key + 100)?;
            }
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |read| {
            assert_eq!(
                map.range(read, Unbounded, Unbounded, usize::MAX)?,
                (0..40).map(|key| (key, key + 100)).collect::<Vec<_>>()
            );
            assert_eq!(forward.next_key(read), Err(Error::StaleCursor));
            assert_eq!(reverse.next_key(read), Err(Error::StaleCursor));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn deletion_without_rebalance_leaves_ancestor_payloads_unwritten() -> Result<()> {
    let mut store = Store::format(WriteTrace::default())?;
    let map = store.write(OWNER, |write| {
        let map = Map::from_iter(write, (1..=10_000u64).map(|rank| (rank * 2, rank)))?;
        map.put(write, 1, 0)?;
        Ok(map)
    })?;
    let branches = store.read(OWNER, |read| {
        let mut pending = vec![NodeId::root(map.meta(read)?.root.unwrap())];
        let mut ranges = Vec::new();
        while let Some(block) = pending.pop() {
            match map.load(read, block, Layout::of::<u64, u64>())? {
                Node::Branch(branch) => {
                    let children = branch.children()?;
                    let start = block.allocation().payload_address()?;
                    ranges.push(start..start + read.block_len(map.id, block.allocation())?);
                    pending.extend(children);
                }
                Node::Leaf { entries, .. } => {
                    if entries[0].key.value == 1 {
                        assert_eq!(entries.len(), 17);
                    }
                    if entries.last().unwrap().key.value == 20_000 {
                        assert_eq!(entries.len(), 32);
                    }
                }
            }
        }
        Ok(ranges)
    })?;
    assert!(
        branches.len() > 1,
        "fixture must exercise multiple ancestor levels"
    );
    store.memory().enabled.set(true);
    store.write(OWNER, |write| {
        assert_eq!(map.take(write, &19_998)?, Some(9_999));
        assert_eq!(map.pop_first(write)?, Some((1, 0)));
        Ok(())
    })?;
    assert!(!store.memory().writes.is_empty());
    for written in &store.memory().writes {
        assert!(
            branches
                .iter()
                .all(|branch| written.end <= branch.start || branch.end <= written.start),
            "unchanged branch payload received write {written:?}"
        );
    }
    store.read(OWNER, |read| {
        assert_eq!(map.len(read)?, 9_999);
        assert_eq!(
            map.range(read, Bound::Unbounded, Bound::Unbounded, usize::MAX)?,
            (1..=10_000u64)
                .filter(|rank| *rank != 9_999)
                .map(|rank| (rank * 2, rank))
                .collect::<Vec<_>>()
        );
        Ok(())
    })
}

#[test]
fn prefix_clear_preserves_topology_at_batch_boundaries_and_root_collapse() -> Result<()> {
    use cdk_rsx_store::{HybridMemory, Storage};
    let limits = [0, 1, 7, 15, 16, 17, 31, 32, 33, 127, 1_024];
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let map = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                // A coprime permutation avoids testing only monotonic, half-full leaves.
                Map::from_iter(
                    write,
                    (0..6_001u64).map(|n| {
                        let key = n * 997 % 6_001;
                        (key, key + 100)
                    }),
                )
            })
        })?;
        let mut remaining: BTreeMap<_, _> = (0..6_001).map(|key| (key, key + 100)).collect();
        let mut step = 0;
        while !remaining.is_empty() {
            let limit = limits[step % limits.len()];
            let old_revision = store.read(OWNER, |read| Ok(map.meta(read)?.revision))?;
            let count = remaining.len().min(limit);
            store.write(OWNER, |write| {
                assert_eq!(map.clear(write, limit)?, count);
                Ok(())
            })?;
            for _ in 0..count {
                remaining.pop_first();
            }
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                let meta = map.meta(read)?;
                assert_eq!(meta.len, remaining.len() as u64);
                if limit == 0 {
                    assert_eq!(meta.revision, old_revision);
                }
                if let Some(root) = meta.root {
                    let tree = walk(map, read, NodeId::root(root), true, &mut BTreeSet::new())?;
                    assert_eq!(tree.entries, remaining.len());
                    assert_eq!(tree.first, *remaining.first_key_value().unwrap().0);
                } else {
                    assert!(remaining.is_empty());
                }
                assert_eq!(
                    map.range(read, Bound::Unbounded, Bound::Unbounded, usize::MAX)?,
                    remaining
                        .iter()
                        .map(|(&key, &value)| (key, value))
                        .collect::<Vec<_>>()
                );
                Ok(())
            })?;
            step += 1;
        }
        store.write(OWNER, |write| {
            assert_eq!(map.clear(write, usize::MAX)?, 0);
            for key in 0..100 {
                map.put(write, key, key)?;
            }
            assert_eq!(map.clear(write, 99)?, 99);
            assert_eq!(map.pop_last(write)?, Some((99, 99)));
            Ok(())
        })?;
    }
    Ok(())
}

/// Every right-leaf split may pool, but the root's leftmost path must terminate
/// at the original ordinary leaf. No structural constructor may replace it with
/// a pooled right survivor.
fn assert_ordinary_leftmost<V: Codec, S: StoreRead>(map: Map<u64, V>, read: &S) -> Result<()> {
    let Some(root) = map.meta(read)?.root else {
        return Ok(());
    };
    // Public admission must keep succeeding, including after complete collapse.
    read.block_len(map.id, root)?;
    let mut node = NodeId::root(root);
    loop {
        assert!(!node.is_pooled(), "leftmost path contains pooled node");
        match map.load(read, node, Layout::of::<u64, V>())? {
            Node::Branch(branch) => node = branch.child(0)?,
            Node::Leaf { .. } => break,
        }
    }
    Ok(())
}

#[test]
fn right_leaf_pool_collapse_regrowth_and_retirement_keep_public_root() -> Result<()> {
    use cdk_rsx_store::{HybridMemory, Storage};
    for placement in [Storage::Retained, Storage::Stable] {
        // Front/back/alternating removal exercise both borrowing directions and
        // both merge positions while preserving the same leftmost identity.
        for mode in 0..3 {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let map = store.write(OWNER, |write| {
                write.with_storage(placement, |write| {
                    Map::from_iter(write, (0..2_500u64).map(|key| (key, key + 1)))
                })
            })?;
            assert!(store.stats()?.private_slots > 100);
            let mut cursor = store.read(OWNER, |read| map.cursor(read, Bound::Included(&64)))?;
            assert_eq!(store.read(OWNER, |read| cursor.next(read))?, Some((64, 65)));
            for remaining in (3..2_500).rev() {
                store.write(OWNER, |write| {
                    if mode == 0 || mode == 2 && remaining % 2 == 0 {
                        assert!(map.pop_first(write)?.is_some());
                    } else {
                        assert!(map.pop_last(write)?.is_some());
                    }
                    Ok(())
                })?;
                if [2_048, 1_024, 32, 3].contains(&remaining) {
                    store = Store::open(store.into_memory())?;
                    store.read(OWNER, |read| {
                        assert_eq!(map.len(read)?, remaining);
                        assert_ordinary_leftmost(map, read)
                    })?;
                }
            }
            assert_eq!(store.stats()?.private_slots, 0);
            assert_eq!(
                store.read(OWNER, |read| cursor.next(read)),
                Err(Error::StaleCursor)
            );
            store.write(OWNER, |write| {
                assert_eq!(map.clear(write, usize::MAX)?, 3);
                for key in 0..96 {
                    map.put(write, key, key + 100)?;
                }
                assert_ordinary_leftmost(map, write)
            })?;
            assert!(store.stats()?.private_slots > 0);
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                assert_eq!(map.get(read, &95)?, Some(195));
                assert_eq!(cursor.next(read), Err(Error::StaleCursor));
                assert_ordinary_leftmost(map, read)
            })?;
            store.write(OWNER, |write| {
                write.retire(map.id)?;
                while write.reclaim_step(5)? != 0 {}
                Ok(())
            })?;
            let stats = store.stats()?;
            assert_eq!(stats.private_slots, 0);
            assert_eq!(stats.private_slot_bytes, 0);
            assert_eq!(stats.pool_reserved_bytes, 0);
        }
    }
    Ok(())
}

#[test]
fn pooled_leaf_rebalance_preserves_handle_occurrences_until_removal() -> Result<()> {
    use crate::Cell as SavedCell;
    use cdk_rsx_store::{HybridMemory, Storage};
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let (map, child) = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                let child = SavedCell::new(write, 7u64)?;
                Ok((
                    Map::from_iter(write, (0..512u64).map(|key| (key, child)))?,
                    child,
                ))
            })
        })?;
        assert!(store.stats()?.private_slots > 0);
        store.write(OWNER, |write| {
            assert_eq!(write.inbound_refs(child.resource())?, 512);
            for remaining in (3..512).rev() {
                if remaining % 2 == 0 {
                    map.pop_first(write)?;
                } else {
                    map.pop_last(write)?;
                }
                assert_eq!(write.inbound_refs(child.resource())?, remaining);
            }
            assert_ordinary_leftmost(map, write)
        })?;
        store = Store::open(store.into_memory())?;
        assert_eq!(store.stats()?.private_slots, 0);
        store.read(OWNER, |read| {
            assert_eq!(read.inbound_refs(child.resource())?, 3);
            assert_eq!(child.get(read)?, 7);
            let entries = map.range(read, Bound::Unbounded, Bound::Unbounded, usize::MAX)?;
            assert_eq!(entries.len(), 3);
            assert!(entries.iter().all(|(_, saved)| *saved == child));
            assert_ordinary_leftmost(map, read)
        })?;
        store.write(OWNER, |write| {
            assert_eq!(map.clear(write, usize::MAX)?, 3);
            assert_eq!(write.inbound_refs(child.resource())?, 0);
            Ok(())
        })?;
    }
    Ok(())
}
