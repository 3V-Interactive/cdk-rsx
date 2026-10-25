//! Bounded traversal and prefix disposal through the public sequence API.
use cdk_rsx_collections::cell::Cell;
use cdk_rsx_collections::sequence::Deque;
use cdk_rsx_store::{
    Codec, Error, HybridMemory, Memory, OwnerId, Result, Storage, Store, StoreRead, StoreWrite,
    VecMemory,
};
use std::{cell::Cell as Counter, fmt::Debug, rc::Rc};

const OWNER: OwnerId = OwnerId(0x53455157);

#[derive(Default)]
struct Traffic {
    reads: Counter<usize>,
    read_bytes: Counter<usize>,
    windows: Counter<usize>,
    window_bytes: Counter<usize>,
}
impl Traffic {
    fn reset(&self) {
        self.reads.set(0);
        self.read_bytes.set(0);
        self.windows.set(0);
        self.window_bytes.set(0);
    }
}

struct ObservedMemory {
    inner: VecMemory,
    traffic: Rc<Traffic>,
    lends: bool,
}
impl ObservedMemory {
    fn new(lends: bool) -> Self {
        Self {
            inner: VecMemory::new(),
            traffic: Rc::default(),
            lends,
        }
    }
}
impl Memory for ObservedMemory {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, offset: u64, bytes: &mut [u8]) -> Result<()> {
        self.traffic.reads.set(self.traffic.reads.get() + 1);
        self.traffic
            .read_bytes
            .set(self.traffic.read_bytes.get() + bytes.len());
        self.inner.read(offset, bytes)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.inner.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.traffic.windows.set(self.traffic.windows.get() + 1);
        self.traffic
            .window_bytes
            .set(self.traffic.window_bytes.get() + len);
        if self.lends {
            self.inner.with_bytes(offset, len, scratch, f)
        } else {
            scratch.resize(len, 0);
            self.read(offset, scratch)?;
            f(scratch)
        }
    }
}

type TestStore = Store<HybridMemory<ObservedMemory, ObservedMemory>>;
fn observed_store(lends: bool, storage: Storage) -> Result<(TestStore, Rc<Traffic>)> {
    let retained = ObservedMemory::new(lends);
    let stable = ObservedMemory::new(lends);
    let traffic = match storage {
        Storage::Retained => retained.traffic.clone(),
        Storage::Stable => stable.traffic.clone(),
    };
    Ok((Store::format(HybridMemory::new(retained, stable))?, traffic))
}

/// MAX_SIZE does not imply an object layout or fixed encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Variable<const LIMIT: usize>(Vec<u8>);
impl<const LIMIT: usize> Codec for Variable<LIMIT> {
    const SCHEMA: u64 = 0x534551570000 + LIMIT as u64;
    const MAX_SIZE: usize = LIMIT;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        if self.0.len() > LIMIT {
            return Err(Error::Codec("variable sequence test bound"));
        }
        out.extend_from_slice(&self.0);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > LIMIT {
            return Err(Error::Codec("variable sequence test bound"));
        }
        Ok(Self(bytes.to_vec()))
    }
}
fn variable<const LIMIT: usize>(index: u64) -> Variable<LIMIT> {
    let len = [0, 1, LIMIT, LIMIT / 2, LIMIT - 1][index as usize % 5];
    Variable(
        (0..len)
            .map(|offset| (index as u8).wrapping_add(offset as u8))
            .collect(),
    )
}

