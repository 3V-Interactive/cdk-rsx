use super::*;
use crate::Arena;
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

#[derive(Default, Debug)]
struct Counts {
    reads: Vec<(u64, usize)>,
    writes: Vec<(u64, Vec<u8>)>,
    growths: usize,
}

struct CountingMemory {
    inner: VecMemory,
    counts: Rc<RefCell<Counts>>,
}

// SAFETY: the only byte authority is the owned VecMemory. Shared counters do
// not expose or mutate its bytes. Every provider operation forwards faithfully.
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

#[test]
fn grouped_mutations_merge_bits_and_only_write_changed_adjacent_bytes() {
    let (mut arena, counts) = new_arena();
    let mut buffer = crate::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut set = BitmapSet::new(&mut arena, 20 * BITS_PER_NODE).unwrap();
    let ids = [0, 0, 1, 7, 8, 9, 32, 33, BITS_PER_NODE, 16 * BITS_PER_NODE];
    reset(&counts);
    workspace.bytes_mut().fill(0xa5);
    assert_eq!(
        set.insert_grouped(&mut arena, &ids, &mut workspace)
            .unwrap(),
        9
    );
    assert_eq!(set.len(), 9);
    assert!(
        counts.borrow().reads.is_empty(),
        "fresh blocks need no reads"
    );
    assert_eq!(
        counts
            .borrow()
            .writes
            .iter()
            .map(|(at, bytes)| (at % crate::BLOCK_BYTES, bytes.clone()))
            .collect::<Vec<_>>(),
        [
            (0, vec![0x83, 3]),
            (4, vec![3]),
            (4096, vec![1]),
            (0, vec![1])
        ]
    );
    reset(&counts);
    assert_eq!(
        set.insert_grouped(&mut arena, &ids, &mut workspace)
            .unwrap(),
        0
    );
    assert_spans(&counts, &[(0, 5), (0, 1), (0, 1)]);
    assert!(counts.borrow().writes.is_empty());
    reset(&counts);
    // Byte one is unchanged, so it separates the two changed write runs.
    assert_eq!(
        set.insert_grouped(&mut arena, &[2, 8, 16, 24], &mut workspace)
            .unwrap(),
        3
    );
    assert_spans(&counts, &[(0, 4)]);
    assert_eq!(
        counts
            .borrow()
            .writes
            .iter()
            .map(|(at, bytes)| (at % crate::BLOCK_BYTES, bytes.clone()))
            .collect::<Vec<_>>(),
        [(0, vec![0x87]), (2, vec![1, 1])]
    );
    reset(&counts);
    let mut removes = ids.to_vec();
    removes.extend([set.id_bound(), u64::MAX]);
    assert_eq!(
        set.remove_grouped(&mut arena, &removes, &mut workspace)
            .unwrap(),
        9
    );
    assert_eq!(set.len(), 3);
    assert_spans(&counts, &[(0, 5), (0, 1), (0, 1)]);
    assert_eq!(counts.borrow().growths, 0);
    assert_eq!(
        counts
            .borrow()
            .writes
            .iter()
            .map(|(at, bytes)| (at % crate::BLOCK_BYTES, bytes.clone()))
            .collect::<Vec<_>>(),
        [(0, vec![4, 0]), (4, vec![0]), (4096, vec![0]), (0, vec![0])]
    );
    reset(&counts);
    assert_eq!(
        set.remove_grouped(&mut arena, &removes, &mut workspace)
            .unwrap(),
        0
    );
    assert!(counts.borrow().writes.is_empty());
}

