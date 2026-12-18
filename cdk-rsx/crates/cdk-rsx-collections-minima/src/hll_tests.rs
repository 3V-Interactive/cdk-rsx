use super::*;
use crate::hash::xxh64;
use crate::{Arena, BLOCK_BYTES, FixedBytes, NodeBuffer};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Access {
    Read(u64, usize),
    Write(u64, usize),
    Grow(u64),
}

#[derive(Default)]
struct Observation {
    accesses: Vec<Access>,
    fail_read_at: Option<u64>,
}

struct Counted {
    memory: VecMemory,
    observation: Rc<RefCell<Observation>>,
}

fn counted() -> (Arena<Counted>, Rc<RefCell<Observation>>) {
    let observation = Rc::new(RefCell::new(Observation::default()));
    let arena = Arena::format(Counted {
        memory: VecMemory::new(),
        observation: observation.clone(),
    })
    .unwrap();
    observation.borrow_mut().accesses.clear();
    (arena, observation)
}

// SAFETY: the wrapper uniquely owns its bytes, forwards bounds/growth, and
// shares only diagnostic counters. Injected failure never aliases byte access.
unsafe impl Memory for Counted {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        self.observation
            .borrow_mut()
            .accesses
            .push(Access::Grow(bytes));
        self.memory.grow_to(bytes)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let mut observation = self.observation.borrow_mut();
        observation.accesses.push(Access::Read(at, out.len()));
        if observation.fail_read_at == Some(at) {
            return Err(Error::InvalidInput("injected HLL read"));
        }
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.observation
            .borrow_mut()
            .accesses
            .push(Access::Write(at, bytes.len()));
        self.memory.write(at, bytes)
    }
}

fn fill<const P: u8>(
    hll: &mut MinimaHll<u64, P>,
    storage: &mut dyn Storage,
    range: core::ops::Range<u64>,
    workspace: &mut Workspace<'_>,
) {
    let mut start = range.start;
    while start < range.end {
        let end = range.end.min(start + HLL_MAX_BATCH_KEYS as u64);
        let keys: Vec<_> = (start..end).collect();
        hll.observe_many(storage, &keys, workspace).unwrap();
        start = end;
    }
}

fn registers<K: FixedKey, const P: u8>(hll: &MinimaHll<K, P>, storage: &dyn Storage) -> Vec<u8> {
    let mut bytes = vec![0; MinimaHll::<K, P>::REGISTER_COUNT];
    if hll.allocated_blocks() != 0 {
        hll.collection.read_at(storage, 0, &mut bytes).unwrap();
    }
    bytes
}

fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
    })
}

fn batch_spans<const P: u8>(keys: &[u64]) -> Vec<(u64, usize)> {
    let mut bounds = std::collections::BTreeMap::<usize, (usize, usize)>::new();
    for key in keys {
        let (register, _) = MinimaHll::<u64, P>::split_hash(xxh64(&key.to_le_bytes(), 0));
        let register = usize::from(register);
        bounds
            .entry(register / NODE_BYTES)
            .and_modify(|(first, last)| {
                *first = (*first).min(register);
                *last = (*last).max(register);
            })
            .or_insert((register, register));
    }
    bounds
        .into_values()
        .map(|(first, last)| (BLOCK_BYTES + first as u64, last - first + 1))
        .collect()
}

fn keys_at_registers<const P: u8>(registers: &[u16]) -> Vec<u64> {
    let mut keys = std::collections::BTreeMap::<u16, u64>::new();
    let mut next = 0u64;
    while keys.len() < registers.len() {
        let (register, _) = MinimaHll::<u64, P>::split_hash(xxh64(&next.to_le_bytes(), 0));
        if registers.contains(&register) {
            keys.entry(register).or_insert(next);
        }
        next += 1;
    }
    registers.iter().map(|register| keys[register]).collect()
}

#[test]
fn requested_geometry_is_dense_lazy_and_nominal_error_is_statistical() {
    fn geometry<const P: u8>(bytes: usize, pages: usize, nominal: f64) {
        let (mut arena, observed) = counted();
        let mut hll = MinimaHll::<u64, P>::new(&mut arena, 41).unwrap();
        assert_eq!(MinimaHll::<u64, P>::REGISTER_COUNT, bytes);
        assert_eq!(MinimaHll::<u64, P>::PAGE_COUNT, pages);
        assert_eq!(MinimaHll::<u64, P>::nominal_relative_error(), nominal);
        assert_eq!(hll.seed(), 41);
        assert_eq!(arena.root().allocated_blocks(), 0);
        let mut buffer = NodeBuffer::new();
        let mut workspace = Workspace::borrowed(&mut buffer);
        let estimate = hll.estimate(&arena, &mut workspace).unwrap();
        assert_eq!(estimate.estimate, 0.0);
        assert_eq!(estimate.zero_registers as usize, bytes);
        assert_eq!(estimate.status, HllEstimateStatus::Estimated);
        assert!(observed.borrow().accesses.is_empty());
        hll.observe(&mut arena, &7, &mut workspace).unwrap();
        assert_eq!(hll.allocated_blocks(), 1);
        assert_eq!(arena.root().allocated_blocks(), 1);
        observed.borrow_mut().accesses.clear();
        hll.estimate(&arena, &mut workspace).unwrap();
        assert_eq!(
            observed.borrow().accesses,
            (0..pages)
                .map(|page| Access::Read(BLOCK_BYTES + (page * NODE_BYTES) as u64, NODE_BYTES))
                .collect::<Vec<_>>()
        );
    }
    geometry::<12>(4096, 1, 0.01625);
    geometry::<14>(16384, 4, 0.008125);
    geometry::<16>(65536, 16, 0.0040625);
    assert_eq!(core::mem::size_of::<HllBatchEntry>(), 4);
    assert_ne!(
        MinimaHll::<u64, 12>::CONTRACT,
        MinimaHll::<u64, 14>::CONTRACT
    );
    assert_ne!(
        MinimaHll::<u64, 12>::CONTRACT,
        MinimaHll::<FixedBytes<8>, 12>::CONTRACT
    );
}

