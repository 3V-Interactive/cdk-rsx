use cdk_rsx_engine_hylix::{Arena, Block, Error, Storage, WorkingSetConfig};
use cdk_rsx_platform::memory::{Memory, MemoryResult, VecMemory};
use std::collections::BTreeMap;

const CONTRACT: [u8; 32] = [93; 32];
const PAGE: u64 = 65_536;

#[derive(Clone)]
struct Capped {
    memory: VecMemory,
    cap: u64,
}
// SAFETY: each instance owns its VecMemory; clones copy its complete image.
unsafe impl Memory for Capped {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        if len > self.cap {
            return Err(Error::Capacity);
        }
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.memory.write(at, bytes)
    }
}
fn capped(pages: u64) -> Arena<Capped> {
    Arena::format(
        Capped {
            memory: VecMemory::new(),
            cap: pages * PAGE,
        },
        CONTRACT,
    )
    .unwrap()
}
fn rejects_stale(storage: &mut dyn Storage, stale: Block) {
    let mut output = [77; 1];
    assert!(storage.read(stale, 0, &mut output).is_err());
    assert_eq!(output, [77]);
    assert!(storage.write(stale, 0, &[1]).is_err());
    assert!(storage.len(stale).is_err());
    assert!(storage.deallocate(stale).is_err());
    assert!(storage.resize(stale, 20).is_err());
    let mut called = false;
    assert!(
        storage
            .read_with(stale, 0, 1, &mut |_| {
                called = true;
                Ok(())
            })
            .is_err()
    );
    assert!(!called);
}

#[test]
fn capped_class_switch_reuses_empty_tail_with_a_live_small_prefix() {
    for pinned in [false, true] {
        let mut arena = capped(3);
        let prefix = if pinned {
            arena.allocate(11).unwrap()
        } else {
            Block::NULL
        };
        if pinned {
            arena.write(prefix, 0, &[7; 11]).unwrap();
        }
        let first = arena.allocate(60_000).unwrap();
        arena.deallocate(first).unwrap();
        let mut arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
        let second = arena.allocate(120_000).unwrap();
        arena.write(second, 119_991, &[9; 9]).unwrap();
        rejects_stale(&mut arena, first);
        assert_eq!(arena.capacity_bytes(), 3 * PAGE);
        if pinned {
            let mut bytes = [0; 11];
            arena.read(prefix, 0, &mut bytes).unwrap();
            assert_eq!(bytes, [7; 11]);
        }
        let mut fresh = capped(3);
        fresh.allocate(120_000).unwrap();
    }
}

#[test]
fn different_class_peaks_do_not_accumulate_reserved_payload() {
    let mut arena = capped(6);
    let pinned = arena.allocate(7).unwrap();
    arena.write(pinned, 0, &[11; 7]).unwrap();
    for _ in 0..3 {
        for len in [20_000, 45_000, 100_000, 200_000, 600, 1_900] {
            let block = arena.allocate(len).unwrap();
            arena.write(block, len - 1, &[17]).unwrap();
            arena.deallocate(block).unwrap();
            rejects_stale(&mut arena, block);
        }
        arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
    }
    assert!(arena.capacity_bytes() <= 5 * PAGE);
    let mut bytes = [0; 7];
    arena.read(pinned, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [11; 7]);
}

#[test]
fn coalesces_both_neighbors_then_splits_without_growing_or_touching_live_bytes() {
    let mut arena = capped(4);
    let prefix = arena.allocate(8).unwrap();
    let left = arena.allocate(20_000).unwrap();
    let middle = arena.allocate(45_000).unwrap();
    let right = arena.allocate(20_000).unwrap();
    let suffix = arena.allocate(17).unwrap();
    arena.write(prefix, 0, &[3; 8]).unwrap();
    arena.write(suffix, 0, &[5; 17]).unwrap();
    let end = arena.high_water().unwrap();
    arena.deallocate(left).unwrap();
    arena.deallocate(right).unwrap();
    arena.deallocate(middle).unwrap();
    let wide = arena.allocate(120_000).unwrap();
    assert_eq!(wide.offset(), left.offset());
    assert_eq!(arena.high_water().unwrap(), end);
    for old in [left, middle, right] {
        rejects_stale(&mut arena, old);
    }
    arena.deallocate(wide).unwrap();
    let first = arena.allocate(60_000).unwrap();
    let second = arena.allocate(60_000).unwrap();
    assert_eq!(first.offset(), left.offset());
    assert_eq!(second.offset(), first.offset() + PAGE);
    assert_eq!(arena.high_water().unwrap(), end);
    arena.write(first, 59_999, &[21]).unwrap();
    arena.write(second, 0, &[23]).unwrap();
    let arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
    let mut a = [0; 8];
    let mut b = [0; 17];
    arena.read(prefix, 0, &mut a).unwrap();
    arena.read(suffix, 0, &mut b).unwrap();
    assert_eq!(a, [3; 8]);
    assert_eq!(b, [5; 17]);
}

