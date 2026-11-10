mod indexed_support;

use cdk_rsx_collections_minima::{
    Arena, Error, Fixed, FixedKey, FrozenHashMap, FrozenHashSet, HashBuildConfig, NodeBuffer,
    Result,
};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use indexed_support::storage;
use std::{cell::Cell, cmp::Reverse, collections::BTreeMap, rc::Rc};

#[test]
fn hash_batches_preserve_all_original_values_duplicates_misses_and_read_bounds() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for n in [0, 1, 128, 3800, 8192u64] {
        let expected: BTreeMap<_, _> = (0..n).map(|i| (i * 2 + 1, !i)).collect();
        let map = FrozenHashMap::build(
            &mut arena,
            expected.iter().rev().map(|(&k, &v)| (k, v)).collect(),
            HashBuildConfig::default(),
            &mut workspace,
        )?;
        let set = FrozenHashSet::build(
            &mut arena,
            expected.keys().rev().copied().collect(),
            HashBuildConfig::default(),
            &mut workspace,
        )?;
        let mut keys: Vec<_> = expected.keys().rev().copied().collect();
        keys.extend([0, 1, 1, n * 2, u64::MAX]);
        let mut values = vec![Some(37); keys.len()];
        counter.reset();
        workspace.bytes_mut().fill(0xa5);
        map.get_many(&arena, &keys, &mut values, &mut workspace)?;
        assert_eq!(
            values,
            keys.iter()
                .map(|key| expected.get(key).copied())
                .collect::<Vec<_>>()
        );
        let reads = counter.counts().reads;
        assert!(reads.len() <= map.stats().buckets as usize * 2);
        assert!(reads.iter().all(|(at, len)| at % 4096 == 0 && *len == 4096));
        let mut present = vec![true; keys.len()];
        counter.reset();
        set.contains_many(&arena, &keys, &mut present, &mut workspace)?;
        assert_eq!(
            present,
            keys.iter()
                .map(|key| expected.contains_key(key))
                .collect::<Vec<_>>()
        );
        assert!(counter.counts().reads.len() <= set.stats().buckets as usize * 2);
        drop(map);
        drop(set);
        assert_eq!(arena.root().allocated_blocks(), 0);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ReverseKey(Reverse<u64>);
impl Fixed for ReverseKey {
    const WIDTH: usize = 8;
    const CONTRACT: [u8; 32] = [39; 32];
    fn encode(&self, bytes: &mut [u8]) {
        self.0.0.encode(bytes);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        u64::decode(bytes).map(|key| Self(Reverse(key)))
    }
}
// SAFETY: canonical u64 identity; Reverse defines a total equality-consistent order.
unsafe impl FixedKey for ReverseKey {}

#[test]
fn custom_order_empty_foreign_root_and_output_preflight_remain_exact() -> Result<()> {
    let (mut arena, counter) = storage();
    let foreign = Arena::format(VecMemory::new())?;
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let map = FrozenHashMap::build(
        &mut arena,
        (0..600u64).map(|i| (ReverseKey(Reverse(i)), !i)).collect(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    let keys = [
        ReverseKey(Reverse(599)),
        ReverseKey(Reverse(0)),
        ReverseKey(Reverse(599)),
        ReverseKey(Reverse(600)),
    ];
    let mut out = vec![None; keys.len()];
    map.get_many(&arena, &keys, &mut out, &mut workspace)?;
    assert_eq!(out, vec![Some(!599), Some(!0), Some(!599), None]);
    counter.reset();
    let mut short = [Some(37)];
    assert!(matches!(
        map.get_many(&foreign, &keys, &mut short, &mut workspace),
        Err(Error::InvalidInput(_))
    ));
    assert_eq!(short, [Some(37)]);
    assert!(counter.counts().reads.is_empty());
    assert!(
        map.get_many(&foreign, &[], &mut [], &mut workspace)
            .is_err()
    );
    let empty = FrozenHashSet::<u64>::build(
        &mut arena,
        vec![],
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    assert!(
        empty
            .contains_many(&foreign, &[1], &mut [true], &mut workspace)
            .is_err()
    );
    Ok(())
}

struct FaultMemory {
    inner: VecMemory,
    remaining: Rc<Cell<Option<usize>>>,
    corrupt: Rc<Cell<bool>>,
}
// SAFETY: the uniquely owned backend forwards all physical operations and only
// injects reads/errors; shared cells cannot alias or mutate its owned storage.
unsafe impl Memory for FaultMemory {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        if let Some(remaining) = self.remaining.get() {
            if remaining == 0 {
                return Err(Error::Corrupt("injected batch read"));
            }
            self.remaining.set(Some(remaining - 1));
        }
        self.inner.read(at, out)?;
        if self.corrupt.get() {
            out[..4].copy_from_slice(&u32::MAX.to_le_bytes());
        }
        Ok(())
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.inner.write(at, bytes)
    }
}

#[test]
fn later_read_failure_preserves_unvisited_positions_and_bad_counts_reject() -> Result<()> {
    let remaining = Rc::new(Cell::new(None));
    let corrupt = Rc::new(Cell::new(false));
    let mut arena = Arena::format(FaultMemory {
        inner: VecMemory::new(),
        remaining: remaining.clone(),
        corrupt: corrupt.clone(),
    })?;
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let map = FrozenHashMap::build(
        &mut arena,
        (0..600u64).map(|key| (key, !key)).collect(),
        HashBuildConfig::default(),
        &mut workspace,
    )?;
    let keys: Vec<_> = (0..600).rev().collect();
    let mut out = vec![Some(37); keys.len()];
    remaining.set(Some(1));
    assert!(matches!(
        map.get_many(&arena, &keys, &mut out, &mut workspace),
        Err(Error::Corrupt("injected batch read"))
    ));
    assert!(out.iter().any(|value| *value == Some(37)));
    assert!(out.iter().any(|value| *value != Some(37)));
    for (key, actual) in keys.iter().zip(out) {
        assert!(actual == Some(37) || actual == Some(!key));
    }
    remaining.set(None);
    corrupt.set(true);
    let mut out = vec![Some(37); keys.len()];
    assert!(matches!(
        map.get_many(&arena, &keys, &mut out, &mut workspace),
        Err(Error::Corrupt("frozen hash bucket count"))
    ));
    assert!(out.iter().all(|value| *value == Some(37)));
    Ok(())
}
