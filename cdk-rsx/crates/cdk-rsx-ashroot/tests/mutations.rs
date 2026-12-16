//! Owned mutation inputs, exact successful prefixes and complete graph deletes.
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features, unused_features)]

use cdk_rsx_ashroot::backend::Resources;
use cdk_rsx_ashroot::{
    BatchCounts, Database, DatabaseSpec, Error, I0, I1, Limits, Projection, PutOutcome, Result,
    TableSpec, Unique,
};
use cdk_rsx_store::{Actor, Store};
use core::ops::Bound::Unbounded;
use std::cell::Cell;
const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "ashroot-mutations-test-v1",
    &[include_str!("mutations.rs")],
);

mod native {
    use super::*;
    use cdk_rsx_ashroot::{Foreign, Restrict, backend::Nyxus};
    use cdk_rsx_engine_nyxus::NyxusData;

    // No Clone: updates must construct a new owned input from an immutable read.
    #[derive(NyxusData)]
    struct Row {
        rank: u64,
        parent: u64,
        has_parent: bool,
        note: u64,
    }
    #[derive(NyxusData)]
    struct Parent {
        note: u64,
    }
    struct Rows;
    struct Parents;
    struct App;
    struct Rank;
    struct ParentId;
    unsafe impl TableSpec for Rows {
        type Key = u64;
        type Row = Row;
        type Backend = Nyxus;
        type Indexes = cdk_rsx_ashroot::list![Unique<Rank>,Foreign<ParentId,Parents,Restrict>];
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn validate(row: &Row) -> Result<()> {
            if row.rank > 1000 {
                Err(Error::InvalidKey)
            } else {
                Ok(())
            }
        }
    }
    unsafe impl TableSpec for Parents {
        type Key = u64;
        type Row = Parent;
        type Backend = Nyxus;
        type Indexes = cdk_rsx_ashroot::list![];
        type Position = I1;
        const POLICY: [u8; 32] = POLICY;
    }
    impl Projection<Rows> for Rank {
        type Key = u64;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Row) -> Result<Option<u64>> {
            Ok(Some(row.rank))
        }
    }
    impl Projection<Rows> for ParentId {
        type Key = u64;
        type Position = I1;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Row) -> Result<Option<u64>> {
            Ok(row.has_parent.then_some(row.parent))
        }
    }
    impl DatabaseSpec for App {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![Rows, Parents];
        const POLICY: [u8; 32] = POLICY;
    }
    mod root {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner=crate::native::root,data=(),dependencies=[POLICY];
            pub(crate) struct Memory;
            pub struct Children { db:cdk_rsx_ashroot::Memory<App> }
        }
        pub fn install() -> (Actor<Memory>, Database<App>) {
            let actor = Store::default()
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
            (actor, db)
        }
    }
    fn row(rank: u64, note: u64) -> Row {
        Row {
            rank,
            parent: 0,
            has_parent: false,
            note,
        }
    }
    fn snapshot(
        actor: &Actor<root::Memory>,
        db: &Database<App>,
    ) -> Vec<(u64, u64, u64, bool, u64)> {
        actor
            .read(|scope, _| {
                Ok(db.read::<Rows, _>(scope, |table| {
                    let rows = table
                        .rows((Unbounded, Unbounded), None, 100, |id, row| {
                            Ok((id, row.rank, row.parent, row.has_parent, row.note))
                        })
                        .collect::<Result<Vec<_>>>()?;
                    let mut expected = rows
                        .iter()
                        .map(|(id, rank, _, _, _)| (*rank, *id))
                        .collect::<Vec<_>>();
                    expected.sort();
                    assert_eq!(
                        table
                            .index::<Rank>()
                            .entries((Unbounded, Unbounded), None, 100)?
                            .collect::<Result<Vec<_>>>()?,
                        expected
                    );
                    Ok(rows)
                }))
            })
            .unwrap()
            .unwrap()
    }

    #[test]
    fn check_inserts_coordinates_one_owner_without_publishing_a_prefix() {
        let (actor, db) = root::install();
        actor
            .with(|scope, _| {
                db.insert::<Parents>(scope, 1, Parent { note: 99 }).unwrap();
                db.insert::<Rows>(scope, 7, row(100, 0)).unwrap();
                Ok(())
            })
            .unwrap();
        let before = snapshot(&actor, &db);
        let linked = |rank, parent| Row {
            parent,
            has_parent: true,
            ..row(rank, 9)
        };
        let good = [(2, linked(20, 1)), (3, linked(30, 1))];
        actor
            .read(|scope, _| {
                let check = |rows: &[(u64, Row)]| db.check_inserts::<Rows>(scope, rows, 2);
                assert_eq!(db.check_inserts::<Rows>(scope, &[], 0), Ok(()));
                assert_eq!(db.check_inserts::<Rows>(scope, &good, 1), Err(Error::Limit));
                assert_eq!(check(&good), Ok(()));
                assert_eq!(check(&[(7, row(20, 0))]), Err(Error::DuplicatePrimary));
                assert_eq!(
                    check(&[(2, row(20, 0)), (2, row(30, 0))]),
                    Err(Error::DuplicatePrimary)
                );
                assert_eq!(
                    check(&[(2, row(20, 0)), (3, row(100, 0))]),
                    Err(Error::Unique { index: 0 })
                );
                assert_eq!(
                    check(&[(2, row(20, 0)), (3, row(1001, 0))]),
                    Err(Error::InvalidKey)
                );
                // Same numeric ID in the proposed child table cannot satisfy a foreign parent.
                assert_eq!(
                    check(&[(2, row(20, 0)), (3, linked(30, 2))]),
                    Err(Error::MissingParent { table: 1 })
                );
                let conflict = [(2, row(20, 0)), (3, row(20, 1))];
                assert_eq!(check(&conflict[..1]), Ok(()));
                assert_eq!(check(&conflict[1..]), Ok(()));
                assert_eq!(check(&conflict), Err(Error::Unique { index: 0 }));
                Ok(())
            })
            .unwrap();
        assert_eq!(snapshot(&actor, &db), before);
        actor
            .with(|scope, _| {
                db.check_inserts::<Rows>(scope, &good, 2).unwrap();
                for (id, value) in good {
                    db.insert::<Rows>(scope, id, value).unwrap();
                }
                assert_eq!(
                    db.remove::<Parents>(scope, 1, Limits::default()),
                    Err(Error::Restricted { table: 0 })
                );
                Ok(())
            })
            .unwrap();
        assert_eq!(
            snapshot(&actor, &db),
            [
                (2, 20, 1, true, 9),
                (3, 30, 1, true, 9),
                (7, 100, 0, false, 0)
            ]
        );
    }

    #[test]
    fn check_inserts_does_not_authorize_a_stale_plan() {
        let (actor, db) = root::install();
        actor
            .with(|scope, _| {
                let rows = [(1, row(10, 0))];
                db.check_inserts::<Rows>(scope, &rows, 1).unwrap();
                db.insert::<Rows>(scope, 2, row(10, 1)).unwrap();
                let [(id, input)] = rows;
                assert_eq!(
                    db.insert::<Rows>(scope, id, input),
                    Err(Error::Unique { index: 0 })
                );
                Ok(())
            })
            .unwrap();
        assert_eq!(snapshot(&actor, &db), [(2, 10, 0, false, 1)]);
    }

    #[test]
    fn upsert_and_owned_update_reject_before_changes_and_call_factory_once() {
        let (actor, db) = root::install();
        let calls = Cell::new(0);
        actor
            .with(|scope, _| {
                Ok((|| {
                    assert_eq!(
                        db.upsert::<Rows>(scope, 1, row(10, 1))?,
                        PutOutcome::Inserted
                    );
                    assert_eq!(
                        db.upsert::<Rows>(scope, 1, row(11, 2))?,
                        PutOutcome::Replaced
                    );
                    db.insert::<Rows>(scope, 2, row(20, 3))?;
                    db.update_with::<Rows>(scope, 1, |old| {
                        calls.set(calls.get() + 1);
                        Ok(row(old.rank + 1, old.note + 10))
                    })?;
                    assert_eq!(calls.get(), 1);
                    assert_eq!(
                        db.update_with::<Rows>(scope, 999, |_| {
                            calls.set(calls.get() + 1);
                            Ok(row(9, 9))
                        }),
                        Err(Error::MissingRow)
                    );
                    assert_eq!(calls.get(), 1);
                    assert_eq!(
                        db.update_with::<Rows>(scope, 1, |_| {
                            calls.set(calls.get() + 1);
                            Err(Error::InvalidKey)
                        }),
                        Err(Error::InvalidKey)
                    );
                    assert_eq!(calls.get(), 2);
                    assert_eq!(
                        db.update_with::<Rows>(scope, 1, |old| Ok(row(20, old.note))),
                        Err(Error::Unique { index: 0 })
                    );
                    assert_eq!(
                        db.upsert::<Rows>(
                            scope,
                            1,
                            Row {
                                rank: 30,
                                parent: 900,
                                has_parent: true,
                                note: 99
                            }
                        ),
                        Err(Error::MissingParent { table: 1 })
                    );
                    assert_eq!(
                        db.upsert::<Rows>(scope, 3, row(1001, 0)),
                        Err(Error::InvalidKey)
                    );
                    Ok::<_, Error>(())
                })())
            })
            .unwrap()
            .unwrap();
        assert_eq!(
            snapshot(&actor, &db),
            [(1, 12, 0, false, 12), (2, 20, 0, false, 3)]
        );
    }

    #[test]
    fn every_batch_failure_position_reports_exact_prefix_and_keeps_suffix() {
        for mode in 0..3 {
            for failure in 0..5 {
                let (actor, db) = root::install();
                actor
                    .with(|scope, _| {
                        Ok((|| {
                            db.insert::<Rows>(scope, 999, row(900, 9))?;
                            for id in 0..5 {
                                if mode == 1 || (mode == 2 && id % 2 == 0) {
                                    db.insert::<Rows>(scope, id, row(100 + id, 0))?;
                                }
                            }
                            Ok::<_, Error>(())
                        })())
                    })
                    .unwrap()
                    .unwrap();
                let consumed = Cell::new(0);
                let mut inputs = (0..5)
                    .map(|id| {
                        let key = if id == failure {
                            match mode {
                                0 => 999,
                                1 => 998,
                                _ => id,
                            }
                        } else {
                            id
                        };
                        let rank = if mode == 2 && id == failure {
                            900
                        } else {
                            10 + id
                        };
                        (key, row(rank, 200 + id))
                    })
                    .inspect(|_| consumed.set(consumed.get() + 1));
                let error = actor
                    .with(|scope, _| {
                        Ok(match mode {
                            0 => db.insert_many::<Rows, _>(scope, &mut inputs, 10),
                            1 => db.replace_many::<Rows, _>(scope, &mut inputs, 10),
                            _ => db.upsert_many::<Rows, _>(scope, &mut inputs, 10),
                        })
                    })
                    .unwrap()
                    .unwrap_err();
                let replaced = if mode == 1 {
                    failure as usize
                } else if mode == 2 {
                    (failure as usize + 1) / 2
                } else {
                    0
                };
                assert_eq!(
                    error.completed,
                    BatchCounts {
                        inserted: failure as usize - replaced,
                        replaced
                    }
                );
                assert_eq!(
                    error.key,
                    Some(match mode {
                        0 => 999,
                        1 => 998,
                        _ => failure,
                    })
                );
                assert_eq!(
                    error.error,
                    match mode {
                        0 => Error::DuplicatePrimary,
                        1 => Error::MissingRow,
                        _ => Error::Unique { index: 0 },
                    }
                );
                assert_eq!(consumed.get(), failure as usize + 1);
                assert_eq!(
                    inputs.next().map(|(key, _)| key),
                    (failure < 4).then_some(failure + 1)
                );
                let rows = snapshot(&actor, &db);
                let mut expected = Vec::new();
                for id in 0..5 {
                    if id < failure {
                        expected.push((id, 10 + id, 0, false, 200 + id));
                    } else if mode == 1 || (mode == 2 && id % 2 == 0) {
                        expected.push((id, 100 + id, 0, false, 0));
                    }
                }
                expected.push((999, 900, 0, false, 9));
                assert_eq!(rows, expected, "mode={mode} failure={failure}");
            }
        }
    }

    #[test]
    fn batch_caps_and_gate_refusal_never_consume_an_extra_input() {
        let (actor, db) = root::install();
        let consumed = Cell::new(0);
        let mut inputs = (0..5)
            .map(|id| (id, row(10 + id, id)))
            .inspect(|_| consumed.set(consumed.get() + 1));
        actor
            .with(|scope, _| {
                Ok((|| {
                    assert_eq!(
                        db.insert_many::<Rows, _>(scope, &mut inputs, 0).unwrap(),
                        BatchCounts::default()
                    );
                    assert_eq!(consumed.get(), 0);
                    assert_eq!(
                        db.insert_many::<Rows, _>(scope, &mut inputs, 2).unwrap(),
                        BatchCounts {
                            inserted: 2,
                            replaced: 0
                        }
                    );
                    assert_eq!(consumed.get(), 2);
                    assert_eq!(
                        db.upsert_many::<Rows, _>(scope, &mut inputs, 2).unwrap(),
                        BatchCounts {
                            inserted: 2,
                            replaced: 0
                        }
                    );
                    assert_eq!(consumed.get(), 4);
                    let mut replacements = (0..5).map(|id| (id, row(20 + id, id)));
                    assert_eq!(
                        db.replace_many::<Rows, _>(scope, &mut replacements, 2)
                            .unwrap(),
                        BatchCounts {
                            inserted: 0,
                            replaced: 2
                        }
                    );
                    assert_eq!(replacements.next().map(|(key, _)| key), Some(2));
                    let attempted = Cell::new(0);
                    let mut nested = std::iter::from_fn(|| {
                        attempted.set(attempted.get() + 1);
                        Some((77, row(77, 0)))
                    });
                    db.update_with::<Rows>(scope, 0, |old| {
                        let error = db
                            .insert_many::<Rows, _>(scope, &mut nested, 1)
                            .unwrap_err();
                        assert_eq!(error.completed, BatchCounts::default());
                        assert_eq!(error.key, None);
                        assert!(matches!(error.error, Error::Store(_)));
                        assert_eq!(attempted.get(), 0);
                        Ok(row(old.rank, old.note + 1))
                    })?;
                    Ok::<_, Error>(())
                })())
            })
            .unwrap()
            .unwrap();
        assert_eq!(inputs.next().map(|(key, _)| key), Some(4));
        assert_eq!(
            snapshot(&actor, &db),
            [
                (0, 20, 0, false, 1),
                (1, 21, 0, false, 1),
                (2, 12, 0, false, 2),
                (3, 13, 0, false, 3)
            ]
        );
    }

    #[test]
    fn multi_delete_and_table_clear_validate_the_complete_relationship_plan() {
        let (actor, db) = root::install();
        actor
            .with(|scope, _| {
                Ok((|| {
                    for id in [10, 20, 30] {
                        db.insert::<Parents>(scope, id, Parent { note: id })?;
                    }
                    db.insert::<Rows>(
                        scope,
                        1,
                        Row {
                            rank: 1,
                            parent: 20,
                            has_parent: true,
                            note: 0,
                        },
                    )?;
                    assert_eq!(
                        db.remove_many::<Parents>(
                            scope,
                            [10, 30],
                            Limits {
                                rows: 1,
                                ..Limits::default()
                            }
                        ),
                        Err(Error::Limit)
                    );
                    assert_eq!(
                        db.clear_table::<Parents>(
                            scope,
                            Limits {
                                rows: 1,
                                ..Limits::default()
                            }
                        ),
                        Err(Error::Limit)
                    );
                    assert_eq!(
                        db.remove_many::<Parents>(scope, [10, 20], Limits::default()),
                        Err(Error::Restricted { table: 0 })
                    );
                    assert_eq!(
                        db.clear_table::<Parents>(scope, Limits::default()),
                        Err(Error::Restricted { table: 0 })
                    );
                    assert_eq!(db.read::<Parents, _>(scope, |table| Ok(table.len()))?, 3);
                    assert_eq!(
                        db.read::<Parents, _>(scope, |table| table
                            .rows((Unbounded, Unbounded), None, 3, |_, parent| Ok(parent.note))
                            .try_fold(0, |sum, note| note.map(|note| sum + note)))?,
                        60
                    );
                    assert_eq!(
                        db.remove_many::<Rows>(scope, [1, 999], Limits::default()),
                        Err(Error::MissingRow)
                    );
                    assert_eq!(db.read::<Rows, _>(scope, |table| Ok(table.len()))?, 1);
                    assert_eq!(
                        db.remove_many::<Rows>(scope, [1, 1], Limits::default())?,
                        cdk_rsx_ashroot::RemoveOutcome {
                            deleted: 1,
                            nullified: 0
                        }
                    );
                    assert_eq!(
                        db.clear_table::<Parents>(scope, Limits::default())?,
                        cdk_rsx_ashroot::RemoveOutcome {
                            deleted: 3,
                            nullified: 0
                        }
                    );
                    assert_eq!(db.read::<Parents, _>(scope, |table| Ok(table.len()))?, 0);
                    Ok::<_, Error>(())
                })())
            })
            .unwrap()
            .unwrap();
    }

    #[test]
    fn atomic_success_returns_value_and_native_error_poison_requires_whole_store_recovery() {
        let (actor, db) = root::install();
        actor
            .with(|scope, _| {
                let value = db.atomic(scope, |db, scope| {
                    db.insert::<Rows>(scope, 1, row(10, 1))?;
                    db.update_with::<Rows>(scope, 1, |old| Ok(row(old.rank + 1, old.note)))?;
                    Ok(42)
                });
                assert_eq!(value, 42);
                Ok(())
            })
            .unwrap();
        assert_eq!(snapshot(&actor, &db), [(1, 11, 0, false, 1)]);
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            actor
                .with(|scope, _| {
                    db.atomic(scope, |db, scope| {
                        db.insert::<Rows>(scope, 2, row(20, 2))?;
                        Err::<(), _>(Error::InvalidKey)
                    });
                    Ok(())
                })
                .unwrap();
        }));
        assert!(failed.is_err());
        assert_eq!(
            actor
                .read(|scope, _| Ok(db.read::<Rows, _>(scope, |table| Ok(table.len()))))
                .unwrap(),
            Err(Error::Corrupt)
        );
        // Native execution has no IC rollback. Do not inspect/reuse the private
        // partially written image; discard the complete Store/provider owner.
        drop(db);
        drop(actor);
    }

    #[test]
    fn native_panics_in_atomic_closures_and_batch_iterators_quarantine_database() {
        for iterator_panic in [false, true] {
            let (actor, db) = root::install();
            let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                actor
                    .with(|scope, _| {
                        if iterator_panic {
                            let mut next = 0;
                            let mut inputs = std::iter::from_fn(|| {
                                next += 1;
                                if next == 2 {
                                    panic!("input producer failed after one success");
                                }
                                Some((next, row(next, 0)))
                            });
                            let _ = db.insert_many::<Rows, _>(scope, &mut inputs, 3);
                        } else {
                            db.atomic(scope, |db, scope| -> Result<()> {
                                db.insert::<Rows>(scope, 1, row(1, 0))?;
                                panic!("business closure failed after one success");
                            });
                        }
                        Ok(())
                    })
                    .unwrap();
            }));
            assert!(failed.is_err());
            assert_eq!(
                actor
                    .read(|scope, _| Ok(db.read::<Rows, _>(scope, |table| Ok(table.len()))))
                    .unwrap(),
                Err(Error::Corrupt)
            );
            drop(db);
            drop(actor);
        }
    }
}

