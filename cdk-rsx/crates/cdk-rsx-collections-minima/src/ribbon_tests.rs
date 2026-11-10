use super::*;
use crate::{Arena, Block, FixedBytes, FixedText, NodeBuffer, Root};
use cdk_rsx_engine_minima::BlockRef;
use cdk_rsx_platform::memory::VecMemory;
use core::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn prepared_equations_preserve_exact_canonical_hashes_across_key_widths() {
    fn check<K: FixedKey>(key: &K, workspace: &mut Workspace<'_>) {
        let mut encoded = vec![0; K::WIDTH];
        key.encode(&mut encoded);
        for seed in [0, 1, u64::MAX, 0x8f31_ef17_325a_921d] {
            for rows in [64, 65, 4096, 1_000_000] {
                let start =
                    ((u128::from(xxh64(&encoded, seed)) * u128::from(rows - 63)) >> 64) as u32;
                let coefficient = xxh64(&encoded, seed ^ COEFFICIENT_DOMAIN) | 1;
                assert_eq!(equation(key, seed, rows, workspace), (start, coefficient));
            }
        }
    }
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut random = 17;
    for _ in 0..1024 {
        let word = next_seed(&mut random);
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
        assert!(block.offset().is_multiple_of(crate::BLOCK_BYTES));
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
fn pairs(n: usize) -> Vec<(u64, [u8; 8])> {
    (0..n as u64)
        .rev()
        .map(|key| (key, key.wrapping_mul(0x9e3779b97f4a7c15).to_le_bytes()))
        .collect()
}
fn solution<K: FixedKey, const V: usize>(
    map: &FrozenRibbon<K, V>,
    storage: &dyn Storage,
) -> Vec<[u8; V]> {
    let mut values = Vec::new();
    for page in 0..(map.rows as usize).div_ceil(FrozenRibbon::<K, V>::ROWS_PER_NODE) {
        let mut bytes = [0; NODE_BYTES];
        map.collection
            .read_at(storage, (page * NODE_BYTES) as u64, &mut bytes)
            .unwrap();
        for row in bytes
            .chunks_exact(V)
            .take((map.rows as usize - values.len()).min(FrozenRibbon::<K, V>::ROWS_PER_NODE))
        {
            values.push(row.try_into().unwrap());
        }
    }
    values
}

// Independent dense Gaussian elimination: a full Boolean matrix, column
// scanning/pivot row swaps and elimination from all rows. No band shifting,
// insertion slots or the production back-substitution implementation.
fn dense_solve(equations: &[(usize, u64, u64)], width: usize) -> Option<Vec<u64>> {
    let mut matrix: Vec<_> = equations
        .iter()
        .map(|&(start, coeff, value)| {
            let row: Vec<_> = (0..width)
                .map(|col| col >= start && col - start < 64 && (coeff >> (col - start)) & 1 != 0)
                .collect();
            (row, value)
        })
        .collect();
    let mut rank = 0;
    let mut pivots = Vec::new();
    for col in 0..width {
        let Some(pivot) = (rank..matrix.len()).find(|&row| matrix[row].0[col]) else {
            continue;
        };
        matrix.swap(rank, pivot);
        let (row_bits, row_value) = matrix[rank].clone();
        for (other, (bits, value)) in matrix.iter_mut().enumerate() {
            if other != rank && bits[col] {
                for (to, from) in bits.iter_mut().zip(&row_bits) {
                    *to ^= from;
                }
                *value ^= row_value;
            }
        }
        pivots.push(col);
        rank += 1;
    }
    if matrix[rank..]
        .iter()
        .any(|(bits, value)| bits.iter().all(|bit| !bit) && *value != 0)
    {
        return None;
    }
    let mut result = vec![0; width];
    for (row, pivot) in pivots.into_iter().enumerate() {
        result[pivot] = matrix[row].1;
    }
    Some(result)
}

#[test]
fn elimination_matches_independent_dense_oracle_for_random_bands_and_inconsistency() {
    let mut rng = 0;
    for n in [1, 2, 3, 7, 31, 80] {
        for _ in 0..8 {
            let width = n + 64;
            let equations: Vec<_> = (0..n)
                .map(|_| {
                    (
                        next_seed(&mut rng) as usize % (width - 63),
                        next_seed(&mut rng) | 1,
                        next_seed(&mut rng),
                    )
                })
                .collect();
            let expected = dense_solve(&equations, width);
            let mut coefficients = vec![0; width];
            let mut values = vec![[0; 8]; width];
            let mut reductions = 0;
            let mut success = true;
            for &(start, coefficient, value) in &equations {
                if !insert(
                    &mut coefficients,
                    &mut values,
                    start,
                    coefficient,
                    value.to_le_bytes(),
                    &mut reductions,
                    u64::MAX,
                )
                .unwrap()
                {
                    success = false;
                    break;
                }
            }
            assert_eq!(success, expected.is_some());
            if let Some(expected) = expected {
                back_substitute(&coefficients, &mut values);
                assert_eq!(
                    values
                        .iter()
                        .map(|bytes| u64::from_le_bytes(*bytes))
                        .collect::<Vec<_>>(),
                    expected
                );
            }
        }
    }
    for conflicting in [false, true] {
        let equations = [
            (3, 0b10101, 17u64),
            (3, 0b10101, if conflicting { 18 } else { 17 }),
        ];
        let mut coefficients = vec![0; 68];
        let mut values = vec![[0; 8]; 68];
        let mut reductions = 0;
        assert!(
            insert(
                &mut coefficients,
                &mut values,
                3,
                0b10101,
                17u64.to_le_bytes(),
                &mut reductions,
                100
            )
            .unwrap()
        );
        assert_eq!(
            insert(
                &mut coefficients,
                &mut values,
                3,
                0b10101,
                equations[1].2.to_le_bytes(),
                &mut reductions,
                100
            )
            .unwrap(),
            !conflicting
        );
        assert_eq!(dense_solve(&equations, 68).is_some(), !conflicting);
    }
}

#[test]
fn diverse_complete_values_sizes_seeds_and_encodings_retrieve_exactly() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    for n in [1, 2, 31, 128, 1025, 10000, 65536] {
        for seed in [0, u64::MAX, 17] {
            let input = pairs(n);
            let map = FrozenRibbon::build(
                &mut arena,
                input.clone(),
                RibbonBuildConfig {
                    seed,
                    ..Default::default()
                },
                &mut buffer.workspace(),
            )
            .unwrap();
            for (key, value) in input {
                assert_eq!(
                    map.retrieve(&arena, &key, &mut buffer.workspace()).unwrap(),
                    value,
                    "n={n} seed={seed}"
                );
            }
            assert_eq!(map.len(), n as u64);
            assert!(map.stats().attempts <= 16);
            assert_eq!(map.stats().work_bytes, map.rows as usize * 16);
        }
    }
    for n in [1, 63, 1025] {
        let input: Vec<_> = (0..n as u64).map(|key| (key, [key as u8; 64])).collect();
        let map = FrozenRibbon::build(
            &mut arena,
            input.clone(),
            Default::default(),
            &mut buffer.workspace(),
        )
        .unwrap();
        for (key, value) in input {
            assert_eq!(
                map.retrieve(&arena, &key, &mut buffer.workspace()).unwrap(),
                value
            );
        }
    }
    let input = vec![
        (FixedText::<10>::new("abcdefghij").unwrap(), [7, 3, 255]),
        (FixedText::<10>::new("0123456789").unwrap(), [0, 0, 0]),
    ];
    let map = FrozenRibbon::build(
        &mut arena,
        input.clone(),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    for (key, value) in input {
        assert_eq!(
            map.retrieve(&arena, &key, &mut buffer.workspace()).unwrap(),
            value
        );
    }
    assert_ne!(
        FrozenRibbon::<u64, 8>::CONTRACT,
        FrozenRibbon::<FixedBytes<8>, 8>::CONTRACT
    );
    assert_ne!(
        FrozenRibbon::<u64, 8>::CONTRACT,
        FrozenRibbon::<u64, 7>::CONTRACT
    );
    assert_eq!(arena.root().allocated_blocks(), map.block_count() as u64);
}

#[test]
fn randomized_datasets_and_dense_published_solution_agree() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut rng = 99;
    for trial in 0..16 {
        let n = trial * 7 + 1;
        let mut set = BTreeSet::new();
        while set.len() < n {
            set.insert(next_seed(&mut rng));
        }
        let mut input: Vec<_> = set
            .into_iter()
            .map(|key| (key, next_seed(&mut rng).to_le_bytes()))
            .collect();
        for at in (1..n).rev() {
            input.swap(at, next_seed(&mut rng) as usize % (at + 1));
        }
        let map = FrozenRibbon::build(
            &mut arena,
            input.clone(),
            RibbonBuildConfig {
                seed: next_seed(&mut rng),
                ..Default::default()
            },
            &mut buffer.workspace(),
        )
        .unwrap();
        let equations: Vec<_> = input
            .iter()
            .map(|(key, value)| {
                let (start, c) = equation(key, map.seed, map.rows, &mut buffer.workspace());
                (start as usize, c, u64::from_le_bytes(*value))
            })
            .collect();
        let expected = dense_solve(&equations, map.rows as usize).unwrap();
        assert_eq!(
            solution(&map, &arena)
                .into_iter()
                .map(u64::from_le_bytes)
                .collect::<Vec<_>>(),
            expected
        );
        for (key, value) in input {
            assert_eq!(
                map.retrieve(&arena, &key, &mut buffer.workspace()).unwrap(),
                value
            );
        }
    }
}

#[test]
fn empty_is_lazy_and_retrieval_is_deliberately_not_membership() {
    fn retained<T: NyxusData>() {}
    retained::<FrozenRibbon<u64, 8>>();
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let empty = FrozenRibbon::<u64, 8>::build(
        &mut storage,
        vec![],
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.block_count(), 0);
    assert_eq!(empty.solution_bytes(), 0);
    assert_eq!(empty.stats().attempts, 0);
    storage.reset();
    assert_eq!(
        empty
            .retrieve(&storage, &42, &mut buffer.workspace())
            .unwrap(),
        [0; 8]
    );
    assert!(storage.counts.borrow().reads.is_empty());
    let zero = FrozenRibbon::<u64, 1>::build(
        &mut storage,
        vec![(1, [0]), (2, [0])],
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    assert_eq!(
        zero.retrieve(&storage, &100000, &mut buffer.workspace())
            .unwrap(),
        [0]
    );
    let foreign = CountStorage::new();
    assert!(
        empty
            .retrieve(&foreign, &42, &mut buffer.workspace())
            .is_err()
    );
    assert!(
        zero.retrieve(&foreign, &1, &mut buffer.workspace())
            .is_err()
    );
}

#[test]
fn scalar_reads_minimum_bounding_span_once_per_node() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let map = FrozenRibbon::build(
        &mut storage,
        pairs(10000),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    let physical = storage.counts.borrow().writes[0].0;
    let mut seen = BTreeSet::new();
    for key in 0..10000 {
        let (start, c) = equation(&key, map.seed, map.rows, &mut buffer.workspace());
        let mut spans = BTreeMap::<usize, (usize, usize)>::new();
        for bit in 0..64 {
            if c & (1 << bit) != 0 {
                let row = start as usize + bit;
                spans
                    .entry(row / 512)
                    .and_modify(|r| r.1 = row)
                    .or_insert((row, row));
            }
        }
        if !seen.insert(spans.len()) {
            continue;
        }
        storage.reset();
        map.retrieve(&storage, &key, &mut buffer.workspace())
            .unwrap();
        let counts = storage.counts.borrow();
        assert_eq!(counts.roots, 0);
        assert!(counts.writes.is_empty());
        assert_eq!(counts.reads.len(), spans.len());
        for (&(at, len), &(low, high)) in counts.reads.iter().zip(spans.values()) {
            assert_eq!(at, physical + (low * 8) as u64);
            assert_eq!(len, (high - low + 1) * 8);
            assert_eq!(at / 4096, (at + len as u64 - 1) / 4096);
        }
    }
    assert_eq!(seen, BTreeSet::from([1, 2]));
}

#[test]
fn bounded_rejections_leave_previous_collection_and_bytes_unchanged() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let mut map = FrozenRibbon::build(
        &mut storage,
        pairs(1000),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    let id = map.identity();
    let old = solution(&map, &storage);
    let blocks = storage.arena.root().allocated_blocks();
    let cases = [
        (
            vec![(1, [0; 8]), (1, [0; 8])],
            Default::default(),
            RibbonBuildError::DuplicateKey,
        ),
        (
            pairs(2),
            RibbonBuildConfig {
                max_entries: 1,
                ..Default::default()
            },
            RibbonBuildError::Capacity,
        ),
        (
            pairs(2),
            RibbonBuildConfig {
                max_rows: 1,
                ..Default::default()
            },
            RibbonBuildError::Capacity,
        ),
        (
            pairs(2),
            RibbonBuildConfig {
                max_work_bytes: 1,
                ..Default::default()
            },
            RibbonBuildError::WorkLimit,
        ),
        (
            pairs(1000),
            RibbonBuildConfig {
                max_reductions: 0,
                ..Default::default()
            },
            RibbonBuildError::WorkLimit,
        ),
        (
            pairs(1),
            RibbonBuildConfig {
                max_attempts: 0,
                ..Default::default()
            },
            RibbonBuildError::InvalidConfig,
        ),
        (
            pairs(1),
            RibbonBuildConfig {
                slack_per_mille: 0,
                ..Default::default()
            },
            RibbonBuildError::InvalidConfig,
        ),
    ];
    for (entries, config, error) in cases {
        storage.reset();
        assert_eq!(
            map.replace(&mut storage, entries, config, &mut buffer.workspace()),
            Err(error)
        );
        {
            let counts = storage.counts.borrow();
            assert_eq!(counts.allocations, 0);
            assert!(counts.writes.is_empty() && counts.reads.is_empty());
        }
        assert_eq!(map.identity(), id);
        assert_eq!(solution(&map, &storage), old);
        assert_eq!(storage.arena.root().allocated_blocks(), blocks);
    }
    storage.reset();
    storage.allocation_limit = Some(1);
    assert_eq!(
        map.replace(
            &mut storage,
            pairs(10000),
            Default::default(),
            &mut buffer.workspace()
        ),
        Err(RibbonBuildError::Storage(Error::Capacity))
    );
    assert_eq!(map.identity(), id);
    assert_eq!(solution(&map, &storage), old);
    assert_eq!(storage.arena.root().allocated_blocks(), blocks);
}

#[test]
fn ownership_replacement_reopen_and_drop_preserve_other_collections() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let first = FrozenRibbon::build(
        &mut storage,
        pairs(10000),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    let expected = solution(&first, &storage);
    let first_blocks = first.block_count();
    storage.reset();
    let mut second = FrozenRibbon::build(
        &mut storage,
        pairs(30000),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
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
            counts.writes.iter().map(|&(_, len)| len).sum::<usize>(),
            second.rows as usize * 8
        );
        assert!(counts.writes[0].0 % 65536 == 0);
        assert!(counts.writes[0].0 >= (first_blocks as u64 + 1) * 65536);
    }
    let old = second.identity();
    second
        .replace(
            &mut storage,
            pairs(10),
            Default::default(),
            &mut buffer.workspace(),
        )
        .unwrap();
    assert_ne!(second.identity(), old);
    assert!(storage.arena.validate(old).is_err());
    let root = storage.arena.root();
    let memory = storage.arena.into_memory().unwrap();
    let arena = Arena::open(memory, root).unwrap();
    assert_eq!(solution(&first, &arena), expected);
    assert_eq!(
        second
            .retrieve(&arena, &9, &mut buffer.workspace())
            .unwrap(),
        9u64.wrapping_mul(0x9e3779b97f4a7c15).to_le_bytes()
    );
    drop(second);
    assert_eq!(arena.root().allocated_blocks(), first_blocks as u64);
    drop(first);
    assert_eq!(arena.root().allocated_blocks(), 0);
}

#[test]
fn admitted_backend_write_fault_traps() {
    let mut storage = CountStorage::new();
    storage.fail_write = Some(1);
    let mut buffer = NodeBuffer::new();
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| FrozenRibbon::build(
            &mut storage,
            pairs(10000),
            Default::default(),
            &mut buffer.workspace()
        )))
        .is_err()
    );
    assert_eq!(storage.counts.borrow().writes.len(), 1);
    // Discard this entire native image: catch_unwind does not emulate IC rollback.
}

