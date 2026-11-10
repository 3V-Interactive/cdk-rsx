use super::*;
use crate::{Arena, FixedBytes, FixedText};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

#[derive(Debug, Default)]
struct Counts {
    reads: Vec<(u64, usize)>,
    writes: Vec<(u64, usize)>,
    growths: usize,
}
struct CountingMemory {
    inner: VecMemory,
    counts: Rc<RefCell<Counts>>,
}
// SAFETY: VecMemory is exclusively owned; shared counters cannot mutate bytes.
unsafe impl Memory for CountingMemory {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.counts.borrow_mut().growths += 1;
        self.inner.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.counts.borrow_mut().reads.push((at, out.len()));
        self.inner.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.counts.borrow_mut().writes.push((at, bytes.len()));
        self.inner.write(at, bytes)
    }
}
fn new_arena() -> (Arena<CountingMemory>, Rc<RefCell<Counts>>) {
    let counts = Rc::new(RefCell::new(Counts::default()));
    let memory = CountingMemory {
        inner: VecMemory::new(),
        counts: Rc::clone(&counts),
    };
    (Arena::format(memory).unwrap(), counts)
}
fn reset(counts: &RefCell<Counts>) {
    *counts.borrow_mut() = Counts::default();
}
fn assert_reads(counts: &RefCell<Counts>, expected: usize, width: usize) {
    let counts = counts.borrow();
    assert_eq!(counts.reads.len(), expected, "{counts:?}");
    assert!(
        counts
            .reads
            .iter()
            .all(|(at, len)| *len == width && at.is_multiple_of(width as u64)),
        "{counts:?}"
    );
}

fn assert_spans(counts: &RefCell<Counts>, expected: &[(usize, usize)]) {
    let counts = counts.borrow();
    assert_eq!(counts.reads.len(), expected.len(), "{counts:?}");
    let mut pages = BTreeSet::new();
    for ((at, len), (offset, span)) in counts.reads.iter().zip(expected) {
        assert_eq!((*at % NODE_BYTES as u64) as usize, *offset);
        assert_eq!(*len, *span);
        assert!(*len > 0 && *len <= NODE_BYTES && len.is_multiple_of(SPLIT_BYTES));
        let page = *at / NODE_BYTES as u64;
        assert_eq!((*at + *len as u64 - 1) / NODE_BYTES as u64, page);
        assert!(pages.insert(page), "repeated logical source page {page}");
    }
}

fn assert_probe_spans(counts: &RefCell<Counts>, probes: &[BloomProbe<u64>]) {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for probe in probes {
        groups.entry(probe.page()).or_default().push(probe.block);
    }
    let spans: Vec<_> = groups
        .values()
        .map(|blocks| {
            let min = *blocks.iter().min().unwrap();
            let max = *blocks.iter().max().unwrap();
            (
                (min % SPLITS_PER_NODE) as usize * SPLIT_BYTES,
                (max - min + 1) as usize * SPLIT_BYTES,
            )
        })
        .collect();
    assert_spans(counts, &spans);
}

#[test]
fn invalid_sizes_reject_before_allocation_and_empty_filter_does_not_fetch() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    reset(&counts);
    for blocks in [0, 1 << 31, u32::MAX] {
        assert!(matches!(
            BlockedBloomFilter::<u64>::new(&mut arena, blocks),
            Err(Error::InvalidInput("Bloom split block count"))
        ));
    }
    let filter = BlockedBloomFilter::<u64>::new(&mut arena, 129).unwrap();
    assert!(filter.is_empty());
    assert_eq!(filter.insertions(), 0);
    assert_eq!(filter.block_count(), 0);
    assert_eq!(filter.bitset_bytes(), 129 * 32);
    assert_eq!(filter.split_block_count(), 129);
    assert!(!filter.may_contain(&arena, &3, &mut workspace).unwrap());
    let probe = filter.prepare(&3, &mut workspace);
    let mut out = [true];
    filter
        .may_contain_grouped(&arena, &[probe], &mut out, &mut workspace)
        .unwrap();
    assert_eq!(out, [false]);
    assert_reads(&counts, 0, SPLIT_BYTES);
    assert_eq!(counts.borrow().growths, 0);
    assert!(counts.borrow().writes.is_empty());
    let largest = BlockedBloomFilter::<u64>::new(&mut arena, (1 << 31) - 1).unwrap();
    for key in [0, 1, u64::MAX] {
        assert!(largest.prepare(&key, &mut workspace).block < (1 << 31) - 1);
    }
    assert_eq!(largest.block_count(), 0);
}

