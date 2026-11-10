use super::*;
use crate::{Arena, BLOCK_BYTES, Block, FixedBytes, NodeBuffer, Root};
use cdk_rsx_engine_minima::BlockRef;
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Access {
    Read(u64, usize),
    Write(u64, usize),
    Grow(u64),
}

struct Counted {
    memory: VecMemory,
    accesses: Rc<RefCell<Vec<Access>>>,
}

fn counted() -> (Arena<Counted>, Rc<RefCell<Vec<Access>>>) {
    let accesses = Rc::new(RefCell::new(Vec::new()));
    let arena = Arena::format(Counted {
        memory: VecMemory::new(),
        accesses: accesses.clone(),
    })
    .unwrap();
    accesses.borrow_mut().clear();
    (arena, accesses)
}

// SAFETY: the unique byte provider is forwarded without aliasing; only the
// diagnostic access log is shared. No loans escape the synchronous operation.
unsafe impl Memory for Counted {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        self.accesses.borrow_mut().push(Access::Grow(bytes));
        self.memory.grow_to(bytes)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.accesses.borrow_mut().push(Access::Read(at, out.len()));
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.accesses
            .borrow_mut()
            .push(Access::Write(at, bytes.len()));
        self.memory.write(at, bytes)
    }
}

fn snapshot<K: FixedKey>(sketch: &CountMinSketch<K>, storage: &dyn Storage) -> Vec<u64> {
    let mut bytes = vec![0; COUNT_MIN_BYTES];
    if sketch.allocated_blocks() != 0 {
        sketch.collection.read_at(storage, 0, &mut bytes).unwrap();
    }
    bytes.chunks_exact(8).map(decode).collect()
}

// Independent specialized XXH64 reference for the eight-byte u64 key domain.
// This does not use production counters(), ROW_DOMAINS or hash::xxh64.
// The formula is the pinned XXH64 specification's short-input path.
fn reference_counter(key: u64, seed: u64, row: usize) -> usize {
    let domain = [
        0x243f_6a88_85a3_08d3,
        0x1319_8a2e_0370_7344,
        0xa409_3822_299f_31d0,
        0x082e_fa98_ec4e_6c89,
    ][row];
    let mut hash = (seed ^ domain)
        .wrapping_add(0x27d4_eb2f_1656_67c5)
        .wrapping_add(8);
    hash ^= key
        .wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        .rotate_left(31)
        .wrapping_mul(0x9e37_79b1_85eb_ca87);
    hash = hash
        .rotate_left(27)
        .wrapping_mul(0x9e37_79b1_85eb_ca87)
        .wrapping_add(0x85eb_ca77_c2b2_ae63);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    hash ^= hash >> 29;
    hash = hash.wrapping_mul(0x1656_67b1_9e37_79f9);
    hash ^= hash >> 32;
    row * 2048 + (hash as usize & 2047)
}

struct Model {
    seed: u64,
    matrix: Vec<u64>,
    exact: BTreeMap<u64, u64>,
}
impl Model {
    fn new(seed: u64) -> Self {
        Self {
            seed,
            matrix: vec![0; 8192],
            exact: BTreeMap::new(),
        }
    }
    fn add(&mut self, key: u64, weight: u64) {
        assert!(weight > 0);
        *self.exact.entry(key).or_default() += weight;
        for row in 0..4 {
            self.matrix[reference_counter(key, self.seed, row)] += weight;
        }
    }
    fn estimate(&self, key: u64) -> u64 {
        (0..4)
            .map(|row| self.matrix[reference_counter(key, self.seed, row)])
            .min()
            .unwrap()
    }
}

fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

// Reach the final physical counter through public updates, without forging an
// impossible matrix: the two keys collide only in row three, at counter 8191.
fn last_counter_collision(seed: u64) -> (u64, u64) {
    let first = (0..)
        .find(|&key| reference_counter(key, seed, 3) == 8191)
        .unwrap();
    let second = (first + 1..)
        .find(|&key| {
            reference_counter(key, seed, 3) == 8191
                && (0..3).all(|row| {
                    reference_counter(key, seed, row) != reference_counter(first, seed, row)
                })
        })
        .unwrap();
    (first, second)
}

#[test]
fn geometry_is_one_lazy_exclusive_block_and_descriptor_is_nyxus_data() {
    fn admitted<T: NyxusData>() {}
    admitted::<CountMinSketch<u64>>();
    assert_eq!(COUNT_MIN_ROWS, 4);
    assert_eq!(COUNT_MIN_WIDTH, 2048);
    assert_eq!(COUNT_MIN_COUNTERS, 8192);
    assert_eq!(COUNT_MIN_BYTES, 65_536);
    assert_eq!(COUNT_MIN_PAGES, 16);
    assert_eq!(core::mem::size_of::<CountMinBatchEntry>(), 16);
    assert_ne!(
        CountMinSketch::<u64>::CONTRACT,
        CountMinSketch::<FixedBytes<8>>::CONTRACT
    );
    let (mut arena, observed) = counted();
    let mut first = CountMinSketch::<u64>::new(&mut arena, 41).unwrap();
    let mut second = CountMinSketch::<u64>::new(&mut arena, 42).unwrap();
    let first_id = first.identity();
    assert_ne!(first_id, second.identity());
    assert_eq!(first.seed(), 41);
    assert_eq!(first.allocated_blocks(), 0);
    assert_eq!(arena.root().allocated_blocks(), 0);
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert_eq!(first.estimate(&arena, &7, &mut workspace).unwrap(), 0);
    assert_eq!(
        first.add_many(&mut arena, &[], &mut workspace).unwrap(),
        CountMinBatchStats::default()
    );
    assert!(observed.borrow().is_empty());
    first.add(&mut arena, &7, 3, &mut workspace).unwrap();
    second.add(&mut arena, &7, 5, &mut workspace).unwrap();
    assert_eq!(first.identity(), first_id);
    assert_eq!(first.allocated_blocks(), 1);
    assert_eq!(second.allocated_blocks(), 1);
    assert_eq!(arena.root().allocated_blocks(), 2);
    assert_eq!(arena.with_memory(|memory| memory.len()), 3 * BLOCK_BYTES);
    assert_eq!(first.estimate(&arena, &7, &mut workspace).unwrap(), 3);
    assert_eq!(second.estimate(&arena, &7, &mut workspace).unwrap(), 5);
    for access in observed.borrow().iter() {
        if let Access::Write(at, len) = access {
            assert!(*at >= BLOCK_BYTES);
            assert!(*len == 8);
            assert!(at.is_multiple_of(8));
        }
    }
    first.retire(&mut arena).unwrap();
    assert_eq!(arena.root().allocated_blocks(), 1);
    assert_eq!(second.estimate(&arena, &7, &mut workspace).unwrap(), 5);
}

