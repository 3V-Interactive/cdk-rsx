//! Real read-frame cursors: bounded work, ordinary iterator composition and DTOs.
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features)]

use cdk_rsx_ashroot::{
    Database, DatabaseSpec, Desc, Descending, Error, I0, I1, Ordered, Projection, Result, TableSpec,
};
use core::ops::Bound::{Excluded, Included, Unbounded};
use std::cell::Cell;

const POLICY: [u8; 32] =
    cdk_rsx_memory_abi::semantic_source("ashroot-query-test-v1", &[include_str!("query.rs")]);
cdk_rsx_ashroot::record! { struct Row { score:u64, payload:u64 } }
struct Score;
struct HighScore;
impl<S: TableSpec<Row = Row>> Projection<S> for Score {
    type Key = u64;
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Row) -> Result<Option<u64>> {
        Ok(Some(row.score))
    }
}
impl<S: TableSpec<Row = Row>> Projection<S> for HighScore {
    type Key = u64;
    type Position = I1;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Row) -> Result<Option<u64>> {
        Ok(Some(row.score))
    }
}
fn row(id: u64) -> Row {
    Row {
        score: (id * 7) % 13,
        payload: id * 100,
    }
}

macro_rules! check_reads {
    ($table:expr) => {{
        let table = $table;
        assert!(table.contains_key(0)?);
        assert!(!table.contains_key(999)?);
        let calls = Cell::new(0);
        {
            let mut rows = table.rows((Unbounded, Unbounded), None, 20, |id, value| {
                calls.set(calls.get() + 1);
                Ok((id, value.payload))
            });
            assert_eq!(calls.get(), 0);
            assert_eq!(rows.next(), Some(Ok((0, 0))));
            assert_eq!(calls.get(), 1);
            assert_eq!(rows.take(1).collect::<Result<Vec<_>>>()?, [(1, 100)]);
            assert_eq!(calls.get(), 2);
        }
        let capped = table
            .rows((Unbounded, Unbounded), None, 5, |id, _| {
                calls.set(calls.get() + 1);
                Ok(id)
            })
            .filter(|item| item.as_ref().is_ok_and(|id| *id > 100))
            .collect::<Result<Vec<_>>>()?;
        assert!(capped.is_empty());
        assert_eq!(calls.get(), 7, "the visit bound applies before filter");
        let mut empty = table.rows((Unbounded, Unbounded), None, 0, |_, _| -> Result<()> {
            panic!("zero cap called mapper")
        });
        assert_eq!(empty.next(), None);
        assert_eq!(empty.next(), None);
        drop(empty);
        assert_eq!(
            table
                .rows((Included(8), Included(3)), None, 10, |id, _| Ok(id))
                .count(),
            0
        );
        assert_eq!(
            table
                .rows((Excluded(u64::MAX), Unbounded), None, 10, |id, _| Ok(id))
                .count(),
            0
        );
        assert_eq!(
            table
                .rows((Unbounded, Unbounded), Some(u64::MAX), 10, |id, _| Ok(id))
                .count(),
            0
        );

        let sum = table
            .rows((Included(3), Excluded(9)), Some(4), 100, |id, _| Ok(id))
            .try_fold(0, |sum, id| id.map(|id| sum + id))?;
        assert_eq!(sum, 5 + 6 + 7 + 8);
        let mut failed = table.rows((Unbounded, Unbounded), None, 100, |id, _| {
            if id == 2 {
                Err(Error::InvalidKey)
            } else {
                Ok(id)
            }
        });
        assert_eq!(failed.next(), Some(Ok(0)));
        assert_eq!(failed.next(), Some(Ok(1)));
        assert_eq!(failed.next(), Some(Err(Error::InvalidKey)));
        assert_eq!(failed.next(), None);
        assert_eq!(failed.next(), None);
        drop(failed);

        let consumed = Cell::new(0);
        let mut ids = [5, 999, 1, 6]
            .into_iter()
            .inspect(|_| consumed.set(consumed.get() + 1));
        let found = table
            .lookup(&mut ids, 3, |id, row| Ok((id, row.map(|row| row.payload))))
            .collect::<Result<Vec<_>>>()?;
        assert_eq!(found, [(5, Some(500)), (999, None), (1, Some(100))]);
        assert_eq!(consumed.get(), 3);
        assert_eq!(ids.next(), Some(6));
        let mut zero_ids =
            std::iter::from_fn(|| -> Option<u64> { panic!("zero cap consumed an ID") });
        assert_eq!(table.lookup(&mut zero_ids, 0, |_, _| Ok(())).next(), None);
        let mut error_ids = [1, 2, 3].into_iter();
        let mut failed = table.lookup(&mut error_ids, 3, |_, _| -> Result<()> {
            Err(Error::InvalidKey)
        });
        assert_eq!(failed.next(), Some(Err(Error::InvalidKey)));
        assert_eq!(failed.next(), None);
        drop(failed);
        assert_eq!(error_ids.next(), Some(2));

        let mut expected = (0..130).map(|id| (row(id).score, id)).collect::<Vec<_>>();
        expected.sort();
        let entries = table
            .index::<Score>()
            .entries((Unbounded, Unbounded), None, 130)?
            .collect::<Result<Vec<_>>>()?;
        assert_eq!(entries, expected);
        let first = entries[0];
        assert_eq!(
            table
                .index::<Score>()
                .entries((Unbounded, Unbounded), Some(first), 1)?
                .collect::<Result<Vec<_>>>()?,
            entries[1..2]
        );
        assert_eq!(
            table
                .index::<Score>()
                .entries((Included(4), Included(4)), None, 130)?
                .collect::<Result<Vec<_>>>()?,
            expected
                .iter()
                .copied()
                .filter(|(score, _)| *score == 4)
                .collect::<Vec<_>>()
        );

        let mut high = (0..130)
            .map(|id| (Desc(row(id).score), id))
            .collect::<Vec<_>>();
        high.sort();
        let top = table
            .index_rows::<HighScore, _>((Unbounded, Unbounded), None, 130, |id, row| {
                Ok((id, row.score, row.payload))
            })?
            .take(100)
            .collect::<Result<Vec<_>>>()?;
        assert_eq!(top.len(), 100);
        assert_eq!(
            top,
            high[..100]
                .iter()
                .map(|(score, id)| (*id, score.0, id * 100))
                .collect::<Vec<_>>()
        );
        let mut joined = table.index_rows::<Score, _>(
            (Unbounded, Unbounded),
            None,
            5,
            |_, _| -> Result<()> { Err(Error::InvalidKey) },
        )?;
        assert_eq!(joined.next(), Some(Err(Error::InvalidKey)));
        assert_eq!(joined.next(), None);
        drop(joined);
        Ok::<_, Error>(())
    }};
}

