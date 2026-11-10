use super::*;
use crate::{Arena, Block, FixedBytes, FixedText, NodeBuffer, Root};
use cdk_rsx_engine_minima::BlockRef;
use cdk_rsx_platform::memory::VecMemory;
use core::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Debug)]
struct Counts {
    roots: usize,
    same_roots: usize,
    validates: usize,
    allocations: usize,
    reads: Vec<(u64, usize)>,
    writes: Vec<(u64, usize)>,
}
struct CountStorage {
    arena: Arena<VecMemory>,
    counts: RefCell<Counts>,
    allocation_limit: Option<usize>,
    fail_write: Option<usize>,
    fail_read: Cell<Option<usize>>,
}
impl CountStorage {
    fn new() -> Self {
        Self {
            arena: Arena::format(VecMemory::new()).unwrap(),
            counts: RefCell::default(),
            allocation_limit: None,
            fail_write: None,
            fail_read: Cell::new(None),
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
        self.counts.borrow_mut().same_roots += 1;
        self.arena.same_root(root)
    }
    fn validate(&self, owner: CollectionId) -> Result<()> {
        self.counts.borrow_mut().validates += 1;
        self.arena.validate(owner)
    }
    fn allocate(&mut self, owner: CollectionId) -> Result<Block> {
        let allocated = self.counts.borrow().allocations;
        if self.allocation_limit == Some(allocated) {
            return Err(Error::Capacity);
        }
        let block = self.arena.allocate(owner)?;
        assert!(block.offset().is_multiple_of(crate::BLOCK_BYTES));
        self.counts.borrow_mut().allocations += 1;
        Ok(block)
    }
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        if self.fail_read.get() == Some(self.counts.borrow().reads.len()) {
            return Err(Error::Corrupt("injected read failure"));
        }
        self.arena.read(block, at, out)?;
        self.counts
            .borrow_mut()
            .reads
            .push((block.offset() + at, out.len()));
        Ok(())
    }
    fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
        if self.fail_write == Some(self.counts.borrow().writes.len()) {
            // Deliberately nonconforming wrapper: the collection must still
            // trap if a provider returns a write error after earlier writes.
            return Err(Error::Corrupt("injected write failure"));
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
        if self.fail_read.get() == Some(self.counts.borrow().reads.len()) {
            return Err(Error::Corrupt("injected read failure"));
        }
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
            // Deliberately nonconforming wrapper: the collection must still
            // trap if a provider returns a write error after earlier writes.
            return Err(Error::Corrupt("injected write failure"));
        }
        self.arena.write_collection(block, at, bytes)?;
        self.counts
            .borrow_mut()
            .writes
            .push((block.offset() + at, bytes.len()));
        Ok(())
    }
}