#[test]
fn grouped_mutation_preflight_and_empty_foreign_owners_do_not_change_bytes() {
    let (mut arena, counts) = new_arena();
    let mut buffer = crate::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut set = BitmapSet::new(&mut arena, 100).unwrap();
    reset(&counts);
    for ids in [&[2, 1][..], &[0, 100][..]] {
        assert!(set.insert_grouped(&mut arena, ids, &mut workspace).is_err());
    }
    assert!(
        set.remove_grouped(&mut arena, &[2, 1], &mut workspace)
            .is_err()
    );
    assert_eq!(set.insert_grouped(&mut arena, &[], &mut workspace), Ok(0));
    assert_eq!(
        set.remove_grouped(&mut arena, &[100, u64::MAX], &mut workspace),
        Ok(0)
    );
    assert_eq!(set.block_count(), 0);
    assert!(counts.borrow().reads.is_empty());
    assert!(counts.borrow().writes.is_empty());
    assert_eq!(counts.borrow().growths, 0);
    let (mut foreign, foreign_counts) = new_arena();
    reset(&foreign_counts);
    assert!(
        set.insert_grouped(&mut foreign, &[], &mut workspace)
            .is_err()
    );
    assert!(
        set.remove_grouped(&mut foreign, &[0], &mut workspace)
            .is_err()
    );
    assert!(foreign_counts.borrow().reads.is_empty());
    assert!(foreign_counts.borrow().writes.is_empty());
    assert_eq!(foreign_counts.borrow().growths, 0);
}

#[test]
fn random_grouped_mutations_match_scalar_transitions_and_preserve_other_bits() {
    let (mut arena, _) = new_arena();
    let mut buffer = crate::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let bound = BITS_PER_NODE * 17 + 19;
    let mut set = BitmapSet::new(&mut arena, bound).unwrap();
    let mut oracle = BTreeSet::new();
    let mut seed = 0x19a8_021d_b981_c3e7;
    for _ in 0..512 {
        let insert = random(&mut seed) & 1 != 0;
        let base = random(&mut seed) % bound;
        let mut ids: Vec<_> = (0..64)
            .map(|_| (base + random(&mut seed) % 33) % bound)
            .collect();
        ids.extend([
            0,
            BITS_PER_NODE - 1,
            BITS_PER_NODE,
            16 * BITS_PER_NODE,
            bound - 1,
        ]);
        ids.sort_unstable();
        let expected = ids
            .iter()
            .filter(|id| {
                if insert {
                    oracle.insert(**id)
                } else {
                    oracle.remove(*id)
                }
            })
            .count() as u64;
        workspace.bytes_mut().fill(0xa5);
        let actual = if insert {
            set.insert_grouped(&mut arena, &ids, &mut workspace)
        } else {
            set.remove_grouped(&mut arena, &ids, &mut workspace)
        }
        .unwrap();
        assert_eq!(actual, expected);
        assert_eq!(set.len(), oracle.len() as u64);
        let mut got = [false; 69];
        set.contains_grouped(&arena, &ids, &mut got, &mut workspace)
            .unwrap();
        assert_eq!(
            got.as_slice(),
            ids.iter().map(|id| oracle.contains(id)).collect::<Vec<_>>()
        );
    }
    // Drop/reacquire exercises stale physical bytes with a poisoned workspace.
    drop(set);
    let mut replacement = BitmapSet::new(&mut arena, bound).unwrap();
    replacement
        .insert_grouped(&mut arena, &[0, bound - 1], &mut workspace)
        .unwrap();
    assert_eq!(replacement.len(), 2);
    for id in oracle
        .into_iter()
        .filter(|id| *id != 0 && *id != bound - 1)
        .take(128)
    {
        assert!(!replacement.contains(&arena, id, &mut workspace).unwrap());
    }
}

fn assert_node_reads(counts: &RefCell<Counts>, expected: usize) {
    let counts = counts.borrow();
    assert_eq!(counts.reads.len(), expected, "{counts:?}");
    assert!(
        counts
            .reads
            .iter()
            .all(|(at, len)| { at.is_multiple_of(NODE_BYTES as u64) && *len == NODE_BYTES })
    );
}

fn assert_byte_reads(counts: &RefCell<Counts>, expected: usize) {
    let counts = counts.borrow();
    assert_eq!(counts.reads.len(), expected, "{counts:?}");
    assert!(counts.reads.iter().all(|(_, len)| *len == 1));
}

