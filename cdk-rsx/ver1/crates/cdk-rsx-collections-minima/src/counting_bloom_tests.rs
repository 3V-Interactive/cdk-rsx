use super::*;
use crate::{Arena, FixedBytes, FixedText, NodeBuffer};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
};

#[derive(Debug, Default)]
struct Counts {
    reads: Vec<(u64, usize)>,
    writes: Vec<(u64, usize)>,
    growths: usize,
    fail_read: Option<usize>,
    fail_write: Option<usize>,
    fail_growth: bool,
}

struct TestMemory {
    inner: VecMemory,
    counts: Rc<RefCell<Counts>>,
}

// SAFETY: the backing is owned exclusively. Shared instrumentation and fault
// controls cannot mutate it. Fault tests restore the complete image before reuse.
unsafe impl Memory for TestMemory {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        let mut counts = self.counts.borrow_mut();
        counts.growths += 1;
        if counts.fail_growth {
            return Err(Error::Capacity);
        }
        drop(counts);
        self.inner.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let mut counts = self.counts.borrow_mut();
        counts.reads.push((at, out.len()));
        if counts.fail_read == Some(counts.reads.len()) {
            return Err(Error::Capacity);
        }
        drop(counts);
        self.inner.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        let mut counts = self.counts.borrow_mut();
        counts.writes.push((at, bytes.len()));
        if counts.fail_write == Some(counts.writes.len()) {
            return Err(Error::Capacity);
        }
        drop(counts);
        self.inner.write(at, bytes)
    }
}

fn arena() -> (Arena<TestMemory>, Rc<RefCell<Counts>>) {
    let counts = Rc::new(RefCell::new(Counts::default()));
    let memory = TestMemory {
        inner: VecMemory::new(),
        counts: counts.clone(),
    };
    (Arena::format(memory).unwrap(), counts)
}

fn reset(counts: &RefCell<Counts>) {
    *counts.borrow_mut() = Counts::default();
}

#[test]
fn packed_patches_preserve_every_address_bit_and_full_counter_values() {
    assert_eq!(core::mem::size_of::<CounterPatch>(), 8);
    for counter in [0, 1, 255, 256, 1 << 32, (1 << 39) - 1] {
        let mut patch = CounterPatch::new(counter);
        assert_eq!(patch.counter(), counter);
        assert_eq!(patch.value(), 1);
        for value in [0, 1, 1024, u16::MAX] {
            patch.set_value(value);
            assert_eq!(patch.counter(), counter);
            assert_eq!(patch.value(), value);
        }
    }
}

#[test]
fn first_batch_needs_no_zero_image_or_unrelated_workspace_bytes() {
    let (mut arena, counts) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 17, 9).unwrap();
    let mut buffer = NodeBuffer([0xa5; NODE_BYTES]);
    let mut scratch = CountingBloomBatchScratch::new();
    reset(&counts);
    let stats = filter
        .insert_many_with_scratch(&mut arena, &[42], &mut scratch, &mut buffer.workspace())
        .unwrap();
    assert_eq!(stats.nodes_read, 0);
    assert_eq!(stats.counters_changed, 8);
    assert!(counts.borrow().reads.is_empty());
    assert_eq!(scratch.patches.capacity(), 0);
    assert!(buffer.0[8..].iter().all(|&byte| byte == 0xa5));
    assert!(
        filter
            .may_contain(&arena, &42, &mut buffer.workspace())
            .unwrap()
    );
}

#[test]
fn singleton_batches_avoid_preparation_allocation_and_preflight_the_last_bank() {
    let (mut arena, counts) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 1, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut scratch = CountingBloomBatchScratch::new();
    filter
        .insert_many_with_scratch(&mut arena, &[42], &mut scratch, &mut workspace)
        .unwrap();
    let mut answer = [false];
    let stats = filter
        .may_contain_many_with_scratch(&arena, &[42], &mut answer, &mut scratch, &mut workspace)
        .unwrap();
    assert_eq!(answer, [true]);
    assert_eq!(stats.nodes_read, 1);
    assert_eq!(scratch.patches.capacity(), 0);
    assert_eq!(scratch.probes.capacity(), 0);
    let (_, hash) = filter.prepare(&42, &mut workspace);
    let last = counter_offset(7, hash, SALTS[7]) as u64;
    for (value, inserting, expected) in [(u16::MAX, true, Error::Overflow), (0, false, underflow())]
    {
        filter
            .nodes
            .write_at(&mut arena, last, &value.to_le_bytes())
            .unwrap();
        let before = physical(&arena);
        reset(&counts);
        let actual = if inserting {
            filter.insert_many_with_scratch(&mut arena, &[42], &mut scratch, &mut workspace)
        } else {
            filter.remove_known_present_many_with_scratch(
                &mut arena,
                &[42],
                &mut scratch,
                &mut workspace,
            )
        };
        assert_eq!(actual, Err(expected));
        assert_eq!(physical(&arena), before);
        assert_eq!(counts.borrow().reads.len(), 1);
        assert!(counts.borrow().writes.is_empty());
        assert_eq!(counts.borrow().growths, 0);
        assert_eq!(scratch.patches.capacity(), 0);
    }
}

