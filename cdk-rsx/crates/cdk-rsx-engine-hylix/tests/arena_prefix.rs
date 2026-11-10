use cdk_rsx_engine_hylix::{Arena, Block, Codec, Error, Storage};
use cdk_rsx_platform::memory::{Memory, MemoryResult, VecMemory};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Read {
    at: u64,
    len: usize,
    zeroed: bool,
}
#[derive(Clone, Default)]
struct Trace {
    reads: Rc<RefCell<Vec<Read>>>,
    writes: Rc<RefCell<Vec<(u64, usize)>>>,
    fail: Rc<Cell<bool>>,
}
impl Trace {
    fn reset(&self) {
        self.reads.borrow_mut().clear();
        self.writes.borrow_mut().clear();
    }
}
struct Checked {
    memory: VecMemory,
    trace: Trace,
}
// SAFETY: the exclusively owned VecMemory is forwarded unchanged. The shared
// controls can inspect counters or fail a read, but cannot mutate saved bytes.
unsafe impl Memory for Checked {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        // A Memory implementation may inspect the entire initialized input
        // slice even before it copies the backing bytes into it.
        self.trace.reads.borrow_mut().push(Read {
            at,
            len: out.len(),
            zeroed: out.iter().all(|byte| *byte == 0),
        });
        if self.trace.fail.replace(false) {
            return Err(Error::Capacity);
        }
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.trace.writes.borrow_mut().push((at, bytes.len()));
        self.memory.write(at, bytes)
    }
}
fn fresh() -> (Arena<Checked>, Trace) {
    let trace = Trace::default();
    (
        Arena::format(
            Checked {
                memory: VecMemory::new(),
                trace: trace.clone(),
            },
            [53; 32],
        )
        .unwrap(),
        trace,
    )
}

fn payload_reads(trace: &Trace, block: Block) -> Vec<Read> {
    let metadata = ((block.generation() >> 24) << 4) / 4096 * 4096;
    trace
        .reads
        .borrow()
        .iter()
        .copied()
        .filter(|read| read.at != metadata)
        .collect()
}