fn assert_range_reads(counts: &RefCell<Counts>, expected: usize) {
    let counts = counts.borrow();
    assert_eq!(counts.reads.len(), expected, "{counts:?}");
    for (at, len) in &counts.reads {
        assert!(at.is_multiple_of(8) && len.is_multiple_of(8));
        assert!(*len > 0 && *len <= NODE_BYTES);
        assert_eq!(
            at / NODE_BYTES as u64,
            (at + *len as u64 - 1) / NODE_BYTES as u64
        );
    }
}

fn assert_spans(counts: &RefCell<Counts>, expected: &[(usize, usize)]) {
    let counts = counts.borrow();
    assert_eq!(counts.reads.len(), expected.len(), "{counts:?}");
    let mut pages = BTreeSet::new();
    for ((at, len), (offset, span)) in counts.reads.iter().zip(expected) {
        assert_eq!((*at % NODE_BYTES as u64) as usize, *offset);
        assert_eq!(*len, *span);
        let page = *at / NODE_BYTES as u64;
        assert!(*len > 0 && *len <= NODE_BYTES);
        assert_eq!((*at + *len as u64 - 1) / NODE_BYTES as u64, page);
        assert!(pages.insert(page), "repeated logical source page {page}");
    }
}

#[test]
fn empty_domains_and_rejection_do_not_fetch_or_allocate() {
    let (mut arena, counts) = new_arena();
    let mut set = BitmapSet::new(&mut arena, 0).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    reset(&counts);
    assert!(set.is_empty());
    assert_eq!(set.len(), 0);
    assert_eq!(set.id_bound(), 0);
    assert_eq!(set.block_count(), 0);
    assert!(!set.contains(&arena, 0, &mut workspace).unwrap());
    assert!(!set.remove(&mut arena, u64::MAX, &mut workspace).unwrap());
    assert_eq!(
        set.insert(&mut arena, 0, &mut workspace),
        Err(Error::Bounds)
    );
    let mut out = [99; 2];
    assert_eq!(
        set.range(&arena, 0, 0, &mut out, 1, &mut workspace)
            .unwrap(),
        RangePage {
            written: 0,
            nodes_read: 0,
            next: None
        }
    );
    assert_eq!(out, [99; 2]);
    assert_eq!(
        set.range(&arena, 0, 1, &mut out, 1, &mut workspace),
        Err(Error::Bounds)
    );
    assert_node_reads(&counts, 0);
    assert_eq!(counts.borrow().growths, 0);
    assert!(counts.borrow().writes.is_empty());
}

#[test]
fn byte_word_node_and_block_boundaries_are_exact() {
    let (mut arena, counts) = new_arena();
    let bound = BITS_PER_NODE * 16 + 19;
    let mut set = BitmapSet::new(&mut arena, bound).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let ids = [
        0,
        1,
        7,
        8,
        63,
        64,
        BITS_PER_NODE - 1,
        BITS_PER_NODE,
        BITS_PER_NODE * 16 - 1,
        BITS_PER_NODE * 16,
        bound - 1,
    ];
    for id in ids {
        assert!(set.insert(&mut arena, id, &mut workspace).unwrap());
        assert!(!set.insert(&mut arena, id, &mut workspace).unwrap());
    }
    assert_eq!(set.len(), ids.len() as u64);
    assert_eq!(set.block_count(), 2);
    reset(&counts);
    for id in ids {
        assert!(set.contains(&arena, id, &mut workspace).unwrap());
    }
    assert_byte_reads(&counts, ids.len());
    reset(&counts);
    assert!(!set.contains(&arena, bound, &mut workspace).unwrap());
    assert!(!set.contains(&arena, u64::MAX, &mut workspace).unwrap());
    assert_eq!(
        set.insert(&mut arena, bound, &mut workspace),
        Err(Error::Bounds)
    );
    assert_node_reads(&counts, 0);
    assert!(counts.borrow().writes.is_empty());
    for id in ids {
        reset(&counts);
        assert!(set.remove(&mut arena, id, &mut workspace).unwrap());
        assert_byte_reads(&counts, 1);
        assert_eq!(counts.borrow().writes.len(), 1);
        assert_eq!(counts.borrow().writes[0].1.len(), 1);
        assert!(!set.remove(&mut arena, id, &mut workspace).unwrap());
    }
    assert!(set.is_empty());
    assert_eq!(
        set.block_count(),
        2,
        "removal does not scan/reclaim dense address space"
    );
}