fn payload<K: FixedKey>(filter: &BlockedCountingBloom<K>, arena: &dyn Storage) -> Vec<u8> {
    let mut bytes = vec![0; filter.counter_bytes() as usize];
    if filter.block_count() != 0 {
        filter.nodes.read_at(arena, 0, &mut bytes).unwrap();
    }
    bytes
}

fn physical(arena: &Arena<TestMemory>) -> Vec<u8> {
    arena.with_memory(|memory| memory.inner.as_bytes().to_vec())
}

fn restore(arena: Arena<TestMemory>, snapshot: Vec<u8>) -> Arena<TestMemory> {
    // This is a native test-host rollback boundary, not a collection journal.
    // These fault cases allocate nothing, so retained ownership is unchanged.
    let root = arena.root();
    let mut memory = arena.into_memory().unwrap();
    memory.inner = VecMemory::from_bytes(snapshot);
    reset(&memory.counts);
    Arena::open(memory, root).unwrap()
}

fn assert_unique_node_reads(counts: &RefCell<Counts>, expected: usize) {
    let counts = counts.borrow();
    assert_eq!(counts.reads.len(), expected, "{counts:?}");
    let mut nodes = BTreeSet::new();
    for &(at, len) in &counts.reads {
        assert!(len > 0 && len <= NODE_BYTES && len.is_multiple_of(2));
        assert_eq!(
            at / NODE_BYTES as u64,
            (at + len as u64 - 1) / NODE_BYTES as u64
        );
        assert!(nodes.insert(at / NODE_BYTES as u64), "{counts:?}");
    }
}

fn keys_for_blocks(
    filter: &BlockedCountingBloom<u64>,
    wanted: &[u32],
    workspace: &mut Workspace<'_>,
) -> Vec<u64> {
    let mut found = BTreeMap::new();
    for key in 0..100_000 {
        let block = filter.prepare(&key, workspace).0;
        if wanted.contains(&block) {
            found.entry(block).or_insert(key);
        }
        if found.len() == wanted.len() {
            return wanted.iter().map(|block| found[block]).collect();
        }
    }
    panic!("missing fixture blocks");
}

fn reference(exact: &BTreeSet<u64>, blocks: u32, seed: u64) -> Vec<u8> {
    // An ordinary exact counter model, separate from the mutation/patch code.
    // Hash identity is independently pinned by the official-C fixtures below
    // and hash.rs's upstream XXH64 boundary vectors.
    let salts: [u32; 8] = [
        0x47b6137b, 0x44974d91, 0x8824ad5b, 0xa2b7289d, 0x705495c7, 0x2df1424b, 0x9efc4947,
        0x5c6bfb31,
    ];
    let mut counters = vec![0u16; blocks as usize * 256];
    for key in exact {
        let hash = crate::hash::xxh64(&key.to_le_bytes(), seed);
        let block = (((hash >> 32) * u64::from(blocks)) >> 32) as usize;
        for (bank, salt) in salts.into_iter().enumerate() {
            let index = block * 256 + bank * 32 + ((hash as u32).wrapping_mul(salt) >> 27) as usize;
            counters[index] += 1;
        }
    }
    counters.into_iter().flat_map(u16::to_le_bytes).collect()
}

#[test]
fn empty_geometry_bounds_and_contracts_do_not_touch_payload() {
    fn admitted<T: NyxusData>() {}
    admitted::<BlockedCountingBloom<u64>>();
    assert_ne!(
        BlockedCountingBloom::<u64>::CONTRACT,
        BlockedCountingBloom::<FixedBytes<8>>::CONTRACT
    );
    let (mut arena, counts) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    reset(&counts);
    for blocks in [0, 1 << 31, u32::MAX] {
        assert!(matches!(
            BlockedCountingBloom::<u64>::new(&mut arena, blocks, 0),
            Err(Error::InvalidInput("counting Bloom block count"))
        ));
    }
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 129, 73).unwrap();
    assert_eq!(filter.seed(), 73);
    assert_eq!(filter.filter_block_count(), 129);
    assert_eq!(filter.counter_bytes(), 129 * 512);
    assert_eq!(filter.block_count(), 0);
    assert!(!filter.may_contain(&arena, &0, &mut workspace).unwrap());
    let mut out = [true; 2];
    let stats = filter
        .may_contain_many(&arena, &[0, 0], &mut out, &mut workspace)
        .unwrap();
    assert_eq!(out, [false; 2]);
    assert_eq!(
        stats,
        CountingBloomBatchStats {
            keys: 2,
            ..Default::default()
        }
    );
    assert_eq!(
        filter.remove_known_present(&mut arena, &0, &mut workspace),
        Err(underflow())
    );
    assert_eq!(
        filter.remove_known_present_many(&mut arena, &[0], &mut workspace),
        Err(underflow())
    );
    assert_eq!(
        filter.insert_many(&mut arena, &[], &mut workspace).unwrap(),
        Default::default()
    );
    assert_eq!(filter.block_count(), 0);
    assert!(counts.borrow().reads.is_empty());
    assert!(counts.borrow().writes.is_empty());
    assert_eq!(counts.borrow().growths, 0);
    let largest = BlockedCountingBloom::<u64>::new(&mut arena, (1 << 31) - 1, 0).unwrap();
    for key in [0, 1, u64::MAX] {
        assert!(largest.prepare(&key, &mut workspace).0 < (1 << 31) - 1);
    }
}