#[test]
fn complete_builder_matches_independent_reference_block_and_lane_fixtures() {
    // Generated with official XXH64 C reference plus the Parquet integer mask
    // formulas. These keys occupy distinct blocks when split_blocks == 129.
    let fixtures = [
        (
            0u64,
            26,
            [
                0x00000200, 0x04000000, 0x00002000, 0x02000000, 0x00000010, 0x10000000, 0x00004000,
                0x00004000,
            ],
        ),
        (
            1,
            80,
            [
                0x08000000, 0x02000000, 0x02000000, 0x00020000, 0x04000000, 0x08000000, 0x00000040,
                0x00000100,
            ],
        ),
        (
            2,
            118,
            [
                0x00100000, 0x00040000, 0x00000400, 0x00040000, 0x00400000, 0x80000000, 0x20000000,
                0x00000020,
            ],
        ),
        (
            7,
            4,
            [
                0x00000010, 0x00000080, 0x08000000, 0x00000200, 0x00000002, 0x00400000, 0x00000200,
                0x00001000,
            ],
        ),
        (
            42,
            91,
            [
                0x00000100, 0x00000080, 0x40000000, 0x00004000, 0x00000400, 0x00008000, 0x08000000,
                0x00000010,
            ],
        ),
        (
            12345678,
            115,
            [
                0x00000080, 0x00000080, 0x00000004, 0x00000080, 0x00001000, 0x00080000, 0x00000010,
                0x08000000,
            ],
        ),
        (
            u64::MAX,
            67,
            [
                0x02000000, 0x00000800, 0x00000020, 0x10000000, 0x00000010, 0x00000004, 0x00100000,
                0x40000000,
            ],
        ),
    ];
    let keys: Vec<_> = fixtures.iter().map(|(key, _, _)| *key).collect();
    let (mut arena, _) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let filter = BlockedBloomFilter::from_keys(&mut arena, &keys, 129, &mut workspace).unwrap();
    assert_eq!(filter.insertions(), keys.len() as u64);
    for (key, block, words) in fixtures {
        assert_eq!(filter.prepare(&key, &mut workspace).block, block);
        assert!(filter.may_contain(&arena, &key, &mut workspace).unwrap());
        let mut encoded = [0; SPLIT_BYTES];
        filter
            .nodes
            .read_at(&arena, u64::from(block) * SPLIT_BYTES as u64, &mut encoded)
            .unwrap();
        let actual: Vec<_> = encoded
            .chunks_exact(4)
            .map(|word| u32::from_le_bytes(word.try_into().unwrap()))
            .collect();
        assert_eq!(actual, words);
    }
}

#[test]
fn grouped_builder_matches_scalar_bits_and_bounds_each_chunk_by_source_page() {
    for count in [
        1,
        BUILD_BATCH_KEYS,
        BUILD_BATCH_KEYS + 1,
        2 * BUILD_BATCH_KEYS + 1,
    ] {
        let keys: Vec<_> = (0..count as u64).map(|key| (key % 2053) * 157).collect();
        let (mut arena, counts) = new_arena();
        let mut buffer = crate::NodeBuffer::new();
        reset(&counts);
        let filter =
            BlockedBloomFilter::from_keys(&mut arena, &keys, 4097, &mut buffer.workspace())
                .unwrap();
        let reads = counts.borrow().reads.clone();
        let writes = counts.borrow().writes.clone();
        let chunk_pages: Vec<_> = keys
            .chunks(BUILD_BATCH_KEYS)
            .map(|chunk| {
                chunk
                    .iter()
                    .map(|key| filter.prepare(key, &mut buffer.workspace()).page())
                    .collect::<BTreeSet<_>>()
                    .len()
            })
            .collect();
        assert_eq!(reads.len(), chunk_pages.iter().skip(1).sum::<usize>());
        assert!(writes.len() <= chunk_pages.iter().sum());
        for &(at, len) in reads.iter().chain(&writes) {
            assert!(at.is_multiple_of(SPLIT_BYTES as u64));
            assert!(len.is_multiple_of(SPLIT_BYTES));
            assert_eq!(
                at / NODE_BYTES as u64,
                (at + len as u64 - 1) / NODE_BYTES as u64
            );
        }
        let mut scalar = BlockedBloomFilter::new(&mut arena, 4097).unwrap();
        for key in &keys {
            scalar
                .insert(&mut arena, key, &mut buffer.workspace())
                .unwrap();
        }
        let mut grouped_bits = vec![0; filter.bitset_bytes() as usize];
        let mut scalar_bits = vec![0; grouped_bits.len()];
        filter.nodes.read_at(&arena, 0, &mut grouped_bits).unwrap();
        scalar.nodes.read_at(&arena, 0, &mut scalar_bits).unwrap();
        assert_eq!(grouped_bits, scalar_bits);
        assert_eq!(filter.insertions(), count as u64);
    }
}

