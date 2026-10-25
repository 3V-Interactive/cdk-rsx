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
        // Collect exact initialized allocations with checked Store access before
        // tracing. This independently checks the tagged extent, not buddy slack.
        let (root, allocations) = store.read(OWNER, |read| {
            let root = map.meta(read)?.root.unwrap();
            let mut pending = vec![NodeId::root(root)];
            let mut allocations = Vec::new();
            while let Some(node) = pending.pop() {
                let block = node.allocation();
                let start = block.payload_address()?;
                let capacity = read.block_len(map.id, block)?;
                if let Some(compiled) = node.capacity(Layout::of::<u64, u64>()) {
                    assert_eq!(compiled as u64, capacity);
                }
                allocations.push((block, start..start + capacity));
                match map.load(read, node, Layout::of::<u64, u64>())? {
                    Node::Branch(branch) => pending.extend(branch.children()?),
                    Node::Leaf { .. } => {
                        if let Some(slab) = map.slab(read, node)? {
                            let start = slab.block.payload_address()?;
                            let capacity = read.block_len(map.id, slab.block)?;
                            assert_eq!(u64::from(slab.capacity), capacity);
                            allocations.push((slab.block, start..start + capacity));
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
                if *block != root {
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

#[test]
fn prefix_clear_repairs_full_donors_with_exact_budgets() -> Result<()> {
    use cdk_rsx_store::{HybridMemory, Storage};
    for placement in [Storage::Retained, Storage::Stable] {
        for limit in [0, 1, 2, 8, 16, 17, 31, 32, 48, usize::MAX] {
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let map = store.write(OWNER, |write| {
                write.with_storage(placement, |write| {
                    // One minimum-size left leaf and one full right leaf.
                    Map::from_iter(write, (0..48u64).map(|key| (key, key + 100)))
                })
            })?;
            let mut cursor = store.read(OWNER, |read| map.cursor(read, Bound::Unbounded))?;
            let removed = limit.min(48);
            store.write(OWNER, |write| {
                assert_eq!(map.clear(write, limit)?, removed);
                if removed == 0 {
                    assert_eq!(cursor.next_key(write)?, Some(0));
                } else {
                    assert!(matches!(cursor.next_key(write), Err(Error::StaleCursor)));
                }
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                let meta = map.meta(read)?;
                if let Some(root) = meta.root {
                    let tree = walk(map, read, NodeId::root(root), true, &mut BTreeSet::new())?;
                    assert_eq!(tree.entries, 48 - removed);
                    assert_eq!(tree.first, removed as u64);
                } else {
                    assert_eq!(removed, 48);
                }
                assert_eq!(
                    map.range(read, Bound::Unbounded, Bound::Unbounded, usize::MAX)?,
                    (removed as u64..48)
                        .map(|key| (key, key + 100))
                        .collect::<Vec<_>>()
                );
                Ok(())
            })?;
            store.write(OWNER, |write| {
                // Ordinary deletion and insertion still work after bulk repair.
                if removed < 48 {
                    assert_eq!(map.pop_last(write)?, Some((47, 147)));
                }
                map.put(write, 100, 200)?;
                assert_eq!(map.get(write, &100)?, Some(200));
                Ok(())
            })?;
        }
    }
    Ok(())
}

#[test]
fn prefix_clear_preserves_odd_capacity_nodes_and_leaf_links() -> Result<()> {
    use cdk_rsx_store::{HybridMemory, Storage};
    type Wide = [u8; 512];
    fn key(rank: u64) -> Wide {
        let mut bytes = [0; 512];
        bytes[..8].copy_from_slice(&rank.to_be_bytes());
        bytes
    }
    fn check<S: StoreRead>(
        map: Map<Wide, u64>,
        read: &S,
        node: NodeId,
        root: bool,
        leaves: &mut Vec<(NodeId, Option<NodeId>)>,
    ) -> Result<(Wide, Wide, usize, usize)> {
        let layout = Layout::of::<Wide, u64>();
        match map.load(read, node, layout)? {
            Node::Leaf { entries, next } => {
                assert!(!entries.is_empty() && entries.len() <= layout.leaf_cap);
                assert!(root || entries.len() >= layout.leaf_cap / 2);
                leaves.push((node, next));
                Ok((
                    entries[0].key.value,
                    entries.last().unwrap().key.value,
                    entries.len(),
                    1,
                ))
            }
            Node::Branch(branch) => {
                assert!(branch.count() <= layout.branch_cap);
                assert!(root || branch.count() >= layout.branch_cap / 2);
                let mut first = None;
                let mut last = key(0);
                let mut count = 0;
                let mut height = None;
                for index in 0..=branch.count() {
                    let (child_first, child_last, child_count, child_height) =
                        check(map, read, branch.child(index)?, false, leaves)?;
                    if index == 0 {
                        first = Some(child_first);
                        height = Some(child_height + 1);
                    } else {
                        assert_eq!(Wide::decode(&branch.key(index - 1))?, child_first);
                        assert!(last < child_first);
                        assert_eq!(height, Some(child_height + 1));
                    }
                    last = child_last;
                    count += child_count;
                }
                Ok((first.unwrap(), last, count, height.unwrap()))
            }
        }
    }
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let map = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                Map::from_iter(
                    write,
                    (0..701).map(|rank| {
                        let rank = rank * 97 % 701;
                        (key(rank), rank)
                    }),
                )
            })
        })?;
        let mut first = 0;
        let limits = [0, 1, 2, 4, 7, 8, 31, 64];
        let mut step = 0;
        while first < 701 {
            let limit = limits[step % limits.len()];
            let removed = limit.min(701 - first);
            store.write(OWNER, |write| {
                assert_eq!(map.clear(write, limit)?, removed);
                Ok(())
            })?;
            first += removed;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |read| {
                if let Some(root) = map.meta(read)?.root {
                    let mut leaves = Vec::new();
                    let (low, high, count, _) =
                        check(map, read, NodeId::root(root), true, &mut leaves)?;
                    assert_eq!(
                        (low, high, count),
                        (key(first as u64), key(700), 701 - first)
                    );
                    for pair in leaves.windows(2) {
                        assert_eq!(pair[0].1.unwrap().allocation(), pair[1].0.allocation());
                    }
                    assert!(leaves.last().unwrap().1.is_none());
                } else {
                    assert_eq!(first, 701);
                }
                assert_eq!(
                    map.range(read, Bound::Unbounded, Bound::Unbounded, usize::MAX)?,
                    (first as u64..701)
                        .map(|rank| (key(rank), rank))
                        .collect::<Vec<_>>()
                );
                Ok(())
            })?;
            step += 1;
        }
    }
    Ok(())
}
