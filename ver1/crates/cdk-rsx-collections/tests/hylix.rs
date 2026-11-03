use cdk_rsx_collections::hylix::{self, Blob, Cell, Map, Queue, Set, Shared, String, Vec};
use cdk_rsx_engine_hylix::{Arena, Block, Result, Storage, decode, encode, using, using_read};
use cdk_rsx_platform::memory::VecMemory;
use std::collections::{BTreeMap, VecDeque};

const CONTRACT: [u8; 32] = [31; 32];
fn fresh() -> Arena<VecMemory> {
    Arena::format(VecMemory::new(), CONTRACT).unwrap()
}

struct CountedStorage {
    arena: Arena<VecMemory>,
    reads: std::rc::Rc<std::cell::Cell<usize>>,
}
impl Storage for CountedStorage {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.frame_begin(writable)
    }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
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
        self.arena.write(block, at, bytes)
    }
}
fn pairs(map: &Map<u64, u64>) -> std::vec::Vec<(u64, u64)> {
    map.iter().map(|(key, value)| (*key, *value)).collect()
}

#[test]
fn ordered_tree_matches_native_across_splits_rotation_merge_and_reopen() {
    let mut arena = fresh();
    let mut map = Map::<u64, u64>::new();
    let mut expected = BTreeMap::new();
    let mut random = 241u64;
    for turn in 0..18_000u64 {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key = (random >> 32) % 2048;
        using(&mut arena, || {
            match random % 5 {
                0 | 1 => assert_eq!(map.insert(key, turn), expected.insert(key, turn)),
                2 => assert_eq!(map.remove(&key), expected.remove(&key)),
                3 => {
                    if let Some(mut row) = map.get_mut(&key) {
                        *row += 7;
                    }
                    if let Some(row) = expected.get_mut(&key) {
                        *row += 7;
                    }
                }
                _ => assert_eq!(map.get(&key).as_deref(), expected.get(&key)),
            }
            assert_eq!(map.len(), expected.len());
            if turn % 113 == 0 {
                assert_eq!(
                    pairs(&map),
                    expected
                        .iter()
                        .map(|(k, v)| (*k, *v))
                        .collect::<std::vec::Vec<_>>()
                );
            }
            Ok(())
        })
        .unwrap();
        if turn % 257 == 0 {
            // Both the carrier and allocator reopen from bytes, with no heap
            // node/index cache surviving between these operations.
            map = decode(&encode(&map)).unwrap();
            arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
        }
    }
    using(&mut arena, || {
        while let Some((key, value)) = expected.pop_first() {
            assert_eq!(map.pop_first(), Some((key, value)));
        }
        assert!(map.is_empty());
        assert!(map.pop_first().is_none());
        assert!(map.remove(&999).is_none());
        map.insert(81, 82);
        assert_eq!(pairs(&map), [(81, 82)]);
        map.clear();
        Ok(())
    })
    .unwrap();
}

#[test]
fn map_ranges_and_borrowed_dynamic_keys_use_exact_ordering() {
    let mut arena = fresh();
    using(&mut arena, || {
        let mut map = Map::new();
        for i in 0u64..100 {
            map.insert(i, 1000 + i);
        }
        assert_eq!(
            map.range(25..=40)
                .map(|(key, _)| *key)
                .collect::<std::vec::Vec<_>>(),
            (25..=40).collect::<std::vec::Vec<_>>()
        );
        assert_eq!(
            map.range(..3)
                .map(|(key, _)| *key)
                .collect::<std::vec::Vec<_>>(),
            [0, 1, 2]
        );
        assert_eq!(
            map.range(98..)
                .map(|(key, _)| *key)
                .collect::<std::vec::Vec<_>>(),
            [98, 99]
        );
        let mut bytes = Map::new();
        bytes.insert(Vec::from_slice(b"z"), 1u64);
        bytes.insert(Vec::from_slice(b"a"), 2);
        bytes.insert(Vec::from_slice(b"middle"), 3);
        assert_eq!(*bytes.get(&b"middle"[..]).unwrap(), 3);
        assert_eq!(bytes.remove(&b"a"[..]), Some(2));
        assert_eq!(
            bytes
                .keys()
                .map(|key| key.to_transient())
                .collect::<std::vec::Vec<_>>(),
            [b"middle".to_vec(), b"z".to_vec()]
        );
        let lower = Vec::from_slice(b"m");
        assert_eq!(
            bytes
                .range_keys((
                    std::ops::Bound::Included(&lower),
                    std::ops::Bound::Unbounded
                ))
                .map(|key| key.to_transient())
                .collect::<std::vec::Vec<_>>(),
            [b"middle".to_vec(), b"z".to_vec()]
        );
        hylix::retire(lower);
        let mut names = Map::new();
        names.insert(String::from("two"), 2u64);
        names.insert(String::from("one"), 1);
        assert_eq!(*names.get("one").unwrap(), 1);
        hylix::retire(names);
        hylix::retire(bytes);
        hylix::retire(map);
        Ok(())
    })
    .unwrap();
}

