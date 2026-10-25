#![cfg(feature = "derive")]

use cdk_rsx_store::binding::{Access, Actor, MapCursor, Memory, MutAccess};
use cdk_rsx_store::collections::map::Map;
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
        pub fn range(
            &self,
            lower: Bound<&u64>,
            upper: Bound<&u64>,
            limit: usize,
        ) -> Result<Vec<(u64, u64)>> {
            self.memory.entries()?.range(lower, upper, limit)
        }
        pub fn keys(
            &self,
            lower: Bound<&u64>,
            upper: Bound<&u64>,
            limit: usize,
        ) -> Result<Vec<u64>> {
            self.memory.entries()?.keys(lower, upper, limit)
        }
        pub fn cursor(&self, lower: Bound<&u64>) -> Result<MapCursor<u64, u64, A>> {
            self.memory.entries()?.cursor(lower)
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
            assert!(app.index().range(Unbounded, Unbounded, 100)?.is_empty());
            assert_eq!(app.index().cursor(Unbounded)?.next()?, None);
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
                index.range(Included(&66), Excluded(&74), 10)?,
                vec![(66, 99), (68, 102), (70, 105), (72, 108)]
            );
            assert_eq!(
                index.keys(Excluded(&66), Included(&74), 3)?,
                vec![68, 70, 72]
            );
            assert_eq!(
                index.keys(Included(&66), Included(&74), 10)?,
                vec![66, 68, 70, 72, 74]
            );
            assert!(index.range(Unbounded, Unbounded, 0)?.is_empty());
            assert!(index.keys(Unbounded, Unbounded, 0)?.is_empty());
            assert!(index.range(Included(&80), Excluded(&70), 10)?.is_empty());
            assert_eq!(index.cursor(Included(&319))?.next()?, None);

            // Seek once in the middle, then cross several leaf boundaries.
            let mut cursor = index.cursor(Excluded(&67))?;
            assert_eq!(cursor.next_key()?, Some(68));
            for i in 35..160 {
                assert_eq!(cursor.next()?, Some((i * 2, i * 3)));
            }
            assert_eq!(cursor.next_key()?, None);
            assert_eq!(cursor.next()?, None);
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
            let mut cursor = app.index().cursor(Unbounded)?;
            assert_eq!(cursor.next()?, Some((1, 10)));
            // The cursor keeps neither a RefCell guard nor a global revision.
            app.index().write_unrelated()?;
            assert_eq!(cursor.next_key()?, Some(2));
            app.index().insert(3, 30)?;
            assert_eq!(cursor.next(), Err(Error::StaleCursor));
            assert_eq!(cursor.next_key(), Err(Error::StaleCursor));

            let mut fresh = app.index().cursor(Included(&2))?;
            assert_eq!(fresh.next()?, Some((2, 20)));
            app.index().insert(3, 300)?;
            assert_eq!(fresh.next(), Err(Error::StaleCursor));
            assert_eq!(app.index().cursor(Excluded(&2))?.next()?, Some((3, 300)));
            Ok(())
        })?;
    }
    Ok(())
}