#[test]
fn scalar_reads_one_32_byte_span_and_duplicate_inserts_do_not_rewrite() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut filter = BlockedBloomFilter::<u64>::new(&mut arena, 256).unwrap();
    filter.insert(&mut arena, &42, &mut workspace).unwrap();
    assert_eq!(filter.block_count(), 1);
    reset(&counts);
    assert!(filter.may_contain(&arena, &42, &mut workspace).unwrap());
    assert_reads(&counts, 1, SPLIT_BYTES);
    assert!(counts.borrow().writes.is_empty());
    reset(&counts);
    filter.insert(&mut arena, &42, &mut workspace).unwrap();
    assert_eq!(
        filter.insertions(),
        2,
        "insertions explicitly includes duplicates"
    );
    assert_reads(&counts, 1, SPLIT_BYTES);
    assert!(counts.borrow().writes.is_empty());
}

#[test]
fn grouped_reads_each_page_once_for_distinct_and_repeated_split_blocks() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let keys: Vec<_> = (0..1_024).collect::<Vec<u64>>();
    let filter = BlockedBloomFilter::from_keys(&mut arena, &keys, 256, &mut workspace).unwrap();
    let mut probes: Vec<_> = keys
        .iter()
        .map(|key| filter.prepare(key, &mut workspace))
        .collect();
    probes.sort_unstable_by_key(BloomProbe::page);
    let mut out = vec![false; probes.len()];
    reset(&counts);
    filter
        .may_contain_grouped(&arena, &probes, &mut out, &mut workspace)
        .unwrap();
    assert!(out.iter().all(|present| *present));
    assert_probe_spans(&counts, &probes);
    let repeated = [probes[0]; 32];
    reset(&counts);
    filter
        .may_contain_grouped(&arena, &repeated, &mut out[..32], &mut workspace)
        .unwrap();
    assert_probe_spans(&counts, &repeated);
    assert_reads(&counts, 1, SPLIT_BYTES);
    let same_page_keys: Vec<_> = keys
        .iter()
        .filter(|key| filter.prepare(key, &mut workspace).page() == 0)
        .take(2)
        .copied()
        .collect();
    reset(&counts);
    for key in same_page_keys {
        assert!(filter.may_contain(&arena, &key, &mut workspace).unwrap());
    }
    assert_reads(&counts, 2, SPLIT_BYTES);
    assert_eq!(
        counts.borrow().reads[0].0 / NODE_BYTES as u64,
        counts.borrow().reads[1].0 / NODE_BYTES as u64
    );
}

#[test]
fn grouped_minimum_spans_allow_unsorted_blocks_and_ignore_poisoned_workspace() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut filter = BlockedBloomFilter::<u64>::new(&mut arena, 256).unwrap();
    let wanted = [10, 11, 12, 200, 240];
    let mut keys = [None; 5];
    for key in 0..100_000 {
        let block = filter.prepare(&key, &mut workspace).block;
        if let Some(at) = wanted.iter().position(|wanted| *wanted == block) {
            keys[at] = Some(key);
        }
        if keys.iter().all(Option::is_some) {
            break;
        }
    }
    let keys = keys.map(Option::unwrap);
    for at in [0, 2, 3] {
        filter
            .insert(&mut arena, &keys[at], &mut workspace)
            .unwrap();
    }
    let order = [2, 0, 1, 2, 4, 3, 4];
    let probes: Vec<_> = order
        .iter()
        .map(|at| filter.prepare(&keys[*at], &mut workspace))
        .collect();
    // Both page groups have equal first/last blocks with an interior minimum.
    // The untouched block queries have zero bytes, so their false answers are exact.
    for poison in [0, 0xff] {
        workspace.bytes_mut().fill(poison);
        let mut found = [false; 7];
        reset(&counts);
        filter
            .may_contain_grouped(&arena, &probes, &mut found, &mut workspace)
            .unwrap();
        assert_eq!(found, [true, true, false, true, false, true, false]);
        assert_spans(&counts, &[(320, 96), (2_304, 1_312)]);
    }
}