#[test]
fn official_xxh64_and_parquet_bank_fixtures_have_exact_le_counter_bytes() {
    // Official XXH64 C-reference vectors already used by the additive filter.
    // Bank positions are the set-bit indices of its independent Parquet masks.
    let fixtures = [
        (0u64, 0x34c96acdcadb1bbb, 26, [9, 26, 13, 25, 4, 28, 14, 14]),
        (1, 0x9f29cb17a2a49995, 80, [27, 25, 25, 17, 26, 27, 6, 8]),
        (2, 0xeac73e4044e82db0, 118, [20, 18, 10, 18, 22, 31, 29, 5]),
        (7, 0x0876cd406afde455, 4, [4, 7, 27, 9, 1, 22, 9, 12]),
        (42, 0xb556806fb6d14353, 91, [8, 7, 30, 14, 10, 15, 27, 4]),
        (
            u64::MAX,
            0x85d136adb773c6c9,
            67,
            [25, 11, 5, 28, 4, 2, 20, 30],
        ),
    ];
    let (mut arena, _) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 129, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for (key, hash, block, _) in fixtures {
        assert_eq!(crate::hash::xxh64(&key.to_le_bytes(), 0), hash);
        assert_eq!(filter.prepare(&key, &mut workspace), (block, hash as u32));
        filter.insert(&mut arena, &key, &mut workspace).unwrap();
    }
    assert_eq!(filter.block_count(), 2);
    for (key, _, block, banks) in fixtures {
        let mut bytes = [0; FILTER_BYTES];
        filter
            .nodes
            .read_at(&arena, u64::from(block) * 512, &mut bytes)
            .unwrap();
        let mut expected = [0; FILTER_BYTES];
        for (bank, index) in banks.into_iter().enumerate() {
            expected[(bank * 32 + index) * 2] = 1;
        }
        assert_eq!(bytes, expected, "key={key}");
        assert!(filter.may_contain(&arena, &key, &mut workspace).unwrap());
    }
}

#[test]
fn scalar_overflow_and_underflow_in_last_bank_change_nothing() {
    let (mut arena, counts) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 1, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    filter.insert(&mut arena, &42, &mut workspace).unwrap();
    let (_, hash) = filter.prepare(&42, &mut workspace);
    let last = counter_offset(7, hash, SALTS[7]) as u64;
    for (value, inserting, expected) in [(u16::MAX, true, Error::Overflow), (0, false, underflow())]
    {
        filter
            .nodes
            .write_at(&mut arena, last, &value.to_le_bytes())
            .unwrap();
        let before = physical(&arena);
        reset(&counts);
        let actual = if inserting {
            filter.insert(&mut arena, &42, &mut workspace)
        } else {
            filter.remove_known_present(&mut arena, &42, &mut workspace)
        };
        assert_eq!(actual, Err(expected));
        assert_eq!(physical(&arena), before);
        assert_eq!(counts.borrow().reads.len(), 1);
        assert_eq!(counts.borrow().reads[0].1, FILTER_BYTES);
        assert!(counts.borrow().writes.is_empty());
        assert_eq!(counts.borrow().growths, 0);
    }
}

#[test]
fn duplicate_exact_set_transitions_and_false_positives_cannot_authorize_removal() {
    let (mut arena, counts) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 1, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut exact = BTreeSet::new();
    for key in (0..200).chain(0..200) {
        if exact.insert(key) {
            filter
                .insert(&mut arena, &key, &mut workspace)
                .expect("set/filter insert");
        }
    }
    assert_eq!(payload(&filter, &arena), reference(&exact, 1, 0));
    let false_positive = (200..10_000)
        .find(|key| filter.may_contain(&arena, key, &mut workspace).unwrap())
        .expect("deterministic dense filter has a false positive");
    assert!(!exact.contains(&false_positive));
    let before = physical(&arena);
    reset(&counts);
    // An exact duplicate insertion and a Bloom-positive absent removal both
    // skip the filter. Its positive result is never used as membership proof.
    if exact.insert(42) {
        filter.insert(&mut arena, &42, &mut workspace).unwrap();
    }
    if exact.remove(&false_positive) {
        filter
            .remove_known_present(&mut arena, &false_positive, &mut workspace)
            .unwrap();
    }
    assert_eq!(physical(&arena), before);
    assert!(counts.borrow().reads.is_empty());
    assert!(counts.borrow().writes.is_empty());
    for key in [42, 42] {
        if exact.remove(&key) {
            filter
                .remove_known_present(&mut arena, &key, &mut workspace)
                .expect("set/filter remove");
        }
    }
    assert_eq!(payload(&filter, &arena), reference(&exact, 1, 0));
    for key in &exact {
        assert!(filter.may_contain(&arena, key, &mut workspace).unwrap());
    }
    assert_eq!(
        reference(&exact, 1, 0)
            .iter()
            .map(|byte| usize::from(*byte))
            .sum::<usize>(),
        exact.len() * 8
    );
}

