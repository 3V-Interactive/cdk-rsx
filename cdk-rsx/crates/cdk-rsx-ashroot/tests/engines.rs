//! Real backend integration: noncloneable stable owners and Minima fixed payloads.
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features)]
#![cfg(any(feature = "hylix", feature = "minima"))]

fn assert_primary_query_edges(
    mut scan: impl FnMut(
        (core::ops::Bound<u64>, core::ops::Bound<u64>),
        Option<u64>,
        &mut [u64],
    ) -> cdk_rsx_ashroot::Result<usize>,
) {
    use core::ops::Bound::{Excluded, Included, Unbounded};
    let mut keys = [99; 4];
    assert_eq!(scan((Unbounded, Unbounded), None, &mut keys).unwrap(), 3);
    assert_eq!(keys, [0, 1, u64::MAX, 99]);
    assert_eq!(
        scan((Included(1), Included(u64::MAX)), None, &mut keys).unwrap(),
        2
    );
    assert_eq!(&keys[..2], &[1, u64::MAX]);
    assert_eq!(
        scan((Unbounded, Unbounded), Some(u64::MAX), &mut keys).unwrap(),
        0
    );
    assert_eq!(
        scan((Excluded(u64::MAX), Unbounded), None, &mut keys).unwrap(),
        0
    );
    assert_eq!(scan((Unbounded, Excluded(0)), None, &mut keys).unwrap(), 0);
    assert_eq!(
        scan((Included(u64::MAX), Included(0)), None, &mut keys).unwrap(),
        0
    );
    assert_eq!(
        scan((Included(1), Excluded(1)), None, &mut keys).unwrap(),
        0
    );
    assert_eq!(scan((Unbounded, Unbounded), None, &mut []).unwrap(), 0);
    let mut one = [99];
    assert_eq!(scan((Unbounded, Unbounded), None, &mut one).unwrap(), 1);
    assert_eq!(one, [0]);
    assert_eq!(scan((Unbounded, Unbounded), Some(0), &mut one).unwrap(), 1);
    assert_eq!(one, [1]);
    assert_eq!(scan((Unbounded, Unbounded), Some(1), &mut one).unwrap(), 1);
    assert_eq!(one, [u64::MAX]);
    assert_eq!(
        scan((Unbounded, Included(1)), Some(1), &mut one).unwrap(),
        0
    );
}

#[cfg(feature = "hylix")]
mod stable {
    use cdk_rsx_ashroot::{
        Database, DatabaseSpec, Error, I0, I1, Limits, Ordered, Projection, Result, TableSpec,
        Unique,
        backend::{Hylix, Resources},
    };
    use cdk_rsx_collections::hylix::{
        Blob, OwnedRecord,
        ownership::{self, Owned, Owners},
    };
    use cdk_rsx_engine_hylix::{Arena, Block, Codec, HylixValue, Storage};
    use cdk_rsx_platform::memory::VecMemory;
    use cdk_rsx_store::{Actor, Store};
    use core::ops::Bound::Unbounded;
    use std::{cell::RefCell, collections::HashMap, rc::Rc};

