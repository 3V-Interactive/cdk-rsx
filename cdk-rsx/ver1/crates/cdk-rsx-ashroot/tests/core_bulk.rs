//! Bulk reset and key-only presence preserve private ownership and exact indexes.
#![feature(rustc_attrs)]
#![allow(internal_features)]

use cdk_rsx_ashroot::{Database, Error, Limits, Result};
use cdk_rsx_store::{Actor, Store};
use std::cell::Cell;
const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();

macro_rules! owner {
    ($owner:path) => {
        mod root {
            use super::*;
            cdk_rsx_store::module_memory! {
                owner = $owner, data = (), dependencies = [POLICY];
                pub(super) struct Memory;
                pub struct Children { db: cdk_rsx_ashroot::Memory<App> }
            }
            pub(super) fn install(
                store: Store,
                resources: cdk_rsx_ashroot::backend::Resources,
            ) -> (Actor<Memory>, Database<App>) {
                let actor = store
                    .install(&KEY, |scope| {
                        let root = scope.create(&KEY, ())?;
                        root.reference()
                            .children(scope, &KEY)?
                            .db
                            .attach(scope, Database::<App>::create(scope, &resources).unwrap())?;
                        Ok(root)
                    })
                    .unwrap();
                let db = actor
                    .read(|scope, root| {
                        let reference = root.children(scope, &KEY)?.db.reference(scope)?.unwrap();
                        Ok(Database::bind(scope, reference, resources).unwrap())
                    })
                    .unwrap();
                (actor, db)
            }
        }
    };
}

