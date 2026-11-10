use super::*;
use crate::{Arena, Block, FixedBytes, FixedText, NodeBuffer, Root};
use cdk_rsx_engine_minima::BlockRef;
use cdk_rsx_platform::memory::VecMemory;
use core::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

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
fn random(counter: &mut u64) -> u64 {
    *counter = counter.wrapping_add(0x9e3779b97f4a7c15);
    mixed(*counter)
}
fn build(storage: &mut dyn Storage, n: u64, workspace: &mut Workspace) -> FrozenZor<u64> {
    FrozenZor::build(storage, (0..n).collect(), Default::default(), workspace).unwrap()
}
fn payload<K: FixedKey>(map: &FrozenZor<K>, storage: &dyn Storage) -> Vec<u8> {
    let pages = (map.geometry.cells as usize).div_ceil(MAIN_PER_NODE as usize)
        + (map.auxiliary_entries as usize).div_ceil(AUX_PER_NODE);
    let mut bytes = vec![0; pages * NODE_BYTES];
    map.collection.read_at(storage, 0, &mut bytes).unwrap();
    bytes
}

// Independent reference model: dynamic incidence BTreeSets and a global ordered
// priority set instead of CSR arrays and intrusive degree buckets. The second
// priority component is insertion time, reproducing the deterministic bucket
// head tie policy. Full-array fingerprints must agree, not just query outcomes.
fn model(hashes: &[u64], geometry: Geometry) -> (Vec<u16>, Vec<u32>, Vec<(u32, u32)>) {
    let mut incidence = vec![BTreeSet::new(); geometry.cells as usize];
    for (key, &hash) in hashes.iter().enumerate() {
        for vertex in geometry.positions(hash) {
            incidence[vertex as usize].insert(key as u32);
        }
    }
    let mut priority = BTreeSet::new();
    let mut stamp = vec![0; incidence.len()];
    let mut tick = 0u64;
    for (vertex, edges) in incidence.iter().enumerate() {
        if !edges.is_empty() {
            stamp[vertex] = tick;
            priority.insert((edges.len(), core::cmp::Reverse(tick), vertex));
            tick += 1;
        }
    }
    let mut abandoned = Vec::new();
    let mut order = Vec::new();
    while let Some(&(degree, _, vertex)) = priority.first() {
        let edges: Vec<_> = incidence[vertex].iter().copied().collect();
        let keep = edges[0];
        let removals: Vec<_> = edges
            .iter()
            .copied()
            .filter(|&key| key != keep)
            .chain([keep])
            .collect();
        assert_eq!(degree, edges.len());
        for key in removals {
            if key != keep {
                abandoned.push(key);
            }
            for cell in geometry.positions(hashes[key as usize]) {
                let cell = cell as usize;
                assert!(priority.remove(&(
                    incidence[cell].len(),
                    core::cmp::Reverse(stamp[cell]),
                    cell
                )));
                assert!(incidence[cell].remove(&key));
                if !incidence[cell].is_empty() {
                    stamp[cell] = tick;
                    priority.insert((incidence[cell].len(), core::cmp::Reverse(tick), cell));
                    tick += 1;
                }
            }
        }
        order.push((keep, vertex as u32));
    }
    let mut values = vec![0; geometry.cells as usize];
    for &(key, pivot) in order.iter().rev() {
        let hash = hashes[key as usize];
        values[pivot as usize] = geometry
            .positions(hash)
            .into_iter()
            .filter(|&v| v != pivot)
            .fold(fingerprint(hash), |value, v| value ^ values[v as usize]);
    }
    abandoned.sort_unstable();
    (values, abandoned, order)
}

#[test]
fn deterministic_continuation_matches_independent_incidence_model() {
    let mut rng = 1;
    for n in [1, 2, 7, 31, 100, 513] {
        for ratio in [300, 1000, 1500] {
            let geometry = geometry(
                n,
                ZorBuildConfig {
                    segment_length: 8,
                    main_cells_per_mille: ratio,
                    ..Default::default()
                },
            )
            .unwrap();
            let mut hashes: Vec<_> = (0..n).map(|_| random(&mut rng)).collect();
            hashes.sort_unstable();
            let (expected, abandoned, order) = model(&hashes, geometry);
            let mut builder = Builder::new(hashes, geometry).unwrap();
            builder.peel();
            builder.assign();
            assert_eq!(builder.values, expected);
            assert_eq!(
                builder
                    .state
                    .iter()
                    .enumerate()
                    .filter(|(_, state)| **state == 2)
                    .map(|(key, _)| key as u32)
                    .collect::<Vec<_>>(),
                abandoned
            );
            assert_eq!(
                builder
                    .order
                    .iter()
                    .map(|link| (link.key, link.pivot))
                    .collect::<Vec<_>>(),
                order
            );
            assert_eq!(builder.order.len() + builder.abandoned as usize, n);
            assert!(builder.degrees.iter().all(|&degree| degree == 0));
            assert!(builder.state.iter().all(|&state| state != 1));
            for link in &builder.order {
                assert!(main_matches(
                    &builder.values,
                    geometry,
                    builder.hashes[link.key as usize]
                ));
            }
        }
    }
}

