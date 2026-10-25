#![cfg(feature = "derive")]

use cdk_rsx_collections::{
    blob::Blob,
    cell::Cell,
    log::AppendLog,
    sequence::{Deque, HistoryRing},
};
use cdk_rsx_store::binding::{Actor, Memory};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Error, HybridMemory, MemoryContract, Persistent, Result, Storage, Store, VecMemory,
};

mod fixture {
    use super::*;

    pub mod memory {
        use super::*;

        pub mod v1 {
            use super::*;

            #[derive(Persistent, MemoryContract)]
            pub struct Memory {
                pub(in super::super) deque: Deque<u64>,
                pub(in super::super) history: HistoryRing<u64>,
                pub(in super::super) log: AppendLog<u64>,
                pub(in super::super) blob: Blob,
                pub(in super::super) cell: Cell<u64>,
            }

            #[derive(Clone, Copy, Persistent)]
            #[persistent(transparent)]
            pub struct MemoryHandle {
                pub(in super::super) inner: ModuleRef<Memory>,
            }

            pub fn new(
                tx: &mut impl cdk_rsx_store::StoreWrite,
                storage: Storage,
            ) -> Result<MemoryHandle> {
                Ok(MemoryHandle {
                    inner: ModuleRef::new_in(tx, storage, |tx| {
                        Ok(Memory {
                            deque: Deque::new(tx)?,
                            history: HistoryRing::new(tx, 64)?,
                            log: AppendLog::new(tx)?,
                            blob: Blob::from_bytes(tx, &(0..173).collect::<Vec<u8>>(), 64)?,
                            cell: Cell::new(tx, 11)?,
                        })
                    })?,
                })
            }
        }
        pub use v1 as current;
    }
    use memory::current as Mem;

    #[derive(Bindings)]
    pub struct Fixture {
        memory: Memory<Mem::Memory>,
    }

