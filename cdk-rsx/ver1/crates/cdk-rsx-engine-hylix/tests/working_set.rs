//! Focused fresh-arena qualification; provider traffic is not IC instructions.
use cdk_rsx_engine_hylix::{
    Arena, Error, Storage, WorkingSetConfig, using, using_read, with_storage, with_storage_read,
};
use cdk_rsx_platform::memory::{Memory, MemoryResult, VecMemory};
use std::{cell::Cell, rc::Rc};

#[derive(Default)]
struct Traffic {
    reads: Cell<u64>,
    bytes_read: Cell<u64>,
    writes: Cell<u64>,
    bytes_written: Cell<u64>,
    anchor_reads: Cell<u64>,
    anchor_writes: Cell<u64>,
}
struct Counted {
    memory: VecMemory,
    traffic: Rc<Traffic>,
}
unsafe impl Memory for Counted {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> MemoryResult<()> {
        self.traffic.reads.set(self.traffic.reads.get() + 1);
        self.traffic
            .bytes_read
            .set(self.traffic.bytes_read.get() + out.len() as u64);
        if at < 4096 {
            self.traffic
                .anchor_reads
                .set(self.traffic.anchor_reads.get() + 1);
        }
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.traffic.writes.set(self.traffic.writes.get() + 1);
        self.traffic
            .bytes_written
            .set(self.traffic.bytes_written.get() + bytes.len() as u64);
        if at < 4096 {
            self.traffic
                .anchor_writes
                .set(self.traffic.anchor_writes.get() + 1);
        }
        self.memory.write(at, bytes)
    }
}
fn fresh(max_segments: usize) -> (Arena<Counted>, Rc<Traffic>) {
    let traffic = Rc::new(Traffic::default());
    let memory = Counted {
        memory: VecMemory::new(),
        traffic: Rc::clone(&traffic),
    };
    let arena = Arena::format_with_config(
        memory,
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 4096,
            max_segments,
            retain_clean: false,
        },
    )
    .unwrap();
    (arena, traffic)
}

