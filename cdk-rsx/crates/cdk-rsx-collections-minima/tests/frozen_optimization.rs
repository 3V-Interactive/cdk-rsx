use cdk_rsx_collections_minima::{
    Arena, Block, BlockRef, CollectionId, Error, Fixed, FixedKey, FrozenHashMap, FrozenHashSet,
    FrozenSortedMap, HashBuildConfig, NodeBuffer, Result, Root, SortedBuildConfig, Storage,
};
use cdk_rsx_platform::memory::VecMemory;
use core::sync::atomic::{AtomicUsize, Ordering};

static KEY_DECODES: AtomicUsize = AtomicUsize::new(0);
static VALUE_DECODES: AtomicUsize = AtomicUsize::new(0);
static BUILDER_KEY_CLONES: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct BuilderKey(u64);
impl Clone for BuilderKey {
    fn clone(&self) -> Self {
        BUILDER_KEY_CLONES.fetch_add(1, Ordering::Relaxed);
        Self(self.0)
    }
}
impl Fixed for BuilderKey {
    const WIDTH: usize = 1000;
    const CONTRACT: [u8; 32] = cdk_rsx_collections_minima::contract(
        "test-u64-le-zero-padded-to1000-v1",
        &[],
        &[u64::CONTRACT],
    );
    fn encode(&self, out: &mut [u8]) {
        out.fill(0);
        self.0.encode(&mut out[..8]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::WIDTH {
            return Err(Error::Bounds);
        }
        if bytes[8..].iter().any(|byte| *byte != 0) {
            return Err(Error::Corrupt("builder test key padding"));
        }
        u64::decode(&bytes[..8]).map(Self)
    }
}
// SAFETY: unique u64 identity with canonical zero padding; native numeric order.
unsafe impl FixedKey for BuilderKey {}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Key(u64);
impl Fixed for Key {
    const WIDTH: usize = 8;
    const CONTRACT: [u8; 32] = u64::CONTRACT;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        KEY_DECODES.fetch_add(1, Ordering::Relaxed);
        u64::decode(bytes).map(Self)
    }
}
// SAFETY: canonical u64 encoding with the same identity and total order.
unsafe impl FixedKey for Key {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Value(u64);
impl Fixed for Value {
    const WIDTH: usize = 8;
    const CONTRACT: [u8; 32] = u64::CONTRACT;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        VALUE_DECODES.fetch_add(1, Ordering::Relaxed);
        u64::decode(bytes).map(Self)
    }
}