#[test]
fn queues_match_native_through_wrap_growth_slot_edits_and_reopen() {
    let mut arena = fresh();
    let mut queue = Queue::new();
    let mut expected = VecDeque::new();
    let mut random = 17u64;
    for turn in 0..5000u64 {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        using(&mut arena, || {
            match random >> 60 {
                0..=3 => {
                    queue.push_front(turn);
                    expected.push_front(turn);
                }
                4..=8 => {
                    queue.push_back(turn);
                    expected.push_back(turn);
                }
                9..=11 => assert_eq!(queue.pop_front(), expected.pop_front()),
                12..=14 => assert_eq!(queue.pop_back(), expected.pop_back()),
                _ => {
                    if let Some(mut value) = queue.front_mut() {
                        *value += 3;
                    }
                    if let Some(value) = expected.front_mut() {
                        *value += 3;
                    }
                }
            }
            assert_eq!(queue.len(), expected.len());
            assert_eq!(
                queue.to_transient(),
                expected.iter().copied().collect::<std::vec::Vec<_>>()
            );
            Ok(())
        })
        .unwrap();
        if turn % 127 == 0 {
            queue = decode(&encode(&queue)).unwrap();
            arena = Arena::open(arena.into_memory(), CONTRACT).unwrap();
        }
    }
    using(&mut arena, || {
        hylix::retire(queue);
        Ok(())
    })
    .unwrap();
}

#[test]
fn nested_owners_move_without_copy_and_retirement_invalidates_snapshots() {
    let mut arena = fresh();
    let stale = using(&mut arena, || {
        let mut outer = Map::<u64, Queue<Cell<Blob>>>::new();
        let mut inner = Queue::new();
        inner.push_back(Cell::new(Blob::from_slice(b"saved exact request")));
        outer.insert(1, inner);
        let mut moved = outer.remove(&1).unwrap();
        let cell = moved.pop_front().unwrap();
        let stale = encode(&cell);
        assert_eq!(cell.read().to_transient(), b"saved exact request");
        hylix::retire(cell);
        hylix::retire(moved);
        hylix::retire(outer);
        Ok(stale)
    })
    .unwrap();
    let stale: Cell<Blob> = decode(&stale).unwrap();
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        using_read(&arena, || {
            let _ = stale.read();
            Ok(())
        })
    }));
    assert!(
        failure.is_err(),
        "retired nested owners must reject stale reads"
    );
}

#[test]
fn shared_snapshots_are_read_only_and_explicit_share_owns_one_more_edge() {
    let mut arena = fresh();
    let (first, second) = using(&mut arena, || {
        let first = Shared::new(Blob::from_slice(b"immutable"));
        let second = first.share();
        assert_eq!(first.strong_count(), 2);
        assert!(Shared::ptr_eq(&first, &second));
        Ok((first, second))
    })
    .unwrap();
    using_read(&arena, || {
        let snapshot = first.snapshot().clone();
        assert_eq!(snapshot.read().to_transient(), b"immutable");
        assert_eq!(snapshot.strong_count(), 2);
        Ok(())
    })
    .unwrap();
    using(&mut arena, || {
        hylix::retire(first);
        assert_eq!(second.strong_count(), 1);
        assert_eq!(second.read().to_transient(), b"immutable");
        hylix::retire(second);
        Ok(())
    })
    .unwrap();
}

#[test]
fn vector_cell_set_and_zero_sized_values_have_stable_carriers() {
    let mut arena = fresh();
    using(&mut arena, || {
        let mut values = Vec::from([3u64, 5, 8]);
        values.push(13);
        *values.get_mut(1).unwrap() = 7;
        assert_eq!(values.to_transient(), [3, 7, 8, 13]);
        values.truncate(2);
        assert_eq!(values.into_transient(), [3, 7]);
        let cell = Cell::new(40u64);
        *cell.edit() += 2;
        assert_eq!(cell.into_inner(), 42);
        let empty = Cell::new(());
        let _ = empty.edit();
        let _: Cell<()> = decode(&encode(&empty)).unwrap();
        hylix::retire(empty);
        let mut set = Set::new();
        assert!(set.insert(8u64));
        assert!(set.insert(3));
        assert!(!set.insert(8));
        assert_eq!(set.pop_first(), Some(3));
        assert!(set.remove(&8));
        hylix::retire(set);
        let mut units: Queue<()> = [(); 20].into_iter().collect();
        assert_eq!(units.pop_front(), Some(()));
        let units: Queue<()> = decode(&encode(&units)).unwrap();
        hylix::retire(units);
        Ok(())
    })
    .unwrap();
}