fn boundary_sweep<T: Codec + Debug + PartialEq>(
    storage: Storage,
    lends: bool,
    value: impl Fn(u64) -> T,
) -> Result<()> {
    const COUNT: u64 = 385;
    let (mut store, _) = observed_store(lends, storage)?;
    let queue = store.write(OWNER, |w| {
        w.with_storage(storage, |w| {
            let queue = Deque::<T>::new(w)?;
            for index in 0..COUNT {
                queue.push_back(w, value(index))?;
            }
            Ok(queue)
        })
    })?;
    store = Store::open(store.into_memory())?;
    store.read(OWNER, |r| {
        for start in (0..32).chain([350, COUNT, COUNT + 1]) {
            for limit in [0, 1, 31, 32, 33, 65, 257] {
                let mut cursor = queue.cursor_at(r, start)?;
                let end = start.saturating_add(limit as u64).min(COUNT);
                assert_eq!(
                    cursor.read_page(r, limit)?,
                    (start..end).map(&value).collect::<Vec<_>>(),
                    "start={start}, limit={limit}, storage={storage:?}, lends={lends}"
                );
                assert_eq!(cursor.remaining(), COUNT.saturating_sub(end.max(start)));
                assert_eq!(cursor.next(r)?, (end < COUNT).then(|| value(end)));

                // Prime the ordinary-step window before a page, including a
                // zero page and runs ending before/on/after chunk boundaries.
                let mut mixed = queue.cursor_at(r, start)?;
                assert_eq!(mixed.next(r)?, (start < COUNT).then(|| value(start)));
                let from = start.saturating_add(1).min(COUNT);
                let end = from.saturating_add(limit as u64).min(COUNT);
                assert_eq!(
                    mixed.read_page(r, limit)?,
                    (from..end).map(&value).collect::<Vec<_>>()
                );
                assert_eq!(mixed.remaining(), COUNT - end);
                assert_eq!(mixed.next(r)?, (end < COUNT).then(|| value(end)));
            }
        }
        Ok(())
    })
}

#[test]
fn ordinary_steps_fetch_one_bounded_live_window_per_chunk() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        for lends in [false, true] {
            let (mut store, traffic) = observed_store(lends, storage)?;
            let queue = store.write(OWNER, |w| {
                w.with_storage(storage, |w| {
                    let queue = Deque::<u64>::new(w)?;
                    for index in 0..385 {
                        queue.push_back(w, index * 7)?;
                    }
                    Ok(queue)
                })
            })?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                let mut cursor = queue.cursor_at(r, 17)?;
                traffic.reset();
                for index in 17..274 {
                    assert_eq!(cursor.next(r)?, Some(index * 7));
                }
                // Nine live chunk windows, plus bounded metadata/link reads.
                // This rejects per-entry lending without prescribing a backend.
                assert!(traffic.windows.get() <= 12);
                assert!(traffic.reads.get() + traffic.windows.get() <= 64);
                assert!(traffic.read_bytes.get() + traffic.window_bytes.get() <= 288 * 8 + 4096);

                // The requested suffix contains one value. Earlier live and
                // unused slots must not be requested with that last value.
                let mut tail = queue.cursor_at(r, 384)?;
                traffic.reset();
                assert_eq!(tail.next(r)?, Some(384 * 7));
                assert_eq!(tail.next(r)?, None);
                assert!(traffic.read_bytes.get() + traffic.window_bytes.get() <= 8 + 256);
                Ok(())
            })?;
        }
    }
    Ok(())
}

#[test]
fn pages_cover_every_chunk_offset_and_representation_on_lending_and_copying_backends() -> Result<()>
{
    for storage in [Storage::Retained, Storage::Stable] {
        for lends in [false, true] {
            boundary_sweep(storage, lends, |index| index * 7)?;
            boundary_sweep(storage, lends, |_| ())?;
            boundary_sweep(storage, lends, variable::<64>)?;
            boundary_sweep(storage, lends, variable::<1024>)?;
        }
    }
    Ok(())
}