#[test]
fn exact_lookup_reuses_search_result_and_membership_needs_no_value_decode() -> Result<()> {
    let mut arena = Arena::format(VecMemory::new())?;
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let entries = || (0..17).map(|i| (Key(i * 2), Value(i + 100))).collect();
    let sorted = FrozenSortedMap::from_sorted(
        &mut arena,
        entries(),
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    let hash = FrozenHashMap::build(
        &mut arena,
        entries(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;

    KEY_DECODES.store(0, Ordering::Relaxed);
    VALUE_DECODES.store(0, Ordering::Relaxed);
    assert_eq!(
        sorted.get(&arena, &Key(16), &mut workspace)?,
        Some(Value(108))
    );
    assert_eq!(KEY_DECODES.load(Ordering::Relaxed), 1);
    assert_eq!(VALUE_DECODES.load(Ordering::Relaxed), 1);

    VALUE_DECODES.store(0, Ordering::Relaxed);
    assert!(hash.contains_key(&arena, &Key(16), &mut workspace)?);
    assert!(!hash.contains_key(&arena, &Key(17), &mut workspace)?);
    assert_eq!(VALUE_DECODES.load(Ordering::Relaxed), 0);
    assert_eq!(
        hash.get(&arena, &Key(16), &mut workspace)?,
        Some(Value(108))
    );
    assert_eq!(VALUE_DECODES.load(Ordering::Relaxed), 1);

    let mut actual = Vec::new();
    assert_eq!(
        sorted.scan(
            &arena,
            Some(&Key(16)),
            3,
            |key, value| {
                actual.push((key, value));
                true
            },
            &mut workspace,
        )?,
        3
    );
    assert_eq!(
        actual,
        vec![
            (Key(16), Value(108)),
            (Key(18), Value(109)),
            (Key(20), Value(110))
        ]
    );
    Ok(())
}

enum Fault {
    Read,
    Count,
    Children,
}
struct FaultStorage<'a> {
    inner: &'a Arena<VecMemory>,
    fault: Fault,
}
impl Storage for FaultStorage<'_> {
    fn root(&self) -> Root {
        self.inner.root()
    }
    fn allocate(&mut self, _: CollectionId) -> Result<Block> {
        Err(Error::InvalidInput("read-only fault storage"))
    }
    fn validate(&self, owner: CollectionId) -> Result<()> {
        self.inner.validate(owner)
    }
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        if matches!(self.fault, Fault::Read) {
            return Err(Error::Corrupt("injected frozen read"));
        }
        self.inner.read(block, at, out)?;
        match self.fault {
            Fault::Read => unreachable!(),
            Fault::Count => out[..4].copy_from_slice(&u32::MAX.to_le_bytes()),
            Fault::Children => {
                let count = u32::from_le_bytes(out[..4].try_into().unwrap()) as usize;
                let values_at = 8 + FrozenSortedMap::<u64, u64>::DIRECTORY_CAPACITY * 8;
                out[values_at..values_at + count * 8].fill(0xff);
            }
        }
        Ok(())
    }
    fn write(&mut self, _: BlockRef<'_>, _: u64, _: &[u8]) -> Result<()> {
        Err(Error::InvalidInput("read-only fault storage"))
    }
    fn read_collection(
        &self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        if matches!(self.fault, Fault::Read) {
            return Err(Error::Corrupt("injected frozen read"));
        }
        self.inner.read_collection(block, at, out)?;
        match self.fault {
            Fault::Read => unreachable!(),
            Fault::Count => out[..4].copy_from_slice(&u32::MAX.to_le_bytes()),
            Fault::Children => {
                let count = u32::from_le_bytes(out[..4].try_into().unwrap()) as usize;
                let values_at = 8 + FrozenSortedMap::<u64, u64>::DIRECTORY_CAPACITY * 8;
                out[values_at..values_at + count * 8].fill(0xff);
            }
        }
        Ok(())
    }
    fn write_collection(
        &mut self,
        _: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        _: u64,
        _: &[u8],
    ) -> Result<()> {
        Err(Error::InvalidInput("read-only fault storage"))
    }
}