#[test]
fn imitated_old_interior_headers_never_authorize_a_coalesced_payload() {
    let mut arena = capped(2);
    let rows: Vec<_> = (0..8).map(|_| arena.allocate(600).unwrap()).collect();
    let suffix = arena.allocate(7).unwrap();
    let stale = [rows[1], rows[5]];
    for row in rows {
        arena.deallocate(row).unwrap();
    }
    let large = arena.allocate(8_000).unwrap();
    let mut expected = vec![29; 8_000];
    for block in stale {
        let at = (block.offset() - 16 - large.offset()) as usize;
        expected[at..at + 8].copy_from_slice(&block.generation().to_le_bytes());
        expected[at + 8..at + 16].copy_from_slice(&((1u64 << 63) | (5 << 56) | 600).to_le_bytes());
    }
    arena.write(large, 0, &expected).unwrap();
    // Clear all decoded authority and segment caches before testing the bytes.
    let mut arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
    for block in stale {
        rejects_stale(&mut arena, block);
        assert!(arena.copy_bytes(block, 0, large, 0, 1).is_err());
        assert!(arena.copy_bytes(large, 0, block, 0, 1).is_err());
    }
    let mut actual = vec![0; 8_000];
    arena.read(large, 0, &mut actual).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(arena.len(suffix).unwrap(), 7);
}

#[test]
fn metadata_islands_remain_protected_and_descriptor_slots_reuse_after_churn() {
    let mut arena = capped(8);
    let rows: Vec<_> = (0..65).map(|_| arena.allocate(3_000).unwrap()).collect();
    let capacity = arena.capacity_bytes();
    for block in rows {
        arena.deallocate(block).unwrap();
    }
    // The second metadata island remains after its preceding payload retires.
    let end = arena.high_water().unwrap();
    assert!(end > 65 * 4_096);
    for _ in 0..3 {
        let rows: Vec<_> = (0..130).map(|_| arena.allocate(1_900).unwrap()).collect();
        for (i, block) in rows.iter().enumerate() {
            arena.write(*block, 0, &(i as u64).to_le_bytes()).unwrap();
        }
        for (i, block) in rows.into_iter().enumerate() {
            let mut bytes = [0; 8];
            arena.read(block, 0, &mut bytes).unwrap();
            assert_eq!(u64::from_le_bytes(bytes), i as u64);
            arena.deallocate(block).unwrap();
        }
        assert_eq!(arena.capacity_bytes(), capacity);
        assert_eq!(arena.high_water().unwrap(), end);
        arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
    }
}

#[test]
fn all_segment_geometries_keep_tiny_allocations_compact_and_generation_safe() {
    for segment in [512, 1_024, 4_096, 65_536] {
        let config = WorkingSetConfig {
            segment_bytes: segment,
            max_segments: 2,
            retain_clean: true,
        };
        let mut arena = Arena::format_with_config(VecMemory::new(), CONTRACT, config).unwrap();
        let begin = arena.high_water().unwrap();
        let rows: Vec<_> = (0..segment / 32)
            .map(|_| arena.allocate(8).unwrap())
            .collect();
        // One metadata segment and one complete payload segment, with no lost slots.
        assert_eq!(arena.high_water().unwrap() - begin, 2 * segment as u64);
        for block in &rows {
            arena.write(*block, 0, &[31; 8]).unwrap();
        }
        for block in rows {
            arena.deallocate(block).unwrap();
        }
        let mut arena = Arena::open_with_config(arena.into_memory(), CONTRACT, config).unwrap();
        let block = arena.allocate(segment as u64 - 16).unwrap();
        arena.write(block, 0, &[37]).unwrap();
        let mut bytes = [0; 1];
        arena.read(block, 0, &mut bytes).unwrap();
        assert_eq!(bytes, [37]);
    }
}