macro_rules! fixture {
    ($module:ident,$backend:ty) => {
        struct Rows;
        struct App;
        unsafe impl TableSpec for Rows {
            type Key = u64;
            type Row = Row;
            type Backend = $backend;
            type Indexes = cdk_rsx_ashroot::list![Ordered<Score>, Descending<HighScore>];
            type Position = I0;
            const POLICY: [u8; 32] = POLICY;
        }
        impl DatabaseSpec for App {
            type Key = u64;
            type Tables = cdk_rsx_ashroot::list![Rows];
            const POLICY: [u8; 32] = POLICY;
        }
        mod root {
            use super::*;
            cdk_rsx_store::module_memory! {
                owner=crate::$module::root,data=(),dependencies=[POLICY];
                pub(crate) struct Memory;
                pub struct Children { db:cdk_rsx_ashroot::Memory<App> }
            }
            pub fn install(
                store: cdk_rsx_store::Store,
                resources: cdk_rsx_ashroot::backend::Resources,
            ) -> (cdk_rsx_store::Actor<Memory>, Database<App>) {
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
                        Ok(Database::bind(scope, reference, resources.clone()).unwrap())
                    })
                    .unwrap();
                (actor, db)
            }
        }
    };
}
mod native {
    use super::*;
    fixture!(native, cdk_rsx_ashroot::backend::Nyxus);
    #[test]
    fn native_lazy_queries_keep_bounded_work_and_standard_composition() {
        let (actor, db) = root::install(
            cdk_rsx_store::Store::default(),
            cdk_rsx_ashroot::backend::Resources::default(),
        );
        actor
            .with(|scope, _| {
                Ok((|| {
                    for id in 0..130 {
                        db.insert::<Rows>(scope, id, row(id))?;
                    }
                    Ok::<_, Error>(())
                })())
            })
            .unwrap()
            .unwrap();
        actor
            .read(|scope, _| Ok(db.read::<Rows, _>(scope, |table| check_reads!(table))))
            .unwrap()
            .unwrap();
    }
}
#[cfg(feature = "hylix")]
mod stable {
    use super::*;
    fixture!(stable, cdk_rsx_ashroot::backend::Hylix);
    #[test]
    fn hylix_lazy_queries_decode_current_rows_within_one_frame() {
        let store = cdk_rsx_store::Store::default()
            .with_hylix(
                cdk_rsx_engine_hylix::Arena::format(
                    cdk_rsx_platform::memory::VecMemory::new(),
                    [42; 32],
                )
                .unwrap(),
            )
            .unwrap();
        let (actor, db) = root::install(store, cdk_rsx_ashroot::backend::Resources::default());
        actor
            .with(|scope, _| {
                Ok(cdk_rsx_collections::hylix::ownership::scope(|owners| {
                    for id in 0..130 {
                        db.insert::<Rows>(scope, id, row(id).into_stable(owners))?;
                    }
                    Ok::<_, Error>(())
                }))
            })
            .unwrap()
            .unwrap();
        actor
            .read(|scope, _| Ok(db.read::<Rows, _>(scope, |table| check_reads!(table))))
            .unwrap()
            .unwrap();
    }
}
#[cfg(feature = "minima")]
mod minima {
    use super::*;
    fixture!(minima, cdk_rsx_ashroot::backend::Minima);
    #[test]
    fn minima_lazy_queries_use_slots_and_release_workspace_before_mapper() {
        let storage = std::rc::Rc::new(std::cell::RefCell::new(
            cdk_rsx_engine_minima::Arena::format(cdk_rsx_platform::memory::VecMemory::new())
                .unwrap(),
        ));
        let authority = storage.borrow().root();
        let resources = cdk_rsx_ashroot::backend::Resources::minima(authority, storage).unwrap();
        let (actor, db) = root::install(cdk_rsx_store::Store::default(), resources);
        actor
            .with(|scope, _| {
                Ok((|| {
                    for id in 0..130 {
                        db.insert::<Rows>(scope, id, row(id))?;
                    }
                    Ok::<_, Error>(())
                })())
            })
            .unwrap()
            .unwrap();
        actor
            .read(|scope, _| Ok(db.read::<Rows, _>(scope, |table| check_reads!(table))))
            .unwrap()
            .unwrap();
        actor
            .read(|scope, _| {
                Ok(db.read::<Rows, _>(scope, |table| {
                    let rows = table
                        .rows((Unbounded, Unbounded), None, 3, |id, _| {
                            db.read::<Rows, _>(scope, |nested| {
                                nested.with_row(id, |row| row.unwrap().payload)
                            })
                        })
                        .collect::<Result<Vec<_>>>()?;
                    assert_eq!(rows, [0, 100, 200]);
                    Ok(())
                }))
            })
            .unwrap()
            .unwrap();
    }
}