mod native {
    use super::*;
    use cdk_rsx_ashroot::{
        I0, I1, Projection, Unique,
        backend::{Nyxus, Resources},
        index::Definition,
    };
    use cdk_rsx_collections::nyxus::{Map, NyxusData, String};
    thread_local! {
        static RETIRED: Cell<usize> = const { Cell::new(0) };
        static PREPARED: Cell<usize> = const { Cell::new(0) };
        static CLEARED: Cell<usize> = const { Cell::new(0) };
        static TRAP_ON_CLEAR: Cell<bool> = const { Cell::new(false) };
    }
    #[derive(NyxusData)]
    struct Row {
        rank: u64,
        text: String,
    }
    impl Drop for Row {
        fn drop(&mut self) {
            RETIRED.set(RETIRED.get() + 1);
        }
    }
    cdk_rsx_ashroot::table! { unsafe Rows {
        key: u64, row: Row, backend: Nyxus, position: I0,
        indexes: cdk_rsx_ashroot::list![Custom, Unique<Rank>], policy: POLICY,
    } }
    cdk_rsx_ashroot::table! { unsafe BulkRows {
        key:u64,row:Row,backend:Nyxus,position:I1,
        indexes:cdk_rsx_ashroot::list![Unique<BulkRank>],policy:POLICY,
    } }
    struct BulkRank;
    impl Projection<BulkRows> for BulkRank {
        type Key = u64;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Row) -> Result<Option<u64>> {
            Ok(Some(row.rank))
        }
    }
    cdk_rsx_ashroot::database! { App { key: u64, tables: [Rows,BulkRows], policy: POLICY } }
    struct Rank;
    impl Projection<Rows> for Rank {
        type Key = u64;
        type Position = I1;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Row) -> Result<Option<u64>> {
            Ok(Some(row.rank))
        }
    }
    struct Custom;
    #[derive(NyxusData)]
    struct CustomStorage {
        entries: Map<u64, u64>,
        deleted: usize,
    }
    // SAFETY: the index owns one immutable rank for each primary identity.
    // prepare/query only read it; commit and clear maintain that exact mapping.
    unsafe impl Definition<Rows> for Custom {
        type Storage = CustomStorage;
        type Delta = (Option<u64>, Option<u64>);
        type Position = I0;
        type Query<'a> = (usize, usize);
        const POLICY: [u8; 32] = POLICY;
        fn new() -> Self::Storage {
            CustomStorage {
                entries: Map::new(),
                deleted: 0,
            }
        }
        fn prepare(
            _: &Self::Storage,
            _: u64,
            old: Option<&Row>,
            new: Option<&Row>,
            _: &mut impl FnMut(usize, u64) -> Result<bool>,
        ) -> Result<Self::Delta> {
            PREPARED.set(PREPARED.get() + 1);
            // A pure row-local constraint exercises expected deletion refusal.
            if new.is_none() && old.is_some_and(|row| row.rank == 99) {
                return Err(Error::InvalidKey);
            }
            Ok((old.map(|r| r.rank), new.map(|r| r.rank)))
        }
        fn commit(storage: &mut Self::Storage, id: u64, delta: Self::Delta) {
            if delta.0 == delta.1 {
                return;
            }
            if let Some(old) = delta.0 {
                assert_eq!(storage.entries.remove(&id), Some(old));
            }
            if let Some(new) = delta.1 {
                assert!(storage.entries.insert(id, new).is_none());
            }
            if delta.0.is_some() && delta.1.is_none() {
                storage.deleted += 1;
            }
            if delta == (Some(77), None) {
                panic!("intentional custom deletion commit failure");
            }
        }
        fn clear(storage: &mut Self::Storage) {
            CLEARED.set(CLEARED.get() + 1);
            storage.entries.clear();
            storage.deleted = 0;
            if TRAP_ON_CLEAR.replace(false) {
                panic!("intentional custom index reset failure");
            }
        }
        fn query(storage: &Self::Storage) -> (usize, usize) {
            (storage.entries.len(), storage.deleted)
        }
    }
    owner!(crate::native::root);

    #[test]
    fn bulk_clear_uses_custom_clear_and_retires_native_rows_without_projecting_them() {
        RETIRED.set(0);
        PREPARED.set(0);
        CLEARED.set(0);
        let (actor, db) = root::install(Store::default(), Resources::default());
        actor
            .with(|scope, _| {
                for id in 1..=3 {
                    db.insert::<Rows>(
                        scope,
                        id,
                        Row {
                            rank: id,
                            text: String::from("owned native"),
                        },
                    )
                    .unwrap();
                }
                let charge = 2 * core::mem::size_of::<cdk_rsx_ashroot::RowId<u64>>() * 3;
                for limits in [
                    Limits {
                        rows: 2,
                        ..Limits::default()
                    },
                    Limits {
                        bytes: charge - 1,
                        ..Limits::default()
                    },
                ] {
                    assert_eq!(db.clear_all(scope, limits), Err(Error::Limit));
                    assert_eq!(RETIRED.get(), 0);
                    assert_eq!(
                        db.read::<Rows, _>(scope, |table| Ok(table.query::<Custom>()))
                            .unwrap(),
                        (3, 0)
                    );
                }
                assert_eq!(
                    db.with_row::<Rows, _>(scope, 1, |row| row.map(|r| r.text.len()))
                        .unwrap(),
                    Some(12)
                );
                PREPARED.set(0);
                assert_eq!(
                    db.clear_all(
                        scope,
                        Limits {
                            rows: 3,
                            bytes: charge,
                            edges: 0
                        }
                    )
                    .unwrap(),
                    3
                );
                assert_eq!(PREPARED.get(), 0, "bulk reset must not prepare row deltas");
                assert_eq!(CLEARED.get(), 1);
                assert_eq!(RETIRED.get(), 3, "each actual native row retires once");
                db.read::<Rows, _>(scope, |table| {
                    assert_eq!(table.query::<Custom>(), (0, 0));
                    assert_eq!(table.index::<Rank>().first(1), None);
                    Ok(())
                })
                .unwrap();
                db.insert::<Rows>(
                    scope,
                    1,
                    Row {
                        rank: 1,
                        text: String::from("replacement"),
                    },
                )
                .unwrap();
                assert!(db.contains_key::<Rows>(scope, 1).unwrap());
                assert_eq!(db.clear_all(scope, Limits::default()).unwrap(), 1);
                assert_eq!(db.clear_all(scope, Limits::default()).unwrap(), 0);
                Ok(())
            })
            .unwrap();
        drop(db);
        drop(actor);
        assert_eq!(RETIRED.get(), 4);
    }

    #[test]
    fn leaf_custom_refusal_preserves_rows_indexes_and_owners() {
        RETIRED.set(0);
        let (actor, db) = root::install(Store::default(), Resources::default());
        actor
            .with(|scope, _| {
                db.insert::<Rows>(
                    scope,
                    1,
                    Row {
                        rank: 99,
                        text: String::from("retained"),
                    },
                )
                .unwrap();
                PREPARED.set(0);
                assert_eq!(
                    db.remove::<Rows>(scope, 1, Limits::default()),
                    Err(Error::InvalidKey)
                );
                assert_eq!(
                    db.remove_with_effects::<Rows>(scope, 1, Limits::default()),
                    Err(Error::InvalidKey)
                );
                assert_eq!(PREPARED.get(), 2);
                assert_eq!(RETIRED.get(), 0);
                // Ordinary preparation refusal must not quarantine the database.
                db.read::<Rows, _>(scope, |table| {
                    assert_eq!(table.query::<Custom>(), (1, 0));
                    assert_eq!(table.index::<Rank>().first(99), Some(1));
                    assert_eq!(
                        table.with_row(1, |row| row.map(|row| row.text.len()))?,
                        Some(8)
                    );
                    Ok(())
                })
                .unwrap();
                db.replace::<Rows>(
                    scope,
                    1,
                    Row {
                        rank: 100,
                        text: String::from("replacement"),
                    },
                )
                .unwrap();
                assert_eq!(RETIRED.get(), 1);
                assert_eq!(
                    db.remove_with_effects::<Rows>(scope, 1, Limits::default())
                        .unwrap(),
                    cdk_rsx_ashroot::RemoveOutcome {
                        deleted: 1,
                        nullified: 0
                    }
                );
                assert_eq!(RETIRED.get(), 2);
                db.read::<Rows, _>(scope, |table| {
                    assert_eq!(table.query::<Custom>(), (0, 1));
                    assert_eq!(table.index::<Rank>().first(100), None);
                    Ok(())
                })
                .unwrap();
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn leaf_custom_commit_failure_quarantines_before_primary_retirement() {
        RETIRED.set(0);
        let (actor, db) = root::install(Store::default(), Resources::default());
        actor
            .with(|scope, _| {
                db.insert::<Rows>(
                    scope,
                    1,
                    Row {
                        rank: 77,
                        text: String::from("owned"),
                    },
                )
                .unwrap();
                Ok(())
            })
            .unwrap();
        let trapped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            actor
                .with(|scope, _| Ok(db.remove_with_effects::<Rows>(scope, 1, Limits::default())))
                .unwrap()
        }));
        assert!(trapped.is_err());
        assert_eq!(
            RETIRED.get(),
            0,
            "the custom commit panicked before primary removal"
        );
        assert_eq!(
            actor
                .read(|scope, _| Ok(db.contains_key::<Rows>(scope, 1)))
                .unwrap(),
            Err(Error::Corrupt)
        );
        drop(db);
        drop(actor);
        assert_eq!(
            RETIRED.get(),
            1,
            "discard retires the actual remaining owner once"
        );
    }

    #[test]
    fn table_clear_retires_nonclone_owners_and_keeps_other_tables() {
        RETIRED.set(0);
        let (actor, db) = root::install(Store::default(), Resources::default());
        actor
            .with(|scope, _| {
                db.insert::<Rows>(
                    scope,
                    9,
                    Row {
                        rank: 9,
                        text: String::from("keep"),
                    },
                )
                .unwrap();
                for id in 1..=3 {
                    db.insert::<BulkRows>(
                        scope,
                        id,
                        Row {
                            rank: id,
                            text: String::from("owned"),
                        },
                    )
                    .unwrap();
                }
                let charge = 2 * core::mem::size_of::<cdk_rsx_ashroot::RowId<u64>>();
                for limits in [
                    Limits {
                        rows: 2,
                        ..Limits::default()
                    },
                    Limits {
                        bytes: 3 * charge - 1,
                        ..Limits::default()
                    },
                    Limits {
                        edges: 0,
                        ..Limits::default()
                    },
                ] {
                    assert_eq!(db.clear_table::<BulkRows>(scope, limits), Err(Error::Limit));
                    assert_eq!(RETIRED.get(), 0);
                }
                assert_eq!(
                    db.clear_table::<BulkRows>(
                        scope,
                        Limits {
                            rows: 3,
                            edges: 1,
                            bytes: 3 * charge
                        }
                    )
                    .unwrap(),
                    cdk_rsx_ashroot::RemoveOutcome {
                        deleted: 3,
                        nullified: 0
                    }
                );
                assert_eq!(RETIRED.get(), 3);
                db.read::<BulkRows, _>(scope, |table| {
                    assert!(table.is_empty());
                    assert_eq!(table.index::<BulkRank>().len(), 0);
                    Ok(())
                })
                .unwrap();
                assert!(db.contains_key::<Rows>(scope, 9).unwrap());
                assert_eq!(
                    db.clear_table::<BulkRows>(
                        scope,
                        Limits {
                            rows: 1,
                            edges: 1,
                            bytes: 1
                        }
                    )
                    .unwrap(),
                    cdk_rsx_ashroot::RemoveOutcome::default()
                );
                for limits in [
                    Limits {
                        rows: 0,
                        ..Limits::default()
                    },
                    Limits {
                        edges: 0,
                        ..Limits::default()
                    },
                    Limits {
                        bytes: 0,
                        ..Limits::default()
                    },
                ] {
                    assert_eq!(db.clear_table::<BulkRows>(scope, limits), Err(Error::Limit));
                }
                db.insert::<BulkRows>(
                    scope,
                    1,
                    Row {
                        rank: 1,
                        text: String::from("reuse"),
                    },
                )
                .unwrap();
                assert_eq!(
                    db.remove::<BulkRows>(scope, 1, Limits::default()).unwrap(),
                    1
                );
                assert_eq!(RETIRED.get(), 4);
                Ok(())
            })
            .unwrap();
        drop(db);
        drop(actor);
        assert_eq!(RETIRED.get(), 5);
    }

    #[test]
    fn custom_default_clear_follows_deletions_and_preserves_query_history() {
        RETIRED.set(0);
        CLEARED.set(0);
        let (actor, db) = root::install(Store::default(), Resources::default());
        actor
            .with(|scope, _| {
                for id in 1..=3 {
                    db.insert::<Rows>(
                        scope,
                        id,
                        Row {
                            rank: id,
                            text: String::from("owned"),
                        },
                    )
                    .unwrap();
                }
                PREPARED.set(0);
                assert_eq!(
                    db.clear_table::<Rows>(scope, Limits::default())
                        .unwrap()
                        .deleted,
                    3
                );
                assert_eq!(PREPARED.get(), 3);
                assert_eq!(CLEARED.get(), 0);
                assert_eq!(RETIRED.get(), 3);
                db.read::<Rows, _>(scope, |table| {
                    assert_eq!(table.query::<Custom>(), (0, 3));
                    assert_eq!(table.index::<Rank>().len(), 0);
                    Ok(())
                })
                .unwrap();
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn custom_default_clear_cannot_bypass_deletion_refusal() {
        RETIRED.set(0);
        CLEARED.set(0);
        let (actor, db) = root::install(Store::default(), Resources::default());
        actor
            .with(|scope, _| {
                db.insert::<Rows>(
                    scope,
                    1,
                    Row {
                        rank: 99,
                        text: String::from("keep"),
                    },
                )
                .unwrap();
                Ok(())
            })
            .unwrap();
        PREPARED.set(0);
        // The existing graph fallback traps custom maintenance refusal; it must
        // not silently reset an index that has not certified bulk equivalence.
        let trapped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            actor
                .with(|scope, _| Ok(db.clear_table::<Rows>(scope, Limits::default())))
                .unwrap()
        }));
        assert!(trapped.is_err());
        assert_eq!(PREPARED.get(), 1);
        assert_eq!(CLEARED.get(), 0);
        assert_eq!(RETIRED.get(), 0);
        assert_eq!(
            actor
                .read(|scope, _| Ok(db.contains_key::<Rows>(scope, 1)))
                .unwrap(),
            Err(Error::Corrupt)
        );
        drop(db);
        drop(actor);
        assert_eq!(RETIRED.get(), 1);
    }

    #[test]
    fn unexpected_bulk_reset_failure_quarantines_the_native_database() {
        let (actor, db) = root::install(Store::default(), Resources::default());
        actor
            .with(|scope, _| {
                db.insert::<Rows>(
                    scope,
                    1,
                    Row {
                        rank: 1,
                        text: String::from("owned"),
                    },
                )
                .unwrap();
                Ok(())
            })
            .unwrap();
        TRAP_ON_CLEAR.set(true);
        let trapped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            actor
                .with(|scope, _| Ok(db.clear_all(scope, Limits::default())))
                .unwrap()
        }));
        assert!(trapped.is_err());
        assert_eq!(
            actor
                .read(|scope, _| Ok(db.contains_key::<Rows>(scope, 1)))
                .unwrap(),
            Err(Error::Corrupt)
        );
        // This is rejection of reuse, not native rollback. Discard the whole owner.
        drop(db);
        drop(actor);
    }
}