    const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "ashroot-stable-engine-test-v1",
        &[include_str!("engines.rs")],
    );

    // Intentionally no Clone: payload owns its unique stable allocation.
    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Row {
        rank: u32,
        payload: Blob,
    }
    struct Rows;
    struct ByRank;
    struct UniqueRank;
    struct App;
    unsafe impl TableSpec for Rows {
        type Key = u64;
        type Row = Row;
        type Backend = Hylix;
        type Indexes = cdk_rsx_ashroot::list![Ordered<ByRank>, Unique<UniqueRank>];
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
    }
    impl Projection<Rows> for ByRank {
        type Key = u32;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Row) -> Result<Option<u32>> {
            Ok(Some(row.rank))
        }
    }
    impl Projection<Rows> for UniqueRank {
        type Key = u32;
        type Position = I1;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Row) -> Result<Option<u32>> {
            Ok(Some(row.rank))
        }
    }
    impl DatabaseSpec for App {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![Rows,];
        const POLICY: [u8; 32] = POLICY;
    }

    type Ledger = Rc<RefCell<HashMap<Block, u64>>>;
    struct Counted {
        arena: Arena<VecMemory>,
        live: Ledger,
    }
    impl Storage for Counted {
        fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_begin(writable)
        }
        fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_finish()
        }
        fn frame_discard(&self) {
            self.arena.frame_discard()
        }
        fn allocate(&mut self, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
            let block = self.arena.allocate(len)?;
            assert!(self.live.borrow_mut().insert(block, len).is_none());
            Ok(block)
        }
        fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.deallocate(block)?;
            assert!(
                self.live.borrow_mut().remove(&block).is_some(),
                "actual owner deallocated twice"
            );
            Ok(())
        }
        fn resize(&mut self, block: Block, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
            let next = self.arena.resize(block, len)?;
            assert!(self.live.borrow_mut().remove(&block).is_some());
            assert!(self.live.borrow_mut().insert(next, len).is_none());
            Ok(next)
        }
        fn len(&self, block: Block) -> cdk_rsx_engine_hylix::Result<u64> {
            self.arena.len(block)
        }
        fn read(&self, block: Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.read(block, at, out)
        }
        fn write(
            &mut self,
            block: Block,
            at: u64,
            bytes: &[u8],
        ) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.write(block, at, bytes)
        }
    }

    mod root {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner=crate::stable::root, data=(), dependencies=[POLICY];
            pub(crate) struct Memory;
            pub struct Children { db:cdk_rsx_ashroot::Memory<App> }
        }
        pub fn install() -> (Actor<Memory>, Database<App>, Ledger) {
            let live = Rc::new(RefCell::new(HashMap::new()));
            let store = Store::default()
                .with_hylix(Counted {
                    arena: Arena::format(VecMemory::new(), [31; 32]).unwrap(),
                    live: live.clone(),
                })
                .unwrap();
            let actor = store
                .install(&KEY, |scope| {
                    let root = scope.create(&KEY, ())?;
                    root.reference().children(scope, &KEY)?.db.attach(
                        scope,
                        Database::<App>::create(scope, &Resources::default()).unwrap(),
                    )?;
                    Ok(root)
                })
                .unwrap();
            let db = actor
                .read(|scope, root| {
                    let reference = root.children(scope, &KEY)?.db.reference(scope)?.unwrap();
                    Ok(Database::bind(scope, reference, Resources::default()).unwrap())
                })
                .unwrap();
            (actor, db, live)
        }
    }

    fn row<'s>(owners: &'s Owners, rank: u32, payload: &[u8]) -> Owned<'s, Row> {
        Row::from_owned_fields(
            owners,
            RowFields {
                rank: owners.plain(rank),
                payload: owners.blob(payload),
            },
        )
    }
    fn contents(
        actor: &Actor<root::Memory>,
        db: &Database<App>,
        id: u64,
    ) -> Option<(u32, Vec<u8>)> {
        actor
            .read(|scope, _| {
                Ok(db
                    .read::<Rows, _>(scope, |table| {
                        table.with_row(id, |row| {
                            row.map(|row| (row.rank, row.payload.to_transient()))
                        })
                    })
                    .unwrap())
            })
            .unwrap()
    }
    fn ranks(actor: &Actor<root::Memory>, db: &Database<App>) -> Vec<(u32, u64)> {
        actor
            .read(|scope, _| {
                Ok(db
                    .read::<Rows, _>(scope, |table| {
                        let mut out = [(0, 0); 8];
                        let n =
                            table
                                .index::<ByRank>()
                                .scan((Unbounded, Unbounded), None, &mut out)?;
                        Ok(out[..n].to_vec())
                    })
                    .unwrap())
            })
            .unwrap()
    }

    #[test]
    fn nested_noncloneable_rows_transfer_reject_and_retire_exactly_once() {
        const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::Memory>();
        assert_eq!(CATALOG.module_count(), 3);
        let (actor, db, live) = root::install();
        let old_payload = vec![0x71; 113];
        actor
            .with(|scope, _| {
                Ok(ownership::scope(|owners| {
                    db.insert::<Rows>(scope, 1, row(owners, 10, &old_payload))
                }))
            })
            .unwrap()
            .unwrap();
        assert_eq!(contents(&actor, &db, 1), Some((10, old_payload.clone())));
        assert_eq!(ranks(&actor, &db), [(10, 1)]);
        assert!(live.borrow().values().any(|len| *len == 113));

        let before = live.borrow().clone();
        for _ in 0..8 {
            assert_eq!(contents(&actor, &db, 1), Some((10, old_payload.clone())));
        }
        assert_eq!(
            *live.borrow(),
            before,
            "decoded snapshot Drop must not retire real children"
        );
        let rejected = actor
            .with(|scope, _| {
                Ok(ownership::scope(|owners| {
                    db.insert::<Rows>(scope, 2, row(owners, 10, &vec![0x72; 619]))
                }))
            })
            .unwrap();
        assert_eq!(rejected, Err(Error::Unique { index: 1 }));
        assert_eq!(
            *live.borrow(),
            before,
            "rejected candidate's actual child must be disposed"
        );
        assert_eq!(contents(&actor, &db, 2), None);
        assert_eq!(ranks(&actor, &db), [(10, 1)]);

        let replacement = vec![0x73; 257];
        actor
            .with(|scope, _| {
                Ok(ownership::scope(|owners| {
                    db.replace::<Rows>(scope, 1, row(owners, 30, &replacement))
                }))
            })
            .unwrap()
            .unwrap();
        assert_eq!(contents(&actor, &db, 1), Some((30, replacement)));
        assert_eq!(ranks(&actor, &db), [(30, 1)]);
        assert!(
            !live.borrow().values().any(|len| *len == 113),
            "displaced actual child leaked"
        );
        assert!(live.borrow().values().any(|len| *len == 257));
        assert_eq!(
            actor
                .with(|scope, _| Ok(db.remove::<Rows>(scope, 1, Limits::default())))
                .unwrap(),
            Ok(1)
        );
        assert_eq!(contents(&actor, &db, 1), None);
        assert!(ranks(&actor, &db).is_empty());
        assert!(
            !live.borrow().values().any(|len| *len == 257),
            "removed actual child leaked"
        );

        // Whole closed-domain destruction retires primary/index/record owners.
        drop(db);
        drop(actor);
        assert!(
            live.borrow().is_empty(),
            "domain destruction leaked stable owners"
        );
    }

    #[test]
    fn stable_primary_key_ranges_preserve_owners_at_extrema() {
        let (actor, db, live) = root::install();
        for (id, rank) in [(0, 10), (1, 20), (u64::MAX, 30)] {
            actor
                .with(|scope, _| {
                    Ok(ownership::scope(|owners| {
                        db.insert::<Rows>(scope, id, row(owners, rank, &[rank as u8; 19]))
                    }))
                })
                .unwrap()
                .unwrap();
        }
        let before = live.borrow().clone();
        super::assert_primary_query_edges(|bounds, after, out| {
            actor
                .read(|scope, _| {
                    Ok(db.read::<Rows, _>(scope, |table| table.scan_keys(bounds, after, out)))
                })
                .unwrap()
        });
        actor
            .read(|scope, _| {
                Ok(db.read::<Rows, _>(scope, |table| {
                    let mut seen = Vec::new();
                    let count =
                        table.visit_rows((Unbounded, Unbounded), Some(0), 1, |id, row| {
                            seen.push((id, row.rank, row.payload.to_transient()));
                            Ok(())
                        })?;
                    assert_eq!(count, 1);
                    assert_eq!(seen, [(1, 20, vec![20; 19])]);
                    Ok(())
                }))
            })
            .unwrap()
            .unwrap();
        assert_eq!(*live.borrow(), before);
        assert_eq!(contents(&actor, &db, 1), Some((20, vec![20; 19])));
        drop(db);
        drop(actor);
        assert!(live.borrow().is_empty());
    }
}

