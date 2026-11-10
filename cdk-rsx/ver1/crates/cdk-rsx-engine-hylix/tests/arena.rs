use cdk_rsx_engine_hylix::{Arena, Block, Buffer, Codec, Error, Storage, decode, encode};
use cdk_rsx_platform::memory::{Memory, MemoryResult, VecMemory};
use std::cell::Cell;
use std::rc::Rc;

const CONTRACT: [u8; 32] = [7; 32];
fn fresh() -> Arena<VecMemory> {
    Arena::format(VecMemory::new(), CONTRACT).unwrap()
}

#[test]
fn roots_reopen_and_exact_contract_admission() {
    let mut arena = fresh();
    let record = arena
        .allocate(<(u64, Option<[u16; 3]>)>::SIZE as u64)
        .unwrap();
    let value = (17, Some([3, 5, 8]));
    Buffer::new().write(&mut arena, record, 0, &value).unwrap();
    arena.set_root(record).unwrap();
    let memory = arena.into_memory();
    assert!(matches!(
        Arena::open(memory.clone(), [8; 32]),
        Err(Error::UnsupportedFormat)
    ));
    let arena = Arena::open(memory, CONTRACT).unwrap();
    assert_eq!(arena.root().unwrap(), record);
    assert_eq!(
        Buffer::new()
            .read::<(u64, Option<[u16; 3]>)>(&arena, record, 0)
            .unwrap(),
        value
    );
    assert!(matches!(
        Arena::format(arena.into_memory(), CONTRACT),
        Err(Error::AlreadyExists)
    ));
}

#[test]
fn reuse_persists_and_stale_generations_never_alias() {
    let mut arena = fresh();
    let first = arena.allocate(120).unwrap();
    let other = arena.allocate(7).unwrap();
    arena.write(first, 0, &[3; 120]).unwrap();
    let end = arena.high_water().unwrap();
    arena.deallocate(first).unwrap();
    assert!(arena.deallocate(first).is_err());
    assert!(arena.read(first, 0, &mut [0]).is_err());
    let mut arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
    let reused = arena.allocate(200).unwrap();
    assert_eq!(first.offset(), reused.offset());
    assert_ne!(first.generation(), reused.generation());
    assert_eq!(arena.high_water().unwrap(), end);
    assert!(arena.write(first, 0, &[5]).is_err());
    arena.write(reused, 0, &[9; 200]).unwrap();
    arena.write(other, 0, &[2; 7]).unwrap();
    let mut bytes = [0; 7];
    arena.read(other, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [2; 7]);
}

#[test]
fn resize_preserves_bytes_in_place_and_across_pages() {
    let mut arena = fresh();
    let block = arena.allocate(17).unwrap();
    arena.write(block, 0, &[4; 17]).unwrap();
    let same = arena.resize(block, 48).unwrap();
    assert_eq!(same, block);
    arena.write(same, 17, &[5; 31]).unwrap();
    let large = arena.resize(same, 150_003).unwrap();
    assert_ne!(large, same);
    assert!(arena.len(same).is_err());
    assert!(arena.capacity_bytes() >= arena.high_water().unwrap());
    assert!(arena.capacity_bytes().is_multiple_of(65_536));
    let mut prefix = [0; 48];
    arena.read(large, 0, &mut prefix).unwrap();
    assert_eq!(&prefix[..17], &[4; 17]);
    assert_eq!(&prefix[17..], &[5; 31]);
    let pattern: Vec<u8> = (0..150_003).map(|i| (i % 251) as u8).collect();
    arena.write(large, 0, &pattern).unwrap();
    let larger = arena.resize(large, 300_001).unwrap();
    let mut actual = vec![0; pattern.len()];
    arena.read(larger, 0, &mut actual).unwrap();
    assert_eq!(actual, pattern);
    let smaller = arena.resize(larger, 9).unwrap();
    assert_eq!(larger, smaller);
    assert_eq!(arena.len(smaller).unwrap(), 9);
    assert!(arena.read(smaller, 8, &mut [0; 2]).is_err());
    assert_eq!(arena.resize(smaller, 0).unwrap(), Block::NULL);
    assert!(arena.len(smaller).is_err());
}

#[test]
fn zero_length_and_bounds_are_explicit() {
    let mut arena = fresh();
    assert_eq!(arena.allocate(0).unwrap(), Block::NULL);
    arena.read(Block::NULL, 0, &mut []).unwrap();
    arena.write(Block::NULL, 0, &[]).unwrap();
    arena.deallocate(Block::NULL).unwrap();
    assert!(arena.read(Block::NULL, 0, &mut [0]).is_err());
    assert!(arena.allocate(u64::MAX).is_err());
    let block = arena.allocate(11).unwrap();
    arena.write(block, 0, &[2; 11]).unwrap();
    let mut output = [77; 12];
    assert_eq!(arena.read(block, 0, &mut output), Err(Error::Bounds));
    assert_eq!(output, [77; 12]);
    assert_eq!(arena.write(block, 10, &[1, 2]), Err(Error::Bounds));
    assert_eq!(arena.read(block, u64::MAX, &mut [0]), Err(Error::Bounds));
}