fn build(
    keys: Vec<u64>,
    storage: &mut dyn Storage,
    workspace: &mut Workspace,
) -> FrozenBinaryFuse<u64> {
    FrozenBinaryFuse::build(storage, keys, BinaryFuseBuildConfig::default(), workspace).unwrap()
}
fn fingerprints<K: FixedKey>(filter: &FrozenBinaryFuse<K>, storage: &dyn Storage) -> Vec<u16> {
    let mut bytes = vec![0; filter.fingerprint_bytes() as usize];
    filter.collection.read_at(storage, 0, &mut bytes).unwrap();
    bytes
        .chunks_exact(2)
        .map(|bytes| u16::from_le_bytes(bytes.try_into().unwrap()))
        .collect()
}
fn checksum(cells: &[u16]) -> u64 {
    cells
        .iter()
        .flat_map(|cell| cell.to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325u64, |h, byte| {
            (h ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
        })
}
fn spans(cells: impl IntoIterator<Item = u32>) -> Vec<(u64, usize)> {
    let mut pages = BTreeMap::<u32, (u32, u32)>::new();
    for cell in cells {
        pages
            .entry(cell / CELLS_PER_NODE)
            .and_modify(|(low, high)| {
                *low = (*low).min(cell);
                *high = (*high).max(cell);
            })
            .or_insert((cell, cell));
    }
    pages
        .values()
        .map(|&(low, high)| (u64::from(low) * 2, ((high - low + 1) * 2) as usize))
        .collect()
}
fn assert_spans(actual: &[(u64, usize)], expected: &[(u64, usize)], physical: u64) {
    assert_eq!(actual.len(), expected.len());
    let mut pages = BTreeSet::new();
    for (&(at, len), &(offset, expected_len)) in actual.iter().zip(expected) {
        assert_eq!((at, len), (physical + offset, expected_len));
        assert_eq!(
            at / NODE_BYTES as u64,
            (at + len as u64 - 1) / NODE_BYTES as u64
        );
        assert!(
            pages.insert(at / NODE_BYTES as u64),
            "a logical page was fetched twice"
        );
        assert!(len > 0 && len <= NODE_BYTES && len.is_multiple_of(2));
    }
}

#[test]
fn reference_addresses_fingerprints_and_seed_vectors() {
    // Unchanged author C header 5b6b321a + upstream xxHash v0.8.3.
    // results/binary-fuse/oracle/{reference_vectors.c,address-vectors.csv}.
    let vectors = [
        (
            0,
            0x34c96acdcadb1bbb,
            0x619b7628ca8eea6a,
            40002,
            [24987, 26424, 27633],
        ),
        (
            1,
            0x9f29cb17a2a49995,
            0x271098d35e590b5a,
            37769,
            [10000, 10374, 11338],
        ),
        (
            42,
            0xb556806fb6d14353,
            0x1eb4d4a01c0b2dbd,
            63773,
            [7860, 8630, 9993],
        ),
        (
            u64::MAX,
            0x85d136adb773c6c9,
            0x94595b9b4d048407,
            57244,
            [37977, 39704, 40030],
        ),
        (
            0x123456789abcdef0,
            0x3ae0074d8d122d3c,
            0x078a2ead79c7b7b3,
            39198,
            [1930, 2555, 3129],
        ),
        (
            1000000,
            0xf126194744ecba1e,
            0x0611f5d198791b08,
            61145,
            [1553, 2063, 3353],
        ),
    ];
    let g = Geometry {
        segment_length: 1024,
        segment_count: 64,
        cells: 66 * 1024,
    };
    let mut buffer = NodeBuffer::new();
    for (key, base, expected_hash, expected_fp, expected_cells) in vectors {
        assert_eq!(hash_key(&key, 0, &mut buffer.workspace()), base);
        let hash = mix(base, 0x123456789abcdef0);
        assert_eq!(hash, expected_hash);
        assert_eq!(fingerprint(hash), expected_fp);
        assert_eq!(g.addresses(hash), expected_cells);
    }
    assert_eq!(
        next_seed(&mut BinaryFuseBuildConfig::default().seed),
        0x6df6b22537d23467
    );
}

#[test]
fn completed_cells_match_author_reference_for_ten_sizes_including_one_million() {
    // Reference uses our explicitly supplied integer geometry, not its float
    // sizing helper. Complete cell fingerprints match, not just hit outcomes.
    let vectors = [
        (1, 4, 1, 12, 0xd2056252649da49e),
        (2, 4, 1, 12, 0xc699f06bfd0ab7ed),
        (3, 4, 3, 20, 0xe9ee1f8689fb992f),
        (7, 8, 1, 24, 0x34002191560d96bf),
        (31, 16, 3, 80, 0xacc26aff8021f26a),
        (100, 32, 4, 192, 0x9dcaa441169da527),
        (1000, 128, 10, 1536, 0xadf029c66a13f98e),
        (10000, 256, 48, 12800, 0xd20731c1d6f09c48),
        (100000, 2048, 56, 118784, 0xe491c57d8cdae945),
        (1000000, 8192, 137, 1138688, 0x9f88bdc86989d79d),
    ];
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    for (n, length, count, cells, expected) in vectors {
        let filter = build((0..n).collect(), &mut arena, &mut buffer.workspace());
        assert_eq!(filter.seed(), 0x6df6b22537d23467);
        assert_eq!(
            filter.geometry,
            Geometry {
                segment_length: length,
                segment_count: count,
                cells
            }
        );
        assert_eq!(checksum(&fingerprints(&filter, &arena)), expected, "n={n}");
        for key in (0..n).step_by((n / 1024).max(1) as usize) {
            assert!(
                filter
                    .may_contain(&arena, &key, &mut buffer.workspace())
                    .unwrap()
            );
        }
    }
    assert_eq!(arena.root().allocated_blocks(), 0);
}

#[test]
fn geometry_has_three_distinct_consecutive_segments_and_bounded_overhead() {
    for n in [
        1,
        2,
        3,
        7,
        31,
        127,
        1000,
        10000,
        100000,
        1000000,
        u32::MAX as usize,
    ] {
        let Ok(g) = geometry(n) else {
            // Very large geometry is an explicit capacity failure, no wrap.
            assert_eq!(n, u32::MAX as usize);
            continue;
        };
        assert!(g.segment_length.is_power_of_two());
        assert!(g.segment_length <= 262144);
        assert_eq!(g.cells, (g.segment_count + 2) * g.segment_length);
        if n >= 100000 {
            assert!(u64::from(g.cells) * 100 <= n as u64 * 120);
        }
        let mut state = 0;
        for hash in [0, 1, u64::MAX]
            .into_iter()
            .chain((0..1000).map(|_| next_seed(&mut state)))
        {
            let [a, b, c] = g.addresses(hash);
            assert!(a < b && b < c && c < g.cells);
            assert_eq!(a / g.segment_length + 1, b / g.segment_length);
            assert_eq!(b / g.segment_length + 1, c / g.segment_length);
        }
    }
}

#[test]
fn empty_is_lazy_retained_and_checks_the_provider_without_payload_reads() {
    fn retained<T: NyxusData>() {}
    retained::<FrozenBinaryFuse<u64>>();
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let filter = build(Vec::new(), &mut storage, &mut buffer.workspace());
    assert!(filter.is_empty());
    assert_eq!(filter.block_count(), 0);
    assert_eq!(filter.fingerprint_bytes(), 0);
    assert_eq!(filter.stats().attempts, 0);
    assert_eq!(filter.stats().work_bytes, 0);
    storage.reset();
    assert!(
        !filter
            .may_contain(&storage, &0, &mut buffer.workspace())
            .unwrap()
    );
    let stats = filter
        .may_contain_many(
            &storage,
            &[0, 1, 2],
            &mut [true; 3],
            &mut buffer.workspace(),
        )
        .unwrap();
    assert_eq!(
        stats,
        BinaryFuseQueryStats {
            keys: 3,
            ..Default::default()
        }
    );
    let counts = storage.counts.borrow();
    assert_eq!(counts.roots, 0);
    assert_eq!(counts.same_roots, 2);
    assert_eq!(counts.validates, 0);
    assert_eq!(counts.allocations, 0);
    assert!(counts.reads.is_empty() && counts.writes.is_empty());
    drop(counts);
    let foreign = CountStorage::new();
    assert!(
        filter
            .may_contain(&foreign, &0, &mut buffer.workspace())
            .is_err()
    );
}

#[test]
fn diverse_sizes_seeds_encodings_and_orders_have_no_false_negatives() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    for n in [1, 2, 9, 63, 127, 255, 511, 2047, 4096, 16385, 65536] {
        for seed in [0, 17, u64::MAX] {
            let keys: Vec<_> = (0..n as u64)
                .rev()
                .map(|i| i.wrapping_mul(0x9e3779b97f4a7c15))
                .collect();
            let filter = FrozenBinaryFuse::build(
                &mut arena,
                keys.clone(),
                BinaryFuseBuildConfig {
                    seed,
                    ..Default::default()
                },
                &mut buffer.workspace(),
            )
            .unwrap();
            assert_eq!(filter.len(), n as u64);
            for key in &keys {
                assert!(
                    filter
                        .may_contain(&arena, key, &mut buffer.workspace())
                        .unwrap(),
                    "n={n} seed={seed}"
                );
            }
            for chunk in keys.chunks(333) {
                let mut out = vec![false; chunk.len()];
                filter
                    .may_contain_many(&arena, chunk, &mut out, &mut buffer.workspace())
                    .unwrap();
                assert!(out.iter().all(|hit| *hit));
            }
        }
    }
    let keys = [
        FixedText::<10>::new("abcdefghij").unwrap(),
        FixedText::<10>::new("0123456789").unwrap(),
    ];
    let filter = FrozenBinaryFuse::build(
        &mut arena,
        keys.to_vec(),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    for key in keys {
        assert!(
            filter
                .may_contain(&arena, &key, &mut buffer.workspace())
                .unwrap()
        );
    }
    assert_ne!(
        FrozenBinaryFuse::<u64>::CONTRACT,
        FrozenBinaryFuse::<FixedBytes<8>>::CONTRACT
    );
}

#[test]
fn duplicate_collision_and_construction_limits_reject_before_owner_creation() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let cases = [
        (
            vec![0u64, 0],
            Default::default(),
            BinaryFuseBuildError::DuplicateKey,
        ),
        (
            vec![0, 1],
            BinaryFuseBuildConfig {
                max_entries: 1,
                ..Default::default()
            },
            BinaryFuseBuildError::Capacity,
        ),
        (
            vec![0, 1],
            BinaryFuseBuildConfig {
                max_cells: 11,
                ..Default::default()
            },
            BinaryFuseBuildError::Capacity,
        ),
        (
            vec![0, 1],
            BinaryFuseBuildConfig {
                max_work_bytes: 249,
                ..Default::default()
            },
            BinaryFuseBuildError::WorkLimit,
        ),
        (
            vec![0, 1],
            BinaryFuseBuildConfig {
                max_attempts: 0,
                ..Default::default()
            },
            BinaryFuseBuildError::InvalidConfig,
        ),
        (
            vec![0, 1],
            BinaryFuseBuildConfig {
                max_attempts: 1,
                seed: 78,
                ..Default::default()
            },
            BinaryFuseBuildError::AttemptsExhausted { attempts: 1 },
        ),
    ];
    for (keys, config, expected) in cases {
        storage.reset();
        assert_eq!(
            FrozenBinaryFuse::build(&mut storage, keys, config, &mut buffer.workspace())
                .err()
                .unwrap(),
            expected
        );
        let counts = storage.counts.borrow();
        assert_eq!(counts.roots, 0);
        assert_eq!(counts.allocations, 0);
        assert!(counts.reads.is_empty() && counts.writes.is_empty());
    }
    // Genuine XXH64(seed=0) collision derived by inverting its bijective lane
    // round for two different 16-byte inputs. Confirmed with upstream v0.8.3.
    let first = FixedBytes::<16>([0; 16]);
    let second = FixedBytes::<16>([
        1, 0, 0, 0, 0, 0, 0, 0, 0x54, 0x17, 0x70, 0xe9, 0x5a, 0xa5, 0x86, 0x51,
    ]);
    assert_ne!(first, second);
    assert_eq!(
        hash_key(&first, 0, &mut buffer.workspace()),
        0xaf09f71516247c32
    );
    assert_eq!(
        hash_key(&second, 0, &mut buffer.workspace()),
        0xaf09f71516247c32
    );
    storage.reset();
    assert_eq!(
        FrozenBinaryFuse::build(
            &mut storage,
            vec![first, second],
            Default::default(),
            &mut buffer.workspace()
        )
        .err()
        .unwrap(),
        BinaryFuseBuildError::HashCollision
    );
    assert_eq!(storage.counts.borrow().roots, 0);
    assert_eq!(storage.counts.borrow().allocations, 0);
    let recovered = FrozenBinaryFuse::build(
        &mut storage,
        vec![0u64, 1],
        BinaryFuseBuildConfig {
            seed: 78,
            max_attempts: 2,
            ..Default::default()
        },
        &mut buffer.workspace(),
    )
    .unwrap();
    assert_eq!(recovered.stats().attempts, 2);
}