#[test]
fn fixed_pages_fetch_bounded_chunk_windows_instead_of_one_window_per_entry() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        for lends in [false, true] {
            let (mut store, traffic) = observed_store(lends, storage)?;
            let queue = store.write(OWNER, |w| {
                w.with_storage(storage, |w| {
                    let queue = Deque::<u64>::new(w)?;
                    for index in 0..512 {
                        queue.push_back(w, index * 7)?;
                    }
                    Ok(queue)
                })
            })?;
            store = Store::open(store.into_memory())?;
            store.read(OWNER, |r| {
                let mut cursor = queue.cursor_at(r, 17)?;
                traffic.reset();
                assert_eq!(
                    cursor.read_page(r, 257)?,
                    (17..274).map(|index| index * 7).collect::<Vec<_>>()
                );
                // Nine chunks are touched. Allow a small fixed metadata margin,
                // but reject per-entry lending and unrelated whole-region reads.
                assert!(
                    traffic.windows.get() <= 12,
                    "{} windows for 257 values ({storage:?}, lends={lends})",
                    traffic.windows.get()
                );
                assert!(traffic.window_bytes.get() <= 257 * 8 + 512);
                assert!(
                    traffic.reads.get() + traffic.windows.get() <= 64,
                    "bounded page issued {} reads and {} windows",
                    traffic.reads.get(),
                    traffic.windows.get()
                );
                assert!(traffic.read_bytes.get() <= 257 * 8 + 4096);
                assert_eq!(cursor.next(r)?, Some(274 * 7));
                Ok(())
            })?;
        }
    }
    Ok(())
}

thread_local! {
    static DECODES: Counter<usize> = const { Counter::new(0) };
    static FAIL_AT: Counter<Option<u64>> = const { Counter::new(None) };
}

#[derive(Debug, PartialEq, Eq)]
struct Fallible<const LIMIT: usize>(u64);
impl<const LIMIT: usize> Codec for Fallible<LIMIT> {
    const SCHEMA: u64 = 0x534551580000 + LIMIT as u64;
    const MAX_SIZE: usize = LIMIT;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        DECODES.with(|count| count.set(count.get() + 1));
        let value = u64::from_le_bytes(
            bytes
                .try_into()
                .map_err(|_| Error::Codec("fallible width"))?,
        );
        if FAIL_AT.with(Counter::get) == Some(value) {
            return Err(Error::Codec("selected decode failure"));
        }
        Ok(Self(value))
    }
}

fn lazy_decode_errors<const LIMIT: usize>(storage: Storage, lends: bool) -> Result<()> {
    let (mut store, _) = observed_store(lends, storage)?;
    let queue = store.write(OWNER, |w| {
        w.with_storage(storage, |w| {
            let queue = Deque::<Fallible<LIMIT>>::new(w)?;
            for index in 0..70 {
                queue.push_back(w, Fallible(index))?;
            }
            Ok(queue)
        })
    })?;
    store.read(OWNER, |r| {
        let mut cursor = queue.cursor(r)?;
        DECODES.with(|count| count.set(0));
        FAIL_AT.with(|at| at.set(Some(5)));
        assert_eq!(cursor.next(r)?, Some(Fallible(0)));
        assert!(cursor.read_page(r, 0)?.is_empty());
        assert_eq!(DECODES.with(Counter::get), 1);
        assert_eq!(
            cursor.read_page(r, 4)?,
            (1..5).map(Fallible).collect::<Vec<_>>()
        );
        assert_eq!(cursor.next(r), Err(Error::Codec("selected decode failure")));
        assert_eq!(cursor.remaining(), 65);
        assert_eq!(
            cursor.read_page(r, 3),
            Err(Error::Codec("selected decode failure"))
        );
        assert_eq!(cursor.remaining(), 65);
        FAIL_AT.with(|at| at.set(None));
        assert_eq!(cursor.next(r)?, Some(Fallible(5)));
        assert_eq!(
            cursor.read_page(r, 33)?,
            (6..39).map(Fallible).collect::<Vec<_>>()
        );
        assert_eq!(cursor.next(r)?, Some(Fallible(39)));

        let mut cursor = queue.cursor(r)?;
        assert_eq!(cursor.next(r)?, Some(Fallible(0)));
        FAIL_AT.with(|at| at.set(Some(25)));
        assert_eq!(
            cursor.read_page(r, 40),
            Err(Error::Codec("selected decode failure"))
        );
        // The completed first chunk advanced; the failed second chunk did
        // not. Its next entry must not come from the old first-chunk window.
        assert_eq!(cursor.remaining(), 54);
        FAIL_AT.with(|at| at.set(None));
        assert_eq!(cursor.next(r)?, Some(Fallible(16)));
        Ok(())
    })
}