#[test]
fn segment_fills_are_initialized_and_repeat_reads_lend_the_cached_bytes() {
    let (mut arena, trace) = fresh();
    let block = arena.allocate(8_192).unwrap();
    let expected: Vec<_> = (0..8_192).map(|n| (n % 251) as u8).collect();
    arena.write(block, 0, &expected).unwrap();
    for (at, len) in [
        (0, 1),
        (239, 1),
        (240, 1),
        (1007, 1),
        (1008, 1),
        (4063, 1),
        (4079, 1),
        (4079, 2),
        (4080, 1),
        (7, 993),
    ] {
        // Exercise the full descriptor/header miss path after cache loss.
        arena.frame_discard();
        trace.reset();
        cdk_rsx_engine_hylix::using_read(&arena, || {
            let mut calls = 0;
            arena.read_with(block, at, len, &mut |bytes| {
                calls += 1;
                assert_eq!(bytes, &expected[at as usize..at as usize + len]);
                Ok(())
            })?;
            assert_eq!(calls, 1);
            let source = block.offset() - 16;
            let last = (block.offset() + at + len as u64 - 1) / 4096 * 4096;
            let mut wanted = vec![Read {
                at: source,
                len: 4096,
                zeroed: true,
            }];
            if last != source {
                wanted.push(Read {
                    at: last,
                    len: 4096,
                    zeroed: true,
                });
            }
            assert_eq!(payload_reads(&trace, block), wanted);
            assert!(trace.writes.borrow().is_empty());
            trace.reset();
            let mut copied = vec![77; len + 4];
            arena.read(block, at, &mut copied[2..2 + len])?;
            assert_eq!(&copied[..2], &[77; 2]);
            assert_eq!(
                &copied[2..2 + len],
                &expected[at as usize..at as usize + len]
            );
            assert_eq!(&copied[2 + len..], &[77; 2]);
            assert!(
                trace.reads.borrow().is_empty(),
                "repeat reads hit the same initialized segments"
            );
            assert!(trace.writes.borrow().is_empty());
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn buffered_visitors_check_logical_ranges_and_corrupt_headers_before_callbacks() {
    let (mut arena, _) = fresh();
    let block = arena.allocate(11).unwrap();
    arena.write(block, 0, &[3; 11]).unwrap();
    cdk_rsx_engine_hylix::using_read(&arena, || {
        for (at, len) in [(10, 2), (12, 0), (u64::MAX, 1), (0, usize::MAX)] {
            assert_eq!(
                arena.read_with(block, at, len, &mut |_| panic!(
                    "invalid logical range reached callback"
                )),
                Err(Error::Bounds)
            );
        }
        arena.read_with(block, 11, 0, &mut |bytes| {
            assert!(bytes.is_empty());
            Ok(())
        })?;
        arena.read_with(Block::NULL, 0, 0, &mut |bytes| {
            assert!(bytes.is_empty());
            Ok(())
        })?;
        for offset in [16, block.offset() - 1] {
            let mut bytes = [0; Block::SIZE];
            bytes[..8].copy_from_slice(&offset.to_le_bytes());
            bytes[8..].copy_from_slice(&block.generation().to_le_bytes());
            let malformed = Block::decode(&bytes)?;
            assert_eq!(
                arena.read_with(malformed, 0, 1, &mut |_| panic!(
                    "invalid address reached callback"
                )),
                Err(Error::Corrupt("Hylix block address"))
            );
        }
        Ok(())
    })
    .unwrap();
    let memory = arena.into_memory().memory;
    let live = 1u64 << 63;
    for (generation, packed, error) in [
        (block.generation() + 1, live | 11, "stale Hylix block"),
        (block.generation(), 11, "stale Hylix block"),
        (
            block.generation(),
            live | (53 << 56) | 11,
            "stale Hylix block",
        ),
        (block.generation(), live, "stale Hylix block"),
        (block.generation(), live | 17, "Hylix block capacity"),
        (
            block.generation(),
            live | (52 << 56) | 11,
            "Hylix block capacity",
        ),
    ] {
        let mut changed = memory.clone();
        changed
            .write(block.offset() - 16, &generation.to_le_bytes())
            .unwrap();
        changed
            .write(block.offset() - 8, &packed.to_le_bytes())
            .unwrap();
        let arena = Arena::open(changed, [53; 32]).unwrap();
        cdk_rsx_engine_hylix::using_read(&arena, || {
            assert_eq!(
                arena.read_with(block, 0, 1, &mut |_| panic!(
                    "corrupt header reached callback"
                )),
                Err(Error::Corrupt(error))
            );
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn visitor_unwind_releases_segment_pin_and_provider_read_borrow() {
    let (mut arena, trace) = fresh();
    let block = arena.allocate(64).unwrap();
    arena.write(block, 0, &[19; 64]).unwrap();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        cdk_rsx_engine_hylix::using(&mut arena, || {
            cdk_rsx_engine_hylix::with_storage_read(|storage| {
                storage.read_with(block, 0, 64, &mut |bytes| {
                    assert_eq!(bytes, &[19; 64]);
                    assert_eq!(
                        cdk_rsx_engine_hylix::with_storage(|storage| storage.deallocate(block)),
                        Err(Error::InvalidInput("Hylix context borrowed"))
                    );
                    cdk_rsx_engine_hylix::with_storage_read(|nested| {
                        nested.read_with(block, 0, 1, &mut |inner| {
                            assert_eq!(inner, &[19]);
                            Ok(())
                        })
                    })?;
                    panic!("visitor unwind");
                })
            })
        })
        .unwrap();
    }));
    assert!(outcome.is_err());
    trace.reset();
    cdk_rsx_engine_hylix::using_read(&arena, || {
        cdk_rsx_engine_hylix::with_storage_read(|storage| {
            storage.read_with(block, 0, 64, &mut |bytes| {
                assert_eq!(bytes, &[19; 64]);
                Ok(())
            })
        })
    })
    .unwrap();
    assert_eq!(
        payload_reads(&trace, block),
        vec![Read {
            at: block.offset() - 16,
            len: 4096,
            zeroed: true
        }]
    );
    assert!(trace.writes.borrow().is_empty());
}

#[cfg(feature = "working-set-profile")]
#[test]
fn cached_header_visitors_need_one_payload_cache_lookup() {
    let (mut arena, _) = fresh();
    let block = arena.allocate(64).unwrap();
    arena.write(block, 0, &[7; 64]).unwrap();
    cdk_rsx_engine_hylix::using_read(&arena, || {
        arena.reset_working_set_stats();
        for _ in 0..3 {
            arena.read_with(block, 8, 32, &mut |bytes| {
                assert_eq!(bytes, &[7; 32]);
                Ok(())
            })?;
        }
        let stats = arena.working_set_stats();
        assert_eq!(
            (stats.misses, stats.hits, stats.reads, stats.read_bytes),
            (1, 2, 1, 4096)
        );
        Ok(())
    })
    .unwrap();
}

#[test]
fn nested_visitors_and_failed_segment_fills_preserve_outer_bytes_and_errors() {
    let (mut arena, trace) = fresh();
    let block = arena.allocate(8_192).unwrap();
    arena.write(block, 0, &[91; 8_192]).unwrap();
    trace.reset();
    cdk_rsx_engine_hylix::using_read(&arena, || {
        assert_eq!(
            arena.read_with(block, 8, 300, &mut |outer| {
                assert_eq!(outer, &[91; 300]);
                assert_eq!(
                    arena.read_with(block, 1008, 1, &mut |inner| {
                        assert_eq!(inner, &[91]);
                        Err(Error::InvalidInput("inner"))
                    }),
                    Err(Error::InvalidInput("inner"))
                );
                assert_eq!(outer, &[91; 300], "nested reads preserve the parent loan");
                Err(Error::InvalidInput("outer"))
            }),
            Err(Error::InvalidInput("outer"))
        );
        assert_eq!(
            payload_reads(&trace, block),
            vec![Read {
                at: block.offset() - 16,
                len: 4096,
                zeroed: true
            }]
        );
        Ok(())
    })
    .unwrap();
    assert!(trace.writes.borrow().is_empty());
    trace.fail.set(true);
    cdk_rsx_engine_hylix::using_read(&arena, || {
        let mut called = false;
        assert_eq!(
            arena.read_with(block, 0, 8, &mut |_| {
                called = true;
                Ok(())
            }),
            Err(Error::Capacity)
        );
        assert!(!called);
        arena.read_with(block, 0, 8, &mut |bytes| {
            assert_eq!(bytes, &[91; 8]);
            Ok(())
        })?;
        Ok(())
    })
    .unwrap();
    assert!(trace.writes.borrow().is_empty());
}

#[test]
fn exact_bounds_empty_reads_and_stale_reuse_still_validate_before_visiting() {
    let (mut arena, trace) = fresh();
    let block = arena.allocate(11).unwrap();
    arena.write(block, 0, &[3; 11]).unwrap();
    trace.reset();
    for (at, len) in [(10, 2), (u64::MAX, 1), (0, usize::MAX)] {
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
    assert_eq!(arena.write(block, 10, &[2; 2]), Err(Error::Bounds));
    assert!(trace.writes.borrow().is_empty());
    trace.reset();
    arena
        .read_with(Block::NULL, 0, 0, &mut |bytes| {
            assert!(bytes.is_empty());
            Ok(())
        })
        .unwrap();
    arena.read(Block::NULL, 0, &mut []).unwrap();
    assert!(trace.reads.borrow().is_empty());
    arena
        .read_with(block, 11, 0, &mut |bytes| {
            assert!(bytes.is_empty());
            Ok(())
        })
        .unwrap();
    assert!(
        trace.reads.borrow().is_empty(),
        "a validated cached header serves an empty read without backing IO"
    );
    arena.deallocate(block).unwrap();
    let replacement = arena.allocate(11).unwrap();
    assert_eq!(block.offset(), replacement.offset());
    assert_ne!(block.generation(), replacement.generation());
    arena.write(replacement, 0, &[7; 11]).unwrap();
    for len in [0, 1, 11] {
        let mut called = false;
        assert!(
            arena
                .read_with(block, 0, len, &mut |_| {
                    called = true;
                    Ok(())
                })
                .is_err()
        );
        assert!(!called);
    }
    let mut output = [77; 11];
    assert!(arena.read(block, 0, &mut output).is_err());
    assert_eq!(output, [77; 11]);
    arena.read(replacement, 0, &mut output).unwrap();
    assert_eq!(output, [7; 11]);
}