#[test]
fn scalar_reads_all_rows_before_writing_and_uses_exact_eight_byte_spans() {
    let (mut arena, observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, 19).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let positions: Vec<_> = (0..4)
        .map(|row| BLOCK_BYTES + 8 * reference_counter(71, 19, row) as u64)
        .collect();
    sketch.add(&mut arena, &71, 9, &mut workspace).unwrap();
    let mut expected = vec![Access::Grow(2 * BLOCK_BYTES)];
    expected.extend(positions.iter().map(|&at| Access::Write(at, 8)));
    assert_eq!(*observed.borrow(), expected);
    observed.borrow_mut().clear();
    sketch.add(&mut arena, &71, 11, &mut workspace).unwrap();
    let expected: Vec<_> = positions
        .iter()
        .map(|&at| Access::Read(at, 8))
        .chain(positions.iter().map(|&at| Access::Write(at, 8)))
        .collect();
    assert_eq!(*observed.borrow(), expected);
    observed.borrow_mut().clear();
    assert_eq!(sketch.estimate(&arena, &71, &mut workspace).unwrap(), 20);
    assert_eq!(
        *observed.borrow(),
        positions
            .iter()
            .map(|&at| Access::Read(at, 8))
            .collect::<Vec<_>>()
    );
}

#[test]
fn zero_estimates_stop_after_the_first_zero_row() {
    let seed = 73;
    let query = 71;
    for zero_row in 0..COUNT_MIN_ROWS {
        let (mut arena, observed) = counted();
        let mut sketch = CountMinSketch::<u64>::new(&mut arena, seed).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let target: Vec<_> = (0..COUNT_MIN_ROWS)
            .map(|row| reference_counter(query, seed, row))
            .collect();
        let unrelated = (0..)
            .find(|&key| {
                (0..COUNT_MIN_ROWS).all(|row| reference_counter(key, seed, row) != target[row])
            })
            .unwrap();
        sketch
            .add(&mut arena, &unrelated, 1, &mut workspace)
            .unwrap();
        for row in 0..zero_row {
            let collision = (0..)
                .find(|&key| {
                    reference_counter(key, seed, row) == target[row]
                        && reference_counter(key, seed, zero_row) != target[zero_row]
                })
                .unwrap();
            sketch
                .add(&mut arena, &collision, 1, &mut workspace)
                .unwrap();
        }
        observed.borrow_mut().clear();
        assert_eq!(sketch.estimate(&arena, &query, &mut workspace).unwrap(), 0);
        assert_eq!(
            *observed.borrow(),
            target[..=zero_row]
                .iter()
                .map(|&counter| Access::Read(BLOCK_BYTES + counter as u64 * 8, 8))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn grouped_estimates_match_independent_matrix_including_order_duplicates_and_maximum_batch() {
    let seed = 73;
    let (mut arena, observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, seed).unwrap();
    let mut model = Model::new(seed);
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for key in 0..1024 {
        let weight = key % 19 + 1;
        sketch
            .add(&mut arena, &key, weight, &mut workspace)
            .unwrap();
        model.add(key, weight);
    }
    let image = snapshot(&sketch, &arena);
    for count in [0, 1, 2, 17, 128, COUNT_MIN_MAX_BATCH_QUERIES] {
        let keys: Vec<_> = (0..count)
            .map(|index| {
                if index % 7 == 0 {
                    17
                } else {
                    (index as u64 * 7919) % 3072
                }
            })
            .collect();
        let expected: Vec<_> = keys.iter().map(|&key| model.estimate(key)).collect();
        let mut output = vec![999; count];
        observed.borrow_mut().clear();
        sketch
            .estimate_many(&arena, &keys, &mut output, &mut workspace)
            .unwrap();
        assert_eq!(output, expected);
        let mut pages = std::collections::BTreeSet::new();
        for access in observed.borrow().iter() {
            match *access {
                Access::Read(at, len) => {
                    assert!(
                        pages.insert(at / NODE_BYTES as u64),
                        "one read per source node"
                    );
                    assert!(at as usize % NODE_BYTES + len <= NODE_BYTES);
                }
                _ => panic!("an estimate cannot change the collection"),
            }
        }
        let mut scratch = vec![CountMinQueryEntry::default(); count * COUNT_MIN_ROWS + 1];
        let tail = scratch.len() - 1;
        scratch[tail] = CountMinQueryEntry {
            offset: 31,
            input: 37,
        };
        sketch
            .estimate_many_with_scratch(&arena, &keys, &mut output, &mut scratch, &mut workspace)
            .unwrap();
        assert_eq!(output, expected);
        assert_eq!((scratch[tail].offset, scratch[tail].input), (31, 37));
    }
    assert_eq!(snapshot(&sketch, &arena), image);
}

#[test]
fn grouped_zero_estimates_skip_all_later_rows_and_empty_batches_do_not_allocate() {
    let seed = 31;
    let (mut arena, observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, seed).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut output = [99; 3];
    sketch
        .estimate_many(&arena, &[1, 2, 1], &mut output, &mut workspace)
        .unwrap();
    assert_eq!(output, [0; 3]);
    assert!(observed.borrow().is_empty());
    assert_eq!(sketch.allocated_blocks(), 0);
    sketch.add(&mut arena, &7, 3, &mut workspace).unwrap();
    let populated = reference_counter(7, seed, 0);
    let keys: Vec<_> = (0..)
        .filter(|&key| reference_counter(key, seed, 0) != populated)
        .take(128)
        .collect();
    let mut output = vec![99; keys.len()];
    observed.borrow_mut().clear();
    sketch
        .estimate_many(&arena, &keys, &mut output, &mut workspace)
        .unwrap();
    assert!(output.iter().all(|&value| value == 0));
    assert!(!observed.borrow().is_empty());
    assert!(observed.borrow().iter().all(|access| matches!(access, Access::Read(at, _) if *at < BLOCK_BYTES + (COUNT_MIN_WIDTH * 8) as u64)));
}

#[test]
fn grouped_estimate_bounds_and_foreign_root_reject_before_output_changes() {
    let (mut arena, observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, 31).unwrap();
    let mut foreign = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut output = [99; 2];
    assert!(
        sketch
            .estimate_many(&foreign, &[1, 2], &mut output, &mut workspace)
            .is_err()
    );
    assert_eq!(output, [99; 2]);
    assert_eq!(
        sketch.estimate_many(&arena, &[1], &mut output, &mut workspace),
        Err(Error::Bounds)
    );
    assert_eq!(
        sketch.estimate_many_with_scratch(
            &arena,
            &[1, 2],
            &mut output,
            &mut [CountMinQueryEntry::default(); 7],
            &mut workspace
        ),
        Err(Error::Bounds)
    );
    assert_eq!(
        CountMinSketch::<u64>::estimate_scratch_len(COUNT_MIN_MAX_BATCH_QUERIES + 1),
        Err(Error::Capacity)
    );
    assert_eq!(output, [99; 2]);
    assert!(observed.borrow().is_empty());
    assert_eq!(sketch.allocated_blocks(), 0);

    sketch.add(&mut arena, &1, 7, &mut workspace).unwrap();
    observed.borrow_mut().clear();
    assert!(
        sketch
            .estimate_many(&foreign, &[1, 2], &mut output, &mut workspace)
            .is_err()
    );
    assert_eq!(output, [99; 2]);
    let excessive = vec![1; COUNT_MIN_MAX_BATCH_QUERIES + 1];
    let mut too_many = vec![99; excessive.len()];
    assert_eq!(
        sketch.estimate_many(&arena, &excessive, &mut too_many, &mut workspace),
        Err(Error::Capacity)
    );
    assert!(too_many.iter().all(|&value| value == 99));
    assert!(observed.borrow().is_empty());
    // Foreign-root validation also applies to an otherwise empty request.
    assert!(
        sketch
            .estimate_many(&foreign, &[], &mut [], &mut workspace)
            .is_err()
    );
    let _other = CountMinSketch::<u64>::new(&mut foreign, 31).unwrap();
}

#[test]
fn grouped_estimates_hash_ten_byte_tuple_identity_with_independent_row_domains() {
    let seed = 37;
    let (mut arena, _) = counted();
    let mut sketch = CountMinSketch::<(u8, u64, u8)>::new(&mut arena, seed).unwrap();
    let mut matrix = vec![0u64; 8192];
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let positions = |key: (u8, u64, u8)| {
        let mut bytes = [0; 10];
        bytes[0] = key.0;
        bytes[1..9].copy_from_slice(&key.1.to_le_bytes());
        bytes[9] = key.2;
        [
            0x243f_6a88_85a3_08d3,
            0x1319_8a2e_0370_7344,
            0xa409_3822_299f_31d0,
            0x082e_fa98_ec4e_6c89,
        ]
        .into_iter()
        .enumerate()
        .map(|(row, domain)| {
            row * 2048 + (crate::hash::xxh64(&bytes, seed ^ domain) as usize & 2047)
        })
        .collect::<Vec<_>>()
    };
    for index in 0..256 {
        let key = ((index % 3) as u8, index / 3, (index % 5) as u8);
        let weight = index % 7 + 1;
        sketch
            .add(&mut arena, &key, weight, &mut workspace)
            .unwrap();
        for counter in positions(key) {
            matrix[counter] += weight;
        }
    }
    let keys: Vec<_> = (0..512)
        .rev()
        .map(|index| ((index % 3) as u8, index / 3, (index % 5) as u8))
        .collect();
    let expected: Vec<_> = keys
        .iter()
        .map(|&key| {
            positions(key)
                .into_iter()
                .map(|counter| matrix[counter])
                .min()
                .unwrap()
        })
        .collect();
    let mut output = vec![0; keys.len()];
    sketch
        .estimate_many(&arena, &keys, &mut output, &mut workspace)
        .unwrap();
    assert_eq!(output, expected);
}

#[test]
fn prepared_word_estimates_preserve_encoded_keys_and_independent_row_domains() {
    for seed in [0, 19, u64::MAX] {
        let (mut arena, _) = counted();
        let mut words = CountMinSketch::<u64>::new(&mut arena, seed).unwrap();
        let mut encoded = CountMinSketch::<FixedBytes<8>>::new(&mut arena, seed).unwrap();
        let mut model = Model::new(seed);
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        for index in 0..128u64 {
            let key = index.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let weight = index % 17 + 1;
            words.add(&mut arena, &key, weight, &mut workspace).unwrap();
            encoded
                .add(
                    &mut arena,
                    &FixedBytes(key.to_le_bytes()),
                    weight,
                    &mut workspace,
                )
                .unwrap();
            model.add(key, weight);
        }
        assert_eq!(snapshot(&words, &arena), model.matrix);
        assert_eq!(snapshot(&encoded, &arena), model.matrix);
        for index in 0..256u64 {
            let key = index.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let expected = model.estimate(key);
            assert_eq!(
                words.estimate(&arena, &key, &mut workspace).unwrap(),
                expected
            );
            assert_eq!(
                encoded
                    .estimate(&arena, &FixedBytes(key.to_le_bytes()), &mut workspace)
                    .unwrap(),
                expected
            );
        }
    }
}

#[test]
fn merge_with_nonzero_node_edges_counts_interior_holes_and_adds_exactly() {
    let seed = 31;
    let (mut arena, observed) = counted();
    let mut destination = CountMinSketch::<u64>::new(&mut arena, seed).unwrap();
    let mut source = CountMinSketch::<u64>::new(&mut arena, seed).unwrap();
    let mut destination_model = Model::new(seed);
    let mut source_model = Model::new(seed);
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for key in 0..17 {
        destination
            .add(&mut arena, &key, 9, &mut workspace)
            .unwrap();
        destination_model.add(key, 9);
    }
    for page in 0..COUNT_MIN_PAGES {
        for counter in [page * COUNTERS_PER_PAGE, (page + 1) * COUNTERS_PER_PAGE - 1] {
            let row = counter / COUNT_MIN_WIDTH;
            let key = (0..)
                .find(|&key| reference_counter(key, seed, row) == counter)
                .unwrap();
            let weight = counter as u64 % 7 + 1;
            source
                .add(&mut arena, &key, weight, &mut workspace)
                .unwrap();
            source_model.add(key, weight);
        }
    }
    let nonzero = source_model
        .matrix
        .iter()
        .filter(|&&value| value != 0)
        .count();
    assert!(nonzero < COUNT_MIN_COUNTERS / 2);
    let expected: Vec<_> = destination_model
        .matrix
        .iter()
        .zip(&source_model.matrix)
        .map(|(a, b)| a + b)
        .collect();
    observed.borrow_mut().clear();
    let stats = destination
        .merge(&mut arena, &source, &mut workspace)
        .unwrap();
    assert_eq!(stats.counters_added as usize, nonzero);
    assert_eq!(stats.pages_read as usize, 2 * COUNT_MIN_PAGES);
    assert_eq!(stats.bytes_read as usize, 2 * COUNT_MIN_BYTES);
    assert_eq!(stats.pages_written as usize, COUNT_MIN_PAGES);
    assert_eq!(stats.write_calls, 1);
    assert_eq!(stats.bytes_written as usize, COUNT_MIN_BYTES);
    assert_eq!(
        observed.borrow().last(),
        Some(&Access::Write(BLOCK_BYTES, COUNT_MIN_BYTES))
    );
    assert_eq!(snapshot(&destination, &arena), expected);

    // Every source page uses the full-span branch. Arrange the only overflow
    // at the final physical counter, after all earlier pages were preflighted.
    let key = (0..)
        .find(|&key| {
            reference_counter(key, seed, 3) == COUNT_MIN_COUNTERS - 1
                && (0..3).all(|row| source_model.matrix[reference_counter(key, seed, row)] == 0)
        })
        .unwrap();
    let mut full = CountMinSketch::<u64>::new(&mut arena, seed).unwrap();
    full.add(&mut arena, &key, u64::MAX, &mut workspace)
        .unwrap();
    let before = snapshot(&full, &arena);
    observed.borrow_mut().clear();
    assert_eq!(
        full.merge(&mut arena, &source, &mut workspace),
        Err(Error::Overflow)
    );
    assert!(
        observed
            .borrow()
            .iter()
            .all(|access| matches!(access, Access::Read(_, _)))
    );
    assert_eq!(snapshot(&full, &arena), before);
}

#[test]
fn final_row_overflow_rejects_without_any_counter_or_descriptor_mutation() {
    let (mut arena, observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let (full_key, key) = last_counter_collision(0);
    sketch
        .add(&mut arena, &full_key, u64::MAX, &mut workspace)
        .unwrap();
    let before = snapshot(&sketch, &arena);
    let identity = sketch.identity();
    let allocation = arena.root().allocated_blocks();
    observed.borrow_mut().clear();
    assert_eq!(
        sketch.add(&mut arena, &key, 1, &mut workspace),
        Err(Error::Overflow)
    );
    assert_eq!(
        *observed.borrow(),
        (0..4)
            .map(|row| Access::Read(BLOCK_BYTES + 8 * reference_counter(key, 0, row) as u64, 8))
            .collect::<Vec<_>>()
    );
    assert_eq!(snapshot(&sketch, &arena), before);
    assert_eq!(sketch.identity(), identity);
    assert_eq!(sketch.seed(), 0);
    assert_eq!(arena.root().allocated_blocks(), allocation);
}

#[test]
fn weights_capacity_and_scratch_rejections_precede_payload_access_and_allocation() {
    let (mut arena, observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert!(sketch.add(&mut arena, &1, 0, &mut workspace).is_err());
    assert!(
        sketch
            .add_many(&mut arena, &[(1, 5), (2, 0)], &mut workspace)
            .is_err()
    );
    assert_eq!(
        sketch.add_many(&mut arena, &[(1, u64::MAX), (1, 1)], &mut workspace),
        Err(Error::Overflow)
    );
    assert_eq!(
        sketch.add_many_with_scratch(
            &mut arena,
            &[(1, 5)],
            &mut [CountMinBatchEntry::default(); 3],
            &mut workspace
        ),
        Err(Error::Bounds)
    );
    assert_eq!(
        CountMinSketch::<u64>::batch_scratch_len(COUNT_MIN_MAX_BATCH_UPDATES + 1),
        Err(Error::Capacity)
    );
    let excessive = vec![(1, 1); COUNT_MIN_MAX_BATCH_UPDATES + 1];
    assert_eq!(
        sketch.add_many(&mut arena, &excessive, &mut workspace),
        Err(Error::Capacity)
    );
    assert_eq!(sketch.allocated_blocks(), 0);
    assert!(observed.borrow().is_empty());
    // All u64 weights, including MAX, are legal when every selected counter fits.
    sketch
        .add(&mut arena, &1, u64::MAX, &mut workspace)
        .unwrap();
    assert_eq!(
        sketch.estimate(&arena, &1, &mut workspace).unwrap(),
        u64::MAX
    );
}

#[test]
fn batch_reads_each_page_once_then_writes_only_contiguous_changed_counter_runs() {
    let (mut arena, observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, 73).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    sketch.add(&mut arena, &10_000, 2, &mut workspace).unwrap();
    let updates: Vec<_> = (0..512)
        .map(|key| (key, key % 13 + 1))
        .chain([(1, 7), (1, 8)])
        .collect();
    let mut changed = BTreeMap::<usize, u64>::new();
    for &(key, weight) in &updates {
        for row in 0..4 {
            *changed.entry(reference_counter(key, 73, row)).or_default() += weight;
        }
    }
    let mut pages = BTreeMap::<usize, (usize, usize)>::new();
    for &counter in changed.keys() {
        pages
            .entry(counter / 512)
            .and_modify(|(_, last)| *last = counter)
            .or_insert((counter, counter));
    }
    let counters: Vec<_> = changed.keys().copied().collect();
    let mut writes = Vec::new();
    let mut at = 0;
    while at < counters.len() {
        let first = counters[at];
        let mut end = at + 1;
        while end < counters.len()
            && counters[end] == first + end - at
            && counters[end] / 512 == first / 512
        {
            end += 1;
        }
        writes.push(Access::Write(
            BLOCK_BYTES + (first * 8) as u64,
            (end - at) * 8,
        ));
        at = end;
    }
    let before = snapshot(&sketch, &arena);
    let mut scratch = vec![CountMinBatchEntry::default(); updates.len() * 4 + 1];
    let tail = scratch.len() - 1;
    scratch[tail] = CountMinBatchEntry {
        value: 99,
        counter: 37,
    };
    observed.borrow_mut().clear();
    let stats = sketch
        .add_many_with_scratch(&mut arena, &updates, &mut scratch, &mut workspace)
        .unwrap();
    assert_eq!(scratch[tail].value, 99);
    assert_eq!(scratch[tail].counter, 37);
    let reads: Vec<_> = pages
        .values()
        .map(|&(first, last)| {
            Access::Read(BLOCK_BYTES + (first * 8) as u64, (last - first + 1) * 8)
        })
        .collect();
    assert_eq!(
        *observed.borrow(),
        reads
            .iter()
            .cloned()
            .chain(writes.iter().cloned())
            .collect::<Vec<_>>()
    );
    assert_eq!(stats.updates, updates.len() as u32);
    assert_eq!(stats.counters_added, changed.len() as u32);
    assert_eq!(stats.pages_read, pages.len() as u32);
    assert_eq!(stats.pages_written, pages.len() as u32);
    assert_eq!(stats.write_calls, writes.len() as u32);
    assert_eq!(
        stats.bytes_read,
        reads
            .iter()
            .map(|access| match access {
                Access::Read(_, len) => *len as u32,
                _ => 0,
            })
            .sum()
    );
    assert_eq!(stats.bytes_written, changed.len() as u32 * 8);
    let after = snapshot(&sketch, &arena);
    for counter in 0..8192 {
        assert_eq!(
            after[counter],
            before[counter] + changed.get(&counter).copied().unwrap_or(0)
        );
    }
}

#[test]
fn batch_final_page_overflow_leaves_every_earlier_page_unchanged() {
    let (mut arena, observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, 3).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let (full_key, key) = last_counter_collision(3);
    let other_key = (0..)
        .find(|&key| {
            (0..4).all(|row| reference_counter(key, 3, row) != reference_counter(full_key, 3, row))
        })
        .unwrap();
    sketch
        .add(&mut arena, &full_key, u64::MAX, &mut workspace)
        .unwrap();
    let before = snapshot(&sketch, &arena);
    observed.borrow_mut().clear();
    assert_eq!(
        sketch.add_many(&mut arena, &[(other_key, 1), (key, 1)], &mut workspace),
        Err(Error::Overflow)
    );
    assert!(
        observed
            .borrow()
            .iter()
            .all(|access| matches!(access, Access::Read(..)))
    );
    assert!(
        matches!(observed.borrow().last(), Some(Access::Read(at, _)) if *at / NODE_BYTES as u64 == 31)
    );
    assert_eq!(snapshot(&sketch, &arena), before);
    assert_eq!(sketch.allocated_blocks(), 1);
}

#[test]
fn dense_batch_matches_sparse_and_model_with_page_reads_and_one_matrix_write() {
    let (mut arena, observed) = counted();
    let mut dense = CountMinSketch::<u64>::new(&mut arena, 3).unwrap();
    let mut sparse = CountMinSketch::<u64>::new(&mut arena, 3).unwrap();
    let mut model = Model::new(3);
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut scratch = vec![u64::MAX; 8193];
    let mut grouping = vec![CountMinBatchEntry::default(); 4000];
    let mut state = 0x468d_501e_ae5f_4b1f;
    for round in 0..8 {
        let updates: Vec<_> = (0..1000)
            .map(|_| (random(&mut state) % 4000, random(&mut state) % 1000 + 1))
            .collect();
        observed.borrow_mut().clear();
        let stats = dense
            .add_many_dense_with_scratch(&mut arena, &updates, &mut scratch, &mut workspace)
            .unwrap();
        assert_eq!(scratch[8192], u64::MAX);
        assert_eq!(stats.updates, 1000);
        assert_eq!(stats.pages_read, if round == 0 { 0 } else { 16 });
        assert_eq!(stats.pages_written, 16);
        assert_eq!(stats.write_calls, 1);
        assert_eq!(stats.bytes_read, if round == 0 { 0 } else { 65_536 });
        assert_eq!(stats.bytes_written, 65_536);
        if round != 0 {
            let log = observed.borrow();
            assert_eq!(log.len(), 17);
            assert!(
                log[..16]
                    .iter()
                    .all(|access| matches!(access, Access::Read(_, 4096)))
            );
            assert_eq!(log[16], Access::Write(BLOCK_BYTES, COUNT_MIN_BYTES));
        }
        let sparse_stats = sparse
            .add_many_with_scratch(&mut arena, &updates, &mut grouping, &mut workspace)
            .unwrap();
        assert_eq!(stats.counters_added, sparse_stats.counters_added);
        for (key, weight) in updates {
            model.add(key, weight);
        }
        assert_eq!(snapshot(&dense, &arena), model.matrix);
        assert_eq!(snapshot(&sparse, &arena), model.matrix);
    }
    // Convenience dispatch takes the same dense path for sufficiently large
    // input, while keeping the sparse scratch API explicit for comparison.
    observed.borrow_mut().clear();
    let stats = dense
        .add_many(
            &mut arena,
            &[(9, 1); COUNT_MIN_DENSE_BATCH_UPDATES],
            &mut workspace,
        )
        .unwrap();
    assert_eq!(stats.pages_read, 16);
    assert_eq!(stats.counters_added, 4);
    assert_eq!(stats.pages_written, 4);
    assert_eq!(stats.write_calls, 4);
    assert_eq!(stats.bytes_written, 4 * NODE_BYTES as u32);
}

#[test]
fn dense_overflow_and_invalid_input_leave_payload_and_lazy_allocation_unchanged() {
    let (mut arena, observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut scratch = vec![0u64; 8192];
    assert_eq!(
        sketch.add_many_dense_with_scratch(
            &mut arena,
            &[(1, 1)],
            &mut scratch[..8191],
            &mut workspace
        ),
        Err(Error::Bounds)
    );
    assert!(
        sketch
            .add_many_dense_with_scratch(&mut arena, &[(1, 0)], &mut scratch, &mut workspace)
            .is_err()
    );
    assert_eq!(
        sketch.add_many_dense_with_scratch(
            &mut arena,
            &[(1, u64::MAX), (1, 1)],
            &mut scratch,
            &mut workspace
        ),
        Err(Error::Overflow)
    );
    assert_eq!(sketch.allocated_blocks(), 0);
    assert!(observed.borrow().is_empty());
    let (full_key, key) = last_counter_collision(0);
    sketch
        .add(&mut arena, &full_key, u64::MAX, &mut workspace)
        .unwrap();
    let before = snapshot(&sketch, &arena);
    let id = sketch.identity();
    observed.borrow_mut().clear();
    assert_eq!(
        sketch.add_many_dense_with_scratch(&mut arena, &[(key, 1)], &mut scratch, &mut workspace),
        Err(Error::Overflow)
    );
    assert_eq!(observed.borrow().len(), 16);
    assert!(
        observed
            .borrow()
            .iter()
            .all(|access| matches!(access, Access::Read(_, 4096)))
    );
    assert_eq!(snapshot(&sketch, &arena), before);
    assert_eq!(sketch.identity(), id);
    assert_eq!(sketch.allocated_blocks(), 1);
}

#[test]
fn randomized_scalar_and_batch_updates_match_an_independent_matrix_and_exact_frequencies() {
    for seed in [0, 1, u64::MAX] {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut sketch = CountMinSketch::<u64>::new(&mut arena, seed).unwrap();
        let mut model = Model::new(seed);
        let mut state = 0x8e2f_701c_93a4_6175 ^ seed;
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        for _ in 0..30 {
            let length = (random(&mut state) % 97 + 1) as usize;
            let updates: Vec<_> = (0..length)
                .map(|_| (random(&mut state) % 5000, random(&mut state) % 10_000 + 1))
                .collect();
            sketch
                .add_many(&mut arena, &updates, &mut workspace)
                .unwrap();
            for &(key, weight) in &updates {
                model.add(key, weight);
            }
            let key = random(&mut state) % 5000;
            let weight = random(&mut state) % 1_000_000 + 1;
            sketch
                .add(&mut arena, &key, weight, &mut workspace)
                .unwrap();
            model.add(key, weight);
            assert_eq!(snapshot(&sketch, &arena), model.matrix);
            for _ in 0..10 {
                let key = random(&mut state) % 6000;
                let estimate = sketch.estimate(&arena, &key, &mut workspace).unwrap();
                assert_eq!(estimate, model.estimate(key));
                assert!(estimate >= model.exact.get(&key).copied().unwrap_or(0));
            }
        }
    }
}

#[test]
fn additive_merge_matches_stream_concatenation_and_repeated_merge_adds_again() {
    let (mut arena, observed) = counted();
    let mut destination = CountMinSketch::<u64>::new(&mut arena, 7).unwrap();
    let mut source = CountMinSketch::<u64>::new(&mut arena, 7).unwrap();
    let mut model = Model::new(7);
    let mut source_model = Model::new(7);
    let mut state = 0xc926_a9bf_593c_0dd3;
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let updates: Vec<_> = (0..2048)
        .map(|_| (random(&mut state) % 30_000, random(&mut state) % 500 + 1))
        .collect();
    destination
        .add_many(&mut arena, &updates[..1024], &mut workspace)
        .unwrap();
    source
        .add_many(&mut arena, &updates[1024..], &mut workspace)
        .unwrap();
    for &(key, weight) in &updates {
        model.add(key, weight);
    }
    for &(key, weight) in &updates[1024..] {
        source_model.add(key, weight);
    }
    let source_before = snapshot(&source, &arena);
    let mut reads = Vec::new();
    let mut destination_bytes = 0;
    for (page, values) in source_model
        .matrix
        .chunks_exact(COUNTERS_PER_PAGE)
        .enumerate()
    {
        reads.push(Access::Read(
            2 * BLOCK_BYTES + (page * NODE_BYTES) as u64,
            NODE_BYTES,
        ));
        if let Some(first) = values.iter().position(|&value| value != 0) {
            let end = values.iter().rposition(|&value| value != 0).unwrap() + 1;
            let len = (end - first) * 8;
            destination_bytes += len as u32;
            reads.push(Access::Read(
                BLOCK_BYTES + (page * NODE_BYTES + first * 8) as u64,
                len,
            ));
        }
    }
    let mut scratch = vec![u64::MAX; 8193];
    observed.borrow_mut().clear();
    let stats = destination
        .merge_with_scratch(&mut arena, &source, &mut scratch, &mut workspace)
        .unwrap();
    assert_eq!(scratch[8192], u64::MAX);
    assert_eq!(stats.pages_read, 32);
    assert_eq!(stats.pages_written, 16);
    let writes = observed.borrow()[reads.len()..].to_vec();
    assert_eq!(stats.write_calls as usize, writes.len());
    assert!(stats.write_calls <= 16);
    assert_eq!(stats.bytes_read, COUNT_MIN_BYTES as u32 + destination_bytes);
    assert_eq!(stats.bytes_written, destination_bytes);
    assert_eq!(&observed.borrow()[..reads.len()], reads.as_slice());
    assert!(
        observed.borrow()[reads.len()..]
            .iter()
            .all(|access| matches!(access, Access::Write(..)))
    );
    assert_eq!(snapshot(&destination, &arena), model.matrix);
    assert_eq!(snapshot(&source, &arena), source_before);
    destination
        .merge(&mut arena, &source, &mut workspace)
        .unwrap();
    for (counter, value) in model.matrix.iter_mut().zip(source_model.matrix) {
        *counter += value;
    }
    assert_eq!(snapshot(&destination, &arena), model.matrix);
}

#[test]
fn merge_overflow_in_last_counter_leaves_both_matrices_and_allocation_unchanged() {
    let (mut arena, observed) = counted();
    let mut destination = CountMinSketch::<u64>::new(&mut arena, 7).unwrap();
    let mut source = CountMinSketch::<u64>::new(&mut arena, 7).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let (full_key, key) = last_counter_collision(7);
    destination
        .add(&mut arena, &full_key, u64::MAX, &mut workspace)
        .unwrap();
    source.add(&mut arena, &key, 1, &mut workspace).unwrap();
    let before = snapshot(&destination, &arena);
    let source_before = snapshot(&source, &arena);
    let identity = destination.identity();
    let blocks = arena.root().allocated_blocks();
    observed.borrow_mut().clear();
    assert_eq!(
        destination.merge(&mut arena, &source, &mut workspace),
        Err(Error::Overflow)
    );
    assert_eq!(observed.borrow().len(), 20);
    assert!(
        observed
            .borrow()
            .iter()
            .all(|access| matches!(access, Access::Read(_, 8 | 4096)))
    );
    assert_eq!(snapshot(&destination, &arena), before);
    assert_eq!(snapshot(&source, &arena), source_before);
    assert_eq!(destination.identity(), identity);
    assert_eq!(arena.root().allocated_blocks(), blocks);
}

#[test]
fn sparse_merge_reads_only_the_four_changed_destination_counters() {
    let (mut arena, observed) = counted();
    let mut destination = CountMinSketch::<u64>::new(&mut arena, 9).unwrap();
    let mut source = CountMinSketch::<u64>::new(&mut arena, 9).unwrap();
    let mut model = Model::new(9);
    let mut buffer = NodeBuffer::new();
    for key in 0..300 {
        destination
            .add(&mut arena, &key, key + 1, &mut buffer.workspace())
            .unwrap();
        model.add(key, key + 1);
    }
    source
        .add(&mut arena, &12345, 7, &mut buffer.workspace())
        .unwrap();
    model.add(12345, 7);
    let mut scratch = vec![u64::MAX; COUNT_MIN_COUNTERS + 1];
    observed.borrow_mut().clear();
    let stats = destination
        .merge_with_scratch(&mut arena, &source, &mut scratch, &mut buffer.workspace())
        .unwrap();
    assert_eq!(
        stats,
        CountMinMergeStats {
            counters_added: 4,
            pages_read: 20,
            pages_written: 4,
            write_calls: 4,
            bytes_read: COUNT_MIN_BYTES as u32 + 32,
            bytes_written: 32,
        }
    );
    assert_eq!(scratch[COUNT_MIN_COUNTERS], u64::MAX);
    let accesses = observed.borrow();
    assert_eq!(accesses.len(), 24);
    assert!(
        accesses[..20]
            .iter()
            .all(|access| matches!(access, Access::Read(..)))
    );
    assert!(
        accesses[20..]
            .iter()
            .all(|access| matches!(access, Access::Write(_, 8)))
    );
    drop(accesses);
    assert_eq!(snapshot(&destination, &arena), model.matrix);
}

#[test]
fn merge_joins_adjacent_partial_spans_and_preserves_the_gaps() {
    let (mut arena, observed) = counted();
    let mut destination = CountMinSketch::<u64>::new(&mut arena, 9).unwrap();
    let mut source = CountMinSketch::<u64>::new(&mut arena, 9).unwrap();
    destination.collection.ensure_nodes(&mut arena, 16).unwrap();
    source.collection.ensure_nodes(&mut arena, 16).unwrap();
    let mut expected = vec![3u64; COUNT_MIN_COUNTERS];
    destination
        .collection
        .write_at(&mut arena, 0, counter_bytes(&expected))
        .unwrap();
    for (counter, value) in [(511, 5u64), (512, 7), (1535, 11), (1536, 13), (8191, 17)] {
        source
            .collection
            .write_at(&mut arena, (counter * 8) as u64, &value.to_le_bytes())
            .unwrap();
        expected[counter] += value;
    }
    observed.borrow_mut().clear();
    let stats = destination
        .merge(&mut arena, &source, &mut NodeBuffer::new().workspace())
        .unwrap();
    assert_eq!(
        stats,
        CountMinMergeStats {
            counters_added: 5,
            pages_read: 21,
            pages_written: 5,
            write_calls: 3,
            bytes_read: COUNT_MIN_BYTES as u32 + 40,
            bytes_written: 40,
        }
    );
    assert_eq!(
        &observed.borrow()[21..],
        &[
            Access::Write(BLOCK_BYTES + 511 * 8, 16),
            Access::Write(BLOCK_BYTES + 1535 * 8, 16),
            Access::Write(BLOCK_BYTES + 8191 * 8, 8),
        ]
    );
    assert_eq!(snapshot(&destination, &arena), expected);
}

#[test]
fn empty_merge_copy_uses_one_buffer_and_no_destination_payload_reads() {
    let (mut arena, observed) = counted();
    let mut destination = CountMinSketch::<u64>::new(&mut arena, 9).unwrap();
    let mut source = CountMinSketch::<u64>::new(&mut arena, 9).unwrap();
    let empty = CountMinSketch::<u64>::new(&mut arena, 9).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert_eq!(
        destination
            .merge(&mut arena, &empty, &mut workspace)
            .unwrap(),
        CountMinMergeStats::default()
    );
    assert!(observed.borrow().is_empty());
    source
        .add(&mut arena, &7, u64::MAX, &mut workspace)
        .unwrap();
    observed.borrow_mut().clear();
    let stats = destination
        .merge(&mut arena, &source, &mut workspace)
        .unwrap();
    assert_eq!(stats.pages_read, 16);
    assert_eq!(stats.bytes_read, 65_536);
    assert_eq!(stats.counters_added, 4);
    assert_eq!(stats.pages_written, 4);
    assert_eq!(stats.bytes_written, 32);
    assert_eq!(observed.borrow().len(), 21);
    assert!(
        observed.borrow()[..16]
            .iter()
            .all(|access| matches!(access, Access::Read(_, 4096)))
    );
    assert_eq!(observed.borrow()[16], Access::Grow(3 * BLOCK_BYTES));
    assert_eq!(snapshot(&destination, &arena), snapshot(&source, &arena));
}

#[test]
fn foreign_storage_and_incompatible_merge_contracts_reject_without_access() {
    let (mut arena, observed) = counted();
    let (mut foreign, foreign_observed) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, 9).unwrap();
    let foreign_sketch = CountMinSketch::<u64>::new(&mut foreign, 9).unwrap();
    let seed_mismatch = CountMinSketch::<u64>::new(&mut arena, 10).unwrap();
    let key_mismatch = CountMinSketch::<FixedBytes<8>>::new(&mut arena, 9).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert!(sketch.add(&mut foreign, &1, 1, &mut workspace).is_err());
    assert!(sketch.estimate(&foreign, &1, &mut workspace).is_err());
    assert!(
        sketch
            .add_many(&mut foreign, &[(1, 1)], &mut workspace)
            .is_err()
    );
    assert!(sketch.add_many(&mut foreign, &[], &mut workspace).is_err());
    assert!(
        sketch
            .merge(&mut arena, &foreign_sketch, &mut workspace)
            .is_err()
    );
    assert!(
        sketch
            .merge(&mut foreign, &foreign_sketch, &mut workspace)
            .is_err()
    );
    assert!(
        sketch
            .merge(&mut arena, &seed_mismatch, &mut workspace)
            .is_err()
    );
    assert!(
        sketch
            .merge(&mut arena, &key_mismatch, &mut workspace)
            .is_err()
    );
    assert_eq!(
        sketch.merge_with_scratch(&mut arena, &seed_mismatch, &mut [0; 8], &mut workspace),
        Err(Error::Bounds)
    );
    assert!(observed.borrow().is_empty());
    assert!(foreign_observed.borrow().is_empty());
    // A populated descriptor must also reject through the provider's live
    // block/domain checks before any mutation, without an extra payload scan.
    sketch.add(&mut arena, &1, 1, &mut workspace).unwrap();
    assert!(sketch.add(&mut foreign, &1, 1, &mut workspace).is_err());
    assert!(sketch.estimate(&foreign, &1, &mut workspace).is_err());
    assert!(foreign_observed.borrow().is_empty());
}

struct FailWrites<'a> {
    inner: &'a mut dyn Storage,
    writes: usize,
}
impl Storage for FailWrites<'_> {
    fn root(&self) -> Root {
        self.inner.root()
    }
    fn same_root(&self, root: &Root) -> bool {
        self.inner.same_root(root)
    }
    fn allocate(&mut self, owner: CollectionId) -> Result<Block> {
        self.inner.allocate(owner)
    }
    fn validate(&self, owner: CollectionId) -> Result<()> {
        self.inner.validate(owner)
    }
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        self.inner.read(block, at, out)
    }
    fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
        self.writes += 1;
        if self.writes == 2 {
            return Err(Error::InvalidInput("injected admitted write failure"));
        }
        self.inner.write(block, at, bytes)
    }
    fn read_collection(
        &self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.inner.read_collection(block, at, out)
    }
    fn write_collection(
        &mut self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> Result<()> {
        self.writes += 1;
        if self.writes == 2 {
            return Err(Error::InvalidInput("injected admitted write failure"));
        }
        self.inner.write_collection(block, at, bytes)
    }
}

#[test]
fn unexpected_backend_error_after_first_write_traps_for_scalar_batch_and_merge() {
    for operation in 0..4 {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut destination = CountMinSketch::<u64>::new(&mut arena, 0).unwrap();
        let mut source = CountMinSketch::<u64>::new(&mut arena, 0).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        destination.add(&mut arena, &1, 5, &mut workspace).unwrap();
        source.add(&mut arena, &2, 5, &mut workspace).unwrap();
        let mut failing = FailWrites {
            inner: &mut arena,
            writes: 0,
        };
        let aborted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match operation {
            0 => destination.add(&mut failing, &4, 1, &mut workspace),
            1 => destination
                .add_many(&mut failing, &[(4, 1)], &mut workspace)
                .map(|_| ()),
            2 => destination
                .merge(&mut failing, &source, &mut workspace)
                .map(|_| ()),
            _ => destination
                .add_many_dense_with_scratch(
                    &mut failing,
                    &[(4, 1)],
                    &mut vec![0; 8192],
                    &mut workspace,
                )
                .map(|_| ()),
        }));
        assert!(aborted.is_err());
        assert_eq!(failing.writes, 2);
        // IC rolls back the physical execution. This native aborted image is
        // intentionally discarded; no compensating writes or journal is used.
    }
}

