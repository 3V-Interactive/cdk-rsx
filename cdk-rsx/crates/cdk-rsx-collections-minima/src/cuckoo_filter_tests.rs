use super::*;
use crate::hash::xxh64;
use crate::{Arena, BLOCK_BYTES, FixedBytes, FixedText, NodeBuffer};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, collections::BTreeMap, collections::BTreeSet, rc::Rc};

#[derive(Default, Debug)]
struct Counts {
    reads: Vec<(u64, usize)>,
    writes: Vec<(u64, usize)>,
    growths: usize,
    fail_read: Option<usize>,
    read_after_write: bool,
}
struct Counted {
    memory: VecMemory,
    counts: Rc<RefCell<Counts>>,
}
// SAFETY: the wrapper exclusively owns VecMemory and shares only counters.
unsafe impl Memory for Counted {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        self.counts.borrow_mut().growths += 1;
        self.memory.grow_to(bytes)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let mut counts = self.counts.borrow_mut();
        counts.read_after_write |= !counts.writes.is_empty();
        counts.reads.push((at, out.len()));
        if counts.fail_read == Some(counts.reads.len()) {
            return Err(Error::InvalidInput("injected cuckoo read"));
        }
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.counts.borrow_mut().writes.push((at, bytes.len()));
        self.memory.write(at, bytes)
    }
}
fn counted() -> (Arena<Counted>, Rc<RefCell<Counts>>) {
    let counts = Rc::new(RefCell::new(Counts::default()));
    let arena = Arena::format(Counted {
        memory: VecMemory::new(),
        counts: counts.clone(),
    })
    .unwrap();
    reset(&counts);
    (arena, counts)
}
fn reset(counts: &RefCell<Counts>) {
    *counts.borrow_mut() = Counts::default();
}
fn image(arena: &Arena<Counted>) -> Vec<u8> {
    arena.with_memory(|memory| {
        let mut bytes = vec![0; memory.memory.len() as usize];
        memory.memory.read(0, &mut bytes).unwrap();
        bytes
    })
}
fn control<K: FixedKey>(filter: &CuckooFilter<K>) -> (u64, u64, u32, usize, crate::CollectionId) {
    (
        filter.len,
        filter.seed,
        filter.buckets,
        filter.nodes.block_count(),
        filter.nodes.identity(),
    )
}
fn payload<K: FixedKey>(filter: &CuckooFilter<K>, storage: &dyn Storage) -> Vec<[u16; ENTRIES]> {
    if filter.nodes.block_count() == 0 {
        return vec![[0; ENTRIES]; filter.buckets as usize];
    }
    let mut bytes = vec![0; filter.payload_bytes() as usize];
    filter.nodes.read_at(storage, 0, &mut bytes).unwrap();
    bytes
        .chunks_exact(BUCKET_BYTES)
        .map(decode_bucket)
        .collect()
}
fn identity(probe: Probe) -> (u16, u32, u32) {
    (
        probe.fingerprint,
        probe.first.min(probe.second),
        probe.first.max(probe.second),
    )
}

// Independent invariant model: exact keys imply a multiset of fingerprint /
// unordered candidate-pair identities. This checks ownership and multiplicity
// without predicting the implementation's placements or search order.
fn assert_model(
    filter: &CuckooFilter<u64>,
    arena: &Arena<Counted>,
    exact: &BTreeSet<u64>,
    workspace: &mut Workspace,
) {
    let mut expected = BTreeMap::new();
    for key in exact {
        *expected
            .entry(identity(filter.probe(key, workspace)))
            .or_insert(0usize) += 1;
        assert!(
            filter.may_contain(arena, key, workspace).unwrap(),
            "lost key {key}"
        );
    }
    let mut actual = BTreeMap::new();
    for (bucket, entries) in payload(filter, arena).into_iter().enumerate() {
        for fingerprint in entries.into_iter().filter(|entry| *entry != 0) {
            let alternate = filter.alternate(bucket as u32, fingerprint);
            let pair = (
                fingerprint,
                (bucket as u32).min(alternate),
                (bucket as u32).max(alternate),
            );
            *actual.entry(pair).or_insert(0usize) += 1;
        }
    }
    assert_eq!(actual, expected);
    assert_eq!(filter.len(), exact.len() as u64);
}