#[cfg(feature = "hylix")]
mod stable {
    use super::*;
    use cdk_rsx_ashroot::{
        Foreign, I0, I1, Restrict,
        backend::{Hylix, Resources},
    };
    use cdk_rsx_collections::hylix::{Blob, OwnedRecord, ownership};
    use cdk_rsx_engine_hylix::{Arena, Block, Codec, HylixValue, Storage};
    use cdk_rsx_platform::memory::VecMemory;
    use std::{cell::RefCell, collections::HashMap, rc::Rc};
    thread_local! { static DECODED: Cell<usize> = const { Cell::new(0) }; }
    #[derive(HylixValue, OwnedRecord)]
    struct Row {
        rank: u64,
        payload: Blob,
    }
    impl Codec for Row {
        const __CODEC_POLICY: [u8; 32] = POLICY;
        const SIZE: usize = u64::SIZE + Blob::SIZE;
        fn encode(&self, bytes: &mut [u8]) {
            self.rank.encode(&mut bytes[..u64::SIZE]);
            self.payload.encode(&mut bytes[u64::SIZE..]);
        }
        fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
            if bytes.len() != Self::SIZE {
                return Err(cdk_rsx_engine_hylix::Error::Bounds);
            }
            DECODED.set(DECODED.get() + 1);
            Ok(Self {
                rank: u64::decode(&bytes[..u64::SIZE])?,
                payload: Blob::decode(&bytes[u64::SIZE..])?,
            })
        }
    }
    cdk_rsx_ashroot::record! { struct Child { parent: u64 } }
    cdk_rsx_ashroot::projection! { Parent for Children[I0] -> u64 {
        dependencies: [POLICY], project: |row| Ok(Some(row.parent)),
    } }
    cdk_rsx_ashroot::table! { unsafe Rows {
        key: u64, row: Row, backend: Hylix, position: I0, indexes: cdk_rsx_ashroot::list![], policy: POLICY,
    } }
    cdk_rsx_ashroot::table! { unsafe Children {
        key: u64, row: Child, backend: Hylix, position: I1,
        indexes: cdk_rsx_ashroot::list![Foreign<Parent, Rows, Restrict>], policy: POLICY,
    } }
    cdk_rsx_ashroot::table! { unsafe OwnedLeaf {
        key:u64,row:Row,backend:Hylix,position:cdk_rsx_ashroot::I2,
        indexes:cdk_rsx_ashroot::list![],policy:POLICY,
    } }
    cdk_rsx_ashroot::database! { App { key: u64, tables: [Rows, Children, OwnedLeaf], policy: POLICY } }
    #[derive(Default)]
    struct Ledger {
        live: HashMap<Block, u64>,
        allocated: usize,
        retired: usize,
    }
    struct Counted {
        arena: Arena<VecMemory>,
        ledger: Rc<RefCell<Ledger>>,
    }
    impl Storage for Counted {
        fn frame_begin(&self, write: bool) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_begin(write)
        }
        fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_finish()
        }
        fn frame_discard(&self) {
            self.arena.frame_discard();
        }
        fn allocate(&mut self, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
            let block = self.arena.allocate(len)?;
            let mut ledger = self.ledger.borrow_mut();
            assert!(ledger.live.insert(block, len).is_none());
            ledger.allocated += 1;
            Ok(block)
        }
        fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.deallocate(block)?;
            let mut ledger = self.ledger.borrow_mut();
            assert!(ledger.live.remove(&block).is_some(), "double retirement");
            ledger.retired += 1;
            Ok(())
        }
        fn resize(&mut self, block: Block, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
            let next = self.arena.resize(block, len)?;
            let mut ledger = self.ledger.borrow_mut();
            assert!(ledger.live.remove(&block).is_some());
            assert!(ledger.live.insert(next, len).is_none());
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
    owner!(crate::stable::root);

    #[test]
    fn stable_table_clear_retires_each_owned_payload_and_accepts_reuse() {
        let ledger = Rc::new(RefCell::new(Ledger::default()));
        let provider = Counted {
            arena: Arena::format(VecMemory::new(), [93; 32]).unwrap(),
            ledger: ledger.clone(),
        };
        let (actor, db) = root::install(
            Store::default().with_hylix(provider).unwrap(),
            Resources::default(),
        );
        actor
            .with(|scope, _| {
                ownership::scope(|owners| {
                    for id in 1..=2 {
                        db.insert::<OwnedLeaf>(
                            scope,
                            id,
                            Row::from_owned_fields(
                                owners,
                                RowFields {
                                    rank: owners.plain(id),
                                    payload: owners.blob(&vec![id as u8; 2053]),
                                },
                            ),
                        )
                        .unwrap();
                    }
                });
                DECODED.set(0);
                let charge = 2 * core::mem::size_of::<cdk_rsx_ashroot::RowId<u64>>();
                assert_eq!(
                    db.clear_table::<OwnedLeaf>(
                        scope,
                        Limits {
                            rows: 2,
                            edges: 1,
                            bytes: 2 * charge - 1
                        }
                    ),
                    Err(Error::Limit)
                );
                assert_eq!(DECODED.get(), 0, "budget refusal does not decode payloads");
                assert_eq!(
                    ledger
                        .borrow()
                        .live
                        .values()
                        .filter(|&&n| n == 2053)
                        .count(),
                    2
                );
                assert_eq!(
                    db.clear_table::<OwnedLeaf>(
                        scope,
                        Limits {
                            rows: 2,
                            edges: 1,
                            bytes: 2 * charge
                        }
                    )
                    .unwrap(),
                    cdk_rsx_ashroot::RemoveOutcome {
                        deleted: 2,
                        nullified: 0
                    }
                );
                assert_eq!(
                    ledger
                        .borrow()
                        .live
                        .values()
                        .filter(|&&n| n == 2053)
                        .count(),
                    0
                );
                ownership::scope(|owners| {
                    db.insert::<OwnedLeaf>(
                        scope,
                        1,
                        Row::from_owned_fields(
                            owners,
                            RowFields {
                                rank: owners.plain(3),
                                payload: owners.blob(&vec![3; 2053]),
                            },
                        ),
                    )
                    .unwrap();
                });
                assert_eq!(
                    db.with_row::<OwnedLeaf, _>(scope, 1, |row| row
                        .map(|r| r.payload.to_transient()))
                        .unwrap(),
                    Some(vec![3; 2053])
                );
                assert_eq!(
                    db.clear_table::<OwnedLeaf>(scope, Limits::default())
                        .unwrap()
                        .deleted,
                    1
                );
                assert_eq!(
                    ledger
                        .borrow()
                        .live
                        .values()
                        .filter(|&&n| n == 2053)
                        .count(),
                    0
                );
                Ok(())
            })
            .unwrap();
        drop(db);
        drop(actor);
        let ledger = ledger.borrow();
        assert!(ledger.live.is_empty());
        assert_eq!(ledger.allocated, ledger.retired);
    }

    #[test]
    fn stable_presence_and_fk_checks_do_not_decode_payloads_and_clear_retires_them_once() {
        let ledger = Rc::new(RefCell::new(Ledger::default()));
        let provider = Counted {
            arena: Arena::format(VecMemory::new(), [91; 32]).unwrap(),
            ledger: ledger.clone(),
        };
        let (actor, db) = root::install(
            Store::default().with_hylix(provider).unwrap(),
            Resources::default(),
        );
        actor
            .with(|scope, _| {
                ownership::scope(|owners| {
                    db.insert::<Rows>(
                        scope,
                        1,
                        Row::from_owned_fields(
                            owners,
                            RowFields {
                                rank: owners.plain(3),
                                payload: owners.blob(&vec![7; 2053]),
                            },
                        ),
                    )
                    .unwrap();
                });
                DECODED.set(0);
                assert!(db.contains_key::<Rows>(scope, 1).unwrap());
                assert!(!db.contains_key::<Rows>(scope, 2).unwrap());
                db.read::<Rows, _>(scope, |table| {
                    assert!(table.contains_key(1)?);
                    Ok(())
                })
                .unwrap();
                ownership::scope(|owners| {
                    db.insert::<Children>(scope, 4, Child { parent: 1 }.into_stable(owners))
                        .unwrap();
                });
                assert_eq!(
                    DECODED.get(),
                    0,
                    "presence/FK checks must not decode parent values"
                );
                assert_eq!(
                    ledger
                        .borrow()
                        .live
                        .values()
                        .filter(|&&n| n == 2053)
                        .count(),
                    1
                );
                assert_eq!(db.clear_all(scope, Limits::default()).unwrap(), 2);
                assert_eq!(
                    ledger
                        .borrow()
                        .live
                        .values()
                        .filter(|&&n| n == 2053)
                        .count(),
                    0
                );
                assert!(!db.contains_key::<Rows>(scope, 1).unwrap());
                ownership::scope(|owners| {
                    db.insert::<Rows>(
                        scope,
                        1,
                        Row::from_owned_fields(
                            owners,
                            RowFields {
                                rank: owners.plain(4),
                                payload: owners.blob(&vec![8; 2053]),
                            },
                        ),
                    )
                    .unwrap();
                    db.insert::<Children>(scope, 4, Child { parent: 1 }.into_stable(owners))
                        .unwrap();
                });
                assert_eq!(db.clear_all(scope, Limits::default()).unwrap(), 2);
                assert_eq!(
                    ledger
                        .borrow()
                        .live
                        .values()
                        .filter(|&&n| n == 2053)
                        .count(),
                    0
                );
                Ok(())
            })
            .unwrap();
        drop(db);
        drop(actor);
        let ledger = ledger.borrow();
        assert!(ledger.live.is_empty());
        assert_eq!(ledger.allocated, ledger.retired);
    }
}