#[test]
fn estimate_matches_independent_histograms_and_rejects_every_corrupt_rank() {
    fn check<const P: u8>() {
        let mut expected = [0u32; 66];
        let bytes: Vec<_> = (0..MinimaHll::<u64, P>::REGISTER_COUNT)
            .map(|index| ((index * 71 + index / 7) % usize::from(66 - P)) as u8)
            .inspect(|&rank| expected[usize::from(rank)] += 1)
            .collect();
        let (mut arena, _) = counted();
        let mut hll = MinimaHll::<u64, P>::new(&mut arena, 0).unwrap();
        hll.collection
            .ensure_nodes(&mut arena, MinimaHll::<u64, P>::PAGE_COUNT as u64)
            .unwrap();
        hll.collection.write_at(&mut arena, 0, &bytes).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        assert_eq!(
            hll.estimate(&arena, &mut workspace).unwrap(),
            MinimaHll::<u64, P>::estimate_counts(&expected)
        );
        for invalid in MinimaHll::<u64, P>::MAX_RANK + 1..=u8::MAX {
            for lane in 0..4 {
                hll.collection
                    .write_at(&mut arena, lane as u64, &[invalid])
                    .unwrap();
                assert_eq!(
                    hll.estimate(&arena, &mut workspace),
                    Err(Error::Corrupt("HLL register rank"))
                );
                hll.collection
                    .write_at(&mut arena, lane as u64, &[bytes[lane]])
                    .unwrap();
            }
        }
    }
    check::<8>();
    check::<9>();
    check::<10>();
    check::<11>();
    check::<12>();
    check::<13>();
    check::<14>();
    check::<15>();
    check::<16>();
}

#[test]
fn estimate_rejects_a_corrupt_page_before_attempting_a_later_failing_read() {
    let (mut arena, observed) = counted();
    let mut hll = MinimaHll::<u64, 16>::new(&mut arena, 0).unwrap();
    hll.collection.ensure_nodes(&mut arena, 16).unwrap();
    hll.collection
        .write_at(
            &mut arena,
            (NODE_BYTES - 1) as u64,
            &[MinimaHll::<u64, 16>::MAX_RANK + 1],
        )
        .unwrap();
    let mut buffer = NodeBuffer::new();
    observed.borrow_mut().accesses.clear();
    observed.borrow_mut().fail_read_at = Some(BLOCK_BYTES + NODE_BYTES as u64);
    assert_eq!(
        hll.estimate(&arena, &mut buffer.workspace()),
        Err(Error::Corrupt("HLL register rank"))
    );
    assert_eq!(
        observed.borrow().accesses,
        vec![Access::Read(BLOCK_BYTES, NODE_BYTES)]
    );
    hll.collection
        .write_at(&mut arena, (NODE_BYTES - 1) as u64, &[0])
        .unwrap();
    observed.borrow_mut().accesses.clear();
    assert_eq!(
        hll.estimate(&arena, &mut buffer.workspace()),
        Err(Error::InvalidInput("injected HLL read"))
    );
    assert_eq!(
        observed.borrow().accesses,
        vec![
            Access::Read(BLOCK_BYTES, NODE_BYTES),
            Access::Read(BLOCK_BYTES + NODE_BYTES as u64, NODE_BYTES),
        ]
    );
}

#[test]
fn scalar_uses_one_byte_and_repeated_keys_never_write_again() {
    let (mut arena, observed) = counted();
    let mut hll = MinimaHll::<u64>::new(&mut arena, 0).unwrap();
    let mut narrow = [0; 8];
    // Official XXH64-v0.8.3: hash(0u64 LE, seed=0) = 34c96acdcadb1bbb.
    // Its high 12 bits select 0x34c; the following bit is one, hence rank 1.
    assert!(
        hll.observe_with_scratch(&mut arena, &0, &mut narrow)
            .unwrap()
    );
    assert_eq!(
        observed.borrow().accesses,
        vec![
            Access::Grow(2 * BLOCK_BYTES),
            Access::Write(BLOCK_BYTES + 0x34c, 1)
        ]
    );
    observed.borrow_mut().accesses.clear();
    assert!(
        !hll.observe_with_scratch(&mut arena, &0, &mut narrow)
            .unwrap()
    );
    assert_eq!(
        observed.borrow().accesses,
        vec![Access::Read(BLOCK_BYTES + 0x34c, 1)]
    );
    observed.borrow_mut().accesses.clear();
    assert_eq!(
        hll.observe_with_scratch(&mut arena, &1, &mut [0; 7])
            .unwrap_err(),
        Error::Bounds
    );
    assert!(observed.borrow().accesses.is_empty());
    assert_eq!(MinimaHll::<u64>::split_hash(0), (0, 53));
    assert_eq!(
        MinimaHll::<u64>::split_hash(0xfff0_0000_0000_0000),
        (4095, 53)
    );
    assert_eq!(
        MinimaHll::<u64>::split_hash(0xfff0_0000_0000_0001),
        (4095, 52)
    );
    assert_eq!(
        MinimaHll::<u64>::split_hash(0xfff8_0000_0000_0000),
        (4095, 1)
    );
}

