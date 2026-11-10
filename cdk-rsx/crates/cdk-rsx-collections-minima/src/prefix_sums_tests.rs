use super::*;
use crate::Arena;
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, rc::Rc};

#[derive(Debug, Default)]
struct Counts {
    reads: Vec<(u64, usize)>,
    writes: Vec<(u64, Vec<u8>)>,
    growths: usize,
}

struct CountingMemory {
    inner: VecMemory,
    counts: Rc<RefCell<Counts>>,
}

// SAFETY: owned VecMemory remains the sole byte authority. Shared counters
// cannot change its image, and all byte operations forward without alteration.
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
        self.counts.borrow_mut().writes.push((at, bytes.to_vec()));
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

fn assert_reads(counts: &RefCell<Counts>, expected: usize) {
    let counts = counts.borrow();
    assert_eq!(counts.reads.len(), expected, "{counts:?}");
    assert!(
        counts
            .reads
            .iter()
            .all(|(at, len)| at.is_multiple_of(8) && *len <= NODE_BYTES && len.is_multiple_of(8))
    );
}

#[test]
fn overflow_rejects_before_allocating_or_writing_and_maximum_total_is_exact() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    reset(&counts);
    assert!(matches!(
        FrozenPrefixSums::from_slice(&mut arena, &[u64::MAX, 1], &mut workspace),
        Err(Error::Overflow)
    ));
    assert_reads(&counts, 0);
    assert_eq!(counts.borrow().growths, 0);
    assert!(counts.borrow().writes.is_empty());
    let sums = FrozenPrefixSums::from_slice(&mut arena, &[0, u64::MAX, 0], &mut workspace).unwrap();
    assert_eq!(sums.total(), u64::MAX);
    assert_eq!(sums.sum(&arena, 0, 3, &mut workspace).unwrap(), u64::MAX);
    assert_eq!(sums.sum(&arena, 1, 2, &mut workspace).unwrap(), u64::MAX);
    assert_eq!(sums.sum(&arena, 2, 3, &mut workspace).unwrap(), 0);
}

#[test]
fn empty_and_retained_endpoints_need_no_nodes() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let empty = FrozenPrefixSums::from_slice(&mut arena, &[], &mut workspace).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.block_count(), 0);
    assert_eq!(empty.total(), 0);
    let sums = FrozenPrefixSums::from_slice(&mut arena, &[3, 0, 9], &mut workspace).unwrap();
    reset(&counts);
    assert_eq!(empty.prefix(&arena, 0, &mut workspace).unwrap(), 0);
    assert_eq!(empty.sum(&arena, 0, 0, &mut workspace).unwrap(), 0);
    assert_eq!(sums.prefix(&arena, 0, &mut workspace).unwrap(), 0);
    assert_eq!(sums.prefix(&arena, 3, &mut workspace).unwrap(), 12);
    assert_eq!(sums.sum(&arena, 0, 3, &mut workspace).unwrap(), 12);
    assert_eq!(sums.sum(&arena, 1, 1, &mut workspace).unwrap(), 0);
    assert_reads(&counts, 0);
    assert_eq!(empty.prefix(&arena, 1, &mut workspace), Err(Error::Bounds));
    assert_eq!(sums.prefix(&arena, 4, &mut workspace), Err(Error::Bounds));
    assert_eq!(sums.sum(&arena, 2, 1, &mut workspace), Err(Error::Bounds));
    assert_eq!(sums.sum(&arena, 0, 4, &mut workspace), Err(Error::Bounds));
    assert_reads(&counts, 0);
}