#[test]
fn geometry_is_power_of_two_lazy_and_retained_control_is_admitted() {
    fn admitted<T: NyxusData>() {}
    admitted::<CuckooFilter<FixedBytes<4096>>>();
    assert_eq!(
        core::mem::size_of::<CuckooFilter<u64>>(),
        core::mem::size_of::<CuckooFilter<FixedBytes<4096>>>()
    );
    assert_ne!(
        CuckooFilter::<u64>::CONTRACT,
        CuckooFilter::<FixedBytes<8>>::CONTRACT
    );
    let (mut arena, counts) = counted();
    for size in [0, 3, 511, 513, u32::MAX] {
        assert!(matches!(
            CuckooFilter::<u64>::new(&mut arena, size, 7),
            Err(Error::InvalidInput("cuckoo power-of-two bucket count"))
        ));
    }
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 16_384, 7).unwrap();
    assert_eq!(filter.bucket_count(), 16_384);
    assert_eq!(filter.capacity(), 65_536);
    assert_eq!(filter.payload_bytes(), 131_072);
    assert_eq!(filter.seed(), 7);
    assert_eq!(filter.len(), 0);
    assert!(filter.is_empty());
    assert_eq!(filter.block_count(), 0);
    assert!(!filter.may_contain(&arena, &1, &mut workspace).unwrap());
    assert!(
        !filter
            .remove_known_present(&mut arena, &1, &mut workspace)
            .unwrap()
    );
    assert!(counts.borrow().reads.is_empty());
    assert!(counts.borrow().writes.is_empty());
    assert_eq!(counts.borrow().growths, 0);
    assert_eq!(
        filter.try_insert(&mut arena, &1, &mut workspace).unwrap(),
        CuckooInsert::Inserted
    );
    assert_eq!(filter.block_count(), 2);
    assert_eq!(arena.root().allocated_blocks(), 2);
    assert_eq!(counts.borrow().writes.len(), 1);
    assert_eq!(counts.borrow().writes[0].1, 2);
    let largest = CuckooFilter::<u64>::new(&mut arena, 1 << 31, u64::MAX).unwrap();
    assert_eq!(largest.block_count(), 0);
    for key in [0, 1, u64::MAX] {
        let probe = largest.probe(&key, &mut workspace);
        assert!(probe.first < 1 << 31 && probe.second < 1 << 31);
    }
}

#[test]
fn fingerprints_and_candidate_buckets_match_official_xxh64_c_reference() {
    // Independent xxHash v0.8.3 C reference plus explicit LE/mask formulas.
    // Oracle source/header/output are preserved in results/cuckoo/oracle.
    let (mut arena, _) = counted();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for (seed, key, fingerprint, first, second) in [
        (0, 0, 7099, 717, 48),
        (0, 1, 39317, 791, 789),
        (0, 2, 11696, 576, 704),
        (0, 7, 58453, 320, 419),
        (0, 42, 17235, 111, 767),
        (0, 12345678, 17708, 667, 573),
        (0, u64::MAX, 50889, 685, 513),
        (1, 0, 4367, 765, 785),
        (1, 42, 23891, 848, 714),
        (0x123456789abcdef0, 0, 32932, 730, 267),
        (0x123456789abcdef0, 42, 57954, 218, 559),
        (0x123456789abcdef0, u64::MAX, 10249, 227, 1017),
        (0, 90864, 1, 226, 613),
    ] {
        let filter = CuckooFilter::<u64>::new(&mut arena, 1024, seed).unwrap();
        let probe = filter.probe(&key, &mut workspace);
        assert_eq!(
            (probe.fingerprint, probe.first, probe.second),
            (fingerprint, first, second)
        );
    }
    assert_eq!(xxh64(&90864u64.to_le_bytes(), 0) as u16, 0);
    let mut filter = CuckooFilter::new(&mut arena, 1024, 0).unwrap();
    assert_eq!(
        filter
            .try_insert(&mut arena, &90864u64, &mut workspace)
            .unwrap(),
        CuckooInsert::Inserted
    );
    assert!(filter.may_contain(&arena, &90864, &mut workspace).unwrap());
    assert!(
        filter
            .remove_known_present(&mut arena, &90864, &mut workspace)
            .unwrap()
    );
    assert!(
        payload(&filter, &arena)
            .iter()
            .all(|bucket| *bucket == [0; ENTRIES])
    );
}

#[test]
fn alternate_is_an_involution_for_every_fingerprint_and_geometry_edges() {
    let (mut arena, _) = counted();
    for buckets in [1, 2, 512, 1024, 1 << 31] {
        for seed in [0, 1, u64::MAX] {
            let filter = CuckooFilter::<u64>::new(&mut arena, buckets, seed).unwrap();
            for fingerprint in 1..=u16::MAX {
                let bucket = u32::from(fingerprint) & (buckets - 1);
                let alternate = filter.alternate(bucket, fingerprint);
                assert!(alternate < buckets);
                assert_eq!(filter.alternate(alternate, fingerprint), bucket);
            }
        }
    }
}

