use super::*;
use crate::{Arena, Block, FixedBytes, FixedText, NodeBuffer, Root};
use cdk_rsx_engine_minima::BlockRef;
use cdk_rsx_platform::memory::VecMemory;
use core::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn prepared_hash_entries_preserve_canonical_domains_across_key_widths() {
    fn check<K: FixedKey>(key: &K, workspace: &mut Workspace<'_>) {
        let mut encoded = vec![0; K::WIDTH];
        key.encode(&mut encoded);
        for seed in [0, 1, u64::MAX, 0x8f31_ef17_325a_921d] {
            for partitions in [0, 1, 7, 4096] {
                let expected_base = xxh64(&encoded, seed ^ PLACEMENT_DOMAIN);
                let expected_partition =
                    ((u128::from(xxh64(&encoded, seed)) * u128::from(partitions)) >> 64) as u32;
                let expected_bucket = bucket(xxh64(&encoded, seed ^ BUCKET_DOMAIN));
                let entry = hash_entry(key, seed, partitions, workspace);
                assert_eq!(
                    (entry.base, entry.partition, entry.bucket),
                    (expected_base, expected_partition, expected_bucket)
                );
            }
        }
    }
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut state = 17;
    for _ in 0..1024 {
        let word = random(&mut state);
        check(&word, &mut workspace);
        check(&FixedBytes(word.to_le_bytes()), &mut workspace);
        check(
            &FixedBytes::<7>(core::array::from_fn(|i| (word >> (i * 8)) as u8)),
            &mut workspace,
        );
        check(
            &FixedBytes::<9>(core::array::from_fn(|i| word.rotate_left(i as u32) as u8)),
            &mut workspace,
        );
        check(
            &FixedBytes::<32>(core::array::from_fn(|i| word.rotate_left(i as u32) as u8)),
            &mut workspace,
        );
    }
}

#[derive(Default)]
struct Counts {
    roots: usize,
    reads: Vec<(u64, usize)>,
    writes: Vec<(u64, usize)>,
    allocations: usize,
}
struct CountStorage {
    arena: Arena<VecMemory>,
    counts: RefCell<Counts>,
    allocation_limit: Option<usize>,
    fail_write: Option<usize>,
}
impl CountStorage {
    fn new() -> Self {
        Self {
            arena: Arena::format(VecMemory::new()).unwrap(),
            counts: RefCell::default(),
            allocation_limit: None,
            fail_write: None,
        }
    }
    fn reset(&self) {
        *self.counts.borrow_mut() = Counts::default();
    }
}
impl Storage for CountStorage {
    fn root(&self) -> Root {
        self.counts.borrow_mut().roots += 1;
        self.arena.root()
    }
    fn same_root(&self, root: &Root) -> bool {
        self.arena.same_root(root)
    }
    fn validate(&self, owner: CollectionId) -> Result<()> {
        self.arena.validate(owner)
    }
    fn allocate(&mut self, owner: CollectionId) -> Result<Block> {
        if self.allocation_limit == Some(self.counts.borrow().allocations) {
            return Err(Error::Capacity);
        }
        let block = self.arena.allocate(owner)?;
        assert_eq!(block.offset() % 65536, 0);
        self.counts.borrow_mut().allocations += 1;
        Ok(block)
    }
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        self.arena.read(block, at, out)?;
        self.counts
            .borrow_mut()
            .reads
            .push((block.offset() + at, out.len()));
        Ok(())
    }
    fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
        if self.fail_write == Some(self.counts.borrow().writes.len()) {
            return Err(Error::Corrupt("injected write"));
        }
        self.arena.write(block, at, bytes)?;
        self.counts
            .borrow_mut()
            .writes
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
        self.counts
            .borrow_mut()
            .reads
            .push((block.offset() + at, out.len()));
        Ok(())
    }
    fn write_collection(
        &mut self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> Result<()> {
        if self.fail_write == Some(self.counts.borrow().writes.len()) {
            return Err(Error::Corrupt("injected write"));
        }
        self.arena.write_collection(block, at, bytes)?;
        self.counts
            .borrow_mut()
            .writes
            .push((block.offset() + at, bytes.len()));
        Ok(())
    }
}
fn build(storage: &mut dyn Storage, n: u64, workspace: &mut Workspace) -> FrozenPhobic<u64> {
    FrozenPhobic::build(storage, (0..n).collect(), Default::default(), workspace).unwrap()
}
fn bytes<K: FixedKey>(map: &FrozenPhobic<K>, storage: &dyn Storage) -> Vec<u8> {
    let mut out = vec![0; map.seed_bytes() as usize];
    map.collection.read_at(storage, 0, &mut out).unwrap();
    out
}
fn random(counter: &mut u64) -> u64 {
    *counter = counter.wrapping_add(0x9e3779b97f4a7c15);
    mixed(*counter)
}