    #[test]
    fn scoped_sequences_support_rust_iteration_and_bounded_pages_in_both_arenas() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let (mut store, actor) = setup(storage)?;
            actor.update(&mut store, |app| {
                let service = app.fixture();
                let deque = service.memory.deque()?;
                let history = service.memory.history()?;
                let log = service.memory.log()?;
                assert!(deque.is_empty()? && history.is_empty()? && log.is_empty()?);
                let mut empty = deque.iter()?;
                assert_eq!(empty.next(), None);
                for value in 0..150 {
                    deque.push_back(value)?;
                    assert_eq!(log.append(value)?, value);
                }
                // Once exhausted, an iterator remains exhausted even if the
                // underlying collection later grows.
                assert_eq!(empty.try_next()?, None);
                for value in 0..200 {
                    assert_eq!(history.push(value)?, value);
                }
                let progress = log.prune_before(20, 20)?;
                assert_eq!(progress.removed, 20);
                assert!(progress.done);
                Ok(())
            })?;
            actor.read(&store, |app| {
                let service = app.fixture();
                let deque = service.memory.deque()?;
                let history = service.memory.history()?;
                let log = service.memory.log()?;
                assert_eq!(deque.len()?, 150);
                assert_eq!(deque.front()?, Some(0));
                assert_eq!(deque.back()?, Some(149));
                assert_eq!(
                    deque.iter()?.collect::<Result<Vec<_>>>()?,
                    (0..150).collect::<Vec<_>>()
                );
                assert_eq!(
                    deque.iter_from(31)?.take(70).collect::<Result<Vec<_>>>()?,
                    (31..101).collect::<Vec<_>>()
                );
                assert_eq!(
                    deque
                        .iter()?
                        .try_fold(0, |sum, value| value.map(|v| sum + v))?,
                    (0..150).sum::<u64>()
                );
                let mut iter = deque.iter()?;
                assert_eq!(iter.size_hint(), (0, Some(150)));
                assert!(iter.read_page(0)?.is_empty());
                assert_eq!(iter.try_next()?, Some(0));
                assert_eq!(iter.read_page(3)?, vec![1, 2, 3]);
                assert_eq!(iter.remaining(), 146);
                assert_eq!(iter.read_page(1000)?, (4..150).collect::<Vec<_>>());
                assert_eq!(iter.size_hint(), (0, Some(0)));
                assert_eq!(iter.next(), None);
                assert!(deque.iter_from(150)?.next().is_none());
                assert!(deque.iter_from(u64::MAX)?.next().is_none());
                assert_eq!(history.capacity()?, 64);
                assert_eq!(history.oldest_sequence()?, 136);
                assert_eq!(history.next_sequence()?, 200);
                assert_eq!(
                    history.iter()?.collect::<Result<Vec<_>>>()?,
                    (136..200).collect::<Vec<_>>()
                );
                assert_eq!(
                    history.iter_from(0)?.take(2).collect::<Result<Vec<_>>>()?,
                    vec![136, 137]
                );
                assert_eq!(
                    history.iter_from(190)?.collect::<Result<Vec<_>>>()?,
                    (190..200).collect::<Vec<_>>()
                );
                assert_eq!(history.read_page(190, 100)?, (190..200).collect::<Vec<_>>());
                assert_eq!(log.first_position()?, 20);
                assert_eq!(log.next_position()?, 150);
                assert_eq!(
                    log.iter()?.collect::<Result<Vec<_>>>()?,
                    (20..150).collect::<Vec<_>>()
                );
                assert_eq!(
                    log.iter_from(123)?.collect::<Result<Vec<_>>>()?,
                    (123..150).collect::<Vec<_>>()
                );
                assert!(matches!(log.iter_from(19), Err(Error::Bounds)));
                assert!(matches!(log.iter_from(151), Err(Error::Bounds)));
                assert_eq!(log.iter_from(150)?.next(), None);
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn scoped_sequence_iterators_release_borrows_and_fuse_after_mutation_errors() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let (mut store, actor) = setup(storage)?;
            actor.update(&mut store, |app| {
                let service = app.fixture();
                let deque = service.memory.deque()?;
                let history = service.memory.history()?;
                let log = service.memory.log()?;
                for value in 0..3 {
                    deque.push_back(value)?;
                    history.push(value)?;
                    log.append(value)?;
                }
                let mut iter = deque.iter()?;
                assert_eq!(iter.try_next()?, Some(0));
                // A write to another collection is allowed between steps.
                assert_eq!(service.memory.cell()?.replace(99)?, 11);
                assert_eq!(iter.next(), Some(Ok(1)));
                deque.push_front(10)?;
                assert_eq!(iter.try_next(), Err(Error::StaleCursor));
                assert_eq!(iter.next(), None);
                assert!(iter.read_page(3)?.is_empty());
                assert_eq!(iter.remaining(), 0);
                let mut history_iter = history.iter()?;
                assert_eq!(history_iter.next(), Some(Ok(0)));
                history.push(3)?;
                assert_eq!(history_iter.read_page(2), Err(Error::StaleCursor));
                assert_eq!(history_iter.try_next()?, None);
                let mut log_iter = log.iter()?;
                assert_eq!(log_iter.next(), Some(Ok(0)));
                log.prune_before(1, 1)?;
                assert_eq!(log_iter.next(), Some(Err(Error::StaleCursor)));
                assert_eq!(log_iter.next(), None);
                let mut next_log_iter = log.iter()?;
                assert_eq!(next_log_iter.next(), Some(Ok(1)));
                log.append(3)?;
                assert_eq!(next_log_iter.try_next(), Err(Error::StaleCursor));
                assert_eq!(next_log_iter.try_next()?, None);
                assert_eq!(deque.pop_back()?, Some(2));
                assert_eq!(deque.pop_front()?, Some(10));
                assert_eq!(deque.truncate_front(1)?, 1);
                assert_eq!(deque.front()?, Some(1));
                assert_eq!(deque.truncate_front(100)?, 1);
                assert!(deque.is_empty()?);
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn ordinary_folds_release_reads_stop_lazily_and_check_cached_revisions() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let (mut store, actor) = setup(storage)?;
            actor.update(&mut store, |app| {
                let service = app.fixture();
                let deque = service.memory.deque()?;
                for value in 0..100 {
                    deque.push_back(value)?;
                }
                let mut iter = deque.iter()?;
                assert_eq!(
                    iter.by_ref().take(5).try_fold(0, |sum, value| {
                        let value = value?;
                        service.memory.cell()?.set(value)?;
                        Ok::<_, Error>(sum + value)
                    })?,
                    10
                );
                assert_eq!(iter.remaining(), 95);
                assert_eq!(
                    iter.try_fold(0, |sum, value| {
                        let value = value?;
                        if value == 8 {
                            return Err(Error::InvalidInput("stop fold"));
                        }
                        Ok(sum + value)
                    }),
                    Err(Error::InvalidInput("stop fold"))
                );
                assert_eq!(iter.remaining(), 91);
                assert_eq!(iter.next(), Some(Ok(9)));
                let mut callbacks = 0;
                assert_eq!(
                    iter.try_fold(0, |sum, value| {
                        let value = value?;
                        callbacks += 1;
                        deque.push_back(100)?;
                        Ok(sum + value)
                    }),
                    Err(Error::StaleCursor)
                );
                assert_eq!(callbacks, 1);
                assert_eq!(iter.next(), None);
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn scoped_blob_cursor_reads_caller_buffers_and_preserves_position_on_failed_seek() -> Result<()>
    {
        for storage in [Storage::Retained, Storage::Stable] {
            let (store, actor) = setup(storage)?;
            actor.read(&store, |app| {
                let service = app.fixture();
                let blob = service.memory.blob()?;
                assert_eq!(blob.len()?, 173);
                assert!(!blob.is_empty()?);
                assert_eq!(blob.stats()?.chunks, 3);
                let mut cursor = blob.cursor();
                let mut buffer = [0; 70];
                assert_eq!(cursor.position(), 0);
                assert_eq!(cursor.read(&mut buffer)?, 70);
                assert_eq!(buffer.to_vec(), (0..70).collect::<Vec<u8>>());
                assert_eq!(cursor.position(), 70);
                cursor.seek(63)?;
                assert_eq!(cursor.read(&mut buffer)?, 70);
                assert_eq!(buffer.to_vec(), (63..133).collect::<Vec<u8>>());
                assert_eq!(cursor.seek(174), Err(Error::Bounds));
                assert_eq!(cursor.position(), 133);
                assert_eq!(cursor.read(&mut buffer)?, 40);
                assert_eq!(&buffer[..40], &(133..173).collect::<Vec<u8>>());
                assert_eq!(cursor.read(&mut buffer)?, 0);
                cursor.seek(173)?;
                assert_eq!(cursor.read(&mut [])?, 0);
                assert_eq!(blob.read_range(174, &mut buffer), Err(Error::Bounds));
                Ok(())
            })?;
        }
        Ok(())
    }
}

#[derive(Persistent)]
struct Root {
    fixture: fixture::memory::v1::MemoryHandle,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}

#[derive(Bindings)]
struct Services {
    fixture: fixture::Fixture,
}

type Backing = HybridMemory<VecMemory, VecMemory>;
fn setup(storage: Storage) -> Result<(Store<Backing>, Actor<Root, Services>)> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create(&mut store, |tx| {
        Ok(Root {
            fixture: fixture::memory::v1::new(tx, storage)?,
        })
    })?;
    let actor = Actor::bind(&store, root, |_, saved| {
        Ok(Services {
            fixture: fixture::Fixture::bind(saved.fixture),
        })
    })?;
    Ok((store, actor))
}