#[test]
fn grouped_rejects_order_foreign_owner_generation_and_length_before_output() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let keys: Vec<_> = (0..64).collect::<Vec<u64>>();
    let filter = BlockedBloomFilter::from_keys(&mut arena, &keys, 256, &mut workspace).unwrap();
    let other = BlockedBloomFilter::<u64>::new(&mut arena, 256).unwrap();
    let mut probes: Vec<_> = keys
        .iter()
        .map(|key| filter.prepare(key, &mut workspace))
        .collect();
    probes.sort_unstable_by_key(BloomProbe::page);
    let last = *probes.last().unwrap();
    assert_eq!(last.page(), 1);
    let backwards = [last, probes[0]];
    let mut untouched = [true; 2];
    reset(&counts);
    assert_eq!(
        filter.may_contain_grouped(&arena, &backwards, &mut untouched, &mut workspace),
        Err(Error::InvalidInput("Bloom probes must be page sorted"))
    );
    assert_eq!(untouched, [true; 2]);
    assert_eq!(
        filter.may_contain_grouped(&arena, &probes[..1], &mut untouched, &mut workspace),
        Err(Error::InvalidInput("Bloom batch output length"))
    );
    let foreign = other.prepare(&0, &mut workspace);
    assert_eq!(
        filter.may_contain_grouped(&arena, &[foreign, foreign], &mut untouched, &mut workspace),
        Err(Error::InvalidInput("foreign Bloom probe"))
    );
    assert_eq!(untouched, [true; 2]);
    assert_reads(&counts, 0, SPLIT_BYTES);
    let old = probes[0];
    filter.retire(&mut arena).unwrap();
    let fresh = BlockedBloomFilter::<u64>::new(&mut arena, 256).unwrap();
    assert_eq!(
        fresh.may_contain_grouped(&arena, &[old, old], &mut untouched, &mut workspace),
        Err(Error::InvalidInput("foreign Bloom probe"))
    );
    assert_reads(&counts, 0, SPLIT_BYTES);
}

#[test]
fn wrong_storage_rejects_even_for_empty_answers_and_empty_batches() {
    let (mut arena, _) = new_arena();
    let (other, _) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let filter = BlockedBloomFilter::<u64>::new(&mut arena, 1).unwrap();
    assert!(filter.may_contain(&other, &0, &mut workspace).is_err());
    assert!(
        filter
            .may_contain_grouped(&other, &[], &mut [], &mut workspace)
            .is_err()
    );
}

#[test]
fn node_end_and_non_power_of_two_block_count_use_all_valid_blocks() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut filter = BlockedBloomFilter::<u64>::new(&mut arena, 129).unwrap();
    let mut edge_keys = [None, None];
    for key in 0..20_000 {
        match filter.prepare(&key, &mut workspace).block {
            127 => edge_keys[0] = Some(key),
            128 => edge_keys[1] = Some(key),
            _ => {}
        }
        if edge_keys.iter().all(Option::is_some) {
            break;
        }
    }
    let edge_keys = edge_keys.map(Option::unwrap);
    for key in edge_keys {
        filter.insert(&mut arena, &key, &mut workspace).unwrap();
        assert!(filter.may_contain(&arena, &key, &mut workspace).unwrap());
    }
    let probes = edge_keys.map(|key| filter.prepare(&key, &mut workspace));
    let mut found = [false; 2];
    reset(&counts);
    filter
        .may_contain_grouped(&arena, &probes, &mut found, &mut workspace)
        .unwrap();
    assert_eq!(found, [true; 2]);
    assert_spans(
        &counts,
        &[(NODE_BYTES - SPLIT_BYTES, SPLIT_BYTES), (0, SPLIT_BYTES)],
    );
}

