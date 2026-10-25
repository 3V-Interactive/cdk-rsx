mod indexed_support;

use cdk_rsx_collections_minima::{
    Arena, BitmapSet, Error, FixedBytes, FixedVec, FrozenHashMap, FrozenPrefixSums,
    FrozenSortedMap, HashBuildConfig, NodeBuffer, Result, SlotArena, SlotId, SortedBuildConfig,
};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use indexed_support::storage;
use std::{cell::Cell, collections::BTreeMap, rc::Rc};

#[test]
fn frozen_bulk_restores_original_positions_for_hits_misses_and_duplicates() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for n in [0, 1, 128, 255, 256, 8192u64] {
        let expected: BTreeMap<_, _> = (0..n).map(|i| (i * 2 + 1, !i)).collect();
        let map = FrozenSortedMap::build(
            &mut arena,
            expected
                .iter()
                .rev()
                .map(|(&key, &value)| (key, value))
                .collect(),
            SortedBuildConfig::default(),
            &mut workspace,
        )?;
        let mut keys: Vec<_> = expected.keys().rev().copied().collect();
        keys.extend([0, 1, 1, n * 2, u64::MAX]);
        let mut actual = vec![Some(37); keys.len()];
        counter.reset();
        workspace.bytes_mut().fill(0xa5);
        map.get_many(&arena, &keys, &mut actual, &mut workspace)?;
        assert_eq!(
            actual,
            keys.iter()
                .map(|key| expected.get(key).copied())
                .collect::<Vec<_>>()
        );
        let reads = counter.counts().reads;
        if n == 0 {
            assert!(reads.is_empty());
        } else {
            assert!(reads.len() <= map.leaf_count() as usize * map.height() as usize + 1);
            assert!(reads.iter().all(|(at, len)| at % 4096 == 0 && *len == 4096));
        }
        for key in [0, 1, n, n * 2, u64::MAX] {
            let mut out = [Some(37)];
            map.get_many(&arena, &[key], &mut out, &mut workspace)?;
            assert_eq!(out, [expected.get(&key).copied()]);
        }
        drop(map);
        assert_eq!(arena.root().allocated_blocks(), 0);
    }
    Ok(())
}

#[test]
fn frozen_bulk_handles_multiple_directory_levels_and_wide_keys() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let key = |i: u64| {
        let mut bytes = [0; 1000];
        bytes[..8].copy_from_slice(&i.to_be_bytes());
        FixedBytes(bytes)
    };
    let map = FrozenSortedMap::from_sorted(
        &mut arena,
        (0..257).map(|i| (key(i * 2), i)).collect(),
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    assert!(map.height() >= 4);
    let keys: Vec<_> = (0..514).rev().map(key).collect();
    let mut out = vec![None; keys.len()];
    counter.reset();
    map.get_many(&arena, &keys, &mut out, &mut workspace)?;
    for (i, actual) in (0..514u64).rev().zip(out) {
        assert_eq!(actual, i.is_multiple_of(2).then_some(i / 2));
    }
    assert!(counter.counts().reads.len() <= map.leaf_count() as usize * map.height() as usize + 4);
    Ok(())
}