#[test]
fn optimized_bucket_table_matches_primary_formula_and_is_monotone() {
    assert_eq!(BETA_Q32[0], 0);
    assert_eq!(BETA_Q32[2048], u32::MAX);
    assert!(BETA_Q32.windows(2).all(|p| p[0] <= p[1]));
    // The analytic formula is independently evaluated only in native tests.
    for i in 0..2048 {
        let x = i as f64 / 2048.0;
        let expected = x + 0.95 * (1.0 - x) * (1.0 - x).ln();
        assert!((BETA_Q32[i] as f64 / 4294967296.0 - expected).abs() < 3e-10);
    }
    for i in 0..100000u64 {
        let hash = i.wrapping_mul(u64::MAX / 100000);
        let x = (hash >> 32) as f64 / 4294967296.0;
        let y = x + 0.95 * (1.0 - x) * (1.0 - x).ln();
        let got = bucket(hash);
        assert!(got < 64);
        assert!((got as f64 / 64.0 - y).abs() < 1.0 / 64.0 + 0.0002);
    }
    // Beta_epsilon intentionally assigns more keys to early buckets than uniform.
    assert!(bucket(1u64 << 63) < 32);
}

#[test]
fn compact_packing_matches_independent_bit_by_bit_reference_all_widths_offsets() {
    let mut rng = 0;
    for width in 0..=32 {
        for bit in 0..80u64 {
            let value = if width == 32 {
                random(&mut rng) as u32
            } else {
                random(&mut rng) as u32 & ((1u32 << width) - 1)
            };
            let mut packed = vec![0; 20];
            pack(&mut packed, bit, width, value);
            let mut expected = vec![0; 20];
            for offset in 0..width {
                if (value >> offset) & 1 != 0 {
                    let at = bit + offset as u64;
                    expected[(at / 8) as usize] |= 1 << (at % 8);
                }
            }
            assert_eq!(packed, expected);
            assert_eq!(unpack(&packed, bit, width), value);
        }
    }
}

#[test]
fn pilot_search_matches_independent_bruteforce_and_checks_self_collisions() {
    let mut rng = 1;
    for size in [3, 8, 17, 64] {
        for count in 1..=size.min(7) {
            let keys: Vec<_> = (0..count)
                .map(|_| Entry {
                    base: random(&mut rng),
                    partition: 0,
                    bucket: 0,
                })
                .collect();
            let mut taken = vec![0; size as usize];
            for i in 0..(size - count) / 2 {
                taken[i as usize] = 1;
            }
            let expected = (0..100000).find(|&pilot| {
                let points: Vec<_> = keys
                    .iter()
                    .map(|key| position(key.base, pilot, size))
                    .collect();
                points.iter().all(|&point| taken[point as usize] == 0)
                    && points.iter().copied().collect::<BTreeSet<_>>().len() == points.len()
            });
            let config = PhobicBuildConfig {
                max_pilot: 100000,
                ..Default::default()
            };
            let mut positions = Vec::new();
            let mut next_free = 0;
            let mut checks = 0;
            let result = find_pilot(
                &keys,
                size,
                &mut taken,
                &mut positions,
                &mut next_free,
                config,
                &mut checks,
            )
            .map(|r| r.unwrap());
            if count > 1 {
                assert_eq!(result, expected);
            } else {
                assert!(result.is_some());
            }
            if let Some(pilot) = result {
                let points: BTreeSet<_> = keys
                    .iter()
                    .map(|key| position(key.base, pilot, size))
                    .collect();
                assert_eq!(points.len(), keys.len());
                assert!(points.into_iter().all(|point| taken[point as usize] == 1));
            }
        }
    }
}