#[test]
fn exact_visited_index_preserves_linear_scan_enqueue_order_and_probe_cap() {
    let (mut arena, _) = counted();
    let mut random = 0x6a09_e667_f3bc_c909u64;
    for buckets in [1, 2, 16, 128, 8192, 1 << 31] {
        for seed in [0, 73, u64::MAX] {
            let filter = CuckooFilter::<u64>::new(&mut arena, buckets, seed).unwrap();
            let mut actual = [Visit::EMPTY; MAX_BUCKET_PROBES];
            actual[0] = Visit::root(0, 13);
            let roots = if buckets == 1 { 1 } else { 2 };
            if roots == 2 {
                actual[1] = Visit::root(buckets - 1, 13);
            }
            let mut expected = actual;
            let mut visited = VisitedBuckets::new();
            for visit in &actual[..roots] {
                assert!(visited.insert(visit.bucket));
            }
            let mut actual_queued = roots;
            let mut expected_queued = roots;
            let mut parent = 0;
            while parent < actual_queued {
                let entries = core::array::from_fn(|_| {
                    random ^= random << 13;
                    random ^= random >> 7;
                    random ^= random << 17;
                    (random as u16).max(1)
                });
                filter.enqueue(
                    &mut actual,
                    &mut visited,
                    &mut actual_queued,
                    parent,
                    entries,
                );
                // The former exact linear scan is an independent order oracle.
                for (slot, fingerprint) in entries.into_iter().enumerate() {
                    if expected_queued == MAX_BUCKET_PROBES {
                        break;
                    }
                    let bucket = filter.alternate(expected[parent].bucket, fingerprint);
                    if expected[..expected_queued]
                        .iter()
                        .any(|visit| visit.bucket == bucket)
                    {
                        continue;
                    }
                    expected[expected_queued] = Visit {
                        bucket,
                        fingerprint,
                        parent: parent as u8,
                        parent_slot: slot as u8,
                    };
                    expected_queued += 1;
                }
                assert_eq!(actual_queued, expected_queued);
                for (actual, expected) in actual[..actual_queued]
                    .iter()
                    .zip(&expected[..expected_queued])
                {
                    assert_eq!(
                        (
                            actual.bucket,
                            actual.fingerprint,
                            actual.parent,
                            actual.parent_slot
                        ),
                        (
                            expected.bucket,
                            expected.fingerprint,
                            expected.parent,
                            expected.parent_slot
                        )
                    );
                }
                assert!(actual_queued <= MAX_BUCKET_PROBES);
                parent += 1;
            }
        }
    }
}

#[test]
fn one_page_snapshots_preserve_reference_bfs_admission_and_every_payload_byte() {
    // Independent Vec/linear-membership BFS, including the original root,
    // slot and queue order. No production Visit or visited-index machinery.
    fn insert(
        buckets: &mut [[u16; 4]],
        probe: Probe,
        alternate: impl Fn(u32, u16) -> u32,
    ) -> CuckooInsert {
        let mut queue = vec![(probe.first, probe.fingerprint, None::<(usize, usize)>)];
        if probe.second != probe.first {
            queue.push((probe.second, probe.fingerprint, None));
        }
        let roots = queue.len();
        for &(bucket, fingerprint, _) in &queue {
            if let Some(slot) = buckets[bucket as usize]
                .iter()
                .position(|&entry| entry == 0)
            {
                buckets[bucket as usize][slot] = fingerprint;
                return CuckooInsert::Inserted;
            }
        }
        let mut next = 0;
        while next < queue.len() {
            let entries = buckets[queue[next].0 as usize];
            if next >= roots {
                if let Some(mut slot) = entries.iter().position(|&entry| entry == 0) {
                    let mut current = next;
                    loop {
                        let (bucket, fingerprint, parent) = queue[current];
                        buckets[bucket as usize][slot] = fingerprint;
                        let Some((parent, parent_slot)) = parent else {
                            break;
                        };
                        current = parent;
                        slot = parent_slot;
                    }
                    return CuckooInsert::Inserted;
                }
            }
            for (slot, fingerprint) in entries.into_iter().enumerate() {
                if queue.len() == 64 {
                    break;
                }
                let bucket = alternate(queue[next].0, fingerprint);
                if !queue.iter().any(|entry| entry.0 == bucket) {
                    queue.push((bucket, fingerprint, Some((next, slot))));
                }
            }
            next += 1;
        }
        CuckooInsert::Full
    }

    for buckets in [1, 2, 16, 128, 512, 1024] {
        for seed in [0, u64::MAX] {
            let mut arena = Arena::format(VecMemory::new()).unwrap();
            let mut filter = CuckooFilter::<u64>::new(&mut arena, buckets, seed).unwrap();
            let mut model = vec![[0; 4]; buckets as usize];
            let mut admitted = Vec::new();
            let mut buffer = NodeBuffer::new();
            let mut workspace = buffer.workspace();
            for index in 0..filter.capacity() + 64 {
                let key = index.wrapping_mul(0x9e37_79b9_7f4a_7c15);
                let probe = filter.probe(&key, &mut workspace);
                let expected = insert(&mut model, probe, |bucket, fingerprint| {
                    filter.alternate(bucket, fingerprint)
                });
                let actual = filter.try_insert(&mut arena, &key, &mut workspace).unwrap();
                assert_eq!(actual, expected, "buckets={buckets} seed={seed} key={key}");
                assert_eq!(payload(&filter, &arena), model);
                if actual == CuckooInsert::Inserted {
                    admitted.push(key);
                }
                assert_eq!(filter.len(), admitted.len() as u64);
            }
            for key in admitted {
                assert!(filter.may_contain(&arena, &key, &mut workspace).unwrap());
            }
        }
    }
}

