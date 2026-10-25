use cdk_rsx_collections_minima::{
    Arena, Block, CollectionId, Error, Fixed, FixedKey, FrozenHashMap, FrozenHashSet,
    FrozenSortedMap, HashBuildConfig, NodeBuffer, Result, Root, SortedBuildConfig, Storage,
    Workspace,
};
use cdk_rsx_engine_minima::BlockRef;
use cdk_rsx_platform::memory::VecMemory;
use core::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

struct CountStorage {
    arena: Arena<VecMemory>,
    reads: RefCell<Vec<(u64, usize)>>,
    writes: RefCell<Vec<(u64, usize)>>,
    allocations: Cell<usize>,
}

impl CountStorage {
    fn new() -> Result<Self> {
        Ok(Self {
            arena: Arena::format(VecMemory::new())?,
            reads: RefCell::new(Vec::new()),
            writes: RefCell::new(Vec::new()),
            allocations: Cell::new(0),
        })
    }
    fn clear_reads(&self) {
        self.reads.borrow_mut().clear();
    }
}

impl Storage for CountStorage {
    fn root(&self) -> Root {
        self.arena.root()
    }
    fn allocate(&mut self, owner: CollectionId) -> Result<Block> {
        let block = self.arena.allocate(owner)?;
        assert_eq!(block.offset() % 65_536, 0);
        self.allocations.set(self.allocations.get() + 1);
        Ok(block)
    }
    fn validate(&self, owner: CollectionId) -> Result<()> {
        self.arena.validate(owner)
    }
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        self.arena.read(block, at, out)?;
        self.reads
            .borrow_mut()
            .push((block.offset() + at, out.len()));
        Ok(())
    }
    fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
        self.arena.write(block, at, bytes)?;
        self.writes
            .borrow_mut()
            .push((block.offset() + at, bytes.len()));
        Ok(())
    }
    fn read_collection(
        &self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.arena.read_collection(block, at, out)?;
        self.reads
            .borrow_mut()
            .push((block.offset() + at, out.len()));
        Ok(())
    }
    fn write_collection(
        &mut self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> Result<()> {
        self.arena.write_collection(block, at, bytes)?;
        self.writes
            .borrow_mut()
            .push((block.offset() + at, bytes.len()));
        Ok(())
    }
}

fn value(key: u64) -> u64 {
    key.rotate_left(19) ^ 0xe37a_51a9_c086_2db4
}

