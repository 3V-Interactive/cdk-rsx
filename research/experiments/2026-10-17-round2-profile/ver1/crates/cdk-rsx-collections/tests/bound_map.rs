#![cfg(feature = "derive")]

use cdk_rsx_collections::binding::MapCursor;
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::binding::{Access, Actor, Memory, MutAccess};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Error, HybridMemory, MemoryContract, Persistent, Result, Storage, Store, VecMemory,
};
use std::ops::Bound::{self, Excluded, Included, Unbounded};

mod index {
    use super::*;

    pub mod memory {
        use super::*;

        pub mod v1 {
            use super::*;

            #[derive(Persistent, MemoryContract)]
            pub struct Memory {
                pub(in super::super) entries: Map<u64, u64>,
                pub(in super::super) unrelated: Map<u64, u64>,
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
                            entries: Map::new(tx)?,
                            unrelated: Map::new(tx)?,
                        })
                    })?,
                })
            }
        }
        pub use v1 as current;
    }
    use memory::current as Mem;

    #[derive(Bindings)]
    pub struct Index {
        memory: Memory<Mem::Memory>,
    }

    impl<A: Access> IndexView<'_, A> {
        pub fn read_page(
            &self,
            lower: Bound<&u64>,
            upper: Bound<&u64>,
            limit: usize,
        ) -> Result<Vec<(u64, u64)>> {
            self.memory.entries()?.read_page(lower, upper, limit)
        }
        pub fn read_keys(
            &self,
            lower: Bound<&u64>,
            upper: Bound<&u64>,
            limit: usize,
        ) -> Result<Vec<u64>> {
            self.memory.entries()?.read_keys(lower, upper, limit)
        }
        pub fn iter_from(&self, lower: Bound<&u64>) -> Result<MapCursor<u64, u64, A>> {
            self.memory.entries()?.iter_from(lower)
        }
    }
    impl<A: MutAccess> IndexView<'_, A> {
        pub fn insert(&self, key: u64, value: u64) -> Result<()> {
            self.memory.entries()?.put(key, value)
        }
        pub fn write_unrelated(&self) -> Result<()> {
            self.memory.unrelated()?.put(1, 999)
        }
    }
}

#[derive(Persistent)]
struct Root {
    index: index::memory::v1::MemoryHandle,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}

#[derive(Bindings)]
struct Services {
    index: index::Index,
}

type Backing = HybridMemory<VecMemory, VecMemory>;
fn setup(storage: Storage) -> Result<(Store<Backing>, Actor<Root, Services>)> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create(&mut store, |tx| {
        Ok(Root {
            index: index::memory::v1::new(tx, storage)?,
        })
    })?;
    let actor = Actor::bind(&store, root, |_, saved| {
        Ok(Services {
            index: index::Index::bind(saved.index),
        })
    })?;
    Ok((store, actor))
}

#[test]
fn scoped_ranges_and_cursors_keep_order_and_bounds_in_both_arenas() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(storage)?;
        actor.read(&store, |app| {
            assert!(app.index().read_page(Unbounded, Unbounded, 100)?.is_empty());
            assert_eq!(app.index().iter_from(Unbounded)?.try_next()?, None);
            Ok(())
        })?;
        actor.update(&mut store, |app| {
            for i in (0..160).rev() {
                app.index().insert(i * 2, i * 3)?;
            }
            Ok(())
        })?;
        actor.read(&store, |app| {
            let index = app.index();
            assert_eq!(
                index.read_page(Included(&66), Excluded(&74), 10)?,
                vec![(66, 99), (68, 102), (70, 105), (72, 108)]
            );
            assert_eq!(
                index.read_keys(Excluded(&66), Included(&74), 3)?,
                vec![68, 70, 72]
            );
            assert_eq!(
                index.read_keys(Included(&66), Included(&74), 10)?,
                vec![66, 68, 70, 72, 74]
            );
            assert!(index.read_page(Unbounded, Unbounded, 0)?.is_empty());
            assert!(index.read_keys(Unbounded, Unbounded, 0)?.is_empty());
            assert!(
                index
                    .read_page(Included(&80), Excluded(&70), 10)?
                    .is_empty()
            );
            assert_eq!(index.iter_from(Included(&319))?.try_next()?, None);

            // Ordinary Rust adapters retain fallible decoding and bounded traversal.
            assert_eq!(
                index
                    .iter_from(Included(&66))?
                    .take(4)
                    .collect::<Result<Vec<_>>>()?,
                vec![(66, 99), (68, 102), (70, 105), (72, 108)]
            );

            // Seek once in the middle, then cross several leaf boundaries.
            let mut cursor = index.iter_from(Excluded(&67))?;
            assert_eq!(cursor.try_next_key()?, Some(68));
            for i in 35..160 {
                assert_eq!(cursor.try_next()?, Some((i * 2, i * 3)));
            }
            assert_eq!(cursor.try_next_key()?, None);
            assert_eq!(cursor.try_next()?, None);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn scoped_cursor_releases_borrow_and_rejects_same_map_mutation() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, actor) = setup(storage)?;
        actor.update(&mut store, |app| {
            app.index().insert(1, 10)?;
            app.index().insert(2, 20)?;
            let mut cursor = app.index().iter_from(Unbounded)?;
            assert_eq!(cursor.try_next()?, Some((1, 10)));
            // The cursor keeps neither a RefCell guard nor a global revision.
            app.index().write_unrelated()?;
            assert_eq!(cursor.try_next_key()?, Some(2));
            app.index().insert(3, 30)?;
            assert_eq!(cursor.try_next(), Err(Error::StaleCursor));
            // A fallible iterator reports an error once, then remains exhausted.
            assert_eq!(cursor.try_next_key()?, None);
            assert_eq!(cursor.next(), None);

            let mut fresh = app.index().iter_from(Included(&2))?;
            assert_eq!(fresh.try_next()?, Some((2, 20)));
            app.index().insert(3, 300)?;
            assert_eq!(fresh.try_next(), Err(Error::StaleCursor));
            assert_eq!(
                app.index().iter_from(Excluded(&2))?.try_next()?,
                Some((3, 300))
            );
            Ok(())
        })?;
    }
    Ok(())
}