#[test]
fn lookups_coalesce_same_page_candidates_and_never_read_unrelated_pages() {
    let (mut arena, counts) = counted();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 1024, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert_eq!(
        filter.try_insert(&mut arena, &0, &mut workspace).unwrap(),
        CuckooInsert::Inserted
    );
    for case in 0..3 {
        let key = (1..1_000_000u64)
            .find(|key| {
                let probe = filter.probe(key, &mut workspace);
                match case {
                    0 => probe.first == probe.second,
                    1 => {
                        probe.first != probe.second
                            && probe.first / BUCKETS_PER_NODE == probe.second / BUCKETS_PER_NODE
                    }
                    _ => probe.first / BUCKETS_PER_NODE != probe.second / BUCKETS_PER_NODE,
                }
            })
            .unwrap();
        let probe = filter.probe(&key, &mut workspace);
        reset(&counts);
        filter.may_contain(&arena, &key, &mut workspace).unwrap();
        let counts = counts.borrow();
        if case < 2 {
            assert_eq!(
                counts.reads,
                vec![(
                    BLOCK_BYTES + u64::from(probe.first.min(probe.second)) * 8,
                    (probe.first.abs_diff(probe.second) as usize + 1) * 8
                )]
            );
        } else {
            assert_eq!(
                counts.reads,
                vec![
                    (BLOCK_BYTES + u64::from(probe.first) * 8, 8),
                    (BLOCK_BYTES + u64::from(probe.second) * 8, 8)
                ]
            );
        }
        for (at, len) in &counts.reads {
            assert_eq!(
                at / NODE_BYTES as u64,
                (at + *len as u64 - 1) / NODE_BYTES as u64
            );
        }
        assert!(counts.writes.is_empty());
        assert_eq!(counts.growths, 0);
    }
    let probe = filter.probe(&0, &mut workspace);
    reset(&counts);
    assert!(filter.may_contain(&arena, &0, &mut workspace).unwrap());
    assert_eq!(
        counts.borrow().reads,
        [(BLOCK_BYTES + u64::from(probe.first) * 8, 8)]
    );
    reset(&counts);
    assert!(
        filter
            .remove_known_present(&mut arena, &0, &mut workspace)
            .unwrap()
    );
    assert_eq!(
        counts.borrow().reads,
        [(BLOCK_BYTES + u64::from(probe.first) * 8, 8)]
    );
    assert_eq!(counts.borrow().writes.len(), 1);
    assert_eq!(counts.borrow().writes[0].1, 2);
}

#[test]
fn low_load_insert_reads_only_the_empty_primary_bucket() {
    let (mut arena, counts) = counted();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, BUCKETS_PER_NODE, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert_eq!(
        filter.try_insert(&mut arena, &0, &mut workspace).unwrap(),
        CuckooInsert::Inserted
    );
    let occupied = filter.probe(&0, &mut workspace).first;
    let key = (1..100_000)
        .find(|key| {
            let probe = filter.probe(key, &mut workspace);
            probe.first != occupied && probe.first.abs_diff(probe.second) >= BUCKETS_PER_NODE / 2
        })
        .unwrap();
    let probe = filter.probe(&key, &mut workspace);
    reset(&counts);
    assert_eq!(
        filter.try_insert(&mut arena, &key, &mut workspace).unwrap(),
        CuckooInsert::Inserted
    );
    assert_eq!(
        counts.borrow().reads,
        [(
            BLOCK_BYTES + u64::from(probe.first) * BUCKET_BYTES as u64,
            BUCKET_BYTES
        )]
    );
    assert_eq!(counts.borrow().writes.len(), 1);
    assert_eq!(counts.borrow().writes[0].1, 2);
    assert_model(
        &filter,
        &arena,
        &[0, key].into_iter().collect(),
        &mut workspace,
    );
}

