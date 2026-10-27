use cdk_rsx_collections::hylix::{self, Blob, Queue, Shared, Vec};
use cdk_rsx_engine_hylix::{
    Arena, Block, Codec, HylixValue, Result, Storage, decode, encode, using, using_read,
};
use cdk_rsx_platform::memory::{Memory, MemoryResult, VecMemory};
use std::{cell::RefCell, rc::Rc};

const CONTRACT: [u8; 32] = [73; 32];

thread_local! {
    static COLD_DECODES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
struct Cold([u8; 1024]);
impl Codec for Cold {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    const SIZE: usize = 1024;
    fn encode(&self, out: &mut [u8]) {
        out.copy_from_slice(&self.0);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        COLD_DECODES.set(COLD_DECODES.get() + 1);
        Ok(Self(
            bytes
                .try_into()
                .map_err(|_| cdk_rsx_engine_hylix::Error::Bounds)?,
        ))
    }
}
// SAFETY: Cold owns only inline bytes, with no stable resources.
unsafe impl HylixValue for Cold {
    fn retire(self, _: &mut dyn Storage) -> Result<()> {
        Ok(())
    }
}
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
struct ProjectedRow {
    key: u64,
    cold: Cold,
}

#[test]
fn vector_field_lookup_decodes_only_the_selected_initialized_field() {
    let (mut storage, trace) = TracedStorage::new();
    let rows = using(&mut storage, || {
        Ok(Vec::from_transient(vec![ProjectedRow {
            key: 17,
            cold: Cold([3; 1024]),
        }]))
    })
    .unwrap();
    COLD_DECODES.set(0);
    trace.reset();
    using_read(&storage, || {
        assert_eq!(*rows.get_field(0, ProjectedRow::FIELDS.key).unwrap(), 17);
        assert_eq!(COLD_DECODES.get(), 0);
        assert_eq!(
            trace.logical.borrow().as_slice(),
            &[ReadCall {
                at: 0,
                len: 8,
                scoped: true
            }]
        );
        assert_eq!(trace.raw.borrow().as_slice(), &[4096]);
        assert!(trace.writes.borrow().is_empty());
        assert!(rows.get_field(1, ProjectedRow::FIELDS.key).is_none());
        assert_eq!(trace.logical.borrow().len(), 1);
        assert_eq!(rows.get(0).unwrap().cold.0[1023], 3);
        assert_eq!(COLD_DECODES.get(), 1);
        Ok(())
    })
    .unwrap();
    using(&mut storage, || {
        hylix::retire(rows);
        Ok(())
    })
    .unwrap();
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ReadCall {
    at: u64,
    len: usize,
    scoped: bool,
}
#[derive(Clone, Default)]
struct Trace {
    logical: Rc<RefCell<std::vec::Vec<ReadCall>>>,
    raw: Rc<RefCell<std::vec::Vec<usize>>>,
    writes: Rc<RefCell<std::vec::Vec<usize>>>,
}
impl Trace {
    fn reset(&self) {
        self.logical.borrow_mut().clear();
        self.raw.borrow_mut().clear();
        self.writes.borrow_mut().clear();
    }
}
struct TracedMemory {
    memory: VecMemory,
    trace: Trace,
}
// SAFETY: VecMemory exclusively owns the bytes; counters cannot modify them.
unsafe impl Memory for TracedMemory {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> MemoryResult<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, bytes: &mut [u8]) -> MemoryResult<()> {
        self.trace.raw.borrow_mut().push(bytes.len());
        self.memory.read(at, bytes)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> MemoryResult<()> {
        self.memory.write(at, bytes)
    }
}
struct TracedStorage {
    arena: Arena<TracedMemory>,
    trace: Trace,
}
impl TracedStorage {
    fn new() -> (Self, Trace) {
        let trace = Trace::default();
        let arena = Arena::format_with_config(
            TracedMemory {
                memory: VecMemory::new(),
                trace: trace.clone(),
            },
            CONTRACT,
            cdk_rsx_engine_hylix::WorkingSetConfig {
                retain_clean: false,
                ..Default::default()
            },
        )
        .unwrap();
        (
            Self {
                arena,
                trace: trace.clone(),
            },
            trace,
        )
    }
}
impl Storage for TracedStorage {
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
    fn read(&self, block: Block, at: u64, bytes: &mut [u8]) -> Result<()> {
        self.trace.logical.borrow_mut().push(ReadCall {
            at,
            len: bytes.len(),
            scoped: false,
        });
        self.arena.read(block, at, bytes)
    }
    fn read_with(
        &self,
        block: Block,
        at: u64,
        len: usize,
        visit: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.trace.logical.borrow_mut().push(ReadCall {
            at,
            len,
            scoped: true,
        });
        self.arena.read_with(block, at, len, visit)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.trace.writes.borrow_mut().push(bytes.len());
        self.arena.write(block, at, bytes)
    }
}

#[test]
fn prefix_windows_keep_bounded_logical_batches_without_eager_decoding() {
    let (mut storage, trace) = TracedStorage::new();
    let queue: Queue<[u8; 20]> =
        using(&mut storage, || Ok((0..128).map(|n| [n; 20]).collect())).unwrap();
    using_read(&storage, || {
        trace.reset();
        assert_eq!(
            queue.iter().map(|row| row[0] as usize).sum::<usize>(),
            (0..128).sum()
        );
        assert_eq!(trace.logical.borrow().len(), 128);
        assert_eq!(trace.raw.borrow().iter().sum::<usize>(), 4_096);

        trace.reset();
        let mut values = std::vec::Vec::new();
        assert_eq!(
            queue.for_each_prefix(128, |row| {
                values.push(row[0]);
                true
            }),
            128
        );
        assert_eq!(values, (0..128).collect::<std::vec::Vec<_>>());
        assert_eq!(
            &*trace.logical.borrow(),
            &[
                ReadCall {
                    at: 0,
                    len: 1_280,
                    scoped: true
                },
                ReadCall {
                    at: 1_280,
                    len: 1_280,
                    scoped: true
                },
            ]
        );
        assert_eq!(trace.raw.borrow().iter().sum::<usize>(), 0);

        trace.reset();
        assert_eq!(queue.for_each_prefix(3, |_| true), 3);
        assert_eq!(
            &*trace.logical.borrow(),
            &[ReadCall {
                at: 0,
                len: 60,
                scoped: true
            }]
        );
        trace.reset();
        assert_eq!(queue.for_each_prefix(0, |_| panic!("empty prefix")), 0);
        assert!(trace.logical.borrow().is_empty());
        let mut visited = std::vec::Vec::new();
        assert_eq!(
            queue.for_each_prefix(128, |row| {
                visited.push(row[0]);
                row[0] < 3
            }),
            3
        );
        assert_eq!(
            visited,
            [0, 1, 2, 3],
            "do not decode rows beyond the first rejection"
        );
        assert_eq!(
            trace.logical.borrow().len(),
            1,
            "do not read another window after rejection"
        );
        Ok(())
    })
    .unwrap();
    using(&mut storage, || {
        hylix::retire(queue);
        Ok(())
    })
    .unwrap();
}

#[test]
fn prefix_windows_respect_wrap_live_items_byte_limits_and_zero_sized_rows() {
    let (mut storage, trace) = TracedStorage::new();
    using(&mut storage, || {
        let mut queue = Queue::with_capacity(256);
        for n in 0..200u64 {
            queue.push_back([n; 29]);
        }
        for n in 0..190u64 {
            assert_eq!(queue.pop_front().unwrap(), [n; 29]);
        }
        for n in 200..390u64 {
            queue.push_back([n; 29]);
        }
        trace.reset();
        let mut observed = std::vec::Vec::new();
        assert_eq!(
            queue.for_each_prefix(200, |row| {
                observed.push(row[0]);
                true
            }),
            200
        );
        assert_eq!(observed, (190..390).collect::<std::vec::Vec<_>>());
        let calls = trace.logical.borrow();
        assert!(calls.iter().all(|call| call.scoped && call.len <= 4_080));
        assert_eq!(calls.iter().map(|call| call.len).sum::<usize>(), 200 * 232);
        for call in &*calls {
            let start = call.at / 232;
            let end = (call.at + call.len as u64) / 232;
            assert!(end <= 256, "a read must not cross ring wrap");
            assert!(
                start >= 190 || end <= 134,
                "a read must not include uninitialized slots"
            );
        }
        drop(calls);
        hylix::retire(queue);

        let wide: Queue<[u8; 8_192]> = [[4; 8_192], [5; 8_192]].into_iter().collect();
        trace.reset();
        assert_eq!(wide.for_each_prefix(2, |row| row[0] > 0), 2);
        assert_eq!(
            trace
                .logical
                .borrow()
                .iter()
                .map(|call| call.len)
                .collect::<std::vec::Vec<_>>(),
            [8_192, 8_192]
        );
        hylix::retire(wide);

        let mut units: Queue<()> = [(); 130].into_iter().collect();
        trace.reset();
        assert_eq!(units.for_each_prefix(129, |_| true), 129);
        assert_eq!(trace.logical.borrow().len(), 3);
        assert!(trace.logical.borrow().iter().all(|call| call.len == 0));
        assert_eq!(units.retire_front_while(65, |_| true), 65);
        assert_eq!(units.len(), 65);
        hylix::retire(units);
        Ok(())
    })
    .unwrap();
}

thread_local! { static RETIRED: RefCell<std::vec::Vec<u64>> = const { RefCell::new(std::vec::Vec::new()) }; }
#[derive(Codec)]
struct Item {
    id: u64,
    body: Shared<Blob>,
}
// SAFETY: the one body field is the complete owning edge of this record.
unsafe impl HylixValue for Item {
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        RETIRED.with_borrow_mut(|ids| ids.push(self.id));
        self.body.retire(storage)
    }
}

#[test]
fn prefix_retirement_removes_actual_owners_once_and_leaves_rejected_suffix_live() {
    let (mut storage, _) = TracedStorage::new();
    using(&mut storage, || {
        RETIRED.with_borrow_mut(std::vec::Vec::clear);
        let mut queue = Queue::with_capacity(128);
        let mut anchors = std::vec::Vec::new();
        for id in 0..100u64 {
            let body = Shared::new(Blob::from_slice(&id.to_le_bytes()));
            anchors.push(body.share());
            queue.push_back(Item { id, body });
        }
        let capacity = queue.capacity();
        assert_eq!(
            queue.retire_front_while(10, |row| {
                assert_eq!(row.body.read().to_transient(), row.id.to_le_bytes());
                row.id < 5
            }),
            5
        );
        assert_eq!(queue.len(), 95);
        assert_eq!(queue.front().unwrap().id, 5);
        RETIRED.with_borrow(|ids| assert_eq!(ids, &[0, 1, 2, 3, 4]));
        for (id, body) in anchors.iter().enumerate() {
            assert_eq!(body.strong_count(), if id < 5 { 1 } else { 2 });
        }
        assert_eq!(
            queue.retire_front_while(70, |_| true),
            70,
            "retirement crosses windows and refills after child mutation"
        );
        assert_eq!(queue.front().unwrap().id, 75);
        queue.clear();
        assert!(queue.is_empty());
        assert_eq!(queue.capacity(), capacity);
        RETIRED.with_borrow(|ids| assert_eq!(ids, &(0..100).collect::<std::vec::Vec<_>>()));
        for body in anchors {
            assert_eq!(body.strong_count(), 1);
            hylix::retire(body);
        }
        queue.push_back(Item {
            id: 100,
            body: Shared::new(Blob::from_slice(b"reuse")),
        });
        assert_eq!(queue.front().unwrap().id, 100);
        hylix::retire(queue);
        RETIRED.with_borrow(|ids| assert_eq!(ids, &(0..101).collect::<std::vec::Vec<_>>()));
        Ok(())
    })
    .unwrap();
}

#[test]
fn vector_insert_remove_and_exact_growth_match_native_with_bounded_overlapping_moves() {
    let (mut storage, trace) = TracedStorage::new();
    using(&mut storage, || {
        let mut values = Vec::new();
        values.reserve_exact(1);
        assert_eq!(values.capacity(), 1);
        let mut expected = std::vec::Vec::new();
        let mut random = 19u64;
        for id in 0..800u64 {
            random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
            if expected.is_empty() || (random >> 60) < 10 {
                if values.len() == values.capacity() {
                    let old = values.capacity();
                    values.reserve_exact(values.len().max(1));
                    assert_eq!(values.capacity(), old * 2);
                }
                let index = (random as usize) % (expected.len() + 1);
                values.insert(index, [id; 29]);
                expected.insert(index, [id; 29]);
            } else {
                let index = (random as usize) % expected.len();
                assert_eq!(values.remove(index), expected.remove(index));
            }
            assert_eq!(values.to_transient(), expected);
            if id % 73 == 0 {
                values = decode(&encode(&values))?;
            }
        }
        assert!(
            trace.writes.borrow().iter().all(|len| *len <= 4_080),
            "growth and overlapping shifts use bounded scratch"
        );
        assert_eq!(values.into_transient(), expected);
        let mut units = Vec::new();
        units.reserve_exact(1);
        units.insert(0, ());
        units.insert(0, ());
        assert_eq!(units.remove(1), ());
        assert_eq!(units.into_transient(), [()]);
        Ok(())
    })
    .unwrap();
}

#[test]
fn vector_moves_and_into_transient_transfer_edges_without_retaining_or_retiring() {
    let (mut storage, _) = TracedStorage::new();
    using(&mut storage, || {
        RETIRED.with_borrow_mut(std::vec::Vec::clear);
        let mut values = Vec::new();
        let mut anchors = std::vec::Vec::new();
        for id in 0..200u64 {
            let body = Shared::new(Blob::from_slice(&id.to_le_bytes()));
            anchors.push(body.share());
            values.insert(0, Item { id, body });
        }
        let removed = values.remove(87);
        assert_eq!(removed.id, 112);
        RETIRED.with_borrow(|ids| assert!(ids.is_empty()));
        for body in &anchors {
            assert_eq!(body.strong_count(), 2);
        }
        let moved = values.into_transient();
        assert_eq!(moved.len(), 199);
        RETIRED.with_borrow(|ids| assert!(ids.is_empty()));
        hylix::retire(removed);
        for item in moved {
            hylix::retire(item);
        }
        RETIRED.with_borrow(|ids| {
            let mut sorted = ids.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, (0..200).collect::<std::vec::Vec<_>>());
        });
        for body in anchors {
            assert_eq!(body.strong_count(), 1);
            hylix::retire(body);
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn prefix_callbacks_exclude_mutation_and_each_traversal_checks_stale_allocation() {
    let (mut storage, _) = TracedStorage::new();
    let stale = using(&mut storage, || {
        let queue: Queue<u64> = (0..100).collect();
        assert_eq!(
            queue.for_each_prefix(100, |_| {
                assert!(cdk_rsx_engine_hylix::with_storage(|_| Ok(())).is_err());
                true
            }),
            100
        );
        let stale = encode(&queue);
        hylix::retire(queue);
        // Reuse its allocator bin; generation checks must still reject stale.
        let replacement: Queue<u64> = (100..200).collect();
        hylix::retire(replacement);
        Ok(stale)
    })
    .unwrap();
    let stale: Queue<u64> = decode(&stale).unwrap();
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        using_read(&storage, || {
            stale.for_each_prefix(100, |_| true);
            Ok(())
        })
        .unwrap();
    }));
    assert!(failed.is_err());
}