#[cfg(feature = "minima")]
mod minima {
    use cdk_rsx_ashroot::{
        Database, DatabaseSpec, Error, I0, I1, Limits, Ordered, Projection, Result, TableSpec,
        Unique,
        backend::{Minima, Resources},
    };
    use cdk_rsx_engine_minima::{Arena, Fixed, Root, fixed_record};
    use cdk_rsx_platform::memory::VecMemory;
    use cdk_rsx_store::{Actor, Store};
    use core::ops::Bound::Unbounded;
    use std::{cell::RefCell, rc::Rc};

    const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
        "ashroot-minima-engine-test-v1",
        &[include_str!("engines.rs")],
    );
    fixed_record! { #[derive(Clone,Debug,PartialEq,Eq)] struct Row { rank:u32, stamp:[u8;16] } }
    struct Rows;
    struct ByRank;
    struct UniqueRank;
    struct App;
    unsafe impl TableSpec for Rows {
        type Key = u64;
        type Row = Row;
        type Backend = Minima;
        type Indexes = cdk_rsx_ashroot::list![Ordered<ByRank>, Unique<UniqueRank>];
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
    }
    impl Projection<Rows> for ByRank {
        type Key = u32;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Row) -> Result<Option<u32>> {
            Ok(Some(row.rank))
        }
    }
    impl Projection<Rows> for UniqueRank {
        type Key = u32;
        type Position = I1;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Row) -> Result<Option<u32>> {
            Ok(Some(row.rank))
        }
    }
    impl DatabaseSpec for App {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![Rows,];
        const POLICY: [u8; 32] = POLICY;
    }
    mod root {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner=crate::minima::root, data=(), dependencies=[POLICY];
            pub(crate) struct Memory;
            pub struct Children {db:cdk_rsx_ashroot::Memory<App>}
        }
        pub fn install(resources: &Resources) -> (Actor<Memory>, Database<App>) {
            let actor = Store::default()
                .install(&KEY, |scope| {
                    let root = scope.create(&KEY, ())?;
                    root.reference()
                        .children(scope, &KEY)?
                        .db
                        .attach(scope, Database::<App>::create(scope, resources).unwrap())?;
                    Ok(root)
                })
                .unwrap();
            let db = actor
                .read(|scope, root| {
                    let reference = root.children(scope, &KEY)?.db.reference(scope)?.unwrap();
                    Ok(Database::bind(scope, reference, resources.clone()).unwrap())
                })
                .unwrap();
            (actor, db)
        }
        pub fn missing_resource(actor: &Actor<Memory>) -> Result<Database<App>> {
            actor
                .read(|scope, root| {
                    let reference = root.children(scope, &KEY)?.db.reference(scope)?.unwrap();
                    Ok(Database::bind(scope, reference, Resources::default()))
                })
                .unwrap()
        }
    }
    fn value(rank: u32, stamp: u8) -> Row {
        Row {
            rank,
            stamp: [stamp; 16],
        }
    }
    fn contents(actor: &Actor<root::Memory>, db: &Database<App>, id: u64) -> Option<Row> {
        actor
            .read(|scope, _| {
                Ok(db
                    .read::<Rows, _>(scope, |table| table.with_row(id, |row| row.cloned()))
                    .unwrap())
            })
            .unwrap()
    }
    fn ranks(actor: &Actor<root::Memory>, db: &Database<App>) -> Vec<(u32, u64)> {
        actor
            .read(|scope, _| {
                Ok(db
                    .read::<Rows, _>(scope, |table| {
                        let mut out = [(0, 0); 8];
                        let n =
                            table
                                .index::<ByRank>()
                                .scan((Unbounded, Unbounded), None, &mut out)?;
                        Ok(out[..n].to_vec())
                    })
                    .unwrap())
            })
            .unwrap()
    }

    #[test]
    fn fixed_payloads_use_actual_slots_and_keep_exact_indexes_through_reuse() {
        const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::Memory>();
        assert_eq!(CATALOG.module_count(), 3);
        let storage = Rc::new(RefCell::new(Arena::format(VecMemory::new()).unwrap()));
        let authority: Root = storage.borrow().root();
        let resources = Resources::minima(authority.clone(), storage.clone()).unwrap();
        let (actor, db) = root::install(&resources);
        assert!(matches!(
            root::missing_resource(&actor),
            Err(Error::Resource)
        ));
        actor
            .read(|scope, _| {
                let rows = [(1, value(10, 0xa7)), (2, value(10, 0xb8))];
                assert_eq!(
                    db.check_inserts::<Rows>(scope, &rows, 2),
                    Err(Error::Unique { index: 1 })
                );
                db.check_inserts::<Rows>(scope, &rows[..1], 1).unwrap();
                Ok(())
            })
            .unwrap();
        assert_eq!(authority.allocated_blocks(), 0);
        actor
            .with(|scope, _| Ok(db.insert::<Rows>(scope, 1, value(10, 0xa7))))
            .unwrap()
            .unwrap();
        assert_eq!(authority.allocated_blocks(), 1);
        assert_eq!(contents(&actor, &db, 1), Some(value(10, 0xa7)));
        assert_eq!(ranks(&actor, &db), [(10, 1)]);
        let mut encoded = vec![0; Row::WIDTH];
        value(10, 0xa7).encode(&mut encoded);
        assert!(
            storage.borrow().with_memory(|m| m
                .as_bytes()
                .windows(encoded.len())
                .any(|bytes| bytes == encoded.as_slice())),
            "primary payload must be encoded in the Minima provider"
        );
        let before = storage.borrow().with_memory(|m| m.as_bytes().to_vec());
        assert_eq!(
            actor
                .with(|scope, _| Ok(db.insert::<Rows>(scope, 2, value(10, 0xb8))))
                .unwrap(),
            Err(Error::Unique { index: 1 })
        );
        assert_eq!(
            storage.borrow().with_memory(|m| m.as_bytes().to_vec()),
            before
        );
        assert_eq!(contents(&actor, &db, 2), None);
        assert_eq!(ranks(&actor, &db), [(10, 1)]);
        actor
            .with(|scope, _| Ok(db.replace::<Rows>(scope, 1, value(25, 0xc9))))
            .unwrap()
            .unwrap();
        assert_eq!(contents(&actor, &db, 1), Some(value(25, 0xc9)));
        assert_eq!(ranks(&actor, &db), [(25, 1)]);
        assert_eq!(
            actor
                .with(|scope, _| Ok(db.remove::<Rows>(scope, 1, Limits::default())))
                .unwrap(),
            Ok(1)
        );
        assert_eq!(contents(&actor, &db, 1), None);
        actor
            .with(|scope, _| Ok(db.insert::<Rows>(scope, 7, value(5, 0xda))))
            .unwrap()
            .unwrap();
        assert_eq!(contents(&actor, &db, 1), None);
        assert_eq!(contents(&actor, &db, 7), Some(value(5, 0xda)));
        assert_eq!(ranks(&actor, &db), [(5, 7)]);
        assert_eq!(
            authority.allocated_blocks(),
            1,
            "free-slot reuse should not acquire another block"
        );
        drop(db);
        drop(actor);
        assert_eq!(
            authority.allocated_blocks(),
            0,
            "closed domain retirement releases real stable blocks"
        );
    }

    #[test]
    fn resource_constructor_rejects_another_root_before_use() {
        let first = Arena::format(VecMemory::new()).unwrap();
        let second = Rc::new(RefCell::new(Arena::format(VecMemory::new()).unwrap()));
        assert!(matches!(
            Resources::minima(first.root(), second),
            Err(Error::Resource)
        ));
    }

    #[test]
    fn public_row_callback_allows_nested_minima_read_but_keeps_write_gate() {
        let storage = Rc::new(RefCell::new(Arena::format(VecMemory::new()).unwrap()));
        let resources = Resources::minima(storage.borrow().root(), storage.clone()).unwrap();
        let (actor, db) = root::install(&resources);
        actor
            .with(|scope, _| Ok(db.insert::<Rows>(scope, 1, value(10, 0xa1))))
            .unwrap()
            .unwrap();
        actor
            .with(|scope, _| Ok(db.insert::<Rows>(scope, 2, value(20, 0xb2))))
            .unwrap()
            .unwrap();
        let before = storage
            .borrow()
            .with_memory(|memory| memory.as_bytes().to_vec());
        let pair = actor
            .with(|scope, _| {
                Ok(db
                    .read::<Rows, _>(scope, |outer| {
                        outer.with_row(1, |first| {
                            let second = db
                                .read::<Rows, _>(scope, |inner| {
                                    inner.with_row(2, |row| row.cloned())
                                })
                                .unwrap();
                            assert_eq!(
                                db.insert::<Rows>(scope, 3, value(30, 0xc3)),
                                Err(Error::Store(cdk_rsx_store::Error::Borrowed))
                            );
                            (first.cloned(), second)
                        })
                    })
                    .unwrap())
            })
            .unwrap();
        assert_eq!(pair, (Some(value(10, 0xa1)), Some(value(20, 0xb2))));
        assert_eq!(
            storage
                .borrow()
                .with_memory(|memory| memory.as_bytes().to_vec()),
            before
        );
        assert_eq!(contents(&actor, &db, 3), None);
    }

    #[test]
    fn minima_primary_ranges_use_directory_without_payload_changes() {
        let storage = Rc::new(RefCell::new(Arena::format(VecMemory::new()).unwrap()));
        let resources = Resources::minima(storage.borrow().root(), storage.clone()).unwrap();
        let (actor, db) = root::install(&resources);
        for (id, rank) in [(0, 10), (1, 20), (u64::MAX, 30)] {
            actor
                .with(|scope, _| Ok(db.insert::<Rows>(scope, id, value(rank, rank as u8))))
                .unwrap()
                .unwrap();
        }
        let before = storage
            .borrow()
            .with_memory(|memory| memory.as_bytes().to_vec());
        super::assert_primary_query_edges(|bounds, after, out| {
            actor
                .read(|scope, _| {
                    Ok(db.read::<Rows, _>(scope, |table| table.scan_keys(bounds, after, out)))
                })
                .unwrap()
        });
        assert_eq!(
            storage
                .borrow()
                .with_memory(|memory| memory.as_bytes().to_vec()),
            before
        );
        assert_eq!(contents(&actor, &db, 1), Some(value(20, 20)));
    }

    #[test]
    fn minima_row_visits_decode_once_then_allow_nested_read_without_mutation() {
        use core::ops::Bound::{Excluded, Included};
        let storage = Rc::new(RefCell::new(Arena::format(VecMemory::new()).unwrap()));
        let resources = Resources::minima(storage.borrow().root(), storage.clone()).unwrap();
        let (actor, db) = root::install(&resources);
        for (id, rank) in [(0, 30), (1, 20), (u64::MAX, 10)] {
            actor
                .with(|scope, _| Ok(db.insert::<Rows>(scope, id, value(rank, rank as u8))))
                .unwrap()
                .unwrap();
        }
        let before = storage
            .borrow()
            .with_memory(|memory| memory.as_bytes().to_vec());
        let mut seen = Vec::new();
        assert_eq!(
            actor
                .with(|scope, _| Ok(db.read::<Rows, _>(scope, |outer| {
                    outer.visit_rows((Unbounded, Unbounded), None, 2, |id, row| {
                        let last = db.read::<Rows, _>(scope, |inner| {
                            inner.with_row(u64::MAX, |row| row.unwrap().rank)
                        })?;
                        assert_eq!(last, 10);
                        assert_eq!(
                            db.insert::<Rows>(scope, 3, value(40, 40)),
                            Err(Error::Store(cdk_rsx_store::Error::Borrowed))
                        );
                        seen.push((id, row.rank));
                        Ok(())
                    })
                })))
                .unwrap()
                .unwrap(),
            2
        );
        assert_eq!(seen, [(0, 30), (1, 20)]);
        actor
            .read(|scope, _| {
                Ok(db.read::<Rows, _>(scope, |table| {
                    seen.clear();
                    assert_eq!(
                        table.visit_rows(
                            (Included(1), Included(u64::MAX)),
                            Some(1),
                            1,
                            |id, row| {
                                seen.push((id, row.rank));
                                Ok(())
                            }
                        )?,
                        1
                    );
                    assert_eq!(seen, [(u64::MAX, 10)]);
                    for (bounds, after, limit) in [
                        ((Unbounded, Unbounded), None, 0),
                        ((Excluded(u64::MAX), Unbounded), None, 3),
                        ((Unbounded, Excluded(0)), None, 3),
                        ((Included(u64::MAX), Included(0)), None, 3),
                        ((Unbounded, Unbounded), Some(u64::MAX), 3),
                    ] {
                        assert_eq!(
                            table.visit_rows(bounds, after, limit, |_, _| panic!(
                                "empty Minima visit"
                            ))?,
                            0
                        );
                    }
                    seen.clear();
                    assert_eq!(
                        table.visit_rows((Unbounded, Unbounded), None, 3, |id, row| {
                            seen.push((id, row.rank));
                            if id == 1 {
                                Err(Error::InvalidKey)
                            } else {
                                Ok(())
                            }
                        }),
                        Err(Error::InvalidKey)
                    );
                    assert_eq!(seen, [(0, 30), (1, 20)]);
                    Ok(())
                }))
            })
            .unwrap()
            .unwrap();
        assert_eq!(
            storage
                .borrow()
                .with_memory(|memory| memory.as_bytes().to_vec()),
            before
        );
        assert_eq!(contents(&actor, &db, 3), None);
    }
}