#[test]
fn aliased_cell_snapshots_share_one_checked_borrow_state() {
    let mut arena = fresh();
    using(&mut arena, || {
        let cell = Cell::new(10u64);
        let alias: Cell<u64> = decode(&encode(&cell)).unwrap();
        {
            let _read = cell.read();
            let _other_read = alias.read();
            assert!(
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| alias.edit())).is_err()
            );
        }
        {
            let mut edit = alias.edit();
            *edit += 4;
            assert!(
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cell.read())).is_err()
            );
            assert!(
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cell.edit())).is_err()
            );
        }
        assert_eq!(*cell.read(), 14);
        hylix::retire(cell);
        Ok(())
    })
    .unwrap();
}

#[test]
fn independent_empty_cells_have_distinct_initialized_borrow_and_reuse_identities() {
    let mut arena = fresh();
    using(&mut arena, || {
        let first = Cell::new(());
        let second = Cell::new(());
        let first_block: Block = decode(&encode(&first))?;
        let second_block: Block = decode(&encode(&second))?;
        assert!(!first_block.is_null() && !second_block.is_null());
        assert_ne!(first_block, second_block);
        let first_read = first.try_read()?;
        {
            let second_edit = second.try_edit()?;
            assert_eq!((*first_read, *second_edit), ((), ()));
            assert!(first.try_edit().is_err());
            assert!(second.try_read().is_err());
        }
        let stale: Cell<()> = decode(&encode(&second))?;
        cdk_rsx_engine_hylix::with_storage(|storage| storage.write(second_block, 0, &[0xa5]))?;
        hylix::retire(second);
        let reused = Cell::new(());
        let block: Block = decode(&encode(&reused))?;
        assert_eq!(block.offset(), second_block.offset());
        assert_ne!(block.generation(), second_block.generation());
        cdk_rsx_engine_hylix::with_storage_read(|storage| {
            assert_eq!(storage.len(block)?, 1);
            let mut byte = [0xff];
            storage.read(block, 0, &mut byte)?;
            assert_eq!(byte, [0]);
            Ok(())
        })?;
        assert!(stale.try_read().is_err());
        assert_eq!(reused.into_inner(), ());
        assert_eq!(*first_read, ());
        drop(first_read);
        assert_eq!(first.into_inner(), ());
        Ok(())
    })
    .unwrap();
}

#[test]
fn split_reuses_decoded_children_and_range_seeks_without_prefix_reads() {
    let reads = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut storage = CountedStorage {
        arena: fresh(),
        reads: reads.clone(),
    };
    using(&mut storage, || {
        let mut map = Map::<u64, u64>::new();
        for i in 0..Map::<u64, u64>::node_keys() as u64 {
            map.insert(i, i);
        }
        reads.set(0);
        map.insert(Map::<u64, u64>::node_keys() as u64, 42);
        assert_eq!(
            reads.get(),
            1,
            "a split must reuse its already decoded root/children"
        );
        for i in 32..4000u64 {
            map.insert(i, i);
        }
        reads.set(0);
        assert_eq!(
            map.range(3990..3995)
                .map(|(key, _)| *key)
                .collect::<std::vec::Vec<_>>(),
            [3990, 3991, 3992, 3993, 3994]
        );
        assert!(
            reads.get() <= 8,
            "bounded range must seek, not decode its 3990-entry prefix"
        );
        hylix::retire(map);
        Ok(())
    })
    .unwrap();
}

#[test]
fn collecting_duplicate_map_keys_retires_the_displaced_owner() {
    let mut arena = fresh();
    using(&mut arena, || {
        let old = Blob::from_slice(b"old");
        let stale = encode(&old);
        let map: Map<u64, Blob> = [(1, old), (1, Blob::from_slice(b"new"))]
            .into_iter()
            .collect();
        assert_eq!(map.get(&1).unwrap().to_transient(), b"new");
        let stale: Blob = decode(&stale).unwrap();
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| stale.to_transient()))
                .is_err()
        );
        hylix::retire(map);
        Ok(())
    })
    .unwrap();
}