#[test]
fn batches_preflight_last_page_and_shared_counter_multiplicity_before_writing() {
    let (mut arena, counts) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 17, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let keys = keys_for_blocks(&filter, &[0, 16], &mut workspace);
    filter
        .insert_many(&mut arena, &keys, &mut workspace)
        .unwrap();
    let (_, hash) = filter.prepare(&keys[1], &mut workspace);
    let last = 16 * 512 + counter_offset(7, hash, SALTS[7]) as u64;
    for (value, inserting, expected) in [(u16::MAX, true, Error::Overflow), (0, false, underflow())]
    {
        filter
            .nodes
            .write_at(&mut arena, last, &value.to_le_bytes())
            .unwrap();
        let before = physical(&arena);
        reset(&counts);
        let actual = if inserting {
            filter.insert_many(&mut arena, &keys, &mut workspace)
        } else {
            filter.remove_known_present_many(&mut arena, &keys, &mut workspace)
        };
        assert_eq!(actual, Err(expected));
        assert_eq!(physical(&arena), before);
        assert_unique_node_reads(&counts, 2);
        assert!(counts.borrow().writes.is_empty());
        assert_eq!(counts.borrow().growths, 0);
    }
    let mut one = BlockedCountingBloom::<u64>::new(&mut arena, 1, 0).unwrap();
    one.insert(&mut arena, &7, &mut workspace).unwrap();
    let before = physical(&arena);
    reset(&counts);
    // Deliberately invalid duplicate deletion exercises aggregate underflow;
    // checking the old count independently for each operation would miss it.
    assert_eq!(
        one.remove_known_present_many(&mut arena, &[7, 7], &mut workspace),
        Err(underflow())
    );
    assert_eq!(physical(&arena), before);
    assert!(counts.borrow().writes.is_empty());
    let (_, hash) = one.prepare(&7, &mut workspace);
    let last = counter_offset(7, hash, SALTS[7]) as u64;
    one.nodes
        .write_at(&mut arena, last, &(u16::MAX - 1).to_le_bytes())
        .unwrap();
    let before = physical(&arena);
    reset(&counts);
    assert_eq!(
        one.insert_many(&mut arena, &[7, 7], &mut workspace),
        Err(Error::Overflow)
    );
    assert_eq!(physical(&arena), before);
    assert!(counts.borrow().writes.is_empty());
}

#[test]
fn scalar_and_grouped_access_spans_are_bounded_and_each_node_is_fetched_once() {
    let (mut arena, counts) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 129, 19).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let keys = keys_for_blocks(&filter, &[1, 7, 8, 15, 128], &mut workspace);
    let mut scratch = CountingBloomBatchScratch::new();
    filter
        .insert_many_with_scratch(&mut arena, &keys, &mut scratch, &mut workspace)
        .unwrap();
    reset(&counts);
    assert!(
        filter
            .may_contain(&arena, &keys[0], &mut workspace)
            .unwrap()
    );
    assert_eq!(counts.borrow().reads.len(), 1);
    assert_eq!(counts.borrow().reads[0].0 % NODE_BYTES as u64, 512);
    assert_eq!(counts.borrow().reads[0].1, 512);
    reset(&counts);
    filter
        .remove_known_present(&mut arena, &keys[0], &mut workspace)
        .unwrap();
    assert_eq!(counts.borrow().reads.len(), 1);
    assert_eq!(counts.borrow().reads[0].1, 512);
    assert_eq!(counts.borrow().writes.len(), 1);
    assert_eq!(counts.borrow().writes[0].1, 512);
    filter.insert(&mut arena, &keys[0], &mut workspace).unwrap();
    for poison in [0, 0xff] {
        workspace.bytes_mut().fill(poison);
        reset(&counts);
        let stats = filter
            .remove_known_present_many_with_scratch(&mut arena, &keys, &mut scratch, &mut workspace)
            .unwrap();
        assert_eq!(stats.keys, 5);
        assert_eq!(stats.counters_changed, 40);
        assert_eq!(stats.nodes_read, 3);
        assert_eq!(stats.spans_written as usize, counts.borrow().writes.len());
        assert_unique_node_reads(&counts, 3);
        assert_eq!(scratch.patches.capacity(), 0);
        assert_eq!(scratch.images.capacity(), keys.len());
        filter
            .insert_many_with_scratch(&mut arena, &keys, &mut scratch, &mut workspace)
            .unwrap();
        let order = [keys[4], keys[0], keys[3], keys[1], keys[2], keys[4]];
        let mut out = [false; 6];
        reset(&counts);
        let stats = filter
            .may_contain_many_with_scratch(&arena, &order, &mut out, &mut scratch, &mut workspace)
            .unwrap();
        assert_eq!(out, [true; 6]);
        assert_eq!(stats.nodes_read, 3);
        assert_unique_node_reads(&counts, 3);
        let actual: Vec<_> = counts
            .borrow()
            .reads
            .iter()
            .map(|(at, len)| (at % 4096, *len))
            .collect();
        assert_eq!(actual, [(512, 3584), (0, 4096), (0, 512)]);
    }
}