#[test]
fn narrow_membership_and_scan_never_decode_poisoned_value_tails() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let entries: Vec<_> = (0..600u64).map(|i| (i, !i)).collect();
    let hash = FrozenHashMap::build(
        &mut arena,
        entries.clone(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    for key in [0, 255, 599, u64::MAX] {
        counter.reset();
        workspace.bytes_mut().fill(0xa5);
        assert_eq!(hash.contains_key(&arena, &key, &mut workspace)?, key < 600);
        assert!(
            counter
                .counts()
                .reads
                .iter()
                .all(|(at, len)| at % 4096 == 0 && *len == 2048)
        );
    }
    let sorted = FrozenSortedMap::from_sorted(
        &mut arena,
        entries,
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    for (start, limit, expected_spans) in [
        (None, 3, vec![2072]),
        (Some(254), 3, vec![4096, 2064]),
        (None, 258, vec![4096, 2072]),
    ] {
        counter.reset();
        workspace.bytes_mut().fill(0xa5);
        let mut actual = Vec::new();
        assert_eq!(
            sorted.scan(
                &arena,
                start.as_ref(),
                limit,
                |key, value| {
                    actual.push((key, value));
                    true
                },
                &mut workspace
            )?,
            limit
        );
        assert_eq!(
            actual,
            (start.unwrap_or(0)..)
                .take(limit)
                .map(|i| (i, !i))
                .collect::<Vec<_>>()
        );
        // Directory reads precede leaves only when an explicit start is used.
        let reads = counter.counts().reads;
        let spans: Vec<_> = reads
            .iter()
            .skip(usize::from(start.is_some()))
            .map(|(_, len)| *len)
            .collect();
        assert_eq!(spans, expected_spans);
    }
    Ok(())
}

#[test]
fn slot_groups_bound_non_power_of_two_nodes_before_maximum_stale_indices() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut slots = SlotArena::<u64>::new(&mut arena)?;
    let ids: Vec<_> = (0..171)
        .map(|i| slots.allocate(&mut arena, &i, &mut workspace))
        .collect::<Result<_>>()?;
    let requested = [
        ids[169],
        ids[169],
        ids[170],
        SlotId::new(slots.identity(), 171, 1)?,
        SlotId::new(slots.identity(), u64::MAX, 1)?,
    ];
    counter.reset();
    let mut values = Vec::new();
    assert_eq!(
        slots.get_many(
            &arena,
            &requested,
            |id, value| {
                values.push((id.index(), value));
                true
            },
            &mut workspace
        )?,
        requested.len()
    );
    assert_eq!(
        values,
        vec![
            (169, Some(169)),
            (169, Some(169)),
            (170, Some(170)),
            (171, None),
            (u64::MAX, None)
        ]
    );
    assert_eq!(
        counter
            .counts()
            .reads
            .iter()
            .map(|(_, len)| *len)
            .collect::<Vec<_>>(),
        [24, 24]
    );
    let mut vector = FixedVec::<FixedBytes<10>>::new(&mut arena)?;
    vector.extend_from_slice(&mut arena, &vec![FixedBytes([3; 10]); 410], &mut workspace)?;
    counter.reset();
    let mut seen = Vec::new();
    vector.get_many(
        &arena,
        &[408, 408, 409],
        |index, value| {
            seen.push((index, value));
            true
        },
        &mut workspace,
    )?;
    assert_eq!(seen.len(), 3);
    assert_eq!(
        counter
            .counts()
            .reads
            .iter()
            .map(|(_, len)| *len)
            .collect::<Vec<_>>(),
        [10, 10]
    );
    Ok(())
}

#[test]
fn scalar_and_metadata_only_shortcuts_keep_foreign_owner_rejection() -> Result<()> {
    let (mut arena, _) = storage();
    let (mut foreign, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut bitmap = BitmapSet::new(&mut arena, 100)?;
    bitmap.insert(&mut arena, 3, &mut workspace)?;
    let sums = FrozenPrefixSums::from_slice(&mut arena, &[1, 2, 3, 4], &mut workspace)?;
    for id in [3, 99, 100, u64::MAX] {
        assert!(bitmap.contains(&foreign, id, &mut workspace).is_err());
        assert!(bitmap.remove(&mut foreign, id, &mut workspace).is_err());
        assert!(bitmap.insert(&mut foreign, id, &mut workspace).is_err());
    }
    assert_eq!(bitmap.len(), 1);
    for end in [0, 1, 4] {
        assert!(sums.prefix(&foreign, end, &mut workspace).is_err());
    }
    for (start, end) in [(0, 0), (0, 4), (0, 1), (1, 4), (1, 2)] {
        assert!(sums.sum(&foreign, start, end, &mut workspace).is_err());
    }
    let sorted = FrozenSortedMap::from_sorted(
        &mut arena,
        vec![(1u64, 7u64)],
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    let mut out = [Some(91)];
    assert!(
        sorted
            .get_many(&foreign, &[1], &mut out, &mut workspace)
            .is_err()
    );
    assert_eq!(out, [Some(91)]);
    assert!(
        sorted
            .get_many(&arena, &[], &mut out, &mut workspace)
            .is_err()
    );
    assert_eq!(out, [Some(91)]);
    assert!(counter.counts().reads.is_empty());
    Ok(())
}

struct FailingMemory {
    bytes: VecMemory,
    left: Rc<Cell<Option<usize>>>,
}
// SAFETY: this uniquely owned backend only injects read failures; it exposes no
// mutable alias and forwards all physical byte operations unchanged.
unsafe impl Memory for FailingMemory {
    fn len(&self) -> u64 {
        self.bytes.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.bytes.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        if let Some(left) = self.left.get() {
            if left == 0 {
                return Err(Error::Capacity);
            }
            self.left.set(Some(left - 1));
        }
        self.bytes.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.bytes.write(at, bytes)
    }
}

#[test]
fn frozen_bulk_failure_preserves_unvisited_original_positions() -> Result<()> {
    let left = Rc::new(Cell::new(None));
    let mut arena = Arena::format(FailingMemory {
        bytes: VecMemory::new(),
        left: left.clone(),
    })?;
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let map = FrozenSortedMap::from_sorted(
        &mut arena,
        (0..600u64).map(|i| (i, !i)).collect(),
        SortedBuildConfig::default(),
        &mut workspace,
    )?;
    let keys: Vec<_> = (0..600u64).rev().collect();
    let mut out = vec![Some(37); keys.len()];
    left.set(Some(0));
    assert_eq!(
        map.get_many(&arena, &keys, &mut out, &mut workspace),
        Err(Error::Capacity)
    );
    assert!(out.iter().all(|value| *value == Some(37)));
    left.set(Some(2)); // First directory and first leaf complete; next directory fails.
    assert_eq!(
        map.get_many(&arena, &keys, &mut out, &mut workspace),
        Err(Error::Capacity)
    );
    for (&key, actual) in keys.iter().zip(out) {
        assert_eq!(actual, if key < 255 { Some(!key) } else { Some(37) });
    }
    Ok(())
}