#[test]
fn hot_rows_load_once_flush_one_span_and_reopen_cold() {
    let (mut arena, traffic) = fresh(4);
    let row = arena.allocate(128).unwrap();
    arena.write(row, 0, &[0; 128]).unwrap();
    let reads = traffic.reads.get();
    let writes = traffic.writes.get();
    let bytes_written = traffic.bytes_written.get();
    using(&mut arena, || {
        with_storage(|s| {
            for value in 1u64..=1000 {
                s.write(row, 64, &value.to_le_bytes())?;
                let mut got = [0; 8];
                s.read(row, 64, &mut got)?;
                assert_eq!(u64::from_le_bytes(got), value);
            }
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(traffic.reads.get() - reads, 1);
    assert_eq!(traffic.writes.get() - writes, 1);
    assert_eq!(traffic.bytes_written.get() - bytes_written, 8);
    let stats = arena.working_set_stats();
    #[cfg(feature = "working-set-profile")]
    assert_eq!(
        (
            stats.reads,
            stats.read_bytes,
            stats.writes,
            stats.written_bytes
        ),
        (1, 4096, 1, 8)
    );
    eprintln!("hot-row: {stats:?}");
    let arena = Arena::open(arena.into_memory(), [13; 32]).unwrap();
    using_read(&arena, || {
        with_storage_read(|s| {
            let mut got = [0; 8];
            s.read(row, 64, &mut got)?;
            assert_eq!(u64::from_le_bytes(got), 1000);
            Ok(())
        })
    })
    .unwrap();
    #[cfg(feature = "working-set-profile")]
    assert_eq!(arena.working_set_stats().misses, 2); // cold descriptor and payload
}

#[test]
fn nested_read_pins_outer_buffer_and_falls_back_when_cache_is_full() {
    let (mut arena, traffic) = fresh(1);
    let a = arena.allocate(64).unwrap();
    let b = arena.allocate(128).unwrap();
    let c = arena.allocate(256).unwrap();
    arena.write(a, 0, &[17; 64]).unwrap();
    arena.write(b, 0, &[29; 128]).unwrap();
    arena.write(c, 0, &[43; 256]).unwrap();
    let writes = traffic.writes.get();
    using_read(&arena, || {
        with_storage_read(|s| {
            s.read_with(a, 0, 64, &mut |outer| {
                let pointer = outer.as_ptr();
                s.read_with(b, 0, 128, &mut |middle| {
                    s.read_with(c, 0, 256, &mut |inner| {
                        assert_eq!(inner, [43; 256]);
                        Ok(())
                    })?;
                    assert_eq!(middle, [29; 128]);
                    Ok(())
                })?;
                assert_eq!(outer.as_ptr(), pointer);
                assert_eq!(outer, [17; 64]);
                Ok(())
            })
        })
    })
    .unwrap();
    assert_eq!(
        traffic.writes.get(),
        writes,
        "queries must not write on fill/eviction/end"
    );
    let stats = arena.working_set_stats();
    #[cfg(feature = "working-set-profile")]
    {
        assert_eq!(stats.peak_segments, 1);
        assert!(stats.uncached_reads >= 2);
    }
    #[cfg(not(feature = "working-set-profile"))]
    let _ = stats;
    // No populated cache survives query completion.
    let _memory = arena.into_memory();
}

#[test]
fn query_evictions_never_flush_and_unrelated_fresh_arenas_do_not_alias() {
    let (mut arena, traffic) = fresh(1);
    let mut blocks = Vec::new();
    for len in [32, 64, 128, 256, 512, 1024] {
        let block = arena.allocate(len).unwrap();
        arena
            .write(block, 0, &vec![len.trailing_zeros() as u8; len as usize])
            .unwrap();
        blocks.push((block, len));
    }
    let writes = traffic.writes.get();
    using_read(&arena, || {
        with_storage_read(|s| {
            for (block, len) in &blocks {
                let mut bytes = vec![0; *len as usize];
                s.read(*block, 0, &mut bytes)?;
                assert!(bytes.iter().all(|n| *n == len.trailing_zeros() as u8));
            }
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(traffic.writes.get(), writes);
    #[cfg(feature = "working-set-profile")]
    assert!(arena.working_set_stats().evictions > 0);
    let arena = Arena::open(arena.into_memory(), [13; 32]).unwrap();
    assert_eq!(arena.working_set_stats().reads, 0);
}

#[test]
fn free_reuse_invalidates_old_generation_inside_the_same_buffered_frame() {
    let (mut arena, _) = fresh(2);
    using(&mut arena, || {
        with_storage(|s| {
            let old = s.allocate(64)?;
            s.write(old, 0, &[3; 64])?;
            s.deallocate(old)?;
            let new = s.allocate(96)?;
            assert_eq!(old.offset(), new.offset());
            assert_ne!(old.generation(), new.generation());
            assert!(s.read(old, 0, &mut [0]).is_err());
            for len in [0, 1, 64] {
                assert!(
                    s.read_with(old, 0, len, &mut |_| panic!(
                        "stale allocation reached callback"
                    ))
                    .is_err()
                );
            }
            s.write(new, 0, &[7; 96])?;
            s.read_with(new, 0, 96, &mut |bytes| {
                assert_eq!(bytes, [7; 96]);
                Ok(())
            })?;
            let mut bytes = [0; 96];
            s.read(new, 0, &mut bytes)?;
            assert_eq!(bytes, [7; 96]);
            Ok(())
        })
    })
    .unwrap();
}

#[test]
fn allocator_anchor_batches_across_data_eviction_and_reopens_with_exact_reuse() {
    let (mut arena, traffic) = fresh(1);
    let anchor_reads = traffic.anchor_reads.get();
    let anchor_writes = traffic.anchor_writes.get();
    let mut freed = Vec::new();
    let rows = using(&mut arena, || {
        with_storage(|s| {
            let mut rows = Vec::new();
            for n in 0u64..100 {
                let row = s.allocate(64)?;
                s.write(row, 0, &n.to_le_bytes())?;
                rows.push(row);
            }
            for row in rows.iter().step_by(3) {
                s.deallocate(*row)?;
                freed.push(*row);
            }
            Ok(rows)
        })
    })
    .unwrap();
    // Data spans several segments and repeatedly evicts the only slot. The
    // decoded anchor does not compete with data or republish on each eviction.
    eprintln!(
        "allocator-batch: anchor_reads={}, anchor_writes={}, {:?}",
        traffic.anchor_reads.get() - anchor_reads,
        traffic.anchor_writes.get() - anchor_writes,
        arena.working_set_stats()
    );
    assert_eq!(traffic.anchor_reads.get() - anchor_reads, 1);
    assert_eq!(traffic.anchor_writes.get() - anchor_writes, 1);
    let end = arena.high_water().unwrap();
    let image = arena.into_memory();
    let mut arena = Arena::open_with_config(
        image,
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 4096,
            max_segments: 1,
            retain_clean: true,
        },
    )
    .unwrap();
    let writes = traffic.writes.get();
    using_read(&arena, || {
        with_storage_read(|s| {
            for (n, row) in rows.iter().enumerate().filter(|(n, _)| n % 3 != 0) {
                let mut bytes = [0; 8];
                s.read(*row, 0, &mut bytes)?;
                assert_eq!(u64::from_le_bytes(bytes), n as u64);
            }
            for old in &freed {
                assert!(s.len(*old).is_err());
            }
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(
        traffic.writes.get(),
        writes,
        "populated query cannot publish allocator state"
    );
    using(&mut arena, || {
        with_storage(|s| {
            let mut holes: std::collections::BTreeMap<_, _> = freed
                .iter()
                .map(|old| (old.offset(), old.generation()))
                .collect();
            for _ in &freed {
                let new = s.allocate(96)?;
                let old_generation = holes
                    .remove(&new.offset())
                    .expect("reuse a persisted free slot");
                assert_ne!(new.generation(), old_generation);
            }
            assert!(holes.is_empty());
            for old in &freed {
                assert!(s.len(*old).is_err());
            }
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(
        arena.high_water().unwrap(),
        end,
        "reopened free list supplies every allocation"
    );
    let mut arena = Arena::open(arena.into_memory(), [13; 32]).unwrap();
    assert_eq!(
        arena.allocate(64).unwrap().offset(),
        rows.last().unwrap().offset() + 128
    );
}

#[test]
fn discarded_allocator_changes_reload_committed_anchor_and_queries_reject_mutation() {
    let (mut arena, traffic) = fresh(4);
    let live = using(&mut arena, || {
        with_storage(|s| {
            let row = s.allocate(64)?;
            s.write(row, 0, &[23; 8])?;
            Ok(row)
        })
    })
    .unwrap();
    let end = arena.high_water().unwrap();
    let writes = traffic.writes.get();
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        using(&mut arena, || {
            with_storage(|s| -> Result<(), Error> {
                s.allocate(512)?;
                s.deallocate(live)?;
                panic!("discard pending allocator metadata");
            })
        })
        .unwrap();
    }));
    assert!(panic.is_err());
    assert_eq!(
        traffic.writes.get(),
        writes,
        "unflushed frame does not publish any allocator change"
    );
    assert_eq!(
        arena.high_water().unwrap(),
        end,
        "discard invalidates the decoded frontier"
    );
    assert_eq!(
        arena.len(live).unwrap(),
        64,
        "discard invalidates the pending free list"
    );
    arena.frame_begin(false).unwrap();
    assert_eq!(
        arena.allocate(64),
        Err(Error::InvalidInput("read-only Hylix working set"))
    );
    assert_eq!(
        arena.deallocate(live),
        Err(Error::InvalidInput("read-only Hylix working set"))
    );
    assert_eq!(
        arena.frame_finish(),
        Err(Error::InvalidInput("no writable working set"))
    );
    arena.frame_discard();
    assert_eq!(traffic.writes.get(), writes);
    let next = arena.allocate(64).unwrap();
    assert_eq!(
        next.generation(),
        live.generation() + 1,
        "aborted generation was never committed"
    );
    let arena = Arena::open(arena.into_memory(), [13; 32]).unwrap();
    assert_eq!(arena.len(next).unwrap(), 64);
    let mut bytes = [0; 8];
    arena.read(live, 0, &mut bytes).unwrap();
    assert_eq!(bytes, [23; 8]);
}

#[test]
fn ordinary_error_flushes_and_panic_discards_working_buffers() {
    let (mut arena, traffic) = fresh(4);
    let row = arena.allocate(8).unwrap();
    arena.write(row, 0, &4u64.to_le_bytes()).unwrap();
    let result: Result<(), Error> = using(&mut arena, || {
        with_storage(|s| {
            s.write(row, 0, &7u64.to_le_bytes())?;
            Err(Error::InvalidInput("business rejection after mutation"))
        })
    });
    assert!(result.is_err());
    let mut got = [0; 8];
    arena.read(row, 0, &mut got).unwrap();
    assert_eq!(u64::from_le_bytes(got), 7);
    let before = traffic.writes.get();
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        using(&mut arena, || {
            with_storage(|s| -> Result<(), Error> {
                s.write(row, 0, &11u64.to_le_bytes())?;
                panic!("late abort");
            })
        })
        .unwrap();
    }));
    assert!(panic.is_err());
    assert_eq!(
        traffic.writes.get(),
        before,
        "one non-evicted dirty buffer must be discarded"
    );
    // This only verifies buffer discard. General native recovery must restore
    // the complete host image; IC rollback remains the production authority.
    let _memory = arena.into_memory();
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Counters {
    count: u64,
    sum: u64,
}
// SAFETY: the exact repr(C) layout is two adjacent initialized u64 values.
unsafe impl cdk_rsx_engine_hylix::plain::Plain for Counters {}
const _: () = assert!(core::mem::size_of::<Counters>() == 16);
const _: () = assert!(core::mem::offset_of!(Counters, sum) == 8);

#[test]
fn native_typed_records_keep_only_offsets_and_reopen_without_saved_pointers() {
    let (mut arena, traffic) = fresh(4);
    let record = arena
        .plain_frame(|frame| {
            let record = frame.new(Counters { count: 0, sum: 0 })?;
            for n in 1..=1000 {
                frame.write(record, |row| {
                    row.count += 1;
                    row.sum += n;
                })?;
            }
            assert_eq!(
                frame.read(record, |row| *row)?,
                Counters {
                    count: 1000,
                    sum: 500_500
                }
            );
            Ok(record)
        })
        .unwrap();
    let mut arena = Arena::open(arena.into_memory(), [13; 32]).unwrap();
    let reads = traffic.reads.get();
    arena
        .plain_frame(|frame| {
            assert_eq!(
                frame.read(record, |row| *row)?,
                Counters {
                    count: 1000,
                    sum: 500_500
                }
            );
            frame.write(record, |row| row.count += 1)?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        traffic.reads.get() - reads,
        2,
        "protected descriptor and record segments"
    );
    eprintln!("plain-record: {:?}", arena.working_set_stats());
}

#[test]
fn every_small_slab_allocation_keeps_its_header_and_payload_in_one_segment() {
    for segment_bytes in [512, 4096, 16_384] {
        let mut arena = Arena::format_with_config(
            VecMemory::new(),
            [13; 32],
            WorkingSetConfig {
                segment_bytes,
                max_segments: 4,
                retain_clean: false,
            },
        )
        .unwrap();
        for len in [16, 31, 64, 127, 200, 300, 496] {
            for _ in 0..13 {
                let block = arena.allocate(len).unwrap();
                let start = block.offset() - 16;
                let end = block.offset() + len - 1;
                assert_eq!(start / segment_bytes as u64, end / segment_bytes as u64);
            }
        }
    }
}

#[test]
fn oversized_request_rejects_before_changing_allocator_bytes() {
    let mut arena = Arena::format(VecMemory::new(), [13; 32]).unwrap();
    let live = arena.allocate(16).unwrap();
    arena.write(live, 0, &[7; 16]).unwrap();
    let memory = arena.into_memory();
    let before = memory.clone().into_bytes();
    let mut arena = Arena::open(memory, [13; 32]).unwrap();
    let result = using(&mut arena, || {
        with_storage(|s| s.allocate(u64::MAX).map(|_| ()))
    });
    assert_eq!(result, Err(Error::Capacity));
    assert_eq!(arena.into_memory().into_bytes(), before);
}

#[test]
fn native_record_slab_geometry_is_frozen_on_reopen() {
    let arena = Arena::format_with_config(
        VecMemory::new(),
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 512,
            max_segments: 4,
            retain_clean: false,
        },
    )
    .unwrap();
    let image = arena.into_memory();
    assert!(matches!(
        Arena::open(image.clone(), [13; 32]),
        Err(Error::UnsupportedFormat)
    ));
    let _arena = Arena::open_with_config(
        image,
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 512,
            max_segments: 16,
            retain_clean: false,
        },
    )
    .unwrap();
}

#[test]
fn clean_cache_survives_updates_but_cannot_change_committed_stable_state() {
    let (arena, traffic) = fresh(4);
    let memory = arena.into_memory();
    let mut arena = Arena::open_with_config(
        memory,
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 4096,
            max_segments: 4,
            retain_clean: true,
        },
    )
    .unwrap();
    let row = arena.allocate(64).unwrap();
    arena.write(row, 0, &[0; 64]).unwrap();
    using(&mut arena, || {
        with_storage(|s| s.write(row, 16, &17u64.to_le_bytes()))
    })
    .unwrap();
    let reads = traffic.reads.get();
    let writes = traffic.writes.get();
    using(&mut arena, || {
        with_storage(|s| {
            let mut bytes = [0; 8];
            s.read(row, 16, &mut bytes)?;
            assert_eq!(u64::from_le_bytes(bytes), 17);
            s.write(row, 16, &29u64.to_le_bytes())
        })
    })
    .unwrap();
    assert_eq!(
        traffic.reads.get(),
        reads,
        "second update uses only coherent clean bytes"
    );
    assert_eq!(
        traffic.writes.get(),
        writes + 1,
        "second update still commits before return"
    );
    let arena = Arena::open(arena.into_memory(), [13; 32]).unwrap();
    let mut bytes = [0; 8];
    arena.read(row, 16, &mut bytes).unwrap();
    assert_eq!(
        u64::from_le_bytes(bytes),
        29,
        "cache loss cannot lose a committed mutation"
    );
}

#[test]
fn unscoped_writes_allocation_resize_and_root_changes_invalidate_clean_aliases() {
    let (arena, _) = fresh(4);
    let mut arena = Arena::open_with_config(
        arena.into_memory(),
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 4096,
            max_segments: 4,
            retain_clean: true,
        },
    )
    .unwrap();
    let row = arena.allocate(64).unwrap();
    arena.write(row, 0, &[3; 64]).unwrap();
    arena.set_root(row).unwrap();
    using(&mut arena, || {
        with_storage(|s| {
            let mut bytes = [0; 64];
            s.read(row, 0, &mut bytes)?;
            assert_eq!(bytes, [3; 64]);
            Ok(())
        })
    })
    .unwrap();
    arena.write(row, 0, &[7; 64]).unwrap();
    let extra = arena.allocate(128).unwrap();
    arena.write(extra, 0, &[11; 128]).unwrap();
    let resized = arena.resize(row, 4096).unwrap();
    arena.set_root(resized).unwrap();
    assert_eq!(arena.root().unwrap(), resized);
    using(&mut arena, || {
        with_storage(|s| {
            assert!(s.read(row, 0, &mut [0]).is_err());
            let mut bytes = [0; 64];
            s.read(resized, 0, &mut bytes)?;
            assert_eq!(bytes, [7; 64]);
            let mut added = [0; 128];
            s.read(extra, 0, &mut added)?;
            assert_eq!(added, [11; 128]);
            let next = s.allocate(64)?;
            assert_ne!(next.generation(), resized.generation());
            Ok(())
        })
    })
    .unwrap();
}

#[test]
fn read_frame_may_hit_clean_cache_then_discards_without_writes() {
    let (arena, traffic) = fresh(4);
    let mut arena = Arena::open_with_config(
        arena.into_memory(),
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 4096,
            max_segments: 4,
            retain_clean: true,
        },
    )
    .unwrap();
    let row = arena.allocate(8).unwrap();
    arena.write(row, 0, &31u64.to_le_bytes()).unwrap();
    using(&mut arena, || {
        with_storage(|s| s.write(row, 0, &37u64.to_le_bytes()))
    })
    .unwrap();
    let reads = traffic.reads.get();
    let writes = traffic.writes.get();
    using_read(&arena, || {
        with_storage_read(|s| {
            let mut bytes = [0; 8];
            s.read(row, 0, &mut bytes)?;
            assert_eq!(u64::from_le_bytes(bytes), 37);
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(traffic.reads.get(), reads);
    assert_eq!(traffic.writes.get(), writes);
    using(&mut arena, || {
        with_storage(|s| s.write(row, 0, &41u64.to_le_bytes()))
    })
    .unwrap();
    assert_eq!(
        traffic.reads.get(),
        reads + 2,
        "query exit releases descriptor and payload cache backing"
    );
}

#[test]
fn warm_frames_flush_returned_errors_and_bound_dirty_eviction() {
    let (arena, traffic) = fresh(1);
    let mut arena = Arena::open_with_config(
        arena.into_memory(),
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 4096,
            max_segments: 1,
            retain_clean: true,
        },
    )
    .unwrap();
    let rows = [
        arena.allocate(32).unwrap(),
        arena.allocate(64).unwrap(),
        arena.allocate(128).unwrap(),
    ];
    let result: Result<(), Error> = using(&mut arena, || {
        with_storage(|s| {
            for (index, block) in rows.iter().enumerate() {
                s.write(*block, 0, &((index + 3) as u64).to_le_bytes())?;
            }
            Err(Error::InvalidInput("returned rejection"))
        })
    });
    assert!(result.is_err());
    let writes = traffic.writes.get();
    using(&mut arena, || {
        with_storage(|s| {
            for (index, block) in rows.iter().enumerate() {
                let mut bytes = [0; 8];
                s.read(*block, 0, &mut bytes)?;
                assert_eq!(u64::from_le_bytes(bytes), (index + 3) as u64);
            }
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(
        traffic.writes.get(),
        writes,
        "clean evictions never republish stable data"
    );
    let stats = arena.working_set_stats();
    #[cfg(feature = "working-set-profile")]
    {
        assert_eq!(stats.peak_segments, 1);
        assert!(stats.evictions > 0);
    }
    #[cfg(not(feature = "working-set-profile"))]
    let _ = stats;
    let arena = Arena::open(arena.into_memory(), [13; 32]).unwrap();
    for (index, block) in rows.iter().enumerate() {
        let mut bytes = [0; 8];
        arena.read(*block, 0, &mut bytes).unwrap();
        assert_eq!(u64::from_le_bytes(bytes), (index + 3) as u64);
    }
}

#[test]
fn warm_finalization_visits_only_deduplicated_dirty_resident_segments() {
    let (arena, traffic) = fresh(256);
    let mut arena = Arena::open_with_config(
        arena.into_memory(),
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 4096,
            max_segments: 256,
            retain_clean: true,
        },
    )
    .unwrap();
    let mut rows = Vec::new();
    for n in 0u64..150 {
        let row = arena.allocate(4000).unwrap();
        arena.write(row, 0, &n.to_le_bytes()).unwrap();
        rows.push(row);
    }
    using(&mut arena, || {
        with_storage(|s| {
            for (n, row) in rows.iter().enumerate() {
                let mut bytes = [0; 8];
                s.read(*row, 0, &mut bytes)?;
                assert_eq!(u64::from_le_bytes(bytes), n as u64);
            }
            Ok(())
        })
    })
    .unwrap();
    arena.reset_working_set_stats();
    let writes = traffic.writes.get();
    using(&mut arena, || {
        with_storage(|s| {
            for n in 0u64..1000 {
                s.write(rows[77], 0, &n.to_le_bytes())?;
            }
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(traffic.writes.get(), writes + 1);
    #[cfg(feature = "working-set-profile")]
    {
        let stats = arena.working_set_stats();
        assert_eq!(
            stats.dirty_flush_visits, 1,
            "149 clean cached segments are never visited by finalization"
        );
        assert_eq!(
            stats.peak_dirty_segments, 1,
            "repeated edits register only one resident key"
        );
    }
    using(&mut arena, || {
        with_storage(|s| {
            let mut bytes = [0; 8];
            s.read(rows[77], 0, &mut bytes)?;
            assert_eq!(u64::from_le_bytes(bytes), 999);
            Ok(())
        })
    })
    .unwrap();
    #[cfg(feature = "working-set-profile")]
    assert_eq!(
        arena.working_set_stats().dirty_flush_visits,
        1,
        "clean write frames do no flush work"
    );
}

#[test]
fn dirty_eviction_updates_a_pinned_moved_key_and_reloads_without_stale_entries() {
    let (arena, traffic) = fresh(2);
    let mut arena = Arena::open_with_config(
        arena.into_memory(),
        [13; 32],
        WorkingSetConfig {
            segment_bytes: 4096,
            max_segments: 2,
            retain_clean: true,
        },
    )
    .unwrap();
    let rows = [
        arena.allocate(4000).unwrap(),
        arena.allocate(4000).unwrap(),
        arena.allocate(4000).unwrap(),
    ];
    for row in rows {
        arena.write(row, 0, &0u64.to_le_bytes()).unwrap();
    }
    let writes = traffic.writes.get();
    using(&mut arena, || {
        with_storage(|s| {
            s.write(rows[0], 0, &17u64.to_le_bytes())?;
            s.write(rows[1], 0, &29u64.to_le_bytes())
        })?;
        with_storage_read(|s| {
            s.read_with(rows[1], 0, 8, &mut |pinned| {
                let mut other = [0; 8];
                s.read(rows[2], 0, &mut other)?;
                assert_eq!(u64::from_le_bytes(other), 0);
                // Evicting rows[0] removes dirty slot0; this pinned rows[1] moves
                // from slot1 to slot0 without moving or writing its borrowed bytes.
                assert_eq!(u64::from_le_bytes(pinned.try_into().unwrap()), 29);
                Ok(())
            })
        })
    })
    .unwrap();
    assert_eq!(
        traffic.writes.get(),
        writes + 2,
        "one eviction flush plus one final flush"
    );
    using(&mut arena, || {
        with_storage(|s| {
            s.write(rows[0], 0, &43u64.to_le_bytes())?;
            s.write(rows[2], 0, &59u64.to_le_bytes())
        })
    })
    .unwrap();
    assert_eq!(
        traffic.writes.get(),
        writes + 4,
        "reloaded offsets register once in the new dirty list"
    );
    #[cfg(feature = "working-set-profile")]
    assert!(arena.working_set_stats().peak_dirty_segments <= 2);
    let arena = Arena::open(arena.into_memory(), [13; 32]).unwrap();
    for (row, expected) in rows.into_iter().zip([43u64, 29, 59]) {
        let mut bytes = [0; 8];
        arena.read(row, 0, &mut bytes).unwrap();
        assert_eq!(u64::from_le_bytes(bytes), expected);
    }
}