#[test]
fn hash_matches_independent_oracle_and_reads_one_or_two_full_nodes() -> Result<()> {
    let mut storage = CountStorage::new()?;
    let mut buffer = NodeBuffer::new();
    let mut workspace = Workspace::borrowed(&mut buffer);
    let expected: BTreeMap<_, _> = (0..60_000u64)
        .map(|index| {
            let key = index.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            (key, value(key))
        })
        .collect();
    let entries = expected
        .iter()
        .rev()
        .map(|(&key, &value)| (key, value))
        .collect();
    let map = FrozenHashMap::build(
        &mut storage,
        entries,
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    assert_eq!(map.len(), expected.len() as u64);
    assert_eq!(map.block_count() as u64 * 16, map.stats().buckets);
    assert_eq!(map.stats().entries, expected.len() as u64);
    let writes = storage.writes.borrow().len();
    storage.clear_reads();
    let mut actual_count = 0;
    let mut primary_count = 0;
    for (key, expected_value) in &expected {
        let before = storage.reads.borrow().len();
        assert_eq!(
            map.get(&storage, key, &mut workspace)?,
            Some(*expected_value)
        );
        let fetched = storage.reads.borrow().len() - before;
        assert!((1..=2).contains(&fetched));
        primary_count += u64::from(fetched == 1);
        actual_count += 1;
    }
    assert_eq!(actual_count, expected.len());
    assert_eq!(primary_count, map.stats().primary_entries);
    for key in [u64::MAX, u64::MAX - 1, u64::MAX / 2, 3] {
        if !expected.contains_key(&key) {
            let before = storage.reads.borrow().len();
            assert_eq!(map.get(&storage, &key, &mut workspace)?, None);
            assert_eq!(storage.reads.borrow().len() - before, 2);
        }
    }
    assert_eq!(storage.writes.borrow().len(), writes);
    assert!(
        storage
            .reads
            .borrow()
            .iter()
            .all(|(at, len)| at % 4096 == 0 && (1..=4096).contains(len))
    );
    Ok(())
}

#[test]
fn exact_set_preserves_all_bit_patterns_and_rejects_duplicates() -> Result<()> {
    let mut storage = CountStorage::new()?;
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut keys = Vec::new();
    for byte in 0..=255u8 {
        let mut key = [byte; 16];
        key[7] = 0;
        key[8] = 255;
        keys.push(key);
    }
    let expected: BTreeSet<_> = keys.iter().copied().collect();
    let set = FrozenHashSet::build(
        &mut storage,
        keys,
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    assert_eq!(set.len(), expected.len() as u64);
    for key in expected.iter() {
        assert!(set.contains(&storage, key, &mut workspace)?);
        let mut absent = *key;
        absent[7] = 1;
        assert!(!set.contains(&storage, &absent, &mut workspace)?);
    }
    let blocks = storage.root().allocated_blocks();
    let result = FrozenHashSet::build(
        &mut storage,
        vec![[0u8; 16]; 2],
        HashBuildConfig::default(),
        &mut workspace,
    );
    assert!(matches!(
        result,
        Err(Error::InvalidInput("duplicate frozen hash key"))
    ));
    assert_eq!(storage.root().allocated_blocks(), blocks);
    Ok(())
}

#[test]
fn collections_share_workspace_but_never_payload_blocks_or_owners() -> Result<()> {
    let mut storage = CountStorage::new()?;
    let mut foreign = CountStorage::new()?;
    let mut buffer = NodeBuffer::new();
    let mut workspace = Workspace::borrowed(&mut buffer);
    let first = FrozenHashMap::build(
        &mut storage,
        (0..400u64).map(|key| (key, value(key))).collect(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    let first_blocks: BTreeSet<_> = storage
        .writes
        .borrow()
        .iter()
        .map(|(at, _)| at / 65_536)
        .collect();
    storage.writes.borrow_mut().clear();
    let second = FrozenHashMap::build(
        &mut storage,
        (400..800u64).map(|key| (key, value(key))).collect(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    let second_blocks: BTreeSet<_> = storage
        .writes
        .borrow()
        .iter()
        .map(|(at, _)| at / 65_536)
        .collect();
    assert!(first_blocks.is_disjoint(&second_blocks));
    assert_eq!(first.get(&storage, &123, &mut workspace)?, Some(value(123)));
    assert_eq!(
        second.get(&storage, &623, &mut workspace)?,
        Some(value(623))
    );
    assert!(first.get(&foreign, &123, &mut workspace).is_err());
    let empty = FrozenHashMap::<u64, u64>::build(
        &mut storage,
        Vec::new(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    assert_eq!(empty.block_count(), 0);
    assert_eq!(empty.get(&storage, &0, &mut workspace)?, None);
    assert!(empty.get(&foreign, &0, &mut workspace).is_err());
    assert!(empty.retire(&mut foreign).is_err());
    assert_eq!(storage.root().allocated_blocks(), 2);
    drop(first);
    assert_eq!(storage.root().allocated_blocks(), 1);
    assert_eq!(
        second.get(&storage, &623, &mut workspace)?,
        Some(value(623))
    );
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Descending(u64);

impl Ord for Descending {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        other.0.cmp(&self.0)
    }
}
impl PartialOrd for Descending {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Fixed for Descending {
    const WIDTH: usize = 8;
    const CONTRACT: [u8; 32] = cdk_rsx_collections_minima::contract(
        "test-u64-le-descending-order-v1",
        &[],
        &[u64::CONTRACT],
    );
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        u64::decode(bytes).map(Self)
    }
}
// SAFETY: one canonical little-endian encoding per u64 identity. Eq is identity
// and Ord reverses the same total order; the semantic contract names that order.
unsafe impl FixedKey for Descending {}

#[test]
fn both_dictionaries_use_custom_ord_and_pin_its_semantic_contract() -> Result<()> {
    let mut storage = CountStorage::new()?;
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let expected: BTreeMap<_, _> = (0..1000u64)
        .map(|key| (Descending(key), value(key)))
        .collect();
    let entries: Vec<_> = expected
        .iter()
        .map(|(key, value)| (key.clone(), *value))
        .collect();
    let sorted = FrozenSortedMap::from_sorted(
        &mut storage,
        entries.clone(),
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    let hash = FrozenHashMap::build(
        &mut storage,
        entries,
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    assert_ne!(
        FrozenSortedMap::<Descending, u64>::CONTRACT,
        FrozenSortedMap::<u64, u64>::CONTRACT
    );
    assert_ne!(
        FrozenHashMap::<Descending, u64>::CONTRACT,
        FrozenHashMap::<u64, u64>::CONTRACT
    );
    for (key, expected) in &expected {
        assert_eq!(hash.get(&storage, key, &mut workspace)?, Some(*expected));
        assert_eq!(sorted.get(&storage, key, &mut workspace)?, Some(*expected));
    }
    let start = Descending(370);
    let mut actual = Vec::new();
    let count = sorted.scan(
        &storage,
        Some(&start),
        31,
        |key, value| {
            actual.push((key, value));
            true
        },
        &mut workspace,
    )?;
    let wanted: Vec<_> = expected
        .range(start..)
        .take(31)
        .map(|(key, value)| (key.clone(), *value))
        .collect();
    assert_eq!(count, wanted.len());
    assert_eq!(actual, wanted);
    Ok(())
}

#[test]
fn sorted_lookup_and_streaming_match_oracle_with_bounded_reads() -> Result<()> {
    let mut storage = CountStorage::new()?;
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let expected: BTreeMap<_, _> = (0..70_000u64)
        .map(|index| {
            let key = index * 3;
            (key, value(key))
        })
        .collect();
    let map = FrozenSortedMap::build(
        &mut storage,
        expected
            .iter()
            .rev()
            .map(|(&key, &value)| (key, value))
            .collect(),
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    assert_eq!(map.height(), 3);
    assert_eq!(map.len(), expected.len() as u64);
    for key in (0..210_003u64).step_by(73) {
        storage.clear_reads();
        assert_eq!(
            map.get(&storage, &key, &mut workspace)?,
            expected.get(&key).copied()
        );
        assert!(storage.reads.borrow().len() <= map.height() as usize);
    }
    storage.clear_reads();
    let mut actual = Vec::new();
    let visited = map.scan(
        &storage,
        None,
        usize::MAX,
        |key, value| {
            actual.push((key, value));
            true
        },
        &mut workspace,
    )?;
    assert_eq!(visited, expected.len());
    assert_eq!(
        actual,
        expected
            .iter()
            .map(|(&key, &value)| (key, value))
            .collect::<Vec<_>>()
    );
    assert_eq!(storage.reads.borrow().len() as u64, map.leaf_count());
    assert!(
        storage
            .reads
            .borrow()
            .iter()
            .all(|(at, len)| at % 4096 == 0 && (1..=4096).contains(len))
    );

    storage.clear_reads();
    actual.clear();
    let start = 27_821;
    let count = map.scan(
        &storage,
        Some(&start),
        1000,
        |key, value| {
            actual.push((key, value));
            actual.len() != 333
        },
        &mut workspace,
    )?;
    let wanted: Vec<_> = expected
        .range(start..)
        .take(333)
        .map(|(&key, &value)| (key, value))
        .collect();
    assert_eq!(count, 333);
    assert_eq!(actual, wanted);
    assert!(storage.reads.borrow().len() <= map.height() as usize + 2);
    Ok(())
}

#[test]
fn invalid_inputs_and_empty_sorted_map_publish_no_payload() -> Result<()> {
    let mut storage = CountStorage::new()?;
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    assert!(
        FrozenSortedMap::from_sorted(
            &mut storage,
            vec![(2u64, 0u64), (1, 0)],
            SortedBuildConfig::default(),
            &mut workspace
        )
        .is_err()
    );
    assert!(
        FrozenSortedMap::build(
            &mut storage,
            vec![(2u64, 0u64), (2, 1)],
            SortedBuildConfig::default(),
            &mut workspace
        )
        .is_err()
    );
    assert!(
        FrozenHashMap::build(
            &mut storage,
            vec![(1u64, 2u64)],
            HashBuildConfig {
                max_entries: 0,
                ..HashBuildConfig::default()
            },
            &mut workspace
        )
        .is_err()
    );
    assert!(
        FrozenHashMap::build(
            &mut storage,
            vec![(1u64, 2u64)],
            HashBuildConfig {
                reseed_attempts: 0,
                ..HashBuildConfig::default()
            },
            &mut workspace
        )
        .is_err()
    );
    assert_eq!(storage.allocations.get(), 0);
    assert_eq!(storage.root().allocated_blocks(), 0);
    assert!(storage.writes.borrow().is_empty());
    let empty = FrozenSortedMap::<u64, u64>::from_sorted(
        &mut storage,
        Vec::new(),
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.height(), 0);
    assert_eq!(empty.block_count(), 0);
    assert_eq!(empty.get(&storage, &0, &mut workspace)?, None);
    assert_eq!(
        empty.scan(
            &storage,
            None,
            100,
            |_, _| panic!("empty scan callback"),
            &mut workspace
        )?,
        0
    );
    Ok(())
}