// Only touched pages exist in the native test heap. This provider exercises
// genuine u64 offsets without pretending a native allocation can hold 500 GiB.
#[derive(Clone)]
struct Sparse {
    len: u64,
    cap: u64,
    pages: BTreeMap<u64, Box<[u8; 4096]>>,
}
// SAFETY: sparse pages and length belong exclusively to this provider; clones
// copy the page map, and every operation enforces the admitted byte bounds.
unsafe impl Memory for Sparse {
    fn len(&self) -> u64 {
        self.len
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        if len > self.cap {
            return Err(Error::Capacity);
        }
        self.len = self.len.max(len);
        Ok(())
    }
    fn read(&self, mut at: u64, mut out: &mut [u8]) -> MemoryResult<()> {
        if at
            .checked_add(out.len() as u64)
            .is_none_or(|end| end > self.len)
        {
            return Err(Error::Bounds);
        }
        while !out.is_empty() {
            let page = at / 4096;
            let offset = (at % 4096) as usize;
            let count = out.len().min(4096 - offset);
            if let Some(bytes) = self.pages.get(&page) {
                out[..count].copy_from_slice(&bytes[offset..offset + count]);
            } else {
                out[..count].fill(0);
            }
            at += count as u64;
            out = &mut out[count..];
        }
        Ok(())
    }
    fn write(&mut self, mut at: u64, mut bytes: &[u8]) -> MemoryResult<()> {
        if at
            .checked_add(bytes.len() as u64)
            .is_none_or(|end| end > self.len)
        {
            return Err(Error::Bounds);
        }
        while !bytes.is_empty() {
            let page = at / 4096;
            let offset = (at % 4096) as usize;
            let count = bytes.len().min(4096 - offset);
            self.pages
                .entry(page)
                .or_insert_with(|| Box::new([0; 4096]))[offset..offset + count]
                .copy_from_slice(&bytes[..count]);
            at += count as u64;
            bytes = &bytes[count..];
        }
        Ok(())
    }
}

#[test]
fn sparse_offsets_near_500_gib_reuse_and_reopen_without_address_truncation() {
    const GIB: u64 = 1 << 30;
    let mut arena = Arena::format(
        Sparse {
            len: 0,
            cap: 500 * GIB,
            pages: BTreeMap::new(),
        },
        CONTRACT,
    )
    .unwrap();
    let mut blocks = Vec::new();
    for gib in [256, 128, 64, 32, 16, 2, 1] {
        blocks.push(arena.allocate(gib * GIB - 16).unwrap());
    }
    let last = *blocks.last().unwrap();
    assert!(last.offset() > 498 * GIB);
    let len = arena.len(last).unwrap();
    arena.write(last, len - 5, &[2, 3, 5, 7, 11]).unwrap();
    let mut arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
    let mut bytes = [0; 5];
    arena.read(last, len - 5, &mut bytes).unwrap();
    assert_eq!(bytes, [2, 3, 5, 7, 11]);
    arena.deallocate(last).unwrap();
    let smaller = arena.allocate(GIB / 2 - 16).unwrap();
    assert_eq!(smaller.offset(), last.offset());
    rejects_stale(&mut arena, last);
    let snapshot = arena.into_memory();
    let mut arena = Arena::open(snapshot.clone(), CONTRACT).unwrap();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        arena.allocate(2 * GIB - 16)
    }));
    assert!(failure.is_err(), "exact provider cap must abort growth");
    drop(arena);
    let arena = Arena::open(snapshot, CONTRACT).unwrap();
    assert_eq!(arena.len(smaller).unwrap(), GIB / 2 - 16);
    assert!(arena.into_memory().pages.len() < 64);
}

#[derive(Clone)]
struct Faulted {
    memory: VecMemory,
    io: std::rc::Rc<std::cell::Cell<usize>>,
    fail: std::rc::Rc<std::cell::Cell<Option<usize>>>,
    changed: std::rc::Rc<std::cell::Cell<bool>>,
}
impl Default for Faulted {
    fn default() -> Self {
        Self {
            memory: VecMemory::new(),
            io: Default::default(),
            fail: Default::default(),
            changed: Default::default(),
        }
    }
}
impl Faulted {
    fn step(&self) -> bool {
        let io = self.io.get() + 1;
        self.io.set(io);
        self.fail.get() == Some(io)
    }
}
// SAFETY: bytes are exclusively owned and independently cloned. Shared cells
// only count operations or inject failure; they grant no external byte writes.
unsafe impl Memory for Faulted {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        if self.step() {
            return Err(Error::Capacity);
        }
        if len > self.memory.len() {
            self.changed.set(true);
        }
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        if self.step() {
            return Err(Error::Capacity);
        }
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        let fail = self.step();
        self.changed.set(true);
        if fail {
            // The failing call is itself a partial mutation, including the
            // first metadata write. Returning Err would expose corrupt state.
            self.memory.write(at, &bytes[..bytes.len().min(3)])?;
            return Err(Error::Capacity);
        }
        self.memory.write(at, bytes)
    }
}