#[test]
fn empty_key_domain_uses_one_byte_scalar_scratch() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut hll = MinimaHll::<()>::new(&mut arena, 0).unwrap();
    assert!(hll.observe_with_scratch(&mut arena, &(), &mut [0]).unwrap());
    assert!(!hll.observe_with_scratch(&mut arena, &(), &mut [0]).unwrap());
    assert!(hll.observe_with_scratch(&mut arena, &(), &mut []).is_err());
}

#[test]
fn batches_fetch_each_touched_page_once_and_only_write_changed_pages() {
    let (mut arena, observed) = counted();
    let mut hll = MinimaHll::<u64, 16>::new(&mut arena, 0).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let keys: Vec<_> = (0..4096).collect();
    let spans = batch_spans::<16>(&keys);
    let mut entries = vec![HllBatchEntry::default(); keys.len() + 1];
    entries[keys.len()] = HllBatchEntry {
        register: 123,
        rank: 7,
    };
    let stats = hll
        .observe_many_with_scratch(&mut arena, &keys, &mut entries, &mut workspace)
        .unwrap();
    assert_eq!(stats.observations, 4096);
    assert_eq!(stats.pages_read, 0);
    assert_eq!(stats.pages_written, 16);
    assert_eq!(entries[keys.len()].register, 123);
    assert_eq!(entries[keys.len()].rank, 7);
    {
        let observation = observed.borrow();
        assert_eq!(observation.accesses[0], Access::Grow(2 * BLOCK_BYTES));
        for (page, &(at, len)) in spans.iter().enumerate() {
            assert_eq!(observation.accesses[1 + page], Access::Write(at, len));
        }
    }
    observed.borrow_mut().accesses.clear();
    let stats = hll.observe_many(&mut arena, &keys, &mut workspace).unwrap();
    assert_eq!(stats.registers_increased, 0);
    assert_eq!(stats.pages_written, 0);
    assert_eq!(stats.pages_read, 16);
    assert_eq!(
        observed.borrow().accesses,
        spans
            .iter()
            .map(|&(at, len)| Access::Read(at, len))
            .collect::<Vec<_>>()
    );
    observed.borrow_mut().accesses.clear();
    assert_eq!(
        hll.observe_many(&mut arena, &[], &mut workspace).unwrap(),
        HllBatchStats::default()
    );
    assert!(observed.borrow().accesses.is_empty());
    let too_many = vec![0; HLL_MAX_BATCH_KEYS + 1];
    assert_eq!(
        hll.observe_many(&mut arena, &too_many, &mut workspace)
            .unwrap_err(),
        Error::Capacity
    );
    assert_eq!(
        hll.observe_many_with_scratch(&mut arena, &[0, 1], &mut entries[..1], &mut workspace)
            .unwrap_err(),
        Error::Bounds
    );
    assert!(observed.borrow().accesses.is_empty());
}

#[test]
fn page_partition_batches_match_scalar_images_and_count_distinct_register_increases() {
    fn check<const P: u8>() {
        let (mut arena, observed) = counted();
        let mut batch = MinimaHll::<u64, P>::new(&mut arena, 93).unwrap();
        let mut scalar = MinimaHll::<u64, P>::new(&mut arena, 93).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        for count in [1, 2, 31, 1000, HLL_MAX_BATCH_KEYS] {
            let keys: Vec<_> = (0..count as u64)
                .rev()
                .map(|at| (at * 73 + count as u64) % 2053)
                .collect();
            let before = registers(&batch, &arena);
            observed.borrow_mut().accesses.clear();
            let stats = batch
                .observe_many(&mut arena, &keys, &mut workspace)
                .unwrap();
            let accesses = observed.borrow().accesses.clone();
            let after = registers(&batch, &arena);
            assert_eq!(
                stats.registers_increased as usize,
                before
                    .iter()
                    .zip(&after)
                    .filter(|(old, next)| old < next)
                    .count()
            );
            assert_eq!(
                stats.pages_read as usize,
                accesses
                    .iter()
                    .filter(|access| matches!(access, Access::Read(..)))
                    .count()
            );
            assert_eq!(
                stats.pages_written as usize,
                accesses
                    .iter()
                    .filter(|access| matches!(access, Access::Write(..)))
                    .count()
            );
            for key in &keys {
                scalar.observe(&mut arena, key, &mut workspace).unwrap();
            }
            assert_eq!(after, registers(&scalar, &arena));
            let repeated = batch
                .observe_many(&mut arena, &keys, &mut workspace)
                .unwrap();
            assert_eq!(repeated.registers_increased, 0);
            assert_eq!(repeated.pages_written, 0);
        }
    }
    check::<8>();
    check::<12>();
    check::<14>();
    check::<16>();
}