#[test]
fn encoding_is_least_significant_bit_first_without_entry_metadata() {
    let (mut arena, counts) = new_arena();
    let mut set = BitmapSet::new(&mut arena, 128).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    set.insert(&mut arena, 0, &mut workspace).unwrap();
    reset(&counts);
    set.insert(&mut arena, 7, &mut workspace).unwrap();
    assert_eq!(counts.borrow().writes[0].1, [0x81]);
    reset(&counts);
    set.insert(&mut arena, 8, &mut workspace).unwrap();
    assert_eq!(counts.borrow().writes[0].1, [0x01]);
    reset(&counts);
    set.insert(&mut arena, 63, &mut workspace).unwrap();
    assert_eq!(counts.borrow().writes[0].1, [0x80]);
    let mut ids = [0; 8];
    let page = set
        .range(&arena, 0, 128, &mut ids, 1, &mut workspace)
        .unwrap();
    assert_eq!(&ids[..page.written], &[0, 7, 8, 63]);
    assert_eq!(page.next, None);
}

#[test]
fn grouped_checks_fetch_minimum_spans_and_reject_before_output() {
    let (mut arena, counts) = new_arena();
    let bound = 20 * BITS_PER_NODE;
    let mut set = BitmapSet::new(&mut arena, bound).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    for id in [1, 3, BITS_PER_NODE, 2 * BITS_PER_NODE + 7] {
        set.insert(&mut arena, id, &mut workspace).unwrap();
    }
    let ids = [
        0,
        1,
        1,
        2,
        3,
        BITS_PER_NODE - 1,
        BITS_PER_NODE,
        2 * BITS_PER_NODE + 7,
        17 * BITS_PER_NODE,
        bound,
        u64::MAX,
    ];
    let mut found = [false; 11];
    reset(&counts);
    set.contains_grouped(&arena, &ids, &mut found, &mut workspace)
        .unwrap();
    assert_eq!(
        found,
        [
            false, true, true, false, true, false, true, true, false, false, false
        ]
    );
    assert_spans(&counts, &[(0, NODE_BYTES), (0, 1), (0, 1)]);
    reset(&counts);
    let mut untouched = [true; 3];
    assert_eq!(
        set.contains_grouped(&arena, &[3, 2, 1], &mut untouched, &mut workspace),
        Err(Error::InvalidInput("bitmap batch IDs must be sorted"))
    );
    assert_eq!(untouched, [true; 3]);
    assert_eq!(
        set.contains_grouped(&arena, &[1, 2], &mut untouched, &mut workspace),
        Err(Error::InvalidInput("bitmap batch output length"))
    );
    assert_node_reads(&counts, 0);
}

#[test]
fn grouped_out_of_domain_tail_shares_the_last_partial_node_safely() {
    let (mut arena, counts) = new_arena();
    let bound = BITS_PER_NODE + 3;
    let mut set = BitmapSet::new(&mut arena, bound).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    set.insert(&mut arena, bound - 1, &mut workspace).unwrap();
    let ids = [bound - 2, bound - 1, bound - 1, bound, bound + 1];
    let mut out = [false; 5];
    reset(&counts);
    set.contains_grouped(&arena, &ids, &mut out, &mut workspace)
        .unwrap();
    assert_eq!(out, [false, true, true, false, false]);
    assert_spans(&counts, &[(0, 1)]);
    reset(&counts);
    set.contains_grouped(&arena, &[], &mut [], &mut workspace)
        .unwrap();
    assert_node_reads(&counts, 0);
}

