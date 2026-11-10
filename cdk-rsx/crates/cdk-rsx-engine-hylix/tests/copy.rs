use cdk_rsx_engine_hylix::{Arena, Block, Error, Result, Storage, WorkingSetConfig};
use cdk_rsx_platform::memory::VecMemory;
use std::cell::Cell;

const CONTRACT: [u8; 32] = [0x45; 32];
fn arena() -> Arena<VecMemory> {
    Arena::format_with_config(
        VecMemory::new(),
        CONTRACT,
        WorkingSetConfig {
            segment_bytes: 512,
            max_segments: 1,
            retain_clean: true,
        },
    )
    .unwrap()
}

struct Observed {
    arena: Arena<VecMemory>,
    reads: Cell<usize>,
    fail_after_write: bool,
    writes: usize,
}
impl Storage for Observed {
    fn frame_begin(&self, writable: bool) -> Result<()> {
        self.arena.frame_begin(writable)
    }
    fn frame_finish(&mut self) -> Result<()> {
        self.arena.frame_finish()
    }
    fn frame_discard(&self) {
        self.arena.frame_discard();
    }
    fn allocate(&mut self, len: u64) -> Result<Block> {
        self.arena.allocate(len)
    }
    fn deallocate(&mut self, block: Block) -> Result<()> {
        self.arena.deallocate(block)
    }
    fn resize(&mut self, block: Block, len: u64) -> Result<Block> {
        self.arena.resize(block, len)
    }
    fn len(&self, block: Block) -> Result<u64> {
        self.arena.len(block)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> Result<()> {
        self.reads.set(self.reads.get() + 1);
        self.arena.read(block, at, out)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.writes += 1;
        self.arena.write(block, at, bytes)?;
        if self.fail_after_write {
            return Err(Error::Corrupt("injected after first copy write"));
        }
        Ok(())
    }
}

#[test]
fn encoded_copy_matches_memmove_for_overlap_crossing_and_one_slot_eviction() {
    for wrapped in [false, true] {
        let mut provider = Observed {
            arena: arena(),
            reads: Cell::new(0),
            writes: 0,
            fail_after_write: false,
        };
        let mut expected: std::vec::Vec<_> = (0..20000).map(|i| (i % 251) as u8).collect();
        let block = provider.allocate(expected.len() as u64).unwrap();
        provider.write(block, 0, &expected).unwrap();
        let storage: &mut dyn Storage = if wrapped {
            &mut provider
        } else {
            &mut provider.arena
        };
        storage.frame_begin(true).unwrap();
        for (from, to, len) in [
            (1, 2, 93),
            (2, 1, 93),
            (0, 1, 16000),
            (1, 0, 16000),
            (111, 8011, 7100),
            (8011, 111, 7100),
            (0, 0, 20000),
        ] {
            expected.copy_within(from..from + len, to);
            storage
                .copy_bytes(block, from as u64, block, to as u64, len as u64)
                .unwrap();
            let mut got = vec![0; expected.len()];
            storage.read(block, 0, &mut got).unwrap();
            assert_eq!(got, expected, "wrapped={wrapped}, {from}->{to}, len={len}");
        }
        let target = storage.allocate(expected.len() as u64).unwrap();
        storage
            .copy_bytes(block, 0, target, 0, expected.len() as u64)
            .unwrap();
        let mut got = vec![0; expected.len()];
        storage.read(target, 0, &mut got).unwrap();
        assert_eq!(
            got, expected,
            "cross-allocation transfers preserve exact encoded bytes"
        );
        storage.deallocate(target).unwrap();
        storage.frame_finish().unwrap();
        if wrapped {
            assert!(provider.reads.get() > 0 && provider.writes > 1);
        }
        let reopened = Arena::open_with_config(
            provider.arena.into_memory(),
            CONTRACT,
            WorkingSetConfig {
                segment_bytes: 512,
                max_segments: 1,
                retain_clean: true,
            },
        )
        .unwrap();
        let mut got = vec![0; expected.len()];
        reopened.read(block, 0, &mut got).unwrap();
        assert_eq!(
            got, expected,
            "committed bytes must survive losing every cache entry"
        );
    }
}

#[test]
fn full_bounds_and_both_generations_are_checked_before_any_destination_write() {
    let mut provider = Observed {
        arena: arena(),
        reads: Cell::new(0),
        writes: 0,
        fail_after_write: false,
    };
    let source = provider.allocate(12000).unwrap();
    let target = provider.allocate(12000).unwrap();
    provider.write(source, 0, &[7; 12000]).unwrap();
    provider.write(target, 0, &[19; 12000]).unwrap();
    let stale = provider.allocate(12000).unwrap();
    provider.deallocate(stale).unwrap();
    let reused = provider.allocate(12000).unwrap();
    assert_eq!(stale.offset(), reused.offset());
    assert_ne!(stale.generation(), reused.generation());
    for wrapped in [false, true] {
        let writes = provider.writes;
        let storage: &mut dyn Storage = if wrapped {
            &mut provider
        } else {
            &mut provider.arena
        };
        storage.frame_begin(true).unwrap();
        for (from, from_at, to, to_at, len) in [
            (source, 1, target, 0, 12000),
            (source, 0, target, 1, 12000),
            (source, 0, target, u64::MAX, 2),
            (source, u64::MAX, target, 0, 2),
            (stale, 0, target, 0, 9000),
            (source, 0, stale, 0, 9000),
        ] {
            assert!(storage.copy_bytes(from, from_at, to, to_at, len).is_err());
        }
        let mut got = [0; 12000];
        storage.read(target, 0, &mut got).unwrap();
        assert_eq!(got, [19; 12000]);
        storage.frame_finish().unwrap();
        assert_eq!(
            provider.writes, writes,
            "default providers must not reach even their first write"
        );
    }
}

#[test]
fn read_only_copy_rejects_before_dirtying_and_zero_sized_null_copy_is_valid() {
    let mut arena = arena();
    let block = arena.allocate(64).unwrap();
    arena.write(block, 0, &[17; 64]).unwrap();
    arena.frame_begin(false).unwrap();
    assert!(matches!(
        arena.copy_bytes(block, 0, block, 8, 32),
        Err(Error::InvalidInput(_))
    ));
    arena.frame_discard();
    let mut got = [0; 64];
    arena.read(block, 0, &mut got).unwrap();
    assert_eq!(got, [17; 64]);
    arena.copy_bytes(Block::NULL, 0, Block::NULL, 0, 0).unwrap();
    assert!(arena.copy_bytes(Block::NULL, 1, Block::NULL, 0, 0).is_err());
}

#[test]
fn a_provider_error_after_the_first_copy_write_traps_before_frame_publication() {
    let mut provider = Observed {
        arena: arena(),
        reads: Cell::new(0),
        writes: 0,
        fail_after_write: false,
    };
    let block = provider.allocate(64).unwrap();
    let original: std::vec::Vec<_> = (0..64u8).collect();
    provider.write(block, 0, &original).unwrap();
    provider.frame_begin(true).unwrap();
    provider.fail_after_write = true;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        provider.copy_bytes(block, 0, block, 16, 8)
    }));
    assert!(
        result.is_err(),
        "an Err after a write attempt cannot authorize frame commit"
    );
    assert_eq!(
        provider.writes, 2,
        "failure was on the very first copy write"
    );
    provider.frame_discard();
    let mut got = [0; 64];
    provider.read(block, 0, &mut got).unwrap();
    assert_eq!(got.as_slice(), original);
}