#[test]
fn fixed_encoding_and_one_or_two_node_endpoint_fetches_are_exact() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let values: Vec<_> = (0..1_205).map(|at| at % 19).collect();
    let sums = FrozenPrefixSums::from_slice(&mut arena, &values, &mut workspace).unwrap();
    assert_eq!(sums.len(), values.len() as u64);
    assert_eq!(sums.block_count(), 1);
    let last_write = counts.borrow().writes.last().unwrap().1.clone();
    assert_eq!(
        last_write.len(),
        (values.len() % ENTRIES_PER_NODE as usize) * 8
    );
    let total: u64 = values.iter().sum();
    assert_eq!(
        &last_write[(values.len() % ENTRIES_PER_NODE as usize - 1) * 8..][..8],
        &total.to_le_bytes()
    );
    for (start, end, reads) in [
        (0, 1, vec![8]),
        (1, 511, vec![4_088]),
        (511, 512, vec![16]),
        (512, 513, vec![8, 8]),
        (513, 1_000, vec![3_904]),
        (1, 1_200, vec![8, 8]),
        (512, 1_205, vec![8]),
        (0, 1_205, vec![]),
    ] {
        reset(&counts);
        assert_eq!(
            sums.sum(&arena, start, end, &mut workspace).unwrap(),
            values[start as usize..end as usize].iter().sum()
        );
        assert_reads(&counts, reads.len());
        assert_eq!(
            counts
                .borrow()
                .reads
                .iter()
                .map(|(_, len)| *len)
                .collect::<Vec<_>>(),
            reads
        );
    }
    reset(&counts);
    assert_eq!(
        sums.prefix(&arena, 512, &mut workspace).unwrap(),
        values[..512].iter().sum()
    );
    assert_reads(&counts, 1);
    reset(&counts);
    assert_eq!(
        sums.prefix(&arena, 513, &mut workspace).unwrap(),
        values[..513].iter().sum()
    );
    assert_reads(&counts, 1);
}

#[test]
fn build_initializes_only_encoded_prefix_bytes_and_reuse_leaves_zero_padding() {
    let (mut arena, counts) = new_arena();
    let mut buffer = crate::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    FrozenPrefixSums::from_slice(&mut arena, &[1; 1024], &mut workspace)
        .unwrap()
        .retire(&mut arena)
        .unwrap();
    workspace.bytes_mut().fill(0xa5);
    reset(&counts);
    let sums = FrozenPrefixSums::from_slice(&mut arena, &[3, 4, 5], &mut workspace).unwrap();
    assert_eq!(counts.borrow().growths, 0);
    assert_eq!(
        counts.borrow().writes.len(),
        17,
        "reuse zeroing plus encoded prefix span"
    );
    assert_eq!(counts.borrow().writes.last().unwrap().1.len(), 24);
    assert!(workspace.bytes()[24..].iter().all(|byte| *byte == 0xa5));
    let bytes = sums.nodes.read_node(&arena, 0, &mut workspace).unwrap();
    assert_eq!(&bytes[..8], &3u64.to_le_bytes());
    assert_eq!(&bytes[8..16], &7u64.to_le_bytes());
    assert_eq!(&bytes[16..24], &12u64.to_le_bytes());
    assert!(bytes[24..].iter().all(|byte| *byte == 0));
}

#[test]
fn grouped_prefixes_preserve_duplicates_boundaries_and_preflight_output() {
    let (mut arena, counts) = new_arena();
    let mut buffer = crate::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let values: Vec<_> = (0..1205).map(|i| i % 19).collect();
    let sums = FrozenPrefixSums::from_slice(&mut arena, &values, &mut workspace).unwrap();
    let ends = [0, 0, 1, 1, 17, 510, 512, 513, 514, 1204, 1205, 1205];
    let mut out = [u64::MAX; 12];
    workspace.bytes_mut().fill(0xa5);
    reset(&counts);
    sums.prefix_many(&arena, &ends, &mut out, &mut workspace)
        .unwrap();
    for (end, sum) in ends.into_iter().zip(out) {
        assert_eq!(sum, values[..end as usize].iter().sum());
    }
    assert_eq!(
        counts
            .borrow()
            .reads
            .iter()
            .map(|(at, len)| (at % NODE_BYTES as u64, *len))
            .collect::<Vec<_>>(),
        [(0, 4096), (0, 16), (1432, 8)]
    );

    reset(&counts);
    let mut untouched = [99; 2];
    assert!(matches!(
        sums.prefix_many(&arena, &[2, 1], &mut untouched, &mut workspace),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        sums.prefix_many(&arena, &[1], &mut untouched, &mut workspace),
        Err(Error::InvalidInput(_))
    ));
    assert_eq!(
        sums.prefix_many(&arena, &[1, 1206], &mut untouched, &mut workspace),
        Err(Error::Bounds)
    );
    assert_eq!(untouched, [99; 2]);
    assert_reads(&counts, 0);
    let (other, _) = new_arena();
    assert!(
        sums.prefix_many(&other, &[], &mut [], &mut workspace)
            .is_err()
    );
    assert!(
        sums.prefix_many(&other, &[0, 1205], &mut untouched, &mut workspace)
            .is_err()
    );
    assert_eq!(untouched, [99; 2]);
}