#[test]
fn randomized_complete_sets_remain_exact_for_all_members() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut rng = 0x1234_5678_9abc_def0;
    for trial in 0..12 {
        let count = 17 + 997 * trial;
        let mut set = BTreeSet::new();
        while set.len() < count {
            set.insert(next_seed(&mut rng));
        }
        let mut keys: Vec<_> = set.into_iter().collect();
        for at in (1..keys.len()).rev() {
            keys.swap(at, next_seed(&mut rng) as usize % (at + 1));
        }
        let filter = FrozenBinaryFuse::build(
            &mut arena,
            keys.clone(),
            BinaryFuseBuildConfig {
                seed: next_seed(&mut rng),
                ..Default::default()
            },
            &mut buffer.workspace(),
        )
        .unwrap();
        for key in &keys {
            assert!(
                filter
                    .may_contain(&arena, key, &mut buffer.workspace())
                    .unwrap()
            );
        }
        assert!(filter.stats().attempts <= BinaryFuseBuildConfig::default().max_attempts);
    }
}

#[test]
fn failed_replacement_preserves_old_identity_cells_and_membership() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let mut filter = build((100..1000).collect(), &mut storage, &mut buffer.workspace());
    let id = filter.identity();
    let old = fingerprints(&filter, &storage);
    let blocks = storage.arena.root().allocated_blocks();
    for (keys, config) in [
        (vec![1, 1], Default::default()),
        (
            vec![0, 1],
            BinaryFuseBuildConfig {
                seed: 78,
                max_attempts: 1,
                ..Default::default()
            },
        ),
        (
            vec![0, 1],
            BinaryFuseBuildConfig {
                max_work_bytes: 1,
                ..Default::default()
            },
        ),
    ] {
        storage.reset();
        assert!(
            filter
                .replace(&mut storage, keys, config, &mut buffer.workspace())
                .is_err()
        );
        assert!(
            storage.counts.borrow().reads.is_empty() && storage.counts.borrow().writes.is_empty()
        );
        assert_eq!(filter.identity(), id);
        assert_eq!(fingerprints(&filter, &storage), old);
        assert_eq!(storage.arena.root().allocated_blocks(), blocks);
    }
    // Simulate deterministic backend capacity failure after one candidate
    // block was claimed. Its unpublished owner must return that block safely.
    storage.reset();
    storage.allocation_limit = Some(1);
    assert_eq!(
        filter
            .replace(
                &mut storage,
                (0..100000).collect(),
                Default::default(),
                &mut buffer.workspace()
            )
            .err()
            .unwrap(),
        BinaryFuseBuildError::Storage(Error::Capacity)
    );
    assert_eq!(storage.arena.root().allocated_blocks(), blocks);
    assert_eq!(filter.identity(), id);
    assert_eq!(fingerprints(&filter, &storage), old);
    storage.allocation_limit = None;
    filter
        .replace(
            &mut storage,
            (2000..3000).collect(),
            Default::default(),
            &mut buffer.workspace(),
        )
        .unwrap();
    assert_ne!(filter.identity(), id);
    assert!(storage.arena.validate(id).is_err());
    assert_eq!(storage.arena.root().allocated_blocks(), 1);
    for key in 2000..3000 {
        assert!(
            filter
                .may_contain(&storage, &key, &mut buffer.workspace())
                .unwrap()
        );
    }
}