#[test]
fn five_addresses_are_distinct_in_consecutive_segments_and_in_bounds() {
    let mut rng = 0;
    for n in [1, 5, 17, 1024, 1000000] {
        for length in [1, 4, 256, 65536] {
            let geometry = geometry(
                n,
                ZorBuildConfig {
                    segment_length: length,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(geometry.cells, geometry.length * geometry.segments);
            for hash in [0, 1, u64::MAX]
                .into_iter()
                .chain((0..100).map(|_| random(&mut rng)))
            {
                let cells = geometry.positions(hash);
                for i in 0..5 {
                    assert!(cells[i] < geometry.cells);
                    if i > 0 {
                        assert!(cells[i] > cells[i - 1]);
                        assert_eq!(cells[i] / length, cells[i - 1] / length + 1);
                    }
                }
            }
        }
    }
}

#[test]
fn all_members_survive_abandonment_across_sizes_seeds_and_layouts() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    for n in [1, 2, 31, 255, 1024, 10000, 65536] {
        for (seed, length, ratio) in [(0, 1, 500), (17, 16, 1000), (u64::MAX, 256, 1000)] {
            let keys: Vec<_> = (0..n as u64)
                .rev()
                .map(|key| key.wrapping_mul(0x9e3779b97f4a7c15))
                .collect();
            let map = FrozenZor::build(
                &mut arena,
                keys.clone(),
                ZorBuildConfig {
                    seed,
                    segment_length: length,
                    main_cells_per_mille: ratio,
                    ..Default::default()
                },
                &mut buffer.workspace(),
            )
            .unwrap();
            for key in &keys {
                assert!(
                    map.may_contain(&arena, key, &mut buffer.workspace())
                        .unwrap(),
                    "n={n} seed={seed}"
                );
            }
            assert_eq!(map.len(), n as u64);
            assert_eq!(map.stats().kept + map.stats().abandoned, n as u32);
            assert!(map.stats().auxiliary_entries <= map.stats().abandoned);
        }
    }
    let keys = vec![
        FixedText::<10>::new("abcdefghij").unwrap(),
        FixedText::<10>::new("0123456789").unwrap(),
    ];
    let map = FrozenZor::build(
        &mut arena,
        keys.clone(),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    for key in keys {
        assert!(
            map.may_contain(&arena, &key, &mut buffer.workspace())
                .unwrap()
        );
    }
    assert_ne!(
        FrozenZor::<u64>::CONTRACT,
        FrozenZor::<FixedBytes<8>>::CONTRACT
    );
}

#[test]
fn auxiliary_contains_every_main_miss_including_real_exceptional_keys() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let map = FrozenZor::build(
        &mut storage,
        (0..10000u64).collect(),
        ZorBuildConfig {
            main_cells_per_mille: 500,
            ..Default::default()
        },
        &mut buffer.workspace(),
    )
    .unwrap();
    assert!(map.abandoned > 4000);
    assert!(map.auxiliary_entries > 0);
    assert!(map.interventions > 0);
    let mut main_misses = 0;
    for key in 0..10000 {
        let hash = hash_key(&key, map.seed, &mut buffer.workspace());
        if !map
            .main_match_hash(&storage, hash, &mut buffer.workspace())
            .unwrap()
        {
            main_misses += 1;
            storage.reset();
            assert!(
                map.may_contain(&storage, &key, &mut buffer.workspace())
                    .unwrap()
            );
            let counts = storage.counts.borrow();
            let aux_start =
                u64::from(map.geometry.cells).div_ceil(MAIN_PER_NODE as u64) * 4096 + 65536;
            assert_eq!(
                counts
                    .reads
                    .iter()
                    .filter(|&&(at, _)| at >= aux_start)
                    .count(),
                1
            );
        }
    }
    assert_eq!(main_misses, map.auxiliary_entries as usize);
}

#[test]
fn hash_collisions_do_not_create_false_negatives() {
    let a = FixedBytes::<16>([0; 16]);
    let b = FixedBytes::<16>([
        1, 0, 0, 0, 0, 0, 0, 0, 0x54, 0x17, 0x70, 0xe9, 0x5a, 0xa5, 0x86, 0x51,
    ]);
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    assert_eq!(
        hash_key(&a, 0, &mut buffer.workspace()),
        hash_key(&b, 0, &mut buffer.workspace())
    );
    let map = FrozenZor::build(
        &mut arena,
        vec![a, b],
        ZorBuildConfig {
            seed: 0,
            ..Default::default()
        },
        &mut buffer.workspace(),
    )
    .unwrap();
    assert!(map.abandoned > 0);
    assert!(
        map.may_contain(&arena, &a, &mut buffer.workspace())
            .unwrap()
    );
    assert!(
        map.may_contain(&arena, &b, &mut buffer.workspace())
            .unwrap()
    );
}

#[test]
fn randomized_sets_and_nonmembers_are_tested_separately() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut rng = 77;
    for trial in 0..16 {
        let n = 97 * trial + 1;
        let mut set = BTreeSet::new();
        while set.len() < n {
            set.insert(random(&mut rng));
        }
        let keys: Vec<_> = set.into_iter().collect();
        let map = FrozenZor::build(
            &mut arena,
            keys.clone(),
            ZorBuildConfig {
                seed: random(&mut rng),
                ..Default::default()
            },
            &mut buffer.workspace(),
        )
        .unwrap();
        for key in keys {
            assert!(
                map.may_contain(&arena, &key, &mut buffer.workspace())
                    .unwrap()
            );
        }
    }
    let map = build(&mut arena, 100000, &mut buffer.workspace());
    let mut false_positives = 0;
    for key in 100000..600000 {
        false_positives += usize::from(
            map.may_contain(&arena, &key, &mut buffer.workspace())
                .unwrap(),
        );
    }
    eprintln!(
        "ZOR16 nonmembers=500000 false_positives={false_positives} stats={:?}",
        map.stats()
    );
    assert!(false_positives <= 40); // fixed-seed regression, not an error-rate proof
}