#[test]
fn grouped_nonzero_byte_spans_ignore_poisoned_workspace_and_match_exact_set() {
    let (mut arena, counts) = new_arena();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let bound = 3 * BITS_PER_NODE;
    let mut set = BitmapSet::new(&mut arena, bound).unwrap();
    let present = [80, 88, BITS_PER_NODE + 300, 2 * BITS_PER_NODE, bound - 1];
    let model: BTreeSet<_> = present.into_iter().collect();
    for id in present {
        set.insert(&mut arena, id, &mut workspace).unwrap();
    }
    let ids = [
        80,
        87,
        88,
        104,
        BITS_PER_NODE + 300,
        BITS_PER_NODE + 300,
        2 * BITS_PER_NODE,
        bound - 1,
    ];
    for poison in [0, 0xff] {
        workspace.bytes_mut().fill(poison);
        let mut found = [false; 8];
        reset(&counts);
        set.contains_grouped(&arena, &ids, &mut found, &mut workspace)
            .unwrap();
        assert_eq!(
            found.to_vec(),
            ids.iter().map(|id| model.contains(id)).collect::<Vec<_>>()
        );
        assert_spans(&counts, &[(10, 4), (37, 1), (0, NODE_BYTES)]);
    }
}

#[test]
fn range_bounds_both_sparse_scanning_and_output_and_resumes_exactly() {
    let (mut arena, counts) = new_arena();
    let bound = 4 * BITS_PER_NODE + 3;
    let mut set = BitmapSet::new(&mut arena, bound).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let ids = [
        0,
        1,
        63,
        64,
        BITS_PER_NODE - 1,
        3 * BITS_PER_NODE + 2,
        bound - 1,
    ];
    for id in ids {
        set.insert(&mut arena, id, &mut workspace).unwrap();
    }
    let mut collected = Vec::new();
    let mut start = 0;
    loop {
        let mut out = [u64::MAX; 2];
        reset(&counts);
        let page = set
            .range(&arena, start, bound, &mut out, 1, &mut workspace)
            .unwrap();
        assert!(page.nodes_read <= 1);
        assert!(page.written <= 2);
        assert_range_reads(&counts, page.nodes_read);
        collected.extend_from_slice(&out[..page.written]);
        let Some(next) = page.next else { break };
        assert!(next > start);
        start = next;
    }
    assert_eq!(collected, ids);
    reset(&counts);
    let mut out = [99; 2];
    let page = set
        .range(&arena, BITS_PER_NODE, bound, &mut out, 1, &mut workspace)
        .unwrap();
    assert_eq!(
        page,
        RangePage {
            written: 0,
            nodes_read: 1,
            next: Some(2 * BITS_PER_NODE)
        }
    );
    assert_eq!(out, [99; 2]);
    assert_node_reads(&counts, 1);
    reset(&counts);
    assert_eq!(
        set.range(&arena, 1, bound, &mut out, 0, &mut workspace)
            .unwrap(),
        RangePage {
            written: 0,
            nodes_read: 0,
            next: Some(1)
        }
    );
    assert_eq!(
        set.range(&arena, 1, bound, &mut [], 1, &mut workspace)
            .unwrap(),
        RangePage {
            written: 0,
            nodes_read: 0,
            next: Some(1)
        }
    );
    assert_node_reads(&counts, 0);
    assert_eq!(
        set.range(&arena, 2, 1, &mut out, 1, &mut workspace),
        Err(Error::Bounds)
    );
    assert_eq!(
        set.range(&arena, 0, bound + 1, &mut out, 1, &mut workspace),
        Err(Error::Bounds)
    );
}