#[test]
fn prefetched_slots_decode_lazily_and_failed_pages_keep_their_position() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        for lends in [false, true] {
            lazy_decode_errors::<64>(storage, lends)?;
            lazy_decode_errors::<1024>(storage, lends)?;
        }
    }
    Ok(())
}

#[test]
fn prefetched_reference_descriptors_never_pin_retired_resources() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = observed_store(false, storage)?;
        let (queue, child) = store.write(OWNER, |w| {
            w.with_storage(storage, |w| {
                let queue = Deque::<(Option<Cell<u64>>, Option<Cell<u64>>)>::new(w)?;
                let child = Cell::new(w, 77u64)?;
                for _ in 0..40 {
                    queue.push_back(w, (Some(child), Some(child)))?;
                }
                child.dispose(w)?;
                Ok((queue, child))
            })
        })?;
        let mut cursor = store.read(OWNER, |r| {
            let mut cursor = queue.cursor(r)?;
            let value = cursor.next(r)?.unwrap();
            assert_eq!(value.0.unwrap().resource(), child.resource());
            assert_eq!(value.1.unwrap().resource(), child.resource());
            assert_eq!(r.inbound_refs(child.resource())?, 80);
            Ok(cursor)
        })?;
        store.write(OWNER, |w| {
            assert_eq!(queue.truncate_front(w, 40)?, 40);
            Ok(())
        })?;
        assert!(store.read(OWNER, |r| child.get(r)).is_err());
        assert!(matches!(
            store.read(OWNER, |r| cursor.next(r)),
            Err(Error::StaleCursor)
        ));
        store.write(OWNER, |w| {
            queue.retire(w)?;
            while w.reclaim_step(8)? != 0 {}
            Ok(())
        })?;
        let replacement = store.write(OWNER, |w| {
            let replacement = Deque::<(Option<Cell<u64>>, Option<Cell<u64>>)>::new(w)?;
            replacement.push_back(w, (None, None))?;
            Ok(replacement)
        })?;
        assert_ne!(queue.id(), replacement.id());
        assert!(store.read(OWNER, |r| cursor.next(r)).is_err());
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Counted(u64);
impl Codec for Counted {
    const SCHEMA: u64 = 0x53455157FFFF;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        out.copy_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        DECODES.with(|count| count.set(count.get() + 1));
        Ok(Self(u64::from_le_bytes(
            bytes
                .try_into()
                .map_err(|_| Error::Codec("counted width"))?,
        )))
    }
}