#[test]
fn one_million_key_build_verifies_every_assignment_before_publication() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let map = FrozenRibbon::build(
        &mut arena,
        pairs(1_000_000),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    for key in (0..1_000_000u64).step_by(997) {
        assert_eq!(
            map.retrieve(&arena, &key, &mut buffer.workspace()).unwrap(),
            key.wrapping_mul(0x9e3779b97f4a7c15).to_le_bytes()
        );
    }
    eprintln!(
        "Ribbon n=1000000 rows={} attempts={} reductions={} useful_bytes={} stable_blocks={}",
        map.rows,
        map.attempts,
        map.reductions,
        map.solution_bytes(),
        map.block_count()
    );
}

#[test]
fn deterministic_failed_retry_budget_remains_unpublished() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let entries = (0..10000u64).map(|key| (key, key.to_le_bytes())).collect();
    let error = FrozenRibbon::build(
        &mut storage,
        entries,
        RibbonBuildConfig {
            seed: 0,
            slack_per_mille: 1,
            max_attempts: 1,
            ..Default::default()
        },
        &mut buffer.workspace(),
    )
    .err()
    .unwrap();
    assert_eq!(error, RibbonBuildError::AttemptsExhausted { attempts: 1 });
    assert_eq!(storage.counts.borrow().roots, 0);
    assert!(storage.counts.borrow().writes.is_empty());
}