#[cfg(feature = "minima")]
mod minima {
    use super::*;
    use cdk_rsx_ashroot::backend::{Minima, Resources};
    use cdk_rsx_engine_minima::{Arena, Fixed};
    use cdk_rsx_platform::memory::VecMemory;
    use std::{cell::RefCell, rc::Rc};
    thread_local! { static DECODED: Cell<usize> = const { Cell::new(0) }; }
    #[derive(Clone)]
    struct Row(u64);
    impl Fixed for Row {
        const WIDTH: usize = 8;
        const CONTRACT: [u8; 32] = POLICY;
        fn encode(&self, bytes: &mut [u8]) {
            self.0.encode(bytes);
        }
        fn decode(bytes: &[u8]) -> cdk_rsx_engine_minima::Result<Self> {
            DECODED.set(DECODED.get() + 1);
            Ok(Self(u64::decode(bytes)?))
        }
    }
    cdk_rsx_ashroot::table! { unsafe Rows {
        key: u64, row: Row, backend: Minima, position: cdk_rsx_ashroot::I0,
        indexes: cdk_rsx_ashroot::list![], policy: POLICY,
    } }
    cdk_rsx_ashroot::database! { App { key: u64, tables: [Rows], policy: POLICY } }
    owner!(crate::minima::root);