#[test]
fn complete_inputs_map_to_exact_permutations_across_sizes_seeds_and_encodings() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    for n in [1, 2, 3, 31, 255, 256, 257, 1000, 10000, 65536] {
        for seed in [0, 17, u64::MAX] {
            let keys: Vec<_> = (0..n)
                .rev()
                .map(|x| (x as u64).wrapping_mul(0x9e3779b97f4a7c15))
                .collect();
            let map = FrozenPhobic::build(
                &mut arena,
                keys.clone(),
                PhobicBuildConfig {
                    seed,
                    ..Default::default()
                },
                &mut buffer.workspace(),
            )
            .unwrap();
            let mut seen = vec![false; n];
            for key in keys {
                let i = map
                    .index(&arena, &key, &mut buffer.workspace())
                    .unwrap()
                    .unwrap() as usize;
                assert!(i < n);
                assert!(!seen[i], "n={n} seed={seed}");
                seen[i] = true;
            }
            assert!(seen.into_iter().all(|bit| bit));
            assert_eq!(map.len(), n as u64);
            assert!(map.stats().seed_bytes <= map.stats().raw_seed_bytes);
        }
    }
    let keys = vec![
        FixedText::<10>::new("abcdefghij").unwrap(),
        FixedText::<10>::new("0123456789").unwrap(),
    ];
    let map = FrozenPhobic::build(
        &mut arena,
        keys.clone(),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    let mut seen = BTreeSet::new();
    for key in keys {
        seen.insert(map.index(&arena, &key, &mut buffer.workspace()).unwrap());
    }
    assert_eq!(seen.len(), 2);
    assert_ne!(
        FrozenPhobic::<u64>::CONTRACT,
        FrozenPhobic::<FixedBytes<8>>::CONTRACT
    );
}

#[test]
fn actual_saved_columns_are_interleaved_and_use_independent_bit_widths() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let map = build(&mut arena, 100000, &mut buffer.workspace());
    let encoded = bytes(&map, &arena);
    let mut used = BTreeMap::<(u32, u32), Vec<(u64, u64)>>::new();
    for key in 0..100000 {
        let entry = hash_entry(&key, map.seed, map.partitions, &mut buffer.workspace());
        let index = map
            .index(&arena, &key, &mut buffer.workspace())
            .unwrap()
            .unwrap();
        used.entry((entry.partition, entry.bucket))
            .or_default()
            .push((entry.base, index));
    }
    let mut cursor = 0;
    for (bucket, column) in map.columns.iter().enumerate() {
        assert_eq!(column.bit_offset, cursor);
        let mut maximum = 0;
        for partition in 0..map.partitions {
            let bit = column.bit_offset + partition as u64 * column.width as u64;
            let pilot = unpack(&encoded, bit, column.width);
            maximum = maximum.max(pilot);
            let low = map.offsets[partition as usize];
            let size = map.offsets[partition as usize + 1] - low;
            if let Some(keys) = used.get(&(partition, bucket as u32)) {
                for &(base, index) in keys {
                    assert_eq!(index, u64::from(low + position(base, pilot, size)));
                }
            }
        }
        assert_eq!(column.width, 32 - maximum.leading_zeros() as u8);
        cursor += map.partitions as u64 * column.width as u64;
    }
    assert_eq!(cursor, map.seed_bits);
    assert!(
        map.columns
            .iter()
            .map(|c| c.width)
            .collect::<BTreeSet<_>>()
            .len()
            > 3
    );
    assert!(map.seed_bytes() < map.stats().raw_seed_bytes / 2);
}

#[test]
fn randomized_datasets_remain_collision_free_after_seed_decoding() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut rng = 42;
    for trial in 0..24 {
        let n = trial * 127 + 1;
        let mut set = BTreeSet::new();
        while set.len() < n {
            set.insert(random(&mut rng));
        }
        let mut keys: Vec<_> = set.into_iter().collect();
        for at in (1..n).rev() {
            keys.swap(at, random(&mut rng) as usize % (at + 1));
        }
        let map = FrozenPhobic::build(
            &mut arena,
            keys.clone(),
            PhobicBuildConfig {
                seed: random(&mut rng),
                ..Default::default()
            },
            &mut buffer.workspace(),
        )
        .unwrap();
        let indices: BTreeSet<_> = keys
            .iter()
            .map(|key| {
                map.index(&arena, key, &mut buffer.workspace())
                    .unwrap()
                    .unwrap()
            })
            .collect();
        assert_eq!(indices, (0..n as u64).collect());
    }
}