#[test]
fn scalar_fetches_each_needed_page_once_without_root_clones_or_metadata_reads() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    for (n, expected_page_counts) in [(1000, vec![1]), (10000, vec![1, 2]), (100000, vec![3])] {
        let filter = build((0..n).collect(), &mut storage, &mut buffer.workspace());
        let physical = storage.counts.borrow().writes.last().unwrap().0
            - (u64::from(filter.geometry.cells).div_ceil(CELLS_PER_NODE as u64) - 1)
                * NODE_BYTES as u64;
        let mut seen = BTreeSet::new();
        for key in 0..5000 {
            let hash = mix(hash_key(&key, 0, &mut buffer.workspace()), filter.seed);
            let expected = spans(filter.geometry.addresses(hash));
            if seen.insert(expected.len()) {
                storage.reset();
                filter
                    .may_contain(&storage, &key, &mut buffer.workspace())
                    .unwrap();
                let counts = storage.counts.borrow();
                assert_spans(&counts.reads, &expected, physical);
                assert_eq!(counts.roots, 0);
                assert_eq!(counts.same_roots, 0);
                assert_eq!(counts.validates, 0);
                assert!(counts.writes.is_empty());
            }
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), expected_page_counts);
        storage.reset();
    }
}

#[test]
fn singleton_convenience_matches_borrowed_batch_spans_stats_and_read_rejection() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let filter = build((0..10000).collect(), &mut storage, &mut buffer.workspace());
    for key in [0, 42, 9999, 10000, u64::MAX] {
        let mut expected = [false];
        let mut cells = [BinaryFuseBatchCell::default(); 3];
        let mut answers = [0; 1];
        storage.reset();
        let expected_stats = filter
            .may_contain_many_with_scratch(
                &storage,
                &[key],
                &mut expected,
                &mut cells,
                &mut answers,
                &mut buffer.workspace(),
            )
            .unwrap();
        let reads = storage.counts.borrow().reads.clone();
        storage.reset();
        let mut actual = [!expected[0]];
        let actual_stats = filter
            .may_contain_many(&storage, &[key], &mut actual, &mut buffer.workspace())
            .unwrap();
        assert_eq!(actual, expected);
        assert_eq!(actual_stats, expected_stats);
        assert_eq!(storage.counts.borrow().reads, reads);
        storage.reset();
        storage.fail_read.set(Some(0));
        actual = [!expected[0]];
        assert_eq!(
            filter.may_contain_many(&storage, &[key], &mut actual, &mut buffer.workspace()),
            Err(Error::Corrupt("injected read failure"))
        );
        assert_eq!(actual, [!expected[0]]);
        assert!(storage.counts.borrow().writes.is_empty());
        storage.fail_read.set(None);
    }
}

