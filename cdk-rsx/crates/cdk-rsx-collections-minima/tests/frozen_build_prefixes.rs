mod indexed_support;
use cdk_rsx_collections_minima::{
    Collection, FixedBytes, FrozenHashMap, FrozenHashSet, FrozenSortedMap, NodeBuffer, Storage,
};
use cdk_rsx_platform::memory::Memory;
use indexed_support::storage;
use std::collections::{BTreeMap, BTreeSet};

fn key(i: u64) -> FixedBytes<10> {
    let mut bytes = [0xb7; 10];
    bytes[..8].copy_from_slice(&i.to_be_bytes());
    FixedBytes(bytes)
}
fn value(i: u64) -> FixedBytes<7> {
    let mut bytes = [0; 7];
    bytes.copy_from_slice(&(!i).to_le_bytes()[..7]);
    FixedBytes(bytes)
}
fn poison(storage: &mut dyn Storage) {
    let mut old = Collection::new(storage).unwrap();
    old.ensure_nodes(storage, 16).unwrap();
    old.write_at(storage, 0, &vec![0xcd; 65536]).unwrap();
    drop(old);
    assert_eq!(storage.root().allocated_blocks(), 0);
}
fn assert_padding(bytes: &[u8], used: &[bool]) {
    for (index, (&byte, &occupied)) in bytes.iter().zip(used).enumerate() {
        if !occupied {
            assert_eq!(byte, 0, "nonzero canonical gap/tail at {index}");
        }
    }
}
fn mark(used: &mut [bool], at: usize, width: usize) {
    used[at..at + width].fill(true);
}
fn count(bytes: &[u8], at: usize, used: &mut [bool]) -> usize {
    mark(used, at, 4);
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

#[test]
fn sparse_hash_nodes_keep_exact_keys_values_and_zero_bytes_on_physical_reuse() {
    for n in [1u64, 32, 1003] {
        for set in [false, true] {
            let (mut arena, counter) = storage();
            poison(&mut arena);
            let mut buffer = NodeBuffer::new();
            let mut w = buffer.workspace();
            w.bytes_mut().fill(0xa5);
            let expected: BTreeMap<_, _> = (0..n)
                .map(|i| (key(i).0, if set { vec![] } else { value(i).0.to_vec() }))
                .collect();
            let (capacity, buckets, owner) = if set {
                let owner = FrozenHashSet::build(
                    &mut arena,
                    (0..n).rev().map(key).collect(),
                    Default::default(),
                    &mut w,
                )
                .unwrap();
                for i in 0..n {
                    assert!(owner.contains(&arena, &key(i), &mut w).unwrap());
                }
                (
                    FrozenHashMap::<FixedBytes<10>, ()>::BUCKET_CAPACITY,
                    owner.stats().buckets,
                    Box::new(owner) as Box<dyn std::any::Any>,
                )
            } else {
                let owner = FrozenHashMap::build(
                    &mut arena,
                    (0..n).rev().map(|i| (key(i), value(i))).collect(),
                    Default::default(),
                    &mut w,
                )
                .unwrap();
                for i in 0..n {
                    assert_eq!(owner.get(&arena, &key(i), &mut w).unwrap(), Some(value(i)));
                }
                (
                    FrozenHashMap::<FixedBytes<10>, FixedBytes<7>>::BUCKET_CAPACITY,
                    owner.stats().buckets,
                    Box::new(owner) as Box<dyn std::any::Any>,
                )
            };
            assert_eq!(buckets, 16);
            let bytes = arena.with_memory(|memory| {
                let mut bytes = vec![0; 65536];
                memory.read(65536, &mut bytes).unwrap();
                bytes
            });
            let mut used = vec![false; 65536];
            let mut seen = BTreeSet::new();
            for bucket in 0..buckets as usize {
                let at = bucket * 4096;
                let count = count(&bytes, at, &mut used);
                assert!(count <= capacity);
                let mut previous = None;
                for slot in 0..count {
                    let k = at + 8 + slot * 10;
                    let key: [u8; 10] = bytes[k..k + 10].try_into().unwrap();
                    assert!(previous.is_none_or(|previous| previous < key));
                    previous = Some(key);
                    assert!(seen.insert(key));
                    mark(&mut used, k, 10);
                    let expected = expected.get(&key).unwrap();
                    let v = at + 8 + capacity * 10 + slot * expected.len();
                    assert_eq!(&bytes[v..v + expected.len()], expected);
                    mark(&mut used, v, expected.len());
                }
            }
            assert_eq!(seen.len(), n as usize);
            assert_padding(&bytes, &used);
            assert!(counter.counts().writes.iter().any(|(_, len)| *len < 4096));
            drop(owner);
            assert_eq!(arena.root().allocated_blocks(), 0);
        }
    }
}

#[test]
fn sorted_leaf_and_directory_prefixes_preserve_complete_nondividing_layout() {
    for n in [1u64, 32, 1003] {
        let (mut arena, _) = storage();
        poison(&mut arena);
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        w.bytes_mut().fill(0xa5);
        let owner = FrozenSortedMap::build(
            &mut arena,
            (0..n).rev().map(|i| (key(i), value(i))).collect(),
            Default::default(),
            &mut w,
        )
        .unwrap();
        let capacity = FrozenSortedMap::<FixedBytes<10>, FixedBytes<7>>::LEAF_CAPACITY;
        let directory = FrozenSortedMap::<FixedBytes<10>, FixedBytes<7>>::DIRECTORY_CAPACITY;
        let leaves = (n as usize).div_ceil(capacity);
        assert!(leaves <= directory);
        let bytes = arena.with_memory(|memory| {
            let mut bytes = vec![0; 65536];
            memory.read(65536, &mut bytes).unwrap();
            bytes
        });
        let mut used = vec![false; 65536];
        for leaf in 0..leaves {
            let at = leaf * 4096;
            let count = count(&bytes, at, &mut used);
            assert_eq!(count, (n as usize - leaf * capacity).min(capacity));
            for slot in 0..count {
                let i = (leaf * capacity + slot) as u64;
                let k = at + 8 + slot * 10;
                let v = at + 8 + capacity * 10 + slot * 7;
                assert_eq!(&bytes[k..k + 10], &key(i).0);
                assert_eq!(&bytes[v..v + 7], &value(i).0);
                mark(&mut used, k, 10);
                mark(&mut used, v, 7);
            }
        }
        if leaves > 1 {
            let at = leaves * 4096;
            assert_eq!(count(&bytes, at, &mut used), leaves);
            for child in 0..leaves {
                let k = at + 8 + child * 10;
                let v = at + 8 + directory * 10 + child * 8;
                assert_eq!(
                    &bytes[k..k + 10],
                    &key((((child + 1) * capacity).min(n as usize) - 1) as u64).0
                );
                assert_eq!(
                    u64::from_le_bytes(bytes[v..v + 8].try_into().unwrap()),
                    child as u64
                );
                mark(&mut used, k, 10);
                mark(&mut used, v, 8);
            }
        }
        assert_padding(&bytes, &used);
        for i in 0..n {
            assert_eq!(owner.get(&arena, &key(i), &mut w).unwrap(), Some(value(i)));
        }
        drop(owner);
        assert_eq!(arena.root().allocated_blocks(), 0);
    }
}