#[test]
fn empty_singleton_and_unknown_results_do_not_claim_membership() {
    fn retained<T: NyxusData>() {}
    retained::<FrozenPhobic<u64>>();
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let empty = build(&mut storage, 0, &mut buffer.workspace());
    assert!(empty.is_empty());
    assert_eq!(empty.block_count(), 0);
    storage.reset();
    assert_eq!(
        empty.index(&storage, &0, &mut buffer.workspace()).unwrap(),
        None
    );
    assert!(storage.counts.borrow().reads.is_empty());
    let one = build(&mut storage, 1, &mut buffer.workspace());
    assert_eq!(
        one.index(&storage, &0, &mut buffer.workspace()).unwrap(),
        Some(0)
    );
    assert_eq!(
        one.index(&storage, &9999, &mut buffer.workspace()).unwrap(),
        Some(0)
    );
    let foreign = CountStorage::new();
    assert!(empty.index(&foreign, &0, &mut buffer.workspace()).is_err());
    assert!(one.index(&foreign, &0, &mut buffer.workspace()).is_err());
}

#[test]
fn scalar_reads_only_seed_bytes_without_header_or_metadata_fetches() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let map = build(&mut storage, 100000, &mut buffer.workspace());
    let physical = storage.counts.borrow().writes[0].0;
    let mut widths = BTreeSet::new();
    let mut crossing = false;
    for key in 0..100000 {
        let entry = hash_entry(&key, map.seed, map.partitions, &mut buffer.workspace());
        let column = map.columns[entry.bucket as usize];
        let bit = column.bit_offset + entry.partition as u64 * column.width as u64;
        let count = (bit % 8 + column.width as u64).div_ceil(8) as usize;
        if column.width == 0 {
            continue;
        }
        let first = count.min(4096 - (bit / 8 % 4096) as usize);
        if !widths.insert(count) && first == count {
            continue;
        }
        crossing |= first < count;
        storage.reset();
        map.index(&storage, &key, &mut buffer.workspace()).unwrap();
        let counts = storage.counts.borrow();
        assert_eq!(counts.roots, 0);
        assert!(counts.writes.is_empty());
        let mut expected = vec![(physical + bit / 8, first)];
        if first < count {
            expected.push((physical + bit / 8 + first as u64, count - first));
        }
        assert_eq!(counts.reads, expected);
        assert!(
            counts
                .reads
                .iter()
                .all(|&(at, len)| at / 4096 == (at + len as u64 - 1) / 4096)
        );
    }
    assert!(widths.len() >= 2);
    assert!(crossing);
}

#[test]
fn admission_failures_preserve_previous_index_identity_and_payload() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let mut map = build(&mut storage, 1000, &mut buffer.workspace());
    let id = map.identity();
    let old = bytes(&map, &storage);
    let blocks = storage.arena.root().allocated_blocks();
    for (keys, config, error) in [
        (
            vec![1, 1],
            Default::default(),
            PhobicBuildError::DuplicateKey,
        ),
        (
            vec![1, 2],
            PhobicBuildConfig {
                max_entries: 1,
                ..Default::default()
            },
            PhobicBuildError::Capacity,
        ),
        (
            vec![1, 2],
            PhobicBuildConfig {
                max_work_bytes: 1,
                ..Default::default()
            },
            PhobicBuildError::WorkLimit,
        ),
        (
            vec![1, 2],
            PhobicBuildConfig {
                max_key_checks: 0,
                ..Default::default()
            },
            PhobicBuildError::WorkLimit,
        ),
        (
            vec![1, 2],
            PhobicBuildConfig {
                max_partitions: 0,
                ..Default::default()
            },
            PhobicBuildError::Capacity,
        ),
        (
            vec![1, 2],
            PhobicBuildConfig {
                max_partition_entries: 1,
                ..Default::default()
            },
            PhobicBuildError::Capacity,
        ),
        (
            vec![1, 2],
            PhobicBuildConfig {
                max_pilot: 0,
                ..Default::default()
            },
            PhobicBuildError::InvalidConfig,
        ),
    ] {
        storage.reset();
        assert_eq!(
            map.replace(&mut storage, keys, config, &mut buffer.workspace()),
            Err(error)
        );
        assert!(
            storage.counts.borrow().reads.is_empty() && storage.counts.borrow().writes.is_empty()
        );
        assert_eq!(storage.counts.borrow().allocations, 0);
        assert_eq!(map.identity(), id);
        assert_eq!(bytes(&map, &storage), old);
        assert_eq!(storage.arena.root().allocated_blocks(), blocks);
    }
    storage.reset();
    storage.allocation_limit = Some(1);
    assert_eq!(
        map.replace(
            &mut storage,
            (0..300000).collect(),
            Default::default(),
            &mut buffer.workspace()
        ),
        Err(PhobicBuildError::Storage(Error::Capacity))
    );
    assert_eq!(map.identity(), id);
    assert_eq!(bytes(&map, &storage), old);
    assert_eq!(storage.arena.root().allocated_blocks(), blocks);
}