#[test]
fn exact_set_model_preserves_all_members_after_every_insert_remove_and_full() {
    let (mut arena, counts) = counted();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 64, 19).unwrap();
    let mut exact = BTreeSet::new();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut full = 0;
    let mut relocations = 0;
    for step in 0..1000u64 {
        if step % 5 == 4 && !exact.is_empty() {
            let index = step as usize % exact.len();
            let key = *exact.iter().nth(index).unwrap();
            assert!(
                filter
                    .remove_known_present(&mut arena, &key, &mut workspace)
                    .unwrap()
            );
            exact.remove(&key);
        } else {
            let key = step.wrapping_mul(0x9e3779b185ebca87);
            let before = image(&arena);
            let before_control = control(&filter);
            let before_blocks = arena.root().allocated_blocks();
            reset(&counts);
            match filter.try_insert(&mut arena, &key, &mut workspace).unwrap() {
                CuckooInsert::Inserted => {
                    exact.insert(key);
                    relocations += usize::from(counts.borrow().writes.len() > 1);
                    assert!(!counts.borrow().read_after_write);
                }
                CuckooInsert::Full => {
                    full += 1;
                    assert_eq!(image(&arena), before);
                    assert_eq!(control(&filter), before_control);
                    assert_eq!(arena.root().allocated_blocks(), before_blocks);
                    assert!(counts.borrow().writes.is_empty());
                    assert_eq!(counts.borrow().growths, 0);
                }
            }
            assert!(counts.borrow().reads.len() <= MAX_BUCKET_PROBES);
        }
        assert_model(&filter, &arena, &exact, &mut workspace);
    }
    assert!(
        full > 0 && relocations > 0,
        "full={full} relocations={relocations}"
    );
}

#[test]
fn relocation_can_move_an_existing_secondary_resident_using_its_own_fingerprint() {
    let (mut arena, counts) = counted();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 128, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut exact = BTreeSet::new();
    let mut moved_secondary = false;
    for key in 0..2000u64 {
        let before = payload(&filter, &arena);
        reset(&counts);
        if filter.try_insert(&mut arena, &key, &mut workspace).unwrap() == CuckooInsert::Full {
            continue;
        }
        assert!(!counts.borrow().read_after_write);
        let after = payload(&filter, &arena);
        for resident in &exact {
            let probe = filter.probe(resident, &mut workspace);
            if probe.first != probe.second
                && before[probe.second as usize].contains(&probe.fingerprint)
                && !after[probe.second as usize].contains(&probe.fingerprint)
            {
                assert!(after[probe.first as usize].contains(&probe.fingerprint));
                moved_secondary = true;
            }
        }
        exact.insert(key);
        assert_model(&filter, &arena, &exact, &mut workspace);
        if moved_secondary {
            break;
        }
    }
    assert!(moved_secondary);
}

#[test]
fn colliding_keys_keep_multiplicity_and_filter_positives_never_authorize_deletion() {
    let (mut arena, _) = counted();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 8, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut seen = BTreeMap::new();
    let (first, second) = (0..1_000_000u64)
        .find_map(|key| {
            let previous = seen.insert(identity(filter.probe(&key, &mut workspace)), key);
            previous.map(|previous| (previous, key))
        })
        .unwrap();
    let mut exact = BTreeSet::new();
    assert_eq!(
        filter
            .try_insert(&mut arena, &first, &mut workspace)
            .unwrap(),
        CuckooInsert::Inserted
    );
    exact.insert(first);
    assert!(filter.may_contain(&arena, &second, &mut workspace).unwrap());
    assert!(
        !exact.contains(&second),
        "positive must not suppress distinct insertion"
    );
    assert_eq!(
        filter
            .try_insert(&mut arena, &second, &mut workspace)
            .unwrap(),
        CuckooInsert::Inserted
    );
    exact.insert(second);
    assert_model(&filter, &arena, &exact, &mut workspace);
    assert!(exact.remove(&first));
    assert!(
        filter
            .remove_known_present(&mut arena, &first, &mut workspace)
            .unwrap()
    );
    assert!(filter.may_contain(&arena, &first, &mut workspace).unwrap());
    assert!(
        !exact.remove(&first),
        "a second removal must be refused by the exact set"
    );
    assert_model(&filter, &arena, &exact, &mut workspace);
    assert!(
        filter
            .remove_known_present(&mut arena, &second, &mut workspace)
            .unwrap()
    );
    exact.remove(&second);
    assert_model(&filter, &arena, &exact, &mut workspace);
}