    #[test]
    fn minima_table_clear_uses_counts_without_decoding_and_reuses_live_storage() {
        let arena = Arena::format(VecMemory::new()).unwrap();
        let resources = Resources::minima(arena.root(), Rc::new(RefCell::new(arena))).unwrap();
        let (actor, db) = root::install(Store::default(), resources);
        actor
            .with(|scope, _| {
                for id in 1..=3 {
                    db.insert::<Rows>(scope, id, Row(id * 10)).unwrap();
                }
                DECODED.set(0);
                let charge = 2 * core::mem::size_of::<cdk_rsx_ashroot::RowId<u64>>();
                assert_eq!(
                    db.clear_table::<Rows>(
                        scope,
                        Limits {
                            rows: 3,
                            edges: 1,
                            bytes: 3 * charge - 1
                        }
                    ),
                    Err(Error::Limit)
                );
                assert_eq!(DECODED.get(), 0);
                assert_eq!(
                    db.clear_table::<Rows>(
                        scope,
                        Limits {
                            rows: 3,
                            edges: 1,
                            bytes: 3 * charge
                        }
                    )
                    .unwrap(),
                    cdk_rsx_ashroot::RemoveOutcome {
                        deleted: 3,
                        nullified: 0
                    }
                );
                assert_eq!(
                    DECODED.get(),
                    0,
                    "Fixed payloads need no per-row retirement decode"
                );
                assert!(!db.contains_key::<Rows>(scope, 1).unwrap());
                db.insert::<Rows>(scope, 1, Row(99)).unwrap();
                assert_eq!(
                    db.with_row::<Rows, _>(scope, 1, |row| row.map(|row| row.0))
                        .unwrap(),
                    Some(99)
                );
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn minima_presence_does_not_decode_or_pin_a_workspace_and_clear_releases_slots() {
        let arena = Arena::format(VecMemory::new()).unwrap();
        let resources = Resources::minima(arena.root(), Rc::new(RefCell::new(arena))).unwrap();
        let (actor, db) = root::install(Store::default(), resources);
        actor
            .with(|scope, _| {
                db.insert::<Rows>(scope, 7, Row(42)).unwrap();
                DECODED.set(0);
                assert!(db.contains_key::<Rows>(scope, 7).unwrap());
                assert!(!db.contains_key::<Rows>(scope, 8).unwrap());
                assert_eq!(DECODED.get(), 0);
                db.read::<Rows, _>(scope, |table| {
                    assert!(table.contains_key(7)?);
                    assert_eq!(
                        db.with_row::<Rows, _>(scope, 7, |row| row.map(|r| r.0))?,
                        Some(42)
                    );
                    Ok(())
                })
                .unwrap();
                assert_eq!(DECODED.get(), 1);
                assert_eq!(db.clear_all(scope, Limits::default()).unwrap(), 1);
                assert!(!db.contains_key::<Rows>(scope, 7).unwrap());
                db.insert::<Rows>(scope, 7, Row(99)).unwrap();
                assert_eq!(
                    db.with_row::<Rows, _>(scope, 7, |row| row.map(|r| r.0))
                        .unwrap(),
                    Some(99)
                );
                Ok(())
            })
            .unwrap();
    }
}

#[cfg(all(feature = "hylix", feature = "minima"))]
mod mixed {
    use super::*;
    use cdk_rsx_ashroot::{
        Foreign, Restrict,
        backend::{Hylix, Minima, Nyxus, Resources},
    };
    use cdk_rsx_collections::hylix::ownership;
    use cdk_rsx_platform::memory::VecMemory;
    use std::{cell::RefCell, rc::Rc};
    cdk_rsx_ashroot::record! { struct Row { parent: u64 } }
    cdk_rsx_ashroot::projection! { StableParent for Stable[I0] -> u64 {
        dependencies: [POLICY], project: |row| Ok(Some(row.parent)),
    } }
    cdk_rsx_ashroot::projection! { SlotParent for Slots[I0] -> u64 {
        dependencies: [POLICY], project: |row| Ok(Some(row.parent)),
    } }
    use cdk_rsx_ashroot::{I0, I1, I2};
    cdk_rsx_ashroot::table! { unsafe Parents {
        key: u64, row: Row, backend: Nyxus, position: I0,
        indexes: cdk_rsx_ashroot::list![], policy: POLICY,
    } }
    cdk_rsx_ashroot::table! { unsafe Stable {
        key: u64, row: Row, backend: Hylix, position: I1,
        indexes: cdk_rsx_ashroot::list![Foreign<StableParent, Parents, Restrict>], policy: POLICY,
    } }
    cdk_rsx_ashroot::table! { unsafe Slots {
        key: u64, row: Row, backend: Minima, position: I2,
        indexes: cdk_rsx_ashroot::list![Foreign<SlotParent, Parents, Restrict>], policy: POLICY,
    } }
    cdk_rsx_ashroot::database! { App { key: u64, tables: [Parents, Stable, Slots], policy: POLICY } }
    owner!(crate::mixed::root);

    #[test]
    fn complete_mixed_domain_reset_removes_restricting_edges_and_keeps_bound_handles_usable() {
        let arena = cdk_rsx_engine_minima::Arena::format(VecMemory::new()).unwrap();
        let hylix = cdk_rsx_engine_hylix::Arena::format(arena.hylix_memory(), [92; 32]).unwrap();
        let resources = Resources::minima(arena.root(), Rc::new(RefCell::new(arena))).unwrap();
        let (actor, db) = root::install(Store::default().with_hylix(hylix).unwrap(), resources);
        let cloned = db.clone();
        actor
            .with(|scope, _| {
                db.insert::<Parents>(scope, 1, Row { parent: 0 }).unwrap();
                ownership::scope(|owners| {
                    db.insert::<Stable>(scope, 2, Row { parent: 1 }.into_stable(owners))
                })
                .unwrap();
                db.insert::<Slots>(scope, 3, Row { parent: 1 }).unwrap();
                assert!(matches!(
                    db.remove::<Parents>(scope, 1, Limits::default()),
                    Err(Error::Restricted { .. })
                ));
                assert_eq!(
                    db.clear_all(
                        scope,
                        Limits {
                            rows: 2,
                            ..Limits::default()
                        }
                    ),
                    Err(Error::Limit)
                );
                assert!(cloned.contains_key::<Parents>(scope, 1).unwrap());
                assert!(cloned.contains_key::<Stable>(scope, 2).unwrap());
                assert!(cloned.contains_key::<Slots>(scope, 3).unwrap());
                assert_eq!(db.clear_all(scope, Limits::default()).unwrap(), 3);
                assert!(!cloned.contains_key::<Parents>(scope, 1).unwrap());
                assert!(!cloned.contains_key::<Stable>(scope, 2).unwrap());
                assert!(!cloned.contains_key::<Slots>(scope, 3).unwrap());
                cloned
                    .insert::<Parents>(scope, 1, Row { parent: 0 })
                    .unwrap();
                assert_eq!(
                    cloned
                        .remove::<Parents>(scope, 1, Limits::default())
                        .unwrap(),
                    1,
                    "old reverse references must be gone"
                );
                cloned
                    .insert::<Parents>(scope, 1, Row { parent: 0 })
                    .unwrap();
                ownership::scope(|owners| {
                    cloned.insert::<Stable>(scope, 2, Row { parent: 1 }.into_stable(owners))
                })
                .unwrap();
                cloned.insert::<Slots>(scope, 3, Row { parent: 1 }).unwrap();
                assert_eq!(cloned.clear_all(scope, Limits::default()).unwrap(), 3);
                Ok(())
            })
            .unwrap();
    }
}