#[test]
fn random_grouped_prefixes_match_exact_folds_with_shared_poisoned_workspace() {
    let (mut arena, _) = new_arena();
    let mut buffer = crate::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut seed = 0xf821_0193_1205_921d;
    let values: Vec<_> = (0..2051).map(|_| random(&mut seed) % 1000).collect();
    let sums = FrozenPrefixSums::from_slice(&mut arena, &values, &mut workspace).unwrap();
    for _ in 0..512 {
        let mut ends: Vec<_> = (0..48).map(|_| random(&mut seed) % 2052).collect();
        ends.sort_unstable();
        let mut out = [u64::MAX; 48];
        workspace.bytes_mut().fill(0xff);
        sums.prefix_many(&arena, &ends, &mut out, &mut workspace)
            .unwrap();
        for (end, sum) in ends.into_iter().zip(out) {
            assert_eq!(sum, values[..end as usize].iter().sum());
        }
    }
    let empty = FrozenPrefixSums::from_slice(&mut arena, &[], &mut workspace).unwrap();
    let mut zeros = [99; 3];
    empty
        .prefix_many(&arena, &[0; 3], &mut zeros, &mut workspace)
        .unwrap();
    assert_eq!(zeros, [0; 3]);
}

#[test]
fn node_and_block_edges_and_padding_do_not_become_inputs() {
    let (mut arena, _) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    for len in [1, 511, 512, 513, 8_191, 8_192, 8_193] {
        let values = vec![7; len];
        let sums = FrozenPrefixSums::from_slice(&mut arena, &values, &mut workspace).unwrap();
        assert_eq!(sums.block_count(), len.div_ceil(8_192));
        assert_eq!(
            sums.sum(&arena, (len - 1) as u64, len as u64, &mut workspace)
                .unwrap(),
            7
        );
        assert_eq!(
            sums.prefix(&arena, len as u64 + 1, &mut workspace),
            Err(Error::Bounds)
        );
        sums.retire(&mut arena).unwrap();
    }
}

#[test]
fn wrong_root_rejects_even_for_retained_or_empty_results() {
    let (mut arena, _) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let sums = FrozenPrefixSums::from_slice(&mut arena, &[4, 9], &mut workspace).unwrap();
    let (other, _) = new_arena();
    assert!(sums.prefix(&other, 0, &mut workspace).is_err());
    assert!(sums.prefix(&other, 2, &mut workspace).is_err());
    assert!(sums.sum(&other, 1, 1, &mut workspace).is_err());
    assert!(sums.sum(&other, 0, 2, &mut workspace).is_err());
}

fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn randomized_ranges_and_shared_workspace_match_direct_exact_folds() {
    let (mut arena, _) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut seed = 0xdead_beef_1205_9912;
    let values: Vec<_> = (0..2_051).map(|_| random(&mut seed) % 1_000_000).collect();
    let other_values: Vec<_> = values.iter().rev().copied().collect();
    let sums = FrozenPrefixSums::from_slice(&mut arena, &values, &mut workspace).unwrap();
    let other = FrozenPrefixSums::from_slice(&mut arena, &other_values, &mut workspace).unwrap();
    for _ in 0..8_000 {
        let start = random(&mut seed) % (values.len() as u64 + 1);
        let end = start + random(&mut seed) % (values.len() as u64 - start + 1);
        assert_eq!(
            sums.sum(&arena, start, end, &mut workspace).unwrap(),
            values[start as usize..end as usize].iter().sum()
        );
        assert_eq!(
            other.sum(&arena, start, end, &mut workspace).unwrap(),
            other_values[start as usize..end as usize].iter().sum()
        );
        assert_eq!(
            sums.prefix(&arena, end, &mut workspace).unwrap(),
            values[..end as usize].iter().sum()
        );
    }
}