#[test]
fn full_single_bucket_and_repeated_identity_do_not_drop_fingerprints() {
    let (mut arena, counts) = counted();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 1, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for _ in 0..ENTRIES {
        assert_eq!(
            filter.try_insert(&mut arena, &42, &mut workspace).unwrap(),
            CuckooInsert::Inserted
        );
    }
    let before = image(&arena);
    let before_control = control(&filter);
    reset(&counts);
    assert_eq!(
        filter.try_insert(&mut arena, &42, &mut workspace).unwrap(),
        CuckooInsert::Full
    );
    assert_eq!(image(&arena), before);
    assert_eq!(control(&filter), before_control);
    assert_eq!(counts.borrow().reads.len(), 1);
    assert!(counts.borrow().writes.is_empty());
    for remaining in (0..ENTRIES).rev() {
        assert!(
            filter
                .remove_known_present(&mut arena, &42, &mut workspace)
                .unwrap()
        );
        assert_eq!(
            filter.may_contain(&arena, &42, &mut workspace).unwrap(),
            remaining != 0
        );
    }
}

#[test]
fn saturated_search_reaches_its_probe_bound_without_mutation() {
    let (mut arena, counts) = counted();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 128, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut exact = BTreeSet::new();
    for key in 0..20_000u64 {
        if filter.try_insert(&mut arena, &key, &mut workspace).unwrap() == CuckooInsert::Inserted {
            exact.insert(key);
        }
        if filter.len() == filter.capacity() {
            break;
        }
    }
    assert_eq!(filter.len(), filter.capacity());
    let before = image(&arena);
    let before_control = control(&filter);
    let buckets = payload(&filter, &arena);
    let mut reached_limit = false;
    for key in 30_000..30_100u64 {
        let probe = filter.probe(&key, &mut workspace);
        reset(&counts);
        assert_eq!(
            filter.try_insert(&mut arena, &key, &mut workspace).unwrap(),
            CuckooInsert::Full
        );
        {
            let counts = counts.borrow();
            assert_eq!(counts.reads.len(), 1);
            assert_eq!(counts.reads[0].1, filter.payload_bytes() as usize);
            assert!(counts.writes.is_empty());
            assert_eq!(counts.growths, 0);
        }
        // One stable read now serves the same 64 logical bucket probes. Count
        // the shared search's callback probes independently of stable calls.
        let roots = usize::from(probe.first != probe.second) + 1;
        let mut probes = roots;
        assert!(
            !filter
                .try_relocate_with(
                    &mut arena,
                    probe,
                    [
                        buckets[probe.first as usize],
                        buckets[probe.second as usize]
                    ],
                    roots,
                    |_, bucket| {
                        probes += 1;
                        Ok(buckets[bucket as usize])
                    },
                )
                .unwrap()
        );
        assert!(probes <= MAX_BUCKET_PROBES);
        reached_limit |= probes == MAX_BUCKET_PROBES;
        assert!(counts.borrow().writes.is_empty());
        assert_eq!(control(&filter), before_control);
        assert_eq!(image(&arena), before);
    }
    assert!(reached_limit);
    assert_model(&filter, &arena, &exact, &mut workspace);
}

#[test]
fn read_errors_reject_before_any_mutation_and_foreign_storage_is_rejected() {
    let (mut arena, counts) = counted();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 64, 0).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    assert_eq!(
        filter.try_insert(&mut arena, &1, &mut workspace).unwrap(),
        CuckooInsert::Inserted
    );
    let before = image(&arena);
    let before_control = control(&filter);
    reset(&counts);
    counts.borrow_mut().fail_read = Some(1);
    assert!(matches!(
        filter.try_insert(&mut arena, &2, &mut workspace),
        Err(Error::InvalidInput("injected cuckoo read"))
    ));
    assert_eq!(image(&arena), before);
    assert_eq!(control(&filter), before_control);
    assert!(counts.borrow().writes.is_empty());
    reset(&counts);
    let (mut foreign, foreign_counts) = counted();
    for operation in [
        filter.may_contain(&foreign, &1, &mut workspace),
        filter.remove_known_present(&mut foreign, &1, &mut workspace),
    ] {
        assert!(operation.is_err());
    }
    assert!(filter.try_insert(&mut foreign, &2, &mut workspace).is_err());
    assert!(foreign_counts.borrow().reads.is_empty());
    assert!(foreign_counts.borrow().writes.is_empty());
    assert_eq!(image(&arena), before);
    assert_eq!(control(&filter), before_control);
}