#[test]
fn proposed_images_bound_scratch_and_commit_once_per_scattered_block() {
    for count in [2, 32, IMAGE_BATCH_KEYS, IMAGE_BATCH_KEYS + 1] {
        let (mut arena, counts) = arena();
        let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 513, 19).unwrap();
        let mut buffer = NodeBuffer([0xa5; NODE_BYTES]);
        let mut workspace = buffer.workspace();
        let wanted: Vec<_> = (0..count as u32).map(|at| at * BLOCKS_PER_NODE).collect();
        let keys = keys_for_blocks(&filter, &wanted, &mut workspace);
        let background = 1_000_000;
        filter
            .insert(&mut arena, &background, &mut workspace)
            .unwrap();
        let mut exact: BTreeSet<_> = keys.iter().copied().collect();
        exact.insert(background);
        let mut scratch = CountingBloomBatchScratch::new();
        reset(&counts);
        let stats = filter
            .insert_many_with_scratch(&mut arena, &keys, &mut scratch, &mut workspace)
            .unwrap();
        assert_eq!(stats.counters_changed, (count * SALTS.len()) as u32);
        assert_eq!(stats.nodes_read, count as u32);
        assert_eq!(stats.spans_written as usize, counts.borrow().writes.len());
        assert_unique_node_reads(&counts, count);
        if count <= IMAGE_BATCH_KEYS {
            assert_eq!(scratch.images.len(), count);
            assert!(scratch.images.capacity() * FILTER_BYTES <= 32 * 1024);
            assert_eq!(scratch.patches.capacity(), 0);
            assert_eq!(stats.spans_written, count as u32);
            assert!(
                counts
                    .borrow()
                    .writes
                    .iter()
                    .all(|&(_, len)| len == FILTER_BYTES)
            );
        } else {
            assert_eq!(scratch.images.capacity(), 0);
            assert!(stats.spans_written > count as u32);
        }
        assert_eq!(payload(&filter, &arena), reference(&exact, 513, 19));
        filter
            .remove_known_present_many_with_scratch(&mut arena, &keys, &mut scratch, &mut workspace)
            .unwrap();
        assert_eq!(
            payload(&filter, &arena),
            reference(&[background].into_iter().collect(), 513, 19)
        );
    }
}

#[test]
fn proposed_image_writes_count_each_physical_block_at_a_coalescing_boundary() {
    let (mut arena, counts) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 129, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let keys = keys_for_blocks(&filter, &[127, 128], &mut workspace);
    filter
        .insert(&mut arena, &1_000_000, &mut workspace)
        .unwrap();
    let initial = payload(&filter, &arena);
    let mut scratch = CountingBloomBatchScratch::new();
    for inserting in [true, false] {
        reset(&counts);
        let stats = if inserting {
            filter.insert_many_with_scratch(&mut arena, &keys, &mut scratch, &mut workspace)
        } else {
            filter.remove_known_present_many_with_scratch(
                &mut arena,
                &keys,
                &mut scratch,
                &mut workspace,
            )
        }
        .unwrap();
        assert_eq!(stats.counters_changed, 16);
        assert_eq!(stats.nodes_read, 2);
        assert_eq!(stats.spans_written, 2);
        assert_eq!(stats.spans_written as usize, counts.borrow().writes.len());
        assert!(
            counts
                .borrow()
                .writes
                .iter()
                .all(|&(_, len)| len == FILTER_BYTES)
        );
    }
    assert_eq!(payload(&filter, &arena), initial);
}

#[test]
fn seeded_random_exact_set_transitions_match_full_counter_model_and_scalar_queries() {
    let (mut arena, _) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 17, 0x123456789abcdef0).unwrap();
    let mut exact = BTreeSet::new();
    let mut scratch = CountingBloomBatchScratch::new();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut random = 0x3141592653589793u64;
    for round in 0..96 {
        let mut accepted = Vec::new();
        for _ in 0..79 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let key = random % 512;
            if round % 3 != 2 {
                if exact.insert(key) {
                    accepted.push(key);
                }
            } else if exact.remove(&key) {
                accepted.push(key);
            }
        }
        if round % 3 != 2 {
            filter
                .insert_many_with_scratch(&mut arena, &accepted, &mut scratch, &mut workspace)
                .unwrap();
        } else {
            filter
                .remove_known_present_many_with_scratch(
                    &mut arena,
                    &accepted,
                    &mut scratch,
                    &mut workspace,
                )
                .unwrap();
        }
        assert_eq!(
            payload(&filter, &arena),
            reference(&exact, 17, filter.seed()),
            "round={round}"
        );
        let keys: Vec<_> = (0..640).rev().collect();
        let mut out = vec![false; keys.len()];
        filter
            .may_contain_many_with_scratch(&arena, &keys, &mut out, &mut scratch, &mut workspace)
            .unwrap();
        for (key, found) in keys.iter().zip(out) {
            assert_eq!(
                found,
                filter.may_contain(&arena, key, &mut workspace).unwrap()
            );
            if exact.contains(key) {
                assert!(found, "false negative key={key} round={round}");
            }
        }
    }
    let remaining: Vec<_> = exact.iter().copied().collect();
    filter
        .remove_known_present_many(&mut arena, &remaining, &mut workspace)
        .unwrap();
    assert!(payload(&filter, &arena).iter().all(|byte| *byte == 0));
    assert_eq!(
        filter.block_count(),
        1,
        "deletion preserves reusable allocation"
    );
}