fn nondivisor_spans<const V: usize>() {
    let mut storage = CountStorage::new();
    let mut buffer = NodeBuffer::new();
    let input: Vec<_> = (0..5000u64)
        .map(|key| {
            (
                key,
                core::array::from_fn::<_, V, _>(|i| {
                    key.wrapping_mul(31).wrapping_add(i as u64) as u8
                }),
            )
        })
        .collect();
    let map = FrozenRibbon::build(
        &mut storage,
        input.clone(),
        Default::default(),
        &mut buffer.workspace(),
    )
    .unwrap();
    let physical = storage.counts.borrow().writes[0].0;
    let per_node = NODE_BYTES / V;
    let mut crosses_block = false;
    for (key, value) in input {
        let (start, coefficient) = equation(&key, map.seed, map.rows, &mut buffer.workspace());
        let mut spans = BTreeMap::<usize, (usize, usize)>::new();
        for bit in 0..64 {
            if coefficient & (1 << bit) != 0 {
                let row = start as usize + bit;
                spans
                    .entry(row / per_node)
                    .and_modify(|range| range.1 = row)
                    .or_insert((row, row));
            }
        }
        let expected: Vec<_> = spans
            .iter()
            .map(|(&page, &(low, high))| {
                (
                    physical + (page * NODE_BYTES + low % per_node * V) as u64,
                    (high - low + 1) * V,
                )
            })
            .collect();
        crosses_block |= expected.first().unwrap().0 / 65536 != expected.last().unwrap().0 / 65536;
        storage.reset();
        buffer.workspace().bytes_mut().fill(0xa5);
        assert_eq!(
            map.retrieve(&storage, &key, &mut buffer.workspace())
                .unwrap(),
            value
        );
        let counts = storage.counts.borrow();
        assert_eq!(counts.reads, expected);
        assert!(
            counts
                .reads
                .iter()
                .all(|&(at, len)| at / 4096 == (at + len as u64 - 1) / 4096)
        );
    }
    assert!(
        crosses_block,
        "V={V} did not exercise a physical block boundary"
    );
}
#[test]
fn nondivisor_value_widths_preserve_padding_and_span_contract() {
    nondivisor_spans::<17>();
    nondivisor_spans::<63>();
}