#[test]
fn bounded_pilot_failure_is_explicit_and_unpublished() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let error = FrozenPhobic::build(
        &mut storage,
        (0..1000u64).collect(),
        PhobicBuildConfig {
            max_pilot: 1,
            ..Default::default()
        },
        &mut buffer.workspace(),
    )
    .err()
    .unwrap();
    assert!(matches!(error, PhobicBuildError::PilotExhausted { .. }));
    assert_eq!(storage.counts.borrow().roots, 0);
    assert!(storage.counts.borrow().writes.is_empty());
}

#[test]
fn owners_reopen_replace_retire_and_keep_blocks_exclusive() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let first = build(&mut storage, 10000, &mut buffer.workspace());
    let first_bytes = bytes(&first, &storage);
    let first_blocks = first.block_count();
    storage.reset();
    let mut second = build(&mut storage, 100000, &mut buffer.workspace());
    {
        let counts = storage.counts.borrow();
        assert!(
            counts
                .writes
                .iter()
                .all(|&(at, len)| at % 65536 == 0 && (1..=65536).contains(&len))
        );
        assert_eq!(counts.writes.len(), second.block_count());
        assert_eq!(
            counts
                .writes
                .iter()
                .map(|&(_, len)| len as u64)
                .sum::<u64>(),
            second.seed_bytes()
        );
        assert!(counts.writes[0].0 >= (first_blocks as u64 + 1) * 65536);
    }
    let old = second.identity();
    second
        .replace(
            &mut storage,
            (0..100).collect(),
            Default::default(),
            &mut buffer.workspace(),
        )
        .unwrap();
    assert_ne!(second.identity(), old);
    assert!(storage.arena.validate(old).is_err());
    let root = storage.arena.root();
    let memory = storage.arena.into_memory().unwrap();
    let arena = Arena::open(memory, root).unwrap();
    assert_eq!(bytes(&first, &arena), first_bytes);
    assert!(
        second
            .index(&arena, &99, &mut buffer.workspace())
            .unwrap()
            .is_some()
    );
    drop(second);
    assert_eq!(arena.root().allocated_blocks(), first_blocks as u64);
    drop(first);
    assert_eq!(arena.root().allocated_blocks(), 0);
}

#[test]
fn backend_write_fault_traps_after_admission() {
    let mut storage = CountStorage::new();
    storage.fail_write = Some(1);
    let mut buffer = NodeBuffer::new();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build(
            &mut storage,
            1_000_000,
            &mut buffer.workspace()
        )))
        .is_err()
    );
    assert_eq!(storage.counts.borrow().writes.len(), 1);
}

#[test]
fn million_key_compressed_index_verifies_every_key_before_stable_writes() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let map = build(&mut arena, 1_000_000, &mut buffer.workspace());
    for key in (0..1_000_000).step_by(997) {
        assert!(
            map.index(&arena, &key, &mut buffer.workspace())
                .unwrap()
                .unwrap()
                < 1_000_000
        );
    }
    eprintln!(
        "PHOBIC n=1000000 stats={:?} blocks={}",
        map.stats(),
        map.block_count()
    );
}