#[test]
fn batch_coalesces_across_queries_preserves_order_and_caller_scratch_suffixes() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let filter = build((0..100000).collect(), &mut storage, &mut buffer.workspace());
    let physical = storage.counts.borrow().writes[0].0;
    let keys: Vec<_> = (0..1000u64)
        .rev()
        .map(|i| i * 200)
        .chain([42, 42, 42])
        .collect();
    let expected_answers: Vec<_> = keys
        .iter()
        .map(|key| {
            filter
                .may_contain(&storage, key, &mut buffer.workspace())
                .unwrap()
        })
        .collect();
    let expected_spans = spans(keys.iter().flat_map(|key| {
        let hash = mix(hash_key(key, 0, &mut buffer.workspace()), filter.seed);
        filter.geometry.addresses(hash)
    }));
    let mut scratch = vec![
        BinaryFuseBatchCell {
            cell: u32::MAX,
            query: u32::MAX
        };
        3 * keys.len() + 1
    ];
    let mut answers = vec![0xbeef; keys.len() + 1];
    let mut actual = vec![false; keys.len()];
    storage.reset();
    let stats = filter
        .may_contain_many_with_scratch(
            &storage,
            &keys,
            &mut actual,
            &mut scratch,
            &mut answers,
            &mut buffer.workspace(),
        )
        .unwrap();
    assert_eq!(actual, expected_answers);
    assert_eq!(stats.pages_read, expected_spans.len());
    assert_eq!(
        stats.bytes_read,
        expected_spans.iter().map(|&(_, len)| len).sum()
    );
    assert_eq!(stats.keys, keys.len());
    let counts = storage.counts.borrow();
    assert_spans(&counts.reads, &expected_spans, physical);
    assert_eq!(counts.roots, 0);
    assert_eq!(counts.same_roots, 1);
    assert_eq!(counts.validates, 0);
    assert!(counts.writes.is_empty());
    drop(counts);
    assert_eq!(scratch.last().unwrap().cell, u32::MAX);
    assert_eq!(answers.last(), Some(&0xbeef));
    let mut convenience = vec![false; keys.len()];
    assert_eq!(
        filter
            .may_contain_many(&storage, &keys, &mut convenience, &mut buffer.workspace())
            .unwrap(),
        stats
    );
    assert_eq!(convenience, actual);
}