#[test]
fn batch_marker_bit_never_hides_a_corrupt_original_register() {
    for invalid in [0x80, 0xff] {
        let (mut arena, observed) = counted();
        let mut hll = MinimaHll::<u64>::new(&mut arena, 0).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let keys = keys_at_registers::<12>(&[100, 300]);
        hll.observe_many(&mut arena, &keys, &mut workspace).unwrap();
        hll.collection
            .write_at(&mut arena, 300, &[invalid])
            .unwrap();
        observed.borrow_mut().accesses.clear();
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                hll.observe_many(&mut arena, &keys, &mut workspace)
            }))
            .is_err()
        );
        assert!(
            observed
                .borrow()
                .accesses
                .iter()
                .all(|access| matches!(access, Access::Read(..)))
        );
    }
}

#[test]
fn singleton_and_far_register_batches_fetch_exactly_one_minimum_span_per_page() {
    let (mut arena, observed) = counted();
    let mut hll = MinimaHll::<u64, 16>::new(&mut arena, 0).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    hll.observe_many(&mut arena, &[0], &mut workspace).unwrap();
    assert_eq!(
        observed.borrow().accesses,
        vec![
            Access::Grow(2 * BLOCK_BYTES),
            Access::Write(BLOCK_BYTES + 0x34c9, 1)
        ]
    );
    let targets: Vec<u16> = (0..30)
        .map(|at| 3 * NODE_BYTES as u16 + 23 + 139 * at)
        .collect();
    let mut keys = keys_at_registers::<16>(&targets);
    keys.extend([1, keys[0]]);
    keys.reverse();
    observed.borrow_mut().accesses.clear();
    let stats = hll.observe_many(&mut arena, &keys, &mut workspace).unwrap();
    assert_eq!(stats.pages_read, 2);
    assert_eq!(stats.pages_written, 2);
    assert_eq!(
        observed.borrow().accesses,
        vec![
            Access::Read(BLOCK_BYTES + u64::from(targets[0]), 4032),
            Access::Write(BLOCK_BYTES + u64::from(targets[0]), 4032),
            Access::Read(BLOCK_BYTES + 0x9f29, 1),
            Access::Write(BLOCK_BYTES + 0x9f29, 1)
        ]
    );
}

#[test]
fn batch_writes_only_the_bounding_span_of_increased_registers() {
    let (mut arena, observed) = counted();
    let mut hll = MinimaHll::<u64, 16>::new(&mut arena, 0).unwrap();
    hll.collection.ensure_nodes(&mut arena, 16).unwrap();
    let targets = [
        3 * NODE_BYTES as u16 + 7,
        3 * NODE_BYTES as u16 + 1200,
        3 * NODE_BYTES as u16 + 4001,
    ];
    let keys = keys_at_registers::<16>(&targets);
    hll.collection
        .write_at(&mut arena, u64::from(targets[0]), &[49])
        .unwrap();
    hll.collection
        .write_at(&mut arena, u64::from(targets[2]), &[49])
        .unwrap();
    observed.borrow_mut().accesses.clear();
    let stats = hll
        .observe_many(
            &mut arena,
            &keys,
            &mut cdk_rsx_engine_minima::NodeBuffer::new().workspace(),
        )
        .unwrap();
    assert_eq!(stats.registers_increased, 1);
    assert_eq!(stats.pages_read, 1);
    assert_eq!(stats.pages_written, 1);
    assert_eq!(
        observed.borrow().accesses,
        vec![
            Access::Read(BLOCK_BYTES + u64::from(targets[0]), 3995),
            Access::Write(BLOCK_BYTES + u64::from(targets[1]), 1)
        ]
    );
}

#[test]
fn batch_validates_only_updated_ranks_and_estimate_detects_untouched_corruption() {
    let (mut arena, observed) = counted();
    let mut hll = MinimaHll::<u64>::new(&mut arena, 0).unwrap();
    hll.collection.ensure_nodes(&mut arena, 1).unwrap();
    let keys = keys_at_registers::<12>(&[100, 300]);
    // One untouched invalid rank lies inside the copied span; another lies
    // outside it. A batch neither interprets nor validates those registers.
    hll.collection.write_at(&mut arena, 200, &[54]).unwrap();
    hll.collection.write_at(&mut arena, 3999, &[54]).unwrap();
    observed.borrow_mut().accesses.clear();
    hll.observe_many(
        &mut arena,
        &keys,
        &mut cdk_rsx_engine_minima::NodeBuffer::new().workspace(),
    )
    .unwrap();
    assert_eq!(
        observed.borrow().accesses,
        vec![
            Access::Read(BLOCK_BYTES + 100, 201),
            Access::Write(BLOCK_BYTES + 100, 201)
        ]
    );
    assert_eq!(
        hll.estimate(
            &arena,
            &mut cdk_rsx_engine_minima::NodeBuffer::new().workspace()
        )
        .unwrap_err(),
        Error::Corrupt("HLL register rank")
    );
    hll.collection.write_at(&mut arena, 100, &[54]).unwrap();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hll.observe_many(
            &mut arena,
            &keys,
            &mut cdk_rsx_engine_minima::NodeBuffer::new().workspace(),
        )
    }));
    assert!(failure.is_err());
    // Dispose the whole image after the simulated IC abort.
}