#[test]
fn minimum_spans_and_auxiliary_page_reads_are_accounted_separately() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let map = build(&mut storage, 100000, &mut buffer.workspace());
    let physical = storage.counts.borrow().writes[0].0;
    let mut widths = BTreeSet::new();
    for key in 0..10000 {
        let hash = hash_key(&key, map.seed, &mut buffer.workspace());
        let cells = map.geometry.positions(hash);
        let mut spans = BTreeMap::<u32, (u32, u32)>::new();
        for cell in cells {
            spans
                .entry(cell / 2048)
                .and_modify(|r| r.1 = cell)
                .or_insert((cell, cell));
        }
        if !widths.insert(spans.len()) {
            continue;
        }
        storage.reset();
        map.main_match_hash(&storage, hash, &mut buffer.workspace())
            .unwrap();
        let counts = storage.counts.borrow();
        let expected: Vec<_> = spans
            .values()
            .map(|&(low, high)| (physical + low as u64 * 2, (high - low + 1) as usize * 2))
            .collect();
        assert_eq!(counts.reads, expected);
        assert_eq!(counts.roots, 0);
        assert!(counts.writes.is_empty());
        assert!(
            counts
                .reads
                .iter()
                .all(|&(at, len)| at / 4096 == (at + len as u64 - 1) / 4096)
        );
    }
    assert_eq!(widths, BTreeSet::from([1, 2]));
}