#[test]
fn batch_shape_capacity_and_foreign_storage_errors_do_not_read_payload_or_change_output() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let mut filter = build((0..10000).collect(), &mut storage, &mut buffer.workspace());
    storage.reset();
    let mut out = [true; 2];
    assert_eq!(
        filter.may_contain_many(&storage, &[0], &mut out, &mut buffer.workspace()),
        Err(Error::Bounds)
    );
    let too_many = vec![0; BINARY_FUSE_MAX_BATCH_KEYS + 1];
    assert_eq!(
        filter.may_contain_many(
            &storage,
            &too_many,
            &mut vec![true; too_many.len()],
            &mut buffer.workspace()
        ),
        Err(Error::Capacity)
    );
    assert_eq!(
        filter.may_contain_many_with_scratch(
            &storage,
            &[0, 1],
            &mut out,
            &mut [BinaryFuseBatchCell::default(); 5],
            &mut [0; 2],
            &mut buffer.workspace()
        ),
        Err(Error::Bounds)
    );
    assert!(out.iter().all(|hit| *hit));
    assert!(storage.counts.borrow().reads.is_empty());
    let mut foreign = CountStorage::new();
    assert!(
        filter
            .may_contain(&foreign, &0, &mut buffer.workspace())
            .is_err()
    );
    assert!(
        filter
            .may_contain_many(&foreign, &[0, 1], &mut out, &mut buffer.workspace())
            .is_err()
    );
    assert!(
        filter
            .replace(
                &mut foreign,
                vec![1, 2],
                Default::default(),
                &mut buffer.workspace()
            )
            .is_err()
    );
    assert!(foreign.counts.borrow().reads.is_empty() && foreign.counts.borrow().writes.is_empty());
    assert!(out.iter().all(|hit| *hit));
}