#[test]
fn dense_distinct_keys_cross_u16_low_byte_and_delete_back_to_zero() {
    let (mut arena, _) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 1, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let keys: Vec<_> = (0..10_000).collect();
    for chunk in keys.chunks(COUNTING_BLOOM_MAX_BATCH_KEYS) {
        filter
            .insert_many(&mut arena, chunk, &mut workspace)
            .unwrap();
    }
    let bytes = payload(&filter, &arena);
    assert_eq!(bytes, reference(&keys.iter().copied().collect(), 1, 0));
    assert!(
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .any(|value| u16::from_le_bytes(*value) > 255)
    );
    for chunk in keys.chunks(COUNTING_BLOOM_MAX_BATCH_KEYS) {
        filter
            .remove_known_present_many(&mut arena, chunk, &mut workspace)
            .unwrap();
    }
    assert!(payload(&filter, &arena).iter().all(|byte| *byte == 0));
}

#[test]
fn batch_bounds_and_foreign_storage_reject_before_reads_writes_or_output_changes() {
    let (mut arena, counts) = arena();
    let (mut foreign, foreign_counts) = self::arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 1, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    reset(&counts);
    reset(&foreign_counts);
    let oversized = vec![0; COUNTING_BLOOM_MAX_BATCH_KEYS + 1];
    assert!(
        filter
            .insert_many(&mut arena, &oversized, &mut workspace)
            .is_err()
    );
    assert!(
        filter
            .remove_known_present_many(&mut arena, &oversized, &mut workspace)
            .is_err()
    );
    let mut out = vec![true; oversized.len()];
    assert!(
        filter
            .may_contain_many(&arena, &oversized, &mut out, &mut workspace)
            .is_err()
    );
    assert!(out.iter().all(|value| *value));
    assert!(
        filter
            .may_contain_many(&arena, &[1], &mut out[..2], &mut workspace)
            .is_err()
    );
    assert!(filter.insert(&mut foreign, &0, &mut workspace).is_err());
    assert!(
        filter
            .remove_known_present(&mut foreign, &0, &mut workspace)
            .is_err()
    );
    assert!(filter.may_contain(&foreign, &0, &mut workspace).is_err());
    assert!(
        filter
            .insert_many(&mut foreign, &[], &mut workspace)
            .is_err()
    );
    assert!(
        filter
            .remove_known_present_many(&mut foreign, &[], &mut workspace)
            .is_err()
    );
    assert!(
        filter
            .may_contain_many(&foreign, &[], &mut [], &mut workspace)
            .is_err()
    );
    assert!(counts.borrow().reads.is_empty());
    assert!(counts.borrow().writes.is_empty());
    assert_eq!(counts.borrow().growths, 0);
    assert!(foreign_counts.borrow().reads.is_empty());
    assert!(foreign_counts.borrow().writes.is_empty());
}

#[test]
fn full_bound_batches_and_maximum_zero_width_and_utf8_fixed_keys_work() {
    let (mut arena, _) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 129, 0).unwrap();
    let keys: Vec<_> = (0..COUNTING_BLOOM_MAX_BATCH_KEYS as u64).collect();
    filter
        .insert_many(&mut arena, &keys, &mut workspace)
        .unwrap();
    let exact = keys.iter().copied().collect();
    assert_eq!(payload(&filter, &arena), reference(&exact, 129, 0));
    let mut out = vec![false; keys.len()];
    filter
        .may_contain_many(&arena, &keys, &mut out, &mut workspace)
        .unwrap();
    assert!(out.iter().all(|value| *value));
    filter
        .remove_known_present_many(&mut arena, &keys, &mut workspace)
        .unwrap();
    assert!(payload(&filter, &arena).iter().all(|byte| *byte == 0));
    let mut unit = BlockedCountingBloom::<()>::new(&mut arena, 1, 0).unwrap();
    unit.insert(&mut arena, &(), &mut workspace).unwrap();
    assert!(unit.may_contain(&arena, &(), &mut workspace).unwrap());
    unit.remove_known_present(&mut arena, &(), &mut workspace)
        .unwrap();
    let mut text = BlockedCountingBloom::<FixedText<4>>::new(&mut arena, 1, 0).unwrap();
    let texts = [
        FixedText::new("éé").unwrap(),
        FixedText::new("abcd").unwrap(),
    ];
    text.insert_many(&mut arena, &texts, &mut workspace)
        .unwrap();
    text.remove_known_present_many(&mut arena, &texts, &mut workspace)
        .unwrap();
    let mut max = BlockedCountingBloom::<FixedBytes<NODE_BYTES>>::new(&mut arena, 1, 0).unwrap();
    let key = FixedBytes(core::array::from_fn(|at| at as u8));
    max.insert(&mut arena, &key, &mut workspace).unwrap();
    assert!(max.may_contain(&arena, &key, &mut workspace).unwrap());
    max.remove_known_present(&mut arena, &key, &mut workspace)
        .unwrap();
}