#[test]
fn empty_foreign_roots_and_capacity_rejections_leave_old_state_unchanged() {
    fn retained<T: NyxusData>() {}
    retained::<FrozenZor<u64>>();
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let empty = build(&mut storage, 0, &mut buffer.workspace());
    assert!(empty.is_empty());
    assert_eq!(empty.block_count(), 0);
    storage.reset();
    assert!(
        !empty
            .may_contain(&storage, &0, &mut buffer.workspace())
            .unwrap()
    );
    assert!(storage.counts.borrow().reads.is_empty());
    let mut map = build(&mut storage, 1000, &mut buffer.workspace());
    let id = map.identity();
    let old = payload(&map, &storage);
    let blocks = storage.arena.root().allocated_blocks();
    for (keys, config, error) in [
        (vec![1, 1], Default::default(), ZorBuildError::DuplicateKey),
        (
            vec![1, 2],
            ZorBuildConfig {
                max_entries: 1,
                ..Default::default()
            },
            ZorBuildError::Capacity,
        ),
        (
            vec![1, 2],
            ZorBuildConfig {
                max_cells: 1,
                ..Default::default()
            },
            ZorBuildError::Capacity,
        ),
        (
            vec![1, 2],
            ZorBuildConfig {
                max_work_bytes: 1,
                ..Default::default()
            },
            ZorBuildError::WorkLimit,
        ),
        (
            vec![1, 2],
            ZorBuildConfig {
                segment_length: 3,
                ..Default::default()
            },
            ZorBuildError::InvalidConfig,
        ),
        (
            (0..1000).collect(),
            ZorBuildConfig {
                main_cells_per_mille: 100,
                max_auxiliary_entries: 0,
                ..Default::default()
            },
            ZorBuildError::Capacity,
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
        assert_eq!(payload(&map, &storage), old);
        assert_eq!(storage.arena.root().allocated_blocks(), blocks);
    }
    storage.reset();
    storage.allocation_limit = Some(1);
    assert_eq!(
        map.replace(
            &mut storage,
            (0..100000).collect(),
            Default::default(),
            &mut buffer.workspace()
        ),
        Err(ZorBuildError::Storage(Error::Capacity))
    );
    assert_eq!(map.identity(), id);
    assert_eq!(payload(&map, &storage), old);
    assert_eq!(storage.arena.root().allocated_blocks(), blocks);
    let mut foreign = CountStorage::new();
    assert!(
        map.may_contain(&foreign, &0, &mut buffer.workspace())
            .is_err()
    );
    assert!(
        empty
            .may_contain(&foreign, &0, &mut buffer.workspace())
            .is_err()
    );
    assert!(
        map.replace(
            &mut foreign,
            vec![1],
            Default::default(),
            &mut buffer.workspace()
        )
        .is_err()
    );
}

#[test]
fn whole_block_owners_reopen_replace_and_drop_independently() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let first = build(&mut storage, 10000, &mut buffer.workspace());
    let old = payload(&first, &storage);
    let first_blocks = first.block_count();
    storage.reset();
    let mut second = build(&mut storage, 100000, &mut buffer.workspace());
    {
        let counts = storage.counts.borrow();
        assert!(
            counts
                .writes
                .iter()
                .all(|&(at, len)| at % 4096 == 0 && (1..=4096).contains(&len))
        );
        assert!(counts.writes[0].0 >= (first_blocks as u64 + 1) * 65536);
    }
    let second_id = second.identity();
    second
        .replace(
            &mut storage,
            vec![9],
            Default::default(),
            &mut buffer.workspace(),
        )
        .unwrap();
    assert_ne!(second.identity(), second_id);
    assert!(storage.arena.validate(second_id).is_err());
    let root = storage.arena.root();
    let memory = storage.arena.into_memory().unwrap();
    let arena = Arena::open(memory, root).unwrap();
    assert_eq!(payload(&first, &arena), old);
    assert!(
        second
            .may_contain(&arena, &9, &mut buffer.workspace())
            .unwrap()
    );
    drop(second);
    assert_eq!(arena.root().allocated_blocks(), first_blocks as u64);
    drop(first);
    assert_eq!(arena.root().allocated_blocks(), 0);
}

#[test]
fn admitted_write_faults_trap_for_ic_rollback() {
    let mut storage = CountStorage::new();
    storage.fail_write = Some(1);
    let mut buffer = NodeBuffer::new();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build(
            &mut storage,
            10000,
            &mut buffer.workspace()
        )))
        .is_err()
    );
    assert_eq!(storage.counts.borrow().writes.len(), 1);
}

#[test]
fn million_key_complete_build_validates_all_members_and_reports_auxiliary() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let map = build(&mut arena, 1000000, &mut buffer.workspace());
    for key in (0..1000000).step_by(997) {
        assert!(
            map.may_contain(&arena, &key, &mut buffer.workspace())
                .unwrap()
        );
    }
    assert!(map.auxiliary_entries > 0);
    eprintln!(
        "ZOR n=1000000 stats={:?} blocks={}",
        map.stats(),
        map.block_count()
    );
}

#[test]
fn exact_encoded_tails_remain_zero_after_poisoned_block_and_workspace_reuse() {
    let mut storage = CountStorage::new();
    let mut old = Collection::new(&mut storage).unwrap();
    old.ensure_nodes(&mut storage, 16).unwrap();
    old.write_at(&mut storage, 0, &vec![0xcd; 65536]).unwrap();
    drop(old);
    let mut buffer = NodeBuffer::new();
    buffer.workspace().bytes_mut().fill(0xa5);
    let map = build(&mut storage, 1003, &mut buffer.workspace());
    let bytes = payload(&map, &storage);
    let main_nodes = (map.geometry.cells as usize).div_ceil(MAIN_PER_NODE as usize);
    let main_end = map.geometry.cells as usize * 2;
    assert!(
        bytes[main_end..main_nodes * NODE_BYTES]
            .iter()
            .all(|&byte| byte == 0)
    );
    let aux_end = main_nodes * NODE_BYTES + map.auxiliary_entries as usize * 8;
    assert!(bytes[aux_end..].iter().all(|&byte| byte == 0));
    for key in 0..1003 {
        assert!(
            map.may_contain(&storage, &key, &mut buffer.workspace())
                .unwrap()
        );
    }
}