#[test]
fn bounded_ranges_fetch_only_selected_words_and_preserve_resume_positions() {
    let (mut arena, counts) = new_arena();
    let mut buffer = crate::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut set = BitmapSet::new(&mut arena, 2 * BITS_PER_NODE).unwrap();
    let present = [
        1,
        61,
        63,
        64,
        199,
        BITS_PER_NODE - 1,
        BITS_PER_NODE,
        BITS_PER_NODE + 1,
    ];
    for id in present {
        set.insert(&mut arena, id, &mut workspace).unwrap();
    }
    for (start, end, spans) in [
        (1, 2, vec![(0, 8)]),
        (61, 200, vec![(0, 32)]),
        (
            BITS_PER_NODE - 2,
            BITS_PER_NODE + 2,
            vec![(4088, 8), (0, 8)],
        ),
        (64, 199, vec![(8, 24)]),
    ] {
        workspace.bytes_mut().fill(0xa5);
        reset(&counts);
        let mut out = [u64::MAX; 16];
        let page = set
            .range(&arena, start, end, &mut out, 2, &mut workspace)
            .unwrap();
        let expected: Vec<_> = present
            .into_iter()
            .filter(|id| (start..end).contains(id))
            .collect();
        assert_eq!(&out[..page.written], expected);
        assert_eq!(page.next, None);
        assert_eq!(page.nodes_read, spans.len());
        assert_spans(&counts, &spans);
    }
    let mut out = [0; 1];
    let page = set
        .range(&arena, 61, 200, &mut out, 1, &mut workspace)
        .unwrap();
    assert_eq!(out, [61]);
    assert_eq!(page.next, Some(62));
    let mut tail = [0; 8];
    let page = set
        .range(&arena, 62, 200, &mut tail, 1, &mut workspace)
        .unwrap();
    assert_eq!(&tail[..page.written], &[63, 64, 199]);
    assert_eq!(page.next, None);
}

#[test]
fn fresh_physical_blocks_skip_reads_but_existing_block_bytes_are_preserved() {
    let (mut arena, counts) = new_arena();
    let mut buffer = crate::NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut set = BitmapSet::new(&mut arena, 32 * BITS_PER_NODE).unwrap();
    reset(&counts);
    assert!(set.insert(&mut arena, 7, &mut workspace).unwrap());
    assert_byte_reads(&counts, 0);
    assert_eq!(counts.borrow().growths, 1);
    assert_eq!(counts.borrow().writes.last().unwrap().1, [0x80]);
    reset(&counts);
    assert!(set.insert(&mut arena, 6, &mut workspace).unwrap());
    assert_byte_reads(&counts, 1);
    assert_eq!(counts.borrow().writes.last().unwrap().1, [0xc0]);
    reset(&counts);
    assert!(
        set.insert(&mut arena, 16 * BITS_PER_NODE + 9, &mut workspace)
            .unwrap()
    );
    assert_byte_reads(&counts, 0);
    assert_eq!(counts.borrow().growths, 1);
    set.retire(&mut arena).unwrap();

    let mut fresh = BitmapSet::new(&mut arena, 16 * BITS_PER_NODE).unwrap();
    reset(&counts);
    assert!(fresh.insert(&mut arena, 0, &mut workspace).unwrap());
    assert_byte_reads(&counts, 0);
    assert_eq!(counts.borrow().growths, 0);
    assert_eq!(
        counts.borrow().writes.len(),
        17,
        "16 zero nodes plus one changed byte"
    );
    assert!(!fresh.contains(&arena, 6, &mut workspace).unwrap());
    assert!(!fresh.contains(&arena, 7, &mut workspace).unwrap());
    assert!(!fresh.contains(&arena, 9, &mut workspace).unwrap());

    assert!(
        fresh
            .insert(&mut arena, BITS_PER_NODE + 17, &mut workspace)
            .unwrap()
    );
    // Collection truncation rounds to whole blocks and does not clear a
    // retained partial block. Do not mistake its unused nodes for new storage.
    fresh.nodes.truncate_nodes(&mut arena, 1).unwrap();
    reset(&counts);
    assert!(
        fresh
            .insert(&mut arena, BITS_PER_NODE + 18, &mut workspace)
            .unwrap()
    );
    assert_byte_reads(&counts, 1);
    assert!(
        fresh
            .contains(&arena, BITS_PER_NODE + 17, &mut workspace)
            .unwrap()
    );
}