#[test]
fn short_build_overwrites_only_its_encoded_cells_and_leaves_padding_zero() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer([0xa5; NODE_BYTES]);
    let filter = build(vec![7], &mut storage, &mut buffer.workspace());
    let used = filter.geometry.cells as usize * 2;
    assert!(used < NODE_BYTES);
    assert_eq!(storage.counts.borrow().writes.len(), 1);
    assert_eq!(storage.counts.borrow().writes[0].1, used);
    assert!(buffer.0[used..].iter().all(|&byte| byte == 0xa5));
    let mut padding = vec![0xff; NODE_BYTES - used];
    filter
        .collection
        .read_at(&storage, used as u64, &mut padding)
        .unwrap();
    assert!(padding.iter().all(|&byte| byte == 0));
    assert!(
        filter
            .may_contain(&storage, &7, &mut buffer.workspace())
            .unwrap()
    );
}

#[test]
fn build_uses_aligned_nodes_and_exclusive_whole_blocks_then_reopens() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let first = build((0..10000).collect(), &mut storage, &mut buffer.workspace());
    let first_cells = fingerprints(&first, &storage);
    storage.reset();
    let second = build((0..100000).collect(), &mut storage, &mut buffer.workspace());
    let second_pages = u64::from(second.geometry.cells).div_ceil(CELLS_PER_NODE as u64) as usize;
    let counts = storage.counts.borrow();
    assert_eq!(counts.writes.len(), second_pages);
    assert!(counts.reads.is_empty());
    for (page, &(at, len)) in counts.writes.iter().enumerate() {
        assert!(at.is_multiple_of(NODE_BYTES as u64));
        let remaining = second.geometry.cells as usize * 2 - page * NODE_BYTES;
        assert_eq!(len, remaining.min(NODE_BYTES));
    }
    let second_start = counts.writes[0].0;
    assert!(second_start.is_multiple_of(crate::BLOCK_BYTES));
    assert!(second_start >= 2 * crate::BLOCK_BYTES);
    assert_eq!(second.block_count(), second_pages.div_ceil(16));
    drop(counts);
    assert_eq!(fingerprints(&first, &storage), first_cells);
    let second_cells = fingerprints(&second, &storage);
    let root = storage.arena.root();
    let memory = storage.arena.into_memory().unwrap();
    let arena = Arena::open(memory, root).unwrap();
    assert_eq!(fingerprints(&second, &arena), second_cells);
    assert_eq!(fingerprints(&first, &arena), first_cells);
    assert!(
        second
            .may_contain(&arena, &99999, &mut buffer.workspace())
            .unwrap()
    );
    let second_blocks = second.block_count() as u64;
    drop(first);
    assert_eq!(arena.root().allocated_blocks(), second_blocks);
    drop(second);
    assert_eq!(arena.root().allocated_blocks(), 0);
}