#[test]
fn retained_seed_and_payload_reopen_and_drop_reuses_only_its_exclusive_blocks() {
    let (mut arena, counts) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 129, 0xfedcba9876543210).unwrap();
    let mut survivor = BlockedCountingBloom::<u64>::new(&mut arena, 1, 7).unwrap();
    filter
        .insert_many(&mut arena, &[1, 2, 3], &mut workspace)
        .unwrap();
    survivor.insert(&mut arena, &42, &mut workspace).unwrap();
    let expected = payload(&filter, &arena);
    let survivor_bytes = payload(&survivor, &arena);
    let root = arena.root();
    let memory = arena.into_memory().unwrap();
    let mut arena = Arena::open(memory, root).unwrap();
    assert_eq!(filter.seed(), 0xfedcba9876543210);
    assert_eq!(filter.filter_block_count(), 129);
    assert_eq!(payload(&filter, &arena), expected);
    reset(&counts);
    filter.retire(&mut arena).unwrap();
    assert!(counts.borrow().reads.is_empty());
    assert!(counts.borrow().writes.is_empty());
    assert_eq!(arena.root().allocated_blocks(), 1);
    let mut fresh = BlockedCountingBloom::<u64>::new(&mut arena, 129, 9).unwrap();
    fresh.insert(&mut arena, &999, &mut workspace).unwrap();
    assert_eq!(payload(&survivor, &arena), survivor_bytes);
    assert_eq!(
        payload(&fresh, &arena),
        reference(&[999].into_iter().collect(), 129, 9)
    );
}

#[test]
fn mutation_storage_read_and_write_faults_trap_and_native_host_restores_whole_update() {
    let (mut arena, counts) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 17, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let keys = keys_for_blocks(&filter, &[0, 16], &mut workspace);
    filter
        .insert_many(&mut arena, &keys, &mut workspace)
        .unwrap();
    let mut exact: BTreeSet<_> = keys.iter().copied().collect();
    for mode in 0..3 {
        let snapshot = physical(&arena);
        let exact_snapshot = exact.clone();
        reset(&counts);
        match mode {
            0 => counts.borrow_mut().fail_read = Some(2),
            1 => counts.borrow_mut().fail_write = Some(2),
            2 => counts.borrow_mut().fail_write = Some(1),
            _ => unreachable!(),
        }
        let failed = catch_unwind(AssertUnwindSafe(|| {
            for key in &keys {
                assert!(exact.remove(key));
            }
            if mode == 2 {
                filter
                    .remove_known_present(&mut arena, &keys[0], &mut workspace)
                    .unwrap();
            } else {
                filter
                    .remove_known_present_many(&mut arena, &keys, &mut workspace)
                    .unwrap();
            }
        }));
        assert!(failed.is_err(), "backend fault must trap, not return Err");
        if mode == 1 {
            assert_ne!(physical(&arena), snapshot, "fault follows an earlier write");
        }
        arena = restore(arena, snapshot);
        exact = exact_snapshot;
        assert_eq!(payload(&filter, &arena), reference(&exact, 17, 0));
        for key in &exact {
            assert!(filter.may_contain(&arena, key, &mut workspace).unwrap());
        }
    }
    let mut empty = BlockedCountingBloom::<u64>::new(&mut arena, 1, 0).unwrap();
    reset(&counts);
    counts.borrow_mut().fail_growth = true;
    assert!(
        catch_unwind(AssertUnwindSafe(|| {
            empty.insert(&mut arena, &7, &mut workspace)
        }))
        .is_err()
    );
    // This failed new execution is discarded; no reuse without host rollback.
}

#[test]
fn dense_batches_match_exact_counter_model_and_report_physical_traffic() {
    for blocks in [1, 8, 17, 128] {
        let (mut arena, counts) = arena();
        let mut x = BlockedCountingBloom::<u64>::new(&mut arena, blocks, 19).unwrap();
        let mut w = NodeBuffer::new();
        let keys: Vec<_> = (0..1024).collect();
        let mut scratch = CountingBloomBatchScratch::new();
        reset(&counts);
        let inserted = x
            .insert_many_with_scratch(&mut arena, &keys, &mut scratch, &mut w.workspace())
            .unwrap();
        assert_eq!(inserted.nodes_read, 0);
        assert_eq!(
            inserted.spans_written as usize,
            counts.borrow().writes.len()
        );
        assert_eq!(inserted.spans_written, 1);
        assert!(counts.borrow().reads.is_empty());
        assert_eq!(scratch.patches.capacity(), 0);
        assert_eq!(scratch.dense.len(), blocks as usize * 256);
        assert!(scratch.dense.capacity() * 2 <= 64 * 1024);
        let bytes = payload(&x, &arena);
        assert_eq!(
            bytes,
            reference(&keys.iter().copied().collect(), blocks, 19)
        );
        assert_eq!(
            inserted.counters_changed as usize,
            bytes.chunks_exact(2).filter(|pair| *pair != [0, 0]).count()
        );
        reset(&counts);
        let removed = x
            .remove_known_present_many_with_scratch(
                &mut arena,
                &keys,
                &mut scratch,
                &mut w.workspace(),
            )
            .unwrap();
        assert_eq!(removed.counters_changed, inserted.counters_changed);
        assert_eq!(
            removed.nodes_read,
            (blocks as usize * FILTER_BYTES).div_ceil(NODE_BYTES) as u32
        );
        assert_eq!(removed.nodes_read as usize, counts.borrow().reads.len());
        assert_eq!(removed.spans_written as usize, counts.borrow().writes.len());
        assert_eq!(removed.spans_written, 1);
        assert!(payload(&x, &arena).iter().all(|value| *value == 0));
    }
}