#[test]
fn unallocated_tail_is_absent_and_all_accesses_validate_the_root() {
    let (mut arena, counts) = new_arena();
    let mut set = BitmapSet::new(&mut arena, u64::MAX).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    set.insert(&mut arena, 1, &mut workspace).unwrap();
    reset(&counts);
    assert!(!set.contains(&arena, u64::MAX - 1, &mut workspace).unwrap());
    assert!(
        !set.remove(&mut arena, u64::MAX - 1, &mut workspace)
            .unwrap()
    );
    let mut out = [0; 2];
    assert_eq!(
        set.range(
            &arena,
            16 * BITS_PER_NODE,
            u64::MAX,
            &mut out,
            1,
            &mut workspace
        )
        .unwrap(),
        RangePage {
            written: 0,
            nodes_read: 0,
            next: None
        }
    );
    assert_node_reads(&counts, 0);
    let (other, _) = new_arena();
    assert!(set.contains(&other, u64::MAX, &mut workspace).is_err());
    assert!(
        set.contains_grouped(&other, &[], &mut [], &mut workspace)
            .is_err()
    );
    assert!(
        set.range(&other, 0, 0, &mut out, 1, &mut workspace)
            .is_err()
    );
}

#[test]
fn shared_workspace_never_confuses_collection_or_retired_block_contents() {
    let (mut arena, _) = new_arena();
    let mut left = BitmapSet::new(&mut arena, 100).unwrap();
    let mut right = BitmapSet::new(&mut arena, 100).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    left.insert(&mut arena, 7, &mut workspace).unwrap();
    right.insert(&mut arena, 8, &mut workspace).unwrap();
    for _ in 0..3 {
        assert!(left.contains(&arena, 7, &mut workspace).unwrap());
        assert!(!right.contains(&arena, 7, &mut workspace).unwrap());
        assert!(right.contains(&arena, 8, &mut workspace).unwrap());
        assert!(!left.contains(&arena, 8, &mut workspace).unwrap());
    }
    left.retire(&mut arena).unwrap();
    let mut fresh = BitmapSet::new(&mut arena, 100).unwrap();
    fresh.insert(&mut arena, 9, &mut workspace).unwrap();
    assert!(!fresh.contains(&arena, 7, &mut workspace).unwrap());
    assert!(right.contains(&arena, 8, &mut workspace).unwrap());
}

fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn randomized_operations_and_bounded_ranges_match_the_exact_set_model() {
    let (mut arena, _) = new_arena();
    let bound = BITS_PER_NODE * 19 + 5;
    let mut set = BitmapSet::new(&mut arena, bound).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut model = BTreeSet::new();
    let mut seed = 0x120b_cafe_8844_0191;
    for step in 0..12_000 {
        let id = random(&mut seed) % (bound + 17);
        match random(&mut seed) % 3 {
            0 if id >= bound => assert_eq!(
                set.insert(&mut arena, id, &mut workspace),
                Err(Error::Bounds)
            ),
            0 => assert_eq!(
                set.insert(&mut arena, id, &mut workspace).unwrap(),
                model.insert(id)
            ),
            1 => assert_eq!(
                set.remove(&mut arena, id, &mut workspace).unwrap(),
                model.remove(&id)
            ),
            _ => assert_eq!(
                set.contains(&arena, id, &mut workspace).unwrap(),
                model.contains(&id)
            ),
        }
        assert_eq!(set.len(), model.len() as u64);
        if step % 79 == 0 {
            let mut ids: Vec<_> = (0..48).map(|_| random(&mut seed) % (bound + 17)).collect();
            ids.sort_unstable();
            let mut found = vec![false; ids.len()];
            set.contains_grouped(&arena, &ids, &mut found, &mut workspace)
                .unwrap();
            assert_eq!(
                found,
                ids.iter().map(|id| model.contains(id)).collect::<Vec<_>>()
            );
            let mut start = random(&mut seed) % (bound + 1);
            let end = start + random(&mut seed) % (bound - start + 1);
            let expected: Vec<_> = model.range(start..end).copied().collect();
            let mut got = Vec::new();
            loop {
                let mut out = [0; 7];
                let page = set
                    .range(&arena, start, end, &mut out, 2, &mut workspace)
                    .unwrap();
                assert!(page.written <= 7 && page.nodes_read <= 2);
                got.extend_from_slice(&out[..page.written]);
                let Some(next) = page.next else { break };
                assert!(next > start);
                start = next;
            }
            assert_eq!(got, expected);
        }
    }
}