#[test]
fn read_failures_counts_and_directory_child_bounds_still_reject() -> Result<()> {
    let mut arena = Arena::format(VecMemory::new())?;
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let entries = || (0..1000u64).map(|i| (i * 2, !i)).collect();
    let sorted = FrozenSortedMap::from_sorted(
        &mut arena,
        entries(),
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    let hash = FrozenHashMap::build(
        &mut arena,
        entries(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    for fault in [Fault::Read, Fault::Count] {
        let storage = FaultStorage {
            inner: &arena,
            fault,
        };
        assert!(matches!(
            hash.get(&storage, &42, &mut workspace),
            Err(Error::Corrupt(_))
        ));
        assert!(matches!(
            hash.contains_key(&storage, &42, &mut workspace),
            Err(Error::Corrupt(_))
        ));
        assert!(matches!(
            sorted.get(&storage, &42, &mut workspace),
            Err(Error::Corrupt(_))
        ));
        let mut out = [Some(37)];
        assert!(matches!(
            sorted.get_many(&storage, &[42], &mut out, &mut workspace),
            Err(Error::Corrupt(_))
        ));
        assert_eq!(out, [Some(37)]);
    }
    let storage = FaultStorage {
        inner: &arena,
        fault: Fault::Children,
    };
    assert!(matches!(
        sorted.get(&storage, &42, &mut workspace),
        Err(Error::Corrupt("frozen sorted child index"))
    ));
    assert!(matches!(
        sorted.scan(&storage, Some(&42), 4, |_, _| true, &mut workspace),
        Err(Error::Corrupt("frozen sorted child index"))
    ));
    let mut out = [Some(37)];
    assert!(matches!(
        sorted.get_many(&storage, &[42], &mut out, &mut workspace),
        Err(Error::Corrupt("frozen sorted child index"))
    ));
    assert_eq!(out, [Some(37)]);
    assert_eq!(hash.get(&arena, &42, &mut workspace)?, Some(!21));
    assert_eq!(sorted.get(&arena, &42, &mut workspace)?, Some(!21));
    Ok(())
}

#[test]
fn sorted_builds_borrow_original_maxima_across_four_levels_without_key_clones() -> Result<()> {
    let mut arena = Arena::format(VecMemory::new())?;
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    BUILDER_KEY_CLONES.store(0, Ordering::Relaxed);
    let sorted = FrozenSortedMap::from_sorted(
        &mut arena,
        (0..137u64).map(|i| (BuilderKey(i * 2), !i)).collect(),
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    let unsorted = FrozenSortedMap::build(
        &mut arena,
        (0..137u64).rev().map(|i| (BuilderKey(i * 2), !i)).collect(),
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    assert_eq!(BUILDER_KEY_CLONES.load(Ordering::Relaxed), 0);
    assert_eq!(sorted.height(), 4);
    assert_eq!(sorted.leaf_count(), 35);
    assert_eq!(sorted.node_count(), 48);
    for map in [&sorted, &unsorted] {
        for key in 0..280u64 {
            workspace.bytes_mut().fill(0xa5);
            let expected = (key.is_multiple_of(2) && key / 2 < 137).then(|| !(key / 2));
            assert_eq!(map.get(&arena, &BuilderKey(key), &mut workspace)?, expected);
        }
        let mut visited = Vec::new();
        assert_eq!(
            map.scan(
                &arena,
                Some(&BuilderKey(43)),
                47,
                |key, value| {
                    visited.push((key.0, value));
                    true
                },
                &mut workspace,
            )?,
            47
        );
        assert_eq!(
            visited,
            (22..69u64).map(|i| (i * 2, !i)).collect::<Vec<_>>()
        );
    }
    Ok(())
}

#[test]
fn set_builder_preserves_exact_seeded_placement_and_bounded_rejection() -> Result<()> {
    let mut arena = Arena::format(VecMemory::new())?;
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let keys: Vec<_> = (0..7000u64)
        .map(|i| i.wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .collect();
    let map = FrozenHashMap::build(
        &mut arena,
        keys.iter().rev().map(|key| (*key, ())).collect(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    let set = FrozenHashSet::build(
        &mut arena,
        keys.clone(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    assert_eq!(map.stats(), set.stats());
    for key in keys.iter().chain([u64::MAX, u64::MAX - 1, 31].iter()) {
        workspace.bytes_mut().fill(0x5a);
        let wanted = keys.contains(key);
        assert_eq!(set.contains(&arena, key, &mut workspace)?, wanted);
        assert_eq!(map.contains_key(&arena, key, &mut workspace)?, wanted);
    }
    let live_blocks = arena.root().allocated_blocks();
    for (keys, config, expected) in [
        (
            vec![5u64, 5],
            HashBuildConfig::default(),
            Error::InvalidInput("duplicate frozen hash key"),
        ),
        (
            vec![1u64],
            HashBuildConfig {
                max_entries: 0,
                ..HashBuildConfig::default()
            },
            Error::Capacity,
        ),
        (
            vec![],
            HashBuildConfig {
                reseed_attempts: 0,
                ..HashBuildConfig::default()
            },
            Error::InvalidInput("frozen hash build limits"),
        ),
    ] {
        assert_eq!(
            FrozenHashSet::build(&mut arena, keys, config, &mut workspace).err(),
            Some(expected)
        );
        assert_eq!(arena.root().allocated_blocks(), live_blocks);
    }
    Ok(())
}