#[test]
fn batch_and_scalar_registers_are_identical_despite_order_and_duplicates() {
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut scalar = MinimaHll::<u64, 14>::new(&mut arena, 17).unwrap();
    let mut batch = MinimaHll::<u64, 14>::new(&mut arena, 17).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let keys: Vec<_> = (0..2048).rev().flat_map(|key| [key, key]).collect();
    batch
        .observe_many(&mut arena, &keys, &mut workspace)
        .unwrap();
    for key in 0..2048 {
        scalar
            .observe_with_scratch(&mut arena, &key, &mut [0; 8])
            .unwrap();
    }
    assert_eq!(registers(&batch, &arena), registers(&scalar, &arena));
    assert_eq!(
        batch.estimate(&arena, &mut workspace).unwrap(),
        scalar.estimate(&arena, &mut workspace).unwrap()
    );
}

#[test]
fn generated_histories_match_register_oracle_through_merge_clear_and_reuse() {
    // At P=8 the high byte selects the register. Count leading zeroes only
    // in the low 56 bits and include the first one (rank 57 for all zeroes).
    fn observe(image: &mut [u8; 256], key: u64, seed: u64) {
        let hash = xxh64(&key.to_le_bytes(), seed);
        let register = &mut image[(hash >> 56) as usize];
        let rank = ((hash & 0x00ff_ffff_ffff_ffff).leading_zeros() - 7) as u8;
        *register = (*register).max(rank);
    }

    for seed in [0, 1, 42, 255, u64::MAX] {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut left = MinimaHll::<u64, 8>::new(&mut arena, seed).unwrap();
        let mut right = MinimaHll::<u64, 8>::new(&mut arena, seed).unwrap();
        let (mut a, mut b) = ([0; 256], [0; 256]);
        let (mut first, mut second) = (NodeBuffer::new(), NodeBuffer::new());
        let (w, o) = (&mut first.workspace(), &mut second.workspace());
        for step in 0..64u64 {
            let key = step.wrapping_mul(197).wrapping_add(seed) % 521;
            match step % 8 {
                0 | 4 => {
                    left.observe(&mut arena, &key, w).unwrap();
                    observe(&mut a, key, seed);
                }
                1 | 2 | 5 => {
                    let (sketch, image) = if step % 8 == 2 {
                        (&mut left, &mut a)
                    } else {
                        (&mut right, &mut b)
                    };
                    let keys: Vec<_> = (0..83).map(|i| (key + i % 67) % 521).collect();
                    sketch.observe_many(&mut arena, &keys, w).unwrap();
                    for k in keys {
                        observe(image, k, seed);
                    }
                }
                3 | 6 => {
                    let before = a;
                    for (dst, src) in a.iter_mut().zip(b) {
                        *dst = (*dst).max(src);
                    }
                    let changes = a.iter().zip(&before).filter(|(x, y)| x != y).count();
                    let stats = left.merge(&mut arena, &right, w, o).unwrap();
                    assert_eq!(stats.registers_increased as usize, changes);
                }
                _ => {
                    left.clear(&mut arena).unwrap();
                    a.fill(0);
                }
            }
            assert_eq!(registers(&left, &arena), a, "left seed {seed} step {step}");
            assert_eq!(
                registers(&right, &arena),
                b,
                "right seed {seed} step {step}"
            );
        }
    }
}