#[cfg(feature = "hylix")]
mod stable {
    use super::*;
    use cdk_rsx_ashroot::backend::Hylix;
    use cdk_rsx_collections::hylix::{
        Blob, OwnedRecord,
        ownership::{self, Owned, Owners},
    };
    use cdk_rsx_engine_hylix::{Arena, Block, Codec, HylixValue, Storage};
    use cdk_rsx_platform::memory::VecMemory;
    use std::{cell::RefCell, collections::HashMap, rc::Rc};
    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Row {
        rank: u64,
        payload: Blob,
    }
    struct Rows;
    struct App;
    struct Rank;
    unsafe impl TableSpec for Rows {
        type Key = u64;
        type Row = Row;
        type Backend = Hylix;
        type Indexes = cdk_rsx_ashroot::list![Unique<Rank>];
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
    }
    impl Projection<Rows> for Rank {
        type Key = u64;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Row) -> Result<Option<u64>> {
            Ok(Some(row.rank))
        }
    }
    impl DatabaseSpec for App {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![Rows];
        const POLICY: [u8; 32] = POLICY;
    }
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
            let mut ledger = self.ledger.borrow_mut();
            assert!(ledger.live.insert(block, len).is_none());
            ledger.allocated += 1;
            Ok(block)
        }
        fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.deallocate(block)?;
            let mut ledger = self.ledger.borrow_mut();
            assert!(ledger.live.remove(&block).is_some(), "owner retired twice");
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
    mod root {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner=crate::stable::root,data=(),dependencies=[POLICY];
            pub(crate) struct Memory;
            pub struct Children {db:cdk_rsx_ashroot::Memory<App>}
        }
        pub fn install() -> (Actor<Memory>, Database<App>, Rc<RefCell<Ledger>>) {
            let ledger = Rc::new(RefCell::new(Ledger::default()));
            let store = Store::default()
                .with_hylix(Counted {
                    arena: Arena::format(VecMemory::new(), [39; 32]).unwrap(),
                    ledger: ledger.clone(),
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
            (actor, db, ledger)
        }
    }
    fn row<'s>(owners: &'s Owners, rank: u64, bytes: usize) -> Owned<'s, Row> {
        Row::from_owned_fields(
            owners,
            RowFields {
                rank: owners.plain(rank),
                payload: owners.blob(&vec![rank as u8; bytes]),
            },
        )
    }
    fn payload_count(ledger: &Rc<RefCell<Ledger>>, bytes: u64) -> usize {
        ledger
            .borrow()
            .live
            .values()
            .filter(|len| **len == bytes)
            .count()
    }

    #[test]
    fn check_inserts_borrows_stable_inputs_on_success_and_refusal() {
        let (actor, db, ledger) = root::install();
        actor
            .with(|scope, _| {
                ownership::scope(|owners| {
                    let pair = [(1, row(owners, 10, 1153)), (2, row(owners, 10, 1459))];
                    assert_eq!(
                        db.check_inserts::<Rows>(scope, &pair, 2),
                        Err(Error::Unique { index: 0 })
                    );
                    assert_eq!(payload_count(&ledger, 1153), 1);
                    assert_eq!(payload_count(&ledger, 1459), 1);
                    assert!(!db.contains_key::<Rows>(scope, 1).unwrap());
                    db.check_inserts::<Rows>(scope, &pair[..1], 1).unwrap();
                    let [(id, first), second] = pair;
                    db.insert::<Rows>(scope, id, first).unwrap();
                    drop(second);
                });
                Ok(())
            })
            .unwrap();
        assert_eq!(payload_count(&ledger, 1153), 1);
        assert_eq!(payload_count(&ledger, 1459), 0);
    }

    #[test]
    fn owned_update_and_batch_failure_retire_each_actual_owner_once() {
        let (actor, db, ledger) = root::install();
        let calls = Cell::new(0);
        actor
            .with(|scope, _| {
                Ok(ownership::scope(|owners| {
                    assert_eq!(
                        db.upsert::<Rows>(scope, 1, row(owners, 10, 1153))?,
                        PutOutcome::Inserted
                    );
                    assert_eq!(payload_count(&ledger, 1153), 1);
                    assert_eq!(
                        db.upsert::<Rows>(scope, 1, row(owners, 20, 1459))?,
                        PutOutcome::Replaced
                    );
                    assert_eq!(payload_count(&ledger, 1153), 0);
                    assert_eq!(payload_count(&ledger, 1459), 1);
                    db.update_with::<Rows>(scope, 1, |old| {
                        calls.set(calls.get() + 1);
                        assert_eq!(old.payload.to_transient(), vec![20; 1459]);
                        Ok(row(owners, old.rank + 10, 1601))
                    })?;
                    assert_eq!(calls.get(), 1);
                    assert_eq!(payload_count(&ledger, 1459), 0);
                    assert_eq!(payload_count(&ledger, 1601), 1);
                    db.insert::<Rows>(scope, 2, row(owners, 40, 1801))?;
                    let consumed = Cell::new(0);
                    let mut inputs = vec![
                        (3, row(owners, 50, 2003)),
                        (4, row(owners, 40, 2203)),
                        (5, row(owners, 60, 2401)),
                    ]
                    .into_iter()
                    .inspect(|_| consumed.set(consumed.get() + 1));
                    let error = db
                        .insert_many::<Rows, _>(scope, &mut inputs, 10)
                        .unwrap_err();
                    assert_eq!(
                        error.completed,
                        BatchCounts {
                            inserted: 1,
                            replaced: 0
                        }
                    );
                    assert_eq!(error.key, Some(4));
                    assert_eq!(error.error, Error::Unique { index: 0 });
                    assert_eq!(consumed.get(), 2);
                    assert_eq!(payload_count(&ledger, 2003), 1);
                    assert_eq!(payload_count(&ledger, 2203), 0);
                    assert_eq!(payload_count(&ledger, 2401), 1);
                    let suffix = inputs.next().unwrap();
                    assert_eq!(suffix.0, 5);
                    drop(suffix);
                    assert_eq!(payload_count(&ledger, 2401), 0);
                    assert_eq!(
                        db.upsert::<Rows>(scope, 1, row(owners, 40, 2609)),
                        Err(Error::Unique { index: 0 })
                    );
                    assert_eq!(payload_count(&ledger, 2609), 0);
                    assert_eq!(payload_count(&ledger, 1601), 1);
                    Ok::<_, Error>(())
                }))
            })
            .unwrap()
            .unwrap();
        actor
            .read(|scope, _| {
                Ok(db.read::<Rows, _>(scope, |table| {
                    assert_eq!(
                        table
                            .rows((Unbounded, Unbounded), None, 10, |id, row| Ok((
                                id,
                                row.rank,
                                row.payload.len()
                            )))
                            .collect::<Result<Vec<_>>>()?,
                        [(1, 30, 1601), (2, 40, 1801), (3, 50, 2003)]
                    );
                    assert_eq!(
                        table
                            .index::<Rank>()
                            .entries((Unbounded, Unbounded), None, 10)?
                            .collect::<Result<Vec<_>>>()?,
                        [(30, 1), (40, 2), (50, 3)]
                    );
                    Ok(())
                }))
            })
            .unwrap()
            .unwrap();
        actor
            .with(|scope, _| Ok(db.clear_all(scope, Limits::default())))
            .unwrap()
            .unwrap();
        for bytes in [1601, 1801, 2003] {
            assert_eq!(payload_count(&ledger, bytes), 0);
        }
        drop(db);
        drop(actor);
        let ledger = ledger.borrow();
        assert!(ledger.live.is_empty());
        assert_eq!(ledger.allocated, ledger.retired);
    }
}