#[test]
fn truncation_discards_leaf_values_and_publishes_once_within_a_chunk() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = observed_store(false, storage)?;
        let (queue, unrelated) = store.write(OWNER, |w| {
            w.with_storage(storage, |w| {
                let queue = Deque::<Counted>::new(w)?;
                for index in 0..200 {
                    queue.push_back(w, Counted(index))?;
                }
                Ok((queue, Cell::new(w, 1u64)?))
            })
        })?;
        let (mut cursor, mut exhausted) =
            store.read(OWNER, |r| Ok((queue.cursor(r)?, queue.cursor_at(r, 200)?)))?;
        store.write(OWNER, |w| unrelated.set(w, 2))?;
        store.read(OWNER, |r| {
            assert_eq!(cursor.read_page(r, 2)?, vec![Counted(0), Counted(1)]);
            assert_eq!(exhausted.read_page(r, 1)?, Vec::<Counted>::new());
            Ok(())
        })?;
        store.write(OWNER, |w| {
            let revision = w.meta(queue.id())?.revision;
            assert_eq!(queue.truncate_front(w, 0)?, 0);
            assert_eq!(w.meta(queue.id())?.revision, revision);
            DECODES.with(|count| count.set(0));
            assert_eq!(queue.truncate_front(w, 3)?, 3);
            assert_eq!(w.meta(queue.id())?.revision, revision + 1);
            assert_eq!(DECODES.with(Counter::get), 0);
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(cursor.next(r), Err(Error::StaleCursor));
            assert_eq!(exhausted.read_page(r, 0), Err(Error::StaleCursor));
            assert_eq!(queue.front(r)?, Some(Counted(3)));
            assert_eq!(queue.len(r)?, 197);
            Ok(())
        })?;
        store.write(OWNER, |w| {
            DECODES.with(|count| count.set(0));
            assert_eq!(queue.truncate_front(w, 65)?, 65);
            assert_eq!(queue.truncate_front(w, 1000)?, 132);
            assert_eq!(DECODES.with(Counter::get), 0);
            assert!(queue.is_empty(w)?);
            let revision = w.meta(queue.id())?.revision;
            assert_eq!(queue.truncate_front(w, 10)?, 0);
            assert_eq!(w.meta(queue.id())?.revision, revision);
            queue.push_back(w, Counted(900))?;
            assert_eq!(queue.pop_front(w)?, Some(Counted(900)));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn truncation_releases_external_values_and_each_duplicate_reference() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = observed_store(false, storage)?;
        // Prime the same resource-kind directories and descriptor metadata,
        // which outlive individual resources and remain in allocation statistics.
        store.write(OWNER, |w| {
            w.with_storage(storage, |w| {
                let queue = Deque::<(Option<Cell<u64>>, Option<Cell<u64>>)>::new(w)?;
                let child = Cell::new(w, 0u64)?;
                queue.retire(w)?;
                child.retire(w)?;
                while w.reclaim_step(8)? != 0 {}
                Ok(())
            })
        })?;
        let infrastructure_blocks = store.stats()?.allocated_blocks;
        let (queue, child) = store.write(OWNER, |w| {
            w.with_storage(storage, |w| {
                let queue = Deque::new(w)?;
                let child = Cell::new(w, 77u64)?;
                for _ in 0..97 {
                    queue.push_back(w, (Some(child), Some(child)))?;
                }
                child.dispose(w)?;
                assert_eq!(w.inbound_refs(child.resource())?, 194);
                Ok((queue, child))
            })
        })?;
        let populated = store.stats()?.allocated_blocks;
        store.write(OWNER, |w| {
            assert_eq!(queue.truncate_front(w, 65)?, 65);
            assert_eq!(w.inbound_refs(child.resource())?, 64);
            assert_eq!(child.get(w)?, 77);
            Ok(())
        })?;
        store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(queue.len(r)?, 32);
            assert_eq!(r.inbound_refs(child.resource())?, 64);
            assert_eq!(child.get(r)?, 77);
            let saved = queue.front(r)?.expect("retained aliases");
            assert_eq!(saved.0.unwrap().resource(), child.resource());
            assert_eq!(saved.1.unwrap().resource(), child.resource());
            Ok(())
        })?;
        // Each pair's representation exceeds inline width, so discarded
        // entries release their external allocation even if pools retain slack.
        assert!(store.stats()?.allocated_blocks + 65 <= populated);
        store.write(OWNER, |w| {
            assert_eq!(queue.truncate_front(w, 31)?, 31);
            assert_eq!(w.inbound_refs(child.resource())?, 2);
            assert_eq!(queue.truncate_front(w, 20)?, 1);
            assert_eq!(w.inbound_refs(child.resource())?, 0);
            Ok(())
        })?;
        assert!(store.read(OWNER, |r| child.get(r)).is_err());
        assert!(store.read(OWNER, |r| queue.is_empty(r))?);
        store.write(OWNER, |w| {
            queue.retire(w)?;
            while w.reclaim_step(8)? != 0 {}
            Ok(())
        })?;
        let retired = store.stats()?;
        assert_eq!(retired.live_resources, 0);
        assert_eq!(retired.retired_resources, 0);
        assert_eq!(retired.private_slots, 0);
        assert_eq!(retired.private_slot_bytes, 0);
        assert_eq!(retired.pool_reserved_bytes, 0);
        assert_eq!(retired.allocated_blocks, infrastructure_blocks);
    }
    Ok(())
}