#[test]
fn short_precision_merge_reads_only_used_source_into_a_fresh_zero_destination() {
    let (mut arena, observed) = counted();
    let mut source = MinimaHll::<u64, 8>::new(&mut arena, 7).unwrap();
    let mut destination = MinimaHll::<u64, 8>::new(&mut arena, 7).unwrap();
    let mut buffer = NodeBuffer::new();
    fill(&mut source, &mut arena, 0..32, &mut buffer.workspace());
    let mut first = NodeBuffer([0xa5; NODE_BYTES]);
    let mut second = NodeBuffer([0x5a; NODE_BYTES]);
    observed.borrow_mut().accesses.clear();
    let stats = destination
        .merge(
            &mut arena,
            &source,
            &mut first.workspace(),
            &mut second.workspace(),
        )
        .unwrap();
    assert_eq!(stats.pages_read, 1);
    assert_eq!(stats.pages_written, 1);
    assert_eq!(
        observed
            .borrow()
            .accesses
            .iter()
            .filter_map(|access| {
                if let Access::Read(at, len) = access {
                    Some((*at, *len))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>(),
        vec![(BLOCK_BYTES, 256)]
    );
    assert!(first.0.iter().all(|&byte| byte == 0xa5));
    assert!(second.0[256..].iter().all(|&byte| byte == 0x5a));
    assert_eq!(registers(&destination, &arena), registers(&source, &arena));
    observed.borrow_mut().accesses.clear();
    let source_estimate = source.estimate(&arena, &mut second.workspace()).unwrap();
    assert_eq!(
        observed.borrow().accesses,
        vec![Access::Read(BLOCK_BYTES, 256)]
    );
    assert_eq!(
        destination
            .estimate(&arena, &mut first.workspace())
            .unwrap()
            .estimate
            .to_bits(),
        source_estimate.estimate.to_bits()
    );
    observed.borrow_mut().accesses.clear();
    let stats = destination
        .merge(
            &mut arena,
            &source,
            &mut first.workspace(),
            &mut second.workspace(),
        )
        .unwrap();
    assert_eq!(stats.pages_read, 2);
    assert_eq!(stats.pages_written, 0);
    assert!(
        observed
            .borrow()
            .accesses
            .iter()
            .all(|access| matches!(access, Access::Read(_, 256)))
    );
}

#[test]
fn overlap_merge_is_exact_union_idempotent_and_rejects_incompatible_inputs() {
    let (mut arena, observed) = counted();
    let mut first = MinimaHll::<u64, 14>::new(&mut arena, 7).unwrap();
    let mut second = MinimaHll::<u64, 14>::new(&mut arena, 7).unwrap();
    let mut union = MinimaHll::<u64, 14>::new(&mut arena, 7).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut other_workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut other_workspace = other_workspace_buffer.workspace();
    fill(&mut first, &mut arena, 0..10000, &mut workspace);
    fill(&mut second, &mut arena, 5000..15000, &mut workspace);
    fill(&mut union, &mut arena, 0..15000, &mut workspace);
    observed.borrow_mut().accesses.clear();
    let stats = first
        .merge(&mut arena, &second, &mut workspace, &mut other_workspace)
        .unwrap();
    assert_eq!(stats.pages_read, 8);
    assert_eq!(stats.pages_written, 4);
    assert!(stats.registers_increased > 0);
    assert_eq!(observed.borrow().accesses.len(), 12);
    assert_eq!(registers(&first, &arena), registers(&union, &arena));
    observed.borrow_mut().accesses.clear();
    let stats = first
        .merge(&mut arena, &second, &mut workspace, &mut other_workspace)
        .unwrap();
    assert_eq!(stats.pages_read, 8);
    assert_eq!(stats.pages_written, 0);
    assert_eq!(stats.registers_increased, 0);
    let different_seed = MinimaHll::<u64, 14>::new(&mut arena, 8).unwrap();
    let different_precision = MinimaHll::<u64, 12>::new(&mut arena, 7).unwrap();
    let different_encoding = MinimaHll::<FixedBytes<8>, 14>::new(&mut arena, 7).unwrap();
    observed.borrow_mut().accesses.clear();
    assert!(
        first
            .merge(
                &mut arena,
                &different_seed,
                &mut workspace,
                &mut other_workspace
            )
            .is_err()
    );
    assert!(
        first
            .merge(
                &mut arena,
                &different_precision,
                &mut workspace,
                &mut other_workspace
            )
            .is_err()
    );
    assert!(
        first
            .merge(
                &mut arena,
                &different_encoding,
                &mut workspace,
                &mut other_workspace
            )
            .is_err()
    );
    assert!(observed.borrow().accesses.is_empty());
    let empty = MinimaHll::<u64, 14>::new(&mut arena, 7).unwrap();
    assert_eq!(
        first
            .merge(&mut arena, &empty, &mut workspace, &mut other_workspace)
            .unwrap(),
        HllMergeStats::default()
    );
    assert!(observed.borrow().accesses.is_empty());
    let mut empty_target = MinimaHll::<u64, 14>::new(&mut arena, 7).unwrap();
    empty_target
        .merge(&mut arena, &second, &mut workspace, &mut other_workspace)
        .unwrap();
    assert_eq!(registers(&empty_target, &arena), registers(&second, &arena));
}

#[test]
fn foreign_providers_are_rejected_before_admission_or_byte_access() {
    let (mut own, _) = counted();
    let (mut foreign, observed) = counted();
    let mut first = MinimaHll::<u64>::new(&mut own, 0).unwrap();
    let second = MinimaHll::<u64>::new(&mut foreign, 0).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    let mut other_workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut other_workspace = other_workspace_buffer.workspace();
    assert!(first.observe(&mut foreign, &1, &mut workspace).is_err());
    assert!(
        first
            .observe_many(&mut foreign, &[1, 2], &mut workspace)
            .is_err()
    );
    assert!(first.estimate(&foreign, &mut workspace).is_err());
    assert!(first.clear(&mut foreign).is_err());
    assert!(
        first
            .merge(&mut foreign, &second, &mut workspace, &mut other_workspace)
            .is_err()
    );
    assert!(observed.borrow().accesses.is_empty());
    assert_eq!(first.allocated_blocks(), 0);
}

#[test]
fn clear_releases_only_its_whole_block_and_generations_reject_retired_owners() {
    let (mut arena, observed) = counted();
    let mut first = MinimaHll::<u64>::new(&mut arena, 0).unwrap();
    let mut survivor = MinimaHll::<u64>::new(&mut arena, 1).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    fill(&mut first, &mut arena, 0..1000, &mut workspace);
    fill(&mut survivor, &mut arena, 0..1000, &mut workspace);
    let expected = registers(&survivor, &arena);
    assert_eq!(arena.root().allocated_blocks(), 2);
    observed.borrow_mut().accesses.clear();
    first.clear(&mut arena).unwrap();
    assert_eq!(arena.root().allocated_blocks(), 1);
    assert!(observed.borrow().accesses.is_empty());
    assert_eq!(
        first.estimate(&arena, &mut workspace).unwrap().estimate,
        0.0
    );
    assert!(observed.borrow().accesses.is_empty());
    first.observe(&mut arena, &9999, &mut workspace).unwrap();
    assert!(
        observed
            .borrow()
            .accesses
            .iter()
            .all(|access| !matches!(access, Access::Read(_, _))),
        "the reacquired block must be initialized before its first observation"
    );
    assert_eq!(arena.root().allocated_blocks(), 2);
    assert_eq!(registers(&survivor, &arena), expected);
    assert_eq!(
        registers(&first, &arena)
            .iter()
            .filter(|&&rank| rank != 0)
            .count(),
        1
    );
    let retired = first.identity();
    drop(first);
    assert!(arena.validate(retired).is_err());
    let replacement = MinimaHll::<u64>::new(&mut arena, 0).unwrap();
    assert_ne!(replacement.identity(), retired);
}

#[test]
fn retained_descriptor_reopens_with_seed_and_bytes_unchanged() {
    let (mut arena, _) = counted();
    let mut hll = MinimaHll::<u64, 14>::new(&mut arena, 0x1234_5678_9abc_def0).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    fill(&mut hll, &mut arena, 0..10000, &mut workspace);
    let expected = hll.estimate(&arena, &mut workspace).unwrap();
    let root = arena.root();
    let memory = arena.into_memory().unwrap();
    let mut arena = Arena::open(memory, root).unwrap();
    assert_eq!(hll.seed(), 0x1234_5678_9abc_def0);
    assert_eq!(hll.estimate(&arena, &mut workspace).unwrap(), expected);
    fill(&mut hll, &mut arena, 0..10000, &mut workspace);
    assert_eq!(hll.estimate(&arena, &mut workspace).unwrap(), expected);
}

#[test]
fn ertl_histogram_corrections_and_full_saturation_match_author_native_oracle() {
    // Ertl's original C++ ImprovedRawEstimator, revision
    // 31285f34935798bb3a789f7bd458379dd6d905b2. Oracle source, compiler
    // command and raw output: results/hll/oracle/{oracle.cpp,vectors.csv}.
    fn check<const P: u8>(expected: [f64; 3]) {
        let m = MinimaHll::<u64, P>::REGISTER_COUNT as u32;
        let last = usize::from(MinimaHll::<u64, P>::MAX_RANK);
        for (pattern, expected) in expected.into_iter().enumerate() {
            let mut counts = [0; 66];
            match pattern {
                0 => {
                    counts[0] = m - 1;
                    counts[1] = 1;
                }
                1 => {
                    counts[1] = m;
                }
                2 => {
                    for rank in [40, last - 2, last - 1, last] {
                        counts[rank] = m / 4;
                    }
                }
                _ => unreachable!(),
            }
            let actual = MinimaHll::<u64, P>::estimate_counts(&counts);
            assert!((actual.estimate - expected).abs() <= expected * 1e-14);
            assert_eq!(actual.status, HllEstimateStatus::Estimated);
        }
        let mut counts = [0; 66];
        counts[last] = m;
        let saturated = MinimaHll::<u64, P>::estimate_counts(&counts);
        assert_eq!(saturated.estimate, f64::INFINITY);
        assert_eq!(saturated.status, HllEstimateStatus::HashSpaceSaturated);
        assert_eq!(saturated.saturated_registers, m);
    }
    check::<12>([1.0001157308199875, 5909.278887481194, 12984118969697282.0]);
    check::<14>([1.0000241666629792, 23637.115549924776, 51810611168248328.0]);
    check::<16>([
        1.0000012766959656,
        94548.462199699105,
        2.0525277703138883e17,
    ]);
    // Private stable fixture exercises the public scan, never a fake public
    // register-import API. Saturation cannot feasibly be reached by enumeration.
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut hll = MinimaHll::<u64>::new(&mut arena, 0).unwrap();
    hll.collection.ensure_nodes(&mut arena, 1).unwrap();
    hll.collection
        .write_node(&mut arena, 0, &[53; NODE_BYTES])
        .unwrap();
    let saturated = hll
        .estimate(
            &arena,
            &mut cdk_rsx_engine_minima::NodeBuffer::new().workspace(),
        )
        .unwrap();
    assert_eq!(saturated.status, HllEstimateStatus::HashSpaceSaturated);
    assert_eq!(saturated.saturated_registers, 4096);
    hll.collection.write_at(&mut arena, 12, &[54]).unwrap();
    assert_eq!(
        hll.estimate(
            &arena,
            &mut cdk_rsx_engine_minima::NodeBuffer::new().workspace()
        )
        .unwrap_err(),
        Error::Corrupt("HLL register rank")
    );
}

#[test]
fn distinct_seeded_keys_match_independent_xxhash_and_author_cpp_estimator() {
    fn check<const P: u8>(vectors: &[(u64, f64, u64)]) {
        for &(seed, expected_estimate, expected_fingerprint) in vectors {
            let mut arena = Arena::format(VecMemory::new()).unwrap();
            let mut hll = MinimaHll::<u64, P>::new(&mut arena, seed).unwrap();
            let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
            let mut workspace = workspace_buffer.workspace();
            fill(&mut hll, &mut arena, 0..100000, &mut workspace);
            let actual = hll.estimate(&arena, &mut workspace).unwrap();
            assert_eq!(
                fingerprint(&registers(&hll, &arena)),
                expected_fingerprint,
                "P={P} seed={seed}"
            );
            assert!(
                (actual.estimate - expected_estimate).abs() <= expected_estimate * 1e-14,
                "P={P} seed={seed}"
            );
        }
    }
    check::<12>(&[
        (0, 100846.26877141357, 0x355df9dbb7dbcd35),
        (1, 101658.08649776247, 0x9361d799f58b313b),
        (0x123456789abcdef0, 98000.440484401595, 0xae67bbc9c8e1513c),
    ]);
    check::<14>(&[
        (0, 99953.235560450412, 0x39c120c448be30c5),
        (1, 99840.095399709884, 0xb9c9329b5ac3e27f),
        (0x123456789abcdef0, 99851.743937499908, 0x82955d9475f8c23b),
    ]);
    check::<16>(&[
        (0, 100040.60657785764, 0xc7b769f47a85a136),
        (1, 100091.51527376386, 0xff0be5812ecc331e),
        (0x123456789abcdef0, 100054.05065981128, 0x9ac5507f16ba1419),
    ]);
}

#[test]
fn deterministic_seed_ensemble_has_small_bias_and_expected_scale_of_error() {
    fn ensemble<const P: u8>(trials: u64) {
        let mut bias = 0.0;
        let mut squared_error = 0.0;
        for seed in 0..trials {
            let mut arena = Arena::format(VecMemory::new()).unwrap();
            let mut hll = MinimaHll::<u64, P>::new(&mut arena, seed).unwrap();
            let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
            let mut workspace = workspace_buffer.workspace();
            fill(&mut hll, &mut arena, 0..100000, &mut workspace);
            let error = hll.estimate(&arena, &mut workspace).unwrap().estimate / 100000.0 - 1.0;
            bias += error;
            squared_error += error * error;
        }
        bias /= trials as f64;
        let rms = (squared_error / trials as f64).sqrt();
        let nominal = MinimaHll::<u64, P>::nominal_relative_error();
        eprintln!(
            "P={P} trials={trials} n=100000 mean_relative_error={bias:.9} rms_relative_error={rms:.9} nominal={nominal:.9}"
        );
        assert!(bias.abs() < nominal);
        assert!(rms < 1.6 * nominal);
    }
    ensemble::<12>(24);
    ensemble::<14>(12);
    ensemble::<16>(12);
}

#[test]
fn a_later_batch_read_failure_traps_after_earlier_page_writes() {
    let (mut arena, observed) = counted();
    let mut hll = MinimaHll::<u64, 14>::new(&mut arena, 0).unwrap();
    let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
    let mut workspace = workspace_buffer.workspace();
    // A previously allocated image requires reads. First admission itself
    // needs none because the newly claimed block is known to be all zero.
    hll.observe(&mut arena, &0, &mut workspace).unwrap();
    observed.borrow_mut().accesses.clear();
    let keys: Vec<_> = (0..4096).collect();
    let spans = batch_spans::<14>(&keys);
    observed.borrow_mut().fail_read_at = Some(spans[1].0);
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        hll.observe_many(&mut arena, &keys, &mut workspace)
    }));
    assert!(failure.is_err());
    assert!(
        observed
            .borrow()
            .accesses
            .contains(&Access::Write(spans[0].0, spans[0].1))
    );
    // The IC rolls back the whole physical execution. Dispose this native
    // image; catching the abort does not make its retained state reusable.
}

#[test]
fn a_later_corrupt_merge_page_traps_after_earlier_page_writes() {
    let (mut arena, observed) = counted();
    let mut source = MinimaHll::<u64, 14>::new(&mut arena, 0).unwrap();
    source.collection.ensure_nodes(&mut arena, 4).unwrap();
    source
        .collection
        .write_node(&mut arena, 0, &[1; NODE_BYTES])
        .unwrap();
    source
        .collection
        .write_at(&mut arena, NODE_BYTES as u64, &[52])
        .unwrap();
    let mut destination = MinimaHll::<u64, 14>::new(&mut arena, 0).unwrap();
    observed.borrow_mut().accesses.clear();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        destination.merge(
            &mut arena,
            &source,
            &mut cdk_rsx_engine_minima::NodeBuffer::new().workspace(),
            &mut cdk_rsx_engine_minima::NodeBuffer::new().workspace(),
        )
    }));
    assert!(failure.is_err());
    assert!(
        observed
            .borrow()
            .accesses
            .contains(&Access::Write(2 * BLOCK_BYTES, NODE_BYTES))
    );
    // As above, the whole image is discarded after this simulated IC abort.
}