struct FaultStorage<'a> {
    arena: &'a mut Arena<Counted>,
    allocations: usize,
    fail_allocation: Option<usize>,
    writes: usize,
    fail_write: Option<usize>,
}
impl Storage for FaultStorage<'_> {
    fn root(&self) -> crate::Root {
        self.arena.root()
    }
    fn same_root(&self, root: &crate::Root) -> bool {
        self.arena.same_root(root)
    }
    fn allocate(&mut self, owner: crate::CollectionId) -> Result<crate::Block> {
        self.allocations += 1;
        if self.fail_allocation == Some(self.allocations) {
            return Err(Error::Capacity);
        }
        self.arena.allocate(owner)
    }
    fn validate(&self, owner: crate::CollectionId) -> Result<()> {
        self.arena.validate(owner)
    }
    fn read(&self, block: crate::BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        self.arena.read(block, at, out)
    }
    fn write(&mut self, block: crate::BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
        self.writes += 1;
        if self.fail_write == Some(self.writes) {
            return Err(Error::Capacity);
        }
        self.arena.write(block, at, bytes)
    }
    fn read_collection(
        &self,
        block: crate::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.arena.read_collection(block, at, out)
    }
    fn write_collection(
        &mut self,
        block: crate::CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> Result<()> {
        self.writes += 1;
        if self.fail_write == Some(self.writes) {
            return Err(Error::Capacity);
        }
        self.arena.write_collection(block, at, bytes)
    }
}

#[test]
fn partial_allocation_and_late_path_write_failures_abort_instead_of_returning() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let (mut arena, _) = counted();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 16_384, 0).unwrap();
    let mut faulty = FaultStorage {
        arena: &mut arena,
        allocations: 0,
        fail_allocation: Some(2),
        writes: 0,
        fail_write: None,
    };
    let aborted = catch_unwind(AssertUnwindSafe(|| {
        filter.try_insert(&mut faulty, &1, &mut workspace)
    }));
    assert!(aborted.is_err());
    assert_eq!(faulty.allocations, 2);
    drop(filter);
    drop(faulty);

    let (mut arena, _) = counted();
    let mut filter = CuckooFilter::<u64>::new(&mut arena, 64, 0).unwrap();
    for key in 0..200 {
        assert_eq!(
            filter.try_insert(&mut arena, &key, &mut workspace).unwrap(),
            CuckooInsert::Inserted
        );
    }
    let buckets = payload(&filter, &arena);
    let key = (10_000..100_000u64)
        .find(|key| {
            let probe = filter.probe(key, &mut workspace);
            [probe.first, probe.second]
                .iter()
                .all(|index| !buckets[*index as usize].contains(&0))
                && [probe.first, probe.second].iter().any(|index| {
                    buckets[*index as usize].iter().any(|fingerprint| {
                        buckets[filter.alternate(*index, *fingerprint) as usize].contains(&0)
                    })
                })
        })
        .unwrap();
    let mut faulty = FaultStorage {
        arena: &mut arena,
        allocations: 0,
        fail_allocation: None,
        writes: 0,
        fail_write: Some(2),
    };
    let aborted = catch_unwind(AssertUnwindSafe(|| {
        filter.try_insert(&mut faulty, &key, &mut workspace)
    }));
    assert!(aborted.is_err());
    assert_eq!(faulty.writes, 2);
    // Native catch_unwind observes an aborted partial image; IC rollback is a
    // separate actual-canister guarantee, not simulated by this collection.
}

#[test]
fn saved_seed_and_canonical_fixed_keys_survive_provider_reopen_and_block_reuse() {
    let (mut arena, counts) = counted();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let keys = [
        FixedText::<4>::new("abcd").unwrap(),
        FixedText::<4>::new("éé").unwrap(),
    ];
    let mut filter = CuckooFilter::new(&mut arena, 16_384, 0x123456789abcdef0).unwrap();
    for key in &keys {
        assert_eq!(
            filter.try_insert(&mut arena, key, &mut workspace).unwrap(),
            CuckooInsert::Inserted
        );
    }
    let expected_probe = filter.probe(&keys[0], &mut workspace);
    let root = arena.root();
    let memory = arena.into_memory().unwrap();
    let mut reopened = Arena::open(memory, root.clone()).unwrap();
    assert_eq!(filter.seed(), 0x123456789abcdef0);
    assert_eq!(
        identity(filter.probe(&keys[0], &mut workspace)),
        identity(expected_probe)
    );
    for key in &keys {
        assert!(filter.may_contain(&reopened, key, &mut workspace).unwrap());
    }
    let mut neighbor = CuckooFilter::<u64>::new(&mut reopened, 8, 11).unwrap();
    assert_eq!(
        neighbor
            .try_insert(&mut reopened, &91, &mut workspace)
            .unwrap(),
        CuckooInsert::Inserted
    );
    filter.retire(&mut reopened).unwrap();
    assert_eq!(root.allocated_blocks(), 1);
    reset(&counts);
    let mut replacement = CuckooFilter::<u64>::new(&mut reopened, 8, 0).unwrap();
    assert_eq!(
        replacement
            .try_insert(&mut reopened, &92, &mut workspace)
            .unwrap(),
        CuckooInsert::Inserted
    );
    assert_eq!(root.allocated_blocks(), 2);
    assert_eq!(
        payload(&replacement, &reopened)
            .iter()
            .flatten()
            .filter(|entry| **entry != 0)
            .count(),
        1
    );
    assert!(
        neighbor
            .may_contain(&reopened, &91, &mut workspace)
            .unwrap()
    );
    drop(replacement);
    drop(neighbor);
    assert_eq!(root.allocated_blocks(), 0);
}