#[test]
fn zero_mixed_hash_and_zero_fingerprint_are_valid_peel_inputs() {
    let seed = 0x1234u64;
    let g = geometry(1).unwrap();
    let mut builder = Builder::new(1, g).unwrap();
    assert!(builder.peel(&[seed.wrapping_neg()], seed));
    assert_eq!(mix(seed.wrapping_neg(), seed), 0);
    assert_eq!(builder.order, [0]);
    assert!(contains_hash(&builder.fingerprints, g, 0));
    assert!(builder.fingerprints.iter().all(|&cell| cell == 0));
}

#[test]
fn readonly_storage_failures_return_without_persistent_mutation() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let filter = build((0..100000).collect(), &mut storage, &mut buffer.workspace());
    storage.reset();
    storage.fail_read.set(Some(1));
    assert_eq!(
        filter.may_contain(&storage, &42, &mut buffer.workspace()),
        Err(Error::Corrupt("injected read failure"))
    );
    assert!(storage.counts.borrow().writes.is_empty());
    storage.reset();
    assert_eq!(
        filter.may_contain_many(
            &storage,
            &[42, 99],
            &mut [false; 2],
            &mut buffer.workspace()
        ),
        Err(Error::Corrupt("injected read failure"))
    );
    assert!(storage.counts.borrow().writes.is_empty());
}

#[test]
fn postwrite_storage_faults_trap() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    storage.fail_write = Some(1);
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        FrozenBinaryFuse::build(
            &mut storage,
            (0..10000u64).collect(),
            Default::default(),
            &mut buffer.workspace(),
        )
    }));
    assert!(failure.is_err());
    assert_eq!(storage.counts.borrow().writes.len(), 1);
    // This whole native image is discarded. A caught panic does not supply
    // replica rollback or authorize reuse of retained/stable state.
}

#[test]
fn deterministic_nonmember_sample_discloses_false_positives_at_sixteen_bits() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let filter = build((0..100000).collect(), &mut arena, &mut buffer.workspace());
    let trials = 2_000_000u64;
    let mut false_positives = 0;
    for key in 100000..100000 + trials {
        false_positives += u64::from(
            filter
                .may_contain(&arena, &key, &mut buffer.workspace())
                .unwrap(),
        );
    }
    eprintln!(
        "binary-fuse-u16 keys=100000 nonmembers={trials} false_positives={false_positives} observed_rate={} nominal_rate={}",
        false_positives as f64 / trials as f64,
        1.0 / 65536.0
    );
    // A broad fixed-seed regression screen, not a claimed statistical bound.
    assert!((5..=70).contains(&false_positives));
}

#[test]
fn reused_peel_scratch_matches_pristine_arrays_after_success_or_failure() {
    let mut buffer = NodeBuffer::new();
    for n in [2, 32, 1003] {
        let geometry = geometry(n).unwrap();
        let mut hashes: Vec<_> = (0..n as u64)
            .map(|key| hash_key(&key, 0, &mut buffer.workspace()))
            .collect();
        hashes.sort_unstable();
        let mut reused = Builder::new(n, geometry).unwrap();
        for seed in [0, 17, u64::MAX, 78] {
            let mut pristine = Builder::new(n, geometry).unwrap();
            assert_eq!(reused.peel(&hashes, seed), pristine.peel(&hashes, seed));
            assert_eq!(reused.order, pristine.order);
            assert_eq!(reused.pivot, pristine.pivot);
            assert_eq!(reused.degrees, pristine.degrees);
            assert_eq!(reused.xor_hashes, pristine.xor_hashes);
            assert_eq!(reused.singletons, pristine.singletons);
            assert_eq!(reused.fingerprints, pristine.fingerprints);
        }
    }
}