#[test]
fn every_coalescing_io_failure_after_mutation_aborts_and_host_snapshot_restores() {
    let mut arena = Arena::format(Faulted::default(), CONTRACT).unwrap();
    let prefix = arena.allocate(8).unwrap();
    let left = arena.allocate(20_000).unwrap();
    let middle = arena.allocate(45_000).unwrap();
    let right = arena.allocate(20_000).unwrap();
    let suffix = arena.allocate(17).unwrap();
    arena.write(prefix, 0, &[13; 8]).unwrap();
    arena.write(middle, 0, &[17; 32]).unwrap();
    arena.write(suffix, 0, &[19; 17]).unwrap();
    arena.deallocate(left).unwrap();
    arena.deallocate(right).unwrap();
    let snapshot = arena.into_memory();
    let mut baseline = Arena::open(snapshot.clone(), CONTRACT).unwrap();
    snapshot.io.set(0);
    baseline.deallocate(middle).unwrap();
    let operations = snapshot.io.get();
    drop(baseline);
    assert!(
        operations > 8,
        "exercise neighbor, list and allocator publication IO"
    );
    for fail in 1..=operations {
        snapshot.fail.set(None);
        let mut arena = Arena::open(snapshot.clone(), CONTRACT).unwrap();
        snapshot.io.set(0);
        snapshot.changed.set(false);
        snapshot.fail.set(Some(fail));
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| arena.deallocate(middle)));
        if snapshot.changed.get() {
            assert!(
                outcome.is_err(),
                "IO {fail}: a partially mutated allocator returned instead of aborting"
            );
        } else {
            assert!(
                matches!(outcome, Ok(Err(Error::Capacity))),
                "IO {fail}: pre-mutation read failure should remain a normal error"
            );
        }
        drop(arena);
        // Native host rollback: discard the failed image, restore the complete
        // independent committed snapshot, then reopen all authority and caches.
        snapshot.fail.set(None);
        let mut restored = Arena::open(snapshot.clone(), CONTRACT).unwrap();
        let mut a = [0; 8];
        let mut b = [0; 32];
        let mut c = [0; 17];
        restored.read(prefix, 0, &mut a).unwrap();
        restored.read(middle, 0, &mut b).unwrap();
        restored.read(suffix, 0, &mut c).unwrap();
        assert_eq!((a, b, c), ([13; 8], [17; 32], [19; 17]));
        restored.deallocate(middle).unwrap();
        let large = restored.allocate(120_000).unwrap();
        assert_eq!(large.offset(), left.offset());
    }
}

#[test]
fn bounded_mixed_class_model_preserves_resize_prefixes_and_all_live_generations() {
    let mut arena = capped(64);
    let mut live: Vec<(Block, Vec<u8>)> = Vec::new();
    let mut stale = Vec::new();
    let mut random = 0x57c6_8d31_9ab4_e20fu64;
    for step in 0..1_200u64 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        if live.is_empty() || (live.len() < 12 && random % 3 == 0) {
            let len =
                [7, 41, 600, 1_900, 3_000, 20_000, 45_000, 90_000][(random >> 8) as usize % 8];
            let block = arena.allocate(len).unwrap();
            let bytes = vec![step as u8; len as usize];
            arena.write(block, 0, &bytes).unwrap();
            live.push((block, bytes));
        } else {
            let index = (random >> 16) as usize % live.len();
            let (block, bytes) = &mut live[index];
            if random & 1 == 0 {
                stale.push(*block);
                arena.deallocate(*block).unwrap();
                live.swap_remove(index);
            } else {
                let len = [11, 110, 700, 2_000, 4_000, 30_000, 60_000][(random >> 24) as usize % 7];
                let old = *block;
                let next = arena.resize(old, len).unwrap();
                let prefix = bytes.len().min(len as usize);
                let mut actual = vec![0; prefix];
                arena.read(next, 0, &mut actual).unwrap();
                assert_eq!(actual, bytes[..prefix]);
                if old != next {
                    stale.push(old);
                }
                bytes.resize(len as usize, step as u8);
                arena.write(next, 0, bytes).unwrap();
                *block = next;
            }
        }
        if step % 41 == 0 {
            arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
            arena.frame_begin(false).unwrap();
            for (block, expected) in &live {
                let mut actual = vec![0; expected.len()];
                arena.read(*block, 0, &mut actual).unwrap();
                assert_eq!(&actual, expected);
            }
            for old in stale.iter().rev().take(20) {
                assert!(arena.len(*old).is_err());
            }
            arena.frame_discard();
        }
    }
    for (block, expected) in live {
        let mut actual = vec![0; expected.len()];
        arena.read(block, 0, &mut actual).unwrap();
        assert_eq!(actual, expected);
        arena.deallocate(block).unwrap();
    }
}