#[test]
fn corrupt_root_and_header_are_rejected_before_decoding() {
    let mut arena = fresh();
    let block = arena.allocate(10).unwrap();
    arena.set_root(block).unwrap();
    let mut bytes = arena.into_memory().into_bytes();
    bytes[block.offset() as usize - 8..block.offset() as usize].fill(0);
    assert!(matches!(
        Arena::open(VecMemory::from_bytes(bytes), CONTRACT),
        Err(Error::Corrupt(_))
    ));
    assert!(matches!(
        Arena::open(VecMemory::from_bytes(vec![0; 65_536]), CONTRACT),
        Err(Error::UnsupportedFormat)
    ));
    let mut malformed = encode(&Block::NULL);
    malformed[0] = 1;
    assert!(Block::decode(&malformed).is_err());
}

#[derive(Default)]
struct Counted {
    memory: VecMemory,
    reads: Cell<usize>,
    writes: usize,
    written: usize,
    grows: usize,
}
// SAFETY: every operation delegates to one exclusively owned VecMemory.
unsafe impl Memory for Counted {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.grows += 1;
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        self.reads.set(self.reads.get() + 1);
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.writes += 1;
        self.written += bytes.len();
        self.memory.write(at, bytes)
    }
}

#[test]
fn fixed_record_read_combines_header_and_payload_and_growth_does_not_fill() {
    let mut arena = Arena::format(Counted::default(), CONTRACT).unwrap();
    let block = arena.allocate(128).unwrap();
    arena.write(block, 0, &[41; 128]).unwrap();
    let memory = arena.into_memory();
    let before = memory.reads.get();
    let arena = Arena::open(memory, CONTRACT).unwrap();
    let mut bytes = [0; 128];
    cdk_rsx_engine_hylix::using_read(&arena, || {
        cdk_rsx_engine_hylix::with_storage_read(|storage| storage.read(block, 0, &mut bytes))
    })
    .unwrap();
    let memory = arena.into_memory();
    // Open reads the anchor; the frame reads protected slab metadata and one
    // shared object-header/payload segment.
    assert_eq!(memory.reads.get() - before, 3);
    assert_eq!(bytes, [41; 128]);
    let mut arena = Arena::open(memory, CONTRACT).unwrap();
    arena.allocate(4_000_000).unwrap();
    let memory = arena.into_memory();
    assert!(memory.written < 2048, "unused payload must not be filled");
    assert_eq!(memory.grows, 2);
}

#[test]
fn mixed_reuse_resize_and_reopen_preserves_all_live_blocks() {
    let mut arena = fresh();
    let mut live: Vec<(Block, Vec<u8>)> = Vec::new();
    let mut random = 19u64;
    for step in 0..3000 {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        let index = (random >> 32) as usize;
        if live.is_empty() || index % 3 == 0 {
            let len = index % 10_000 + 1;
            let bytes = vec![step as u8; len];
            let block = arena.allocate(len as u64).unwrap();
            arena.write(block, 0, &bytes).unwrap();
            live.push((block, bytes));
        } else if index % 3 == 1 {
            let index = index % live.len();
            let (block, expected) = live.swap_remove(index);
            let mut bytes = vec![0; expected.len()];
            arena.read(block, 0, &mut bytes).unwrap();
            assert_eq!(bytes, expected);
            arena.deallocate(block).unwrap();
        } else {
            let index = index % live.len();
            let (block, expected) = &mut live[index];
            let len = ((random >> 48) as usize % 15_000).max(1);
            let old_len = expected.len();
            *block = arena.resize(*block, len as u64).unwrap();
            let mut prefix = vec![0; old_len.min(len)];
            arena.read(*block, 0, &mut prefix).unwrap();
            assert_eq!(prefix, expected[..prefix.len()]);
            expected.resize(len, step as u8);
            arena.write(*block, 0, expected).unwrap();
        }
        if step % 127 == 0 {
            arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
        }
    }
    for (block, expected) in live {
        let mut bytes = vec![0; expected.len()];
        arena.read(block, 0, &mut bytes).unwrap();
        assert_eq!(bytes, expected);
        arena.deallocate(block).unwrap();
    }
}