#[test]
fn dense_reused_scratch_reads_selected_pages_and_drops_stale_proposals() {
    let (mut arena, counts) = arena();
    let mut filter = BlockedCountingBloom::<u64>::new(&mut arena, 17, 19).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let initial: Vec<_> = (0..1024).collect();
    let mut scratch = CountingBloomBatchScratch::new();
    filter
        .insert_many_with_scratch(&mut arena, &initial, &mut scratch, &mut workspace)
        .unwrap();
    let original = payload(&filter, &arena);
    // Distinct exact-set additions select two separated source pages, with a
    // partial final page. Stale proposed values cannot stand in for a read.
    let additions: Vec<_> = (1024..)
        .filter(|key| matches!(filter.prepare(key, &mut workspace).0, 0 | 16))
        .take(DENSE_BATCH_KEYS)
        .collect();
    scratch.dense.fill(u16::MAX);
    reset(&counts);
    let inserted = filter
        .insert_many_with_scratch(&mut arena, &additions, &mut scratch, &mut workspace)
        .unwrap();
    assert_unique_node_reads(&counts, 2);
    assert_eq!(inserted.nodes_read, 2);
    assert_eq!(inserted.spans_written, 2);
    assert_eq!(counts.borrow().writes.len(), 2);
    let expected: BTreeSet<_> = initial.iter().chain(&additions).copied().collect();
    let after = payload(&filter, &arena);
    assert_eq!(after, reference(&expected, 17, 19));
    assert_eq!(
        inserted.counters_changed as usize,
        original
            .chunks_exact(2)
            .zip(after.chunks_exact(2))
            .filter(|(before, after)| before != after)
            .count()
    );
    reset(&counts);
    filter
        .remove_known_present_many_with_scratch(
            &mut arena,
            &additions,
            &mut scratch,
            &mut workspace,
        )
        .unwrap();
    assert_unique_node_reads(&counts, 2);
    assert_eq!(payload(&filter, &arena), original);

    // Reuse the same initialized backing for a smaller, unallocated owner.
    // It must start from zero rather than the preceding owner's proposals.
    let mut fresh = BlockedCountingBloom::<u64>::new(&mut arena, 8, 20).unwrap();
    reset(&counts);
    fresh
        .insert_many_with_scratch(&mut arena, &initial, &mut scratch, &mut workspace)
        .unwrap();
    assert!(counts.borrow().reads.is_empty());
    assert_eq!(
        payload(&fresh, &arena),
        reference(&initial.into_iter().collect(), 8, 20)
    );
}

#[test]
fn dense_preflight_preserves_late_atomicity_and_earlier_arithmetic_priority() {
    for critical in [0, 1] {
        for inserting in [true, false] {
            let (mut arena, counts) = arena();
            let mut x = BlockedCountingBloom::<u64>::new(&mut arena, 17, 0).unwrap();
            let mut buffer = NodeBuffer::new();
            let mut w = buffer.workspace();
            let two = keys_for_blocks(&x, &[0, 16], &mut w);
            // Repeated contributions deliberately stress aggregate arithmetic;
            // callers still require distinct exact-set insertion transitions.
            let keys: Vec<_> = two.iter().copied().cycle().take(DENSE_BATCH_KEYS).collect();
            x.insert_many(&mut arena, &keys, &mut w).unwrap();
            let (block, hash) = x.prepare(&two[critical], &mut w);
            let at = u64::from(block) * 512 + counter_offset(7, hash, SALTS[7]) as u64;
            let value = if inserting { u16::MAX } else { 0 };
            x.nodes
                .write_at(&mut arena, at, &value.to_le_bytes())
                .unwrap();
            let before = physical(&arena);
            reset(&counts);
            if critical == 0 {
                counts.borrow_mut().fail_read = Some(2);
            }
            let result = if inserting {
                x.insert_many(&mut arena, &keys, &mut w)
            } else {
                x.remove_known_present_many(&mut arena, &keys, &mut w)
            };
            assert_eq!(
                result,
                Err(if inserting {
                    Error::Overflow
                } else {
                    underflow()
                })
            );
            assert_eq!(counts.borrow().reads.len(), critical + 1);
            assert!(counts.borrow().writes.is_empty());
            assert_eq!(counts.borrow().growths, 0);
            assert_eq!(physical(&arena), before);
        }
    }
}

#[test]
fn dense_backend_late_write_and_allocation_failures_trap() {
    let (mut arena, counts) = arena();
    let mut x = BlockedCountingBloom::<u64>::new(&mut arena, 17, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let two = keys_for_blocks(&x, &[0, 16], &mut w);
    let keys: Vec<_> = two.iter().copied().cycle().take(DENSE_BATCH_KEYS).collect();
    x.insert_many(&mut arena, &keys, &mut w).unwrap();
    reset(&counts);
    counts.borrow_mut().fail_write = Some(2);
    assert!(
        catch_unwind(AssertUnwindSafe(
            || x.remove_known_present_many(&mut arena, &keys, &mut w)
        ))
        .is_err()
    );
    assert_eq!(counts.borrow().writes.len(), 2);
    // Dispose this aborted image; native catch_unwind is not rollback.
    let (mut fresh, fresh_counts) = self::arena();
    let mut empty = BlockedCountingBloom::<u64>::new(&mut fresh, 128, 0).unwrap();
    reset(&fresh_counts);
    fresh_counts.borrow_mut().fail_growth = true;
    assert!(
        catch_unwind(AssertUnwindSafe(
            || empty.insert_many(&mut fresh, &keys, &mut w)
        ))
        .is_err()
    );
}