#[test]
fn retired_ownership_generations_reject_and_reused_block_is_zeroed() {
    let (mut arena, _) = counted();
    let mut sketch = CountMinSketch::<u64>::new(&mut arena, 0).unwrap();
    let old = sketch.identity();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    sketch
        .add(&mut arena, &3, u64::MAX, &mut workspace)
        .unwrap();
    sketch.retire(&mut arena).unwrap();
    assert!(arena.validate(old).is_err());
    let mut next = CountMinSketch::<u64>::new(&mut arena, 0).unwrap();
    assert_ne!(next.identity(), old);
    next.add(&mut arena, &3, 2, &mut workspace).unwrap();
    assert_eq!(next.estimate(&arena, &3, &mut workspace).unwrap(), 2);
    assert_eq!(snapshot(&next, &arena).iter().copied().sum::<u64>(), 8);
    assert_eq!(arena.root().allocated_blocks(), 1);
}

#[test]
fn canonical_fixed_byte_and_empty_key_domains_are_supported() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut bytes = CountMinSketch::<FixedBytes<4096>>::new(&mut arena, 0).unwrap();
    let mut unit = CountMinSketch::<()>::new(&mut arena, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let key = FixedBytes([0x6d; 4096]);
    bytes.add(&mut arena, &key, 7, &mut workspace).unwrap();
    assert_eq!(bytes.estimate(&arena, &key, &mut workspace).unwrap(), 7);
    unit.add(&mut arena, &(), 3, &mut workspace).unwrap();
    unit.add_many(&mut arena, &[((), 5), ((), 6)], &mut workspace)
        .unwrap();
    assert_eq!(unit.estimate(&arena, &(), &mut workspace).unwrap(), 14);
}