#[test]
fn generic_fixed_keys_include_exact_utf8_zero_width_and_maximum_workspace_width() {
    let (mut arena, _) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let texts = [
        FixedText::<4>::new("éé").unwrap(),
        FixedText::<4>::new("abcd").unwrap(),
    ];
    let filter = BlockedBloomFilter::from_keys(&mut arena, &texts, 3, &mut workspace).unwrap();
    for key in texts {
        assert!(filter.may_contain(&arena, &key, &mut workspace).unwrap());
    }
    let unit = BlockedBloomFilter::from_keys(&mut arena, &[()], 1, &mut workspace).unwrap();
    assert!(unit.may_contain(&arena, &(), &mut workspace).unwrap());
    let max = FixedBytes::<NODE_BYTES>(core::array::from_fn(|at| at as u8));
    let bytes = BlockedBloomFilter::from_keys(&mut arena, &[max], 3, &mut workspace).unwrap();
    assert!(bytes.may_contain(&arena, &max, &mut workspace).unwrap());
}

#[test]
fn complete_builder_has_no_false_negatives_and_grouped_false_positives_match_scalar() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let keys: Vec<_> = (0..16_384).map(|at| at * 2).collect::<Vec<u64>>();
    let exact: BTreeSet<_> = keys.iter().copied().collect();
    let filter = BlockedBloomFilter::from_keys(&mut arena, &keys, 1_024, &mut workspace).unwrap();
    for key in &keys {
        assert!(
            filter.may_contain(&arena, key, &mut workspace).unwrap(),
            "false negative key={key}"
        );
    }
    let absent: Vec<_> = (0..16_384).map(|at| at * 2 + 1).collect::<Vec<u64>>();
    let scalar: Vec<_> = absent
        .iter()
        .map(|key| {
            assert!(!exact.contains(key));
            filter.may_contain(&arena, key, &mut workspace).unwrap()
        })
        .collect();
    let false_positives = scalar.iter().filter(|found| **found).count();
    assert!(
        false_positives > 0 && false_positives < 512,
        "deterministic finite-sample FPs={false_positives}"
    );
    let mut grouped: Vec<_> = absent
        .iter()
        .enumerate()
        .map(|(at, key)| (filter.prepare(key, &mut workspace), at))
        .collect();
    grouped.sort_unstable_by_key(|(probe, _)| probe.page());
    let probes: Vec<_> = grouped.iter().map(|(probe, _)| *probe).collect();
    let mut found = vec![false; probes.len()];
    reset(&counts);
    filter
        .may_contain_grouped(&arena, &probes, &mut found, &mut workspace)
        .unwrap();
    for (at, (_, original)) in grouped.iter().enumerate() {
        assert_eq!(found[at], scalar[*original]);
    }
    assert_probe_spans(&counts, &probes);
    println!(
        "Bloom deterministic sample: inserted=16384 absent=16384 split_blocks=1024 false_positives={false_positives}"
    );
}

#[test]
fn dense_builders_match_scalar_bits_with_one_bounded_proposed_image() {
    for splits in [1, 256, 1024] {
        for count in [DENSE_BUILD_KEYS, 1024, BUILD_BATCH_KEYS + 1] {
            let (mut arena, counts) = new_arena();
            let mut buffer = crate::NodeBuffer::new();
            let keys: Vec<_> = (0..count as u64).map(|key| (key % 2053) * 157).collect();
            reset(&counts);
            let built =
                BlockedBloomFilter::from_keys(&mut arena, &keys, splits, &mut buffer.workspace())
                    .unwrap();
            assert!(counts.borrow().reads.is_empty());
            assert_eq!(counts.borrow().writes.len(), 1);
            assert_eq!(counts.borrow().writes[0].1, built.bitset_bytes() as usize);
            assert!(counts.borrow().writes[0].1 <= DENSE_BUILD_BYTES as usize);
            let mut scalar = BlockedBloomFilter::new(&mut arena, splits).unwrap();
            for key in &keys {
                scalar
                    .insert(&mut arena, key, &mut buffer.workspace())
                    .unwrap();
            }
            let mut expected = vec![0; built.bitset_bytes() as usize];
            let mut actual = vec![0; expected.len()];
            built.nodes.read_at(&arena, 0, &mut actual).unwrap();
            scalar.nodes.read_at(&arena, 0, &mut expected).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(built.insertions(), count as u64);
        }
    }
}