#[test]
fn escaped_map_edit_cannot_publish_into_another_arena_with_matching_blocks() {
    let mut first = fresh();
    let mut second = fresh();
    let mut left = Map::new();
    let mut right = Map::new();
    using(&mut first, || {
        left.insert(1u64, 11u64);
        Ok(())
    })
    .unwrap();
    using(&mut second, || {
        right.insert(1u64, 22u64);
        Ok(())
    })
    .unwrap();
    assert_eq!(
        encode(&left),
        encode(&right),
        "the two providers intentionally reuse the same block identities"
    );
    let image = first.into_memory();
    let mut first = Arena::open(image.clone(), CONTRACT).unwrap();
    let mut escaped = None;
    let owner = &mut left;
    let slot = &mut escaped;
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        using(&mut first, move || {
            let mut edit = owner.get_mut(&1).unwrap();
            *edit = 999;
            *slot = Some(edit);
            Ok(())
        })
    }));
    assert!(
        failure.is_err(),
        "all collection writers must fail frame finalization while live"
    );
    assert!(
        using(&mut second, || Ok(())).is_err(),
        "failed context is quarantined before another provider can run"
    );
    first = Arena::open(image, CONTRACT).unwrap();
    // SAFETY: the complete failed provider image has just been restored.
    unsafe {
        cdk_rsx_engine_hylix::reset_context_after_rollback().unwrap();
    }
    using(&mut second, || {
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(escaped.take())))
                .is_err()
        );
        assert_eq!(
            *right.get(&1).unwrap(),
            22,
            "stale left writer must not overwrite right's row"
        );
        hylix::retire(right);
        Ok(())
    })
    .unwrap();
    drop(escaped);
    using(&mut first, || {
        assert_eq!(*left.get(&1).unwrap(), 11);
        hylix::retire(left);
        Ok(())
    })
    .unwrap();
}

#[test]
fn map_reads_decode_only_selected_values_and_replacements_write_one_row() {
    use cdk_rsx_engine_hylix::{Codec, HylixValue};
    use std::{cell::Cell as Counter, rc::Rc};
    thread_local! {
        static DECODES:Counter<usize>=const {Counter::new(0)};
        static ENCODES:Counter<usize>=const {Counter::new(0)};
    }
    struct Value([u64; 32]);
    impl Codec for Value {
        const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
        const SIZE: usize = 256;
        fn encode(&self, out: &mut [u8]) {
            ENCODES.set(ENCODES.get() + 1);
            self.0.encode(out);
        }
        fn decode(bytes: &[u8]) -> Result<Self> {
            DECODES.set(DECODES.get() + 1);
            Ok(Self(<[u64; 32]>::decode(bytes)?))
        }
    }
    // SAFETY: the value consists only of nonowning scalar integers.
    unsafe impl HylixValue for Value {
        fn retire(self, _: &mut dyn Storage) -> Result<()> {
            Ok(())
        }
    }
    struct Writes {
        arena: Arena<VecMemory>,
        bytes: Rc<Counter<usize>>,
    }
    impl Storage for Writes {
        fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_begin(writable)
        }
        fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_finish()
        }
        fn frame_discard(&self) {
            self.arena.frame_discard();
        }

        fn allocate(&mut self, n: u64) -> Result<Block> {
            self.arena.allocate(n)
        }
        fn deallocate(&mut self, b: Block) -> Result<()> {
            self.arena.deallocate(b)
        }
        fn resize(&mut self, b: Block, n: u64) -> Result<Block> {
            self.arena.resize(b, n)
        }
        fn len(&self, b: Block) -> Result<u64> {
            self.arena.len(b)
        }
        fn read(&self, b: Block, a: u64, out: &mut [u8]) -> Result<()> {
            self.arena.read(b, a, out)
        }
        fn write(&mut self, b: Block, a: u64, bytes: &[u8]) -> Result<()> {
            self.bytes.set(self.bytes.get() + bytes.len());
            self.arena.write(b, a, bytes)
        }
    }
    let bytes = Rc::new(Counter::new(0));
    let mut arena = Writes {
        arena: fresh(),
        bytes: bytes.clone(),
    };
    let mut map = Map::<u64, Value>::new();
    using(&mut arena, || {
        for id in 0..1024 {
            map.insert(id, Value([id; 32]));
        }
        DECODES.set(0);
        ENCODES.set(0);
        bytes.set(0);
        assert_eq!(map.get(&900).unwrap().0, [900; 32]);
        assert!(map.get(&2048).is_none());
        assert_eq!(
            DECODES.get(),
            1,
            "a lookup must not decode unrelated values"
        );
        DECODES.set(0);
        assert_eq!(map.insert(900, Value([901; 32])).unwrap().0, [900; 32]);
        assert_eq!(DECODES.get(), 1);
        assert_eq!(ENCODES.get(), 1);
        assert_eq!(
            bytes.get(),
            Value::SIZE,
            "overwrite must publish only its value span"
        );
        DECODES.set(0);
        assert_eq!(map.iter().take(1).count(), 1);
        assert_eq!(DECODES.get(), 1, "early-stop iteration is lazy");
        DECODES.set(0);
        assert_eq!(map.range(900..).take(3).count(), 3);
        assert_eq!(
            DECODES.get(),
            3,
            "range seeking does not decode the skipped prefix"
        );
        hylix::retire(map);
        Ok(())
    })
    .unwrap();
}