#[test]
fn codecs_reject_bad_tags_and_support_zero_sized_values() {
    type Record = (u64, bool, Option<[u16; 3]>, [(); 3]);
    let value: Record = (u64::MAX, true, Some([5, 8, 13]), [(); 3]);
    assert_eq!(decode::<Record>(&encode(&value)).unwrap(), value);
    assert!(bool::decode(&[7]).is_err());
    assert!(Option::<u64>::decode(&[2; 9]).is_err());
    assert!(decode::<Record>(&[0; 5]).is_err());
    assert_eq!(decode::<usize>(&encode(&usize::MAX)).unwrap(), usize::MAX);
    assert_eq!(decode::<isize>(&encode(&isize::MIN)).unwrap(), isize::MIN);
}

#[test]
fn principal_has_a_fixed_bounded_padding_independent_contract() {
    for principal in [
        ic_principal::Principal::management_canister(),
        ic_principal::Principal::anonymous(),
        ic_principal::Principal::from_slice(&[42; 29]),
    ] {
        let bytes = encode(&principal);
        assert_eq!(bytes.len(), 30);
        assert_eq!(
            decode::<ic_principal::Principal>(&bytes).unwrap(),
            principal
        );
        assert!(
            bytes[1 + principal.as_slice().len()..]
                .iter()
                .all(|b| *b == 0)
        );
    }
    assert!(decode::<ic_principal::Principal>(&[30; 30]).is_err());
}

#[derive(Clone, Default)]
struct Failing {
    memory: VecMemory,
    fail_at: Rc<Cell<Option<usize>>>,
    writes: Rc<Cell<usize>>,
}
// SAFETY: cloning makes an independent image; only failure controls/counters
// are shared, and all byte operations delegate to the exclusively owned image.
unsafe impl Memory for Failing {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.writes.set(self.writes.get() + 1);
        if self.fail_at.get() == Some(self.writes.get()) {
            return Err(Error::Capacity);
        }
        self.memory.write(at, bytes)
    }
}

#[test]
fn partial_mutation_aborts_instead_of_returning_an_error_and_host_restores() {
    let mut arena = Arena::format(Failing::default(), CONTRACT).unwrap();
    let existing = arena.allocate(13).unwrap();
    arena.write(existing, 0, &[11; 13]).unwrap();
    let snapshot = arena.into_memory();
    let end = Arena::open(snapshot.clone(), CONTRACT)
        .unwrap()
        .high_water()
        .unwrap();
    // The allocation header is written, then allocator publication fails.
    snapshot.fail_at.set(Some(snapshot.writes.get() + 2));
    let mut arena = Arena::open(snapshot.clone(), CONTRACT).unwrap();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| arena.allocate(20)));
    assert!(
        failure.is_err(),
        "partial mutation must abort, never return Err"
    );
    assert_eq!(
        failure.unwrap_err().downcast_ref::<Error>(),
        Some(&Error::Capacity)
    );
    // This is the native test-host rollback boundary. The partially changed
    // arena is discarded; production IC execution restores the whole message.
    drop(arena);
    snapshot.fail_at.set(None);
    let mut arena = Arena::open(snapshot, CONTRACT).unwrap();
    assert_eq!(arena.high_water().unwrap(), end);
    let mut bytes = [0; 13];
    arena.read(existing, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [11; 13]);
    arena.allocate(20).unwrap();
}

#[test]
fn scoped_read_checks_bounds_before_visiting_and_allows_nested_reads() {
    let mut arena = Arena::format(Counted::default(), CONTRACT).unwrap();
    let block = arena.allocate(8192).unwrap();
    let bytes: Vec<_> = (0..8192).map(|i| (i % 251) as u8).collect();
    arena.write(block, 0, &bytes).unwrap();
    for (at, len) in [
        (0, 0),
        (8, 120),
        (0, 500),
        (20, 4050),
        (4000, 200),
        (0, 8192),
    ] {
        let mut calls = 0;
        arena
            .read_with(block, at, len, &mut |actual| {
                calls += 1;
                assert_eq!(actual, &bytes[at as usize..at as usize + len]);
                assert_eq!(cdk_rsx_engine_hylix::read_value::<u8>(&arena, block, 3)?, 3);
                Ok(())
            })
            .unwrap();
        assert_eq!(calls, 1);
    }
    for (at, len) in [(8190, 3), (u64::MAX, 1), (0, usize::MAX)] {
        let mut called = false;
        assert!(
            arena
                .read_with(block, at, len, &mut |_| {
                    called = true;
                    Ok(())
                })
                .is_err()
        );
        assert!(!called);
    }
    assert_eq!(
        arena.read_with(block, 0, 8, &mut |_| Err(Error::InvalidInput("visitor"))),
        Err(Error::InvalidInput("visitor"))
    );
    arena.deallocate(block).unwrap();
    let mut called = false;
    assert!(
        arena
            .read_with(block, 0, 8, &mut |_| {
                called = true;
                Ok(())
            })
            .is_err()
    );
    assert!(!called);
}