#[test]
#[ignore = "native byte-traffic screen; no IC cost claim"]
fn native_construction_and_probe_screen() {
    println!(
        "kind,seed,entries,capacity,load,reads,read_bytes,writes,write_bytes,max_reads,false_positives,native_micros"
    );
    for seed in [0, 1, 0x123456789abcdef0, u64::MAX] {
        let (mut arena, counts) = counted();
        let mut filter = CuckooFilter::<u64>::new(&mut arena, 32_768, seed).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut reads = 0usize;
        let mut read_bytes = 0usize;
        let mut writes = 0usize;
        let mut write_bytes = 0usize;
        let mut max_reads = 0usize;
        let mut milestones = [50, 76, 80, 90, 95].into_iter().peekable();
        let start = std::time::Instant::now();
        loop {
            let key = filter.len() * 2 + 2;
            let before_control = control(&filter);
            reset(&counts);
            let outcome = filter.try_insert(&mut arena, &key, &mut workspace).unwrap();
            let observed = counts.borrow();
            reads += observed.reads.len();
            read_bytes += observed.reads.iter().map(|(_, len)| len).sum::<usize>();
            writes += observed.writes.len();
            write_bytes += observed.writes.iter().map(|(_, len)| len).sum::<usize>();
            max_reads = max_reads.max(observed.reads.len());
            assert!(!observed.read_after_write);
            if outcome == CuckooInsert::Full {
                assert_eq!(control(&filter), before_control);
                assert!(observed.writes.is_empty());
                println!(
                    "full_attempt,{seed},{},{},{:.8},{},{},0,0,{},0,0",
                    filter.len(),
                    filter.capacity(),
                    filter.len() as f64 / filter.capacity() as f64,
                    observed.reads.len(),
                    observed.reads.iter().map(|(_, len)| len).sum::<usize>(),
                    observed.reads.len()
                );
                println!(
                    "first_full,{seed},{},{},{:.8},{reads},{read_bytes},{writes},{write_bytes},{max_reads},0,{}",
                    filter.len(),
                    filter.capacity(),
                    filter.len() as f64 / filter.capacity() as f64,
                    start.elapsed().as_micros()
                );
                break;
            }
            if milestones
                .peek()
                .is_some_and(|percent| filter.len() * 100 >= filter.capacity() * *percent)
            {
                let percent = milestones.next().unwrap();
                println!(
                    "build_{percent},{seed},{},{},{:.8},{reads},{read_bytes},{writes},{write_bytes},{max_reads},0,{}",
                    filter.len(),
                    filter.capacity(),
                    filter.len() as f64 / filter.capacity() as f64,
                    start.elapsed().as_micros()
                );
            }
        }
        for (kind, range) in [
            ("present", 0..filter.len()),
            ("absent", 1_000_000..1_100_000),
        ] {
            reset(&counts);
            let start = std::time::Instant::now();
            let mut positives = 0;
            let probes = range.end - range.start;
            for key in range {
                let key = key * 2 + 2;
                let positive = filter.may_contain(&arena, &key, &mut workspace).unwrap();
                if kind == "present" {
                    assert!(positive, "seed={seed} lost {key}");
                } else {
                    positives += usize::from(positive);
                }
            }
            let observed = counts.borrow();
            let bytes = observed.reads.iter().map(|(_, len)| len).sum::<usize>();
            println!(
                "{kind},{seed},{probes},{},{:.8},{},{bytes},0,0,2,{positives},{}",
                filter.capacity(),
                filter.len() as f64 / filter.capacity() as f64,
                observed.reads.len(),
                start.elapsed().as_micros()
            );
        }
    }
}
