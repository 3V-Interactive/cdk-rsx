//! Mixed Nyxus/Hylix/Minima: one logical workload and independent BTreeMap.
//! Eight-byte records [op,id,score,group,unique,active,arg,tail], missing bytes0.
//! op%10: insert,replace,upsert,update factory,remove,three-row prefix batch,
//! clear_table,primary query,clear_all,index query. Batch arg%3 selects mode,
//! tail%4 max inputs; remove/clear arg bit0 selects zero limits. Update arg bit0
//! refuses inside the factory. Keys have16 ordinary values plus u64::MAX.
//! Consecutive queries also propose inserts in groups of up to three. Each
//! query checks the group so far with tail%4 as the whole-group limit.
//! All primary/index data are recomputed after every step, including refusals.
use super::ashroot_support::{self as support, POLICY};
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_ashroot::{
    BatchCounts, BatchError, Database, DatabaseSpec, Descending, Error, I0, I1, I2, I3, I4,
    Ordered, Projection, PutOutcome, Result, TableSpec, Unique,
};
use cdk_rsx_collections::hylix::ownership;
use cdk_rsx_store::Actor;
use std::{
    cell::Cell,
    collections::BTreeMap,
    ops::Bound::{self, Excluded, Included, Unbounded},
};
cdk_rsx_ashroot::record! {pub struct Row {pub score:u64,pub group:u64,pub unique:u64,pub active:bool}}
struct Native;
struct Stable;
struct Hybrid;
struct App;
struct Score;
struct Down;
struct Code;
struct Group;
struct Composite;
macro_rules! table {
    ($t:ty,$b:ty,$p:ty) => {
        // SAFETY: portable resource-free immutable row and pure scalar projections.
        unsafe impl TableSpec for $t {
            type Key = u64;
            type Row = Row;
            type Backend = $b;
            type Position = $p;
            type Indexes = cdk_rsx_ashroot::list![
                Ordered<Score>,
                Descending<Down>,
                Unique<Code>,
                Ordered<Group>,
                Ordered<Composite>
            ];
            const POLICY: [u8; 32] = POLICY;
            fn validate(row: &Row) -> Result<()> {
                if row.score > 200 {
                    Err(Error::InvalidKey)
                } else {
                    Ok(())
                }
            }
        }
        impl Projection<$t> for Score {
            type Key = u64;
            type Position = I0;
            const POLICY: [u8; 32] = POLICY;
            fn project(r: &Row) -> Result<Option<u64>> {
                Ok(Some(r.score))
            }
        }
        impl Projection<$t> for Down {
            type Key = u64;
            type Position = I1;
            const POLICY: [u8; 32] = POLICY;
            fn project(r: &Row) -> Result<Option<u64>> {
                Ok(Some(r.score))
            }
        }
        impl Projection<$t> for Code {
            type Key = u64;
            type Position = I2;
            const POLICY: [u8; 32] = POLICY;
            fn project(r: &Row) -> Result<Option<u64>> {
                Ok(Some(r.unique))
            }
        }
        impl Projection<$t> for Group {
            type Key = u64;
            type Position = I3;
            const POLICY: [u8; 32] = POLICY;
            fn project(r: &Row) -> Result<Option<u64>> {
                Ok(r.active.then_some(r.group))
            }
        }
        impl Projection<$t> for Composite {
            type Key = (u64, u64);
            type Position = I4;
            const POLICY: [u8; 32] = POLICY;
            fn project(r: &Row) -> Result<Option<Self::Key>> {
                Ok(Some((r.group, r.score)))
            }
        }
    };
}
table!(Native, cdk_rsx_ashroot::backend::Nyxus, I0);
table!(Stable, cdk_rsx_ashroot::backend::Hylix, I1);
table!(Hybrid, cdk_rsx_ashroot::backend::Minima, I2);
impl DatabaseSpec for App {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![Native, Stable, Hybrid];
    const POLICY: [u8; 32] = POLICY;
}
mod root {
    use super::*;
    cdk_rsx_store::module_memory! {owner=crate::targets::ashroot_mutations::root,data=(),dependencies=[POLICY];
    pub(crate) struct Memory;pub struct Children {db:cdk_rsx_ashroot::Memory<App>}}
    pub fn install(
        store: cdk_rsx_store::Store,
        res: &cdk_rsx_ashroot::backend::Resources,
    ) -> (Actor<Memory>, Database<App>) {
        let actor = store
            .install(&KEY, |s| {
                let root = s.create(&KEY, ())?;
                root.reference()
                    .children(s, &KEY)?
                    .db
                    .attach(s, Database::create(s, res).unwrap())?;
                Ok(root)
            })
            .unwrap();
        let db = actor
            .read(|s, r| {
                Ok(Database::bind(
                    s,
                    r.children(s, &KEY)?.db.reference(s)?.unwrap(),
                    res.clone(),
                )
                .unwrap())
            })
            .unwrap();
        (actor, db)
    }
}
fn put(model: &mut BTreeMap<u64, Row>, mode: u8, id: u64, row: Row) -> Result<PutOutcome> {
    let exists = model.contains_key(&id);
    if mode == 0 && exists {
        return Err(Error::DuplicatePrimary);
    }
    if mode == 1 && !exists {
        return Err(Error::MissingRow);
    }
    if row.score > 200 {
        return Err(Error::InvalidKey);
    }
    if model
        .iter()
        .any(|(k, r)| *k != id && r.unique == row.unique)
    {
        return Err(Error::Unique { index: 2 });
    }
    model.insert(id, row);
    Ok(if exists {
        PutOutcome::Replaced
    } else {
        PutOutcome::Inserted
    })
}
fn batch(
    model: &mut BTreeMap<u64, Row>,
    mode: u8,
    items: &[(u64, Row)],
    max: usize,
) -> (core::result::Result<BatchCounts, BatchError<u64>>, usize) {
    let mut counts = BatchCounts::default();
    let mut consumed = 0;
    for &(id, row) in items.iter().take(max) {
        consumed += 1;
        match put(model, mode, id, row) {
            Ok(PutOutcome::Inserted) => counts.inserted += 1,
            Ok(PutOutcome::Replaced) => counts.replaced += 1,
            Err(error) => {
                return (
                    Err(BatchError {
                        completed: counts,
                        key: Some(id),
                        error,
                    }),
                    consumed,
                );
            }
        }
    }
    (Ok(counts), consumed)
}
fn in_bounds(key: u64, bounds: (Bound<u64>, Bound<u64>)) -> bool {
    (match bounds.0 {
        Included(v) => key >= v,
        Excluded(v) => key > v,
        Unbounded => true,
    }) && (match bounds.1 {
        Included(v) => key <= v,
        Excluded(v) => key < v,
        Unbounded => true,
    })
}
macro_rules! audit {
    ($db:expr,$s:expr,$t:ty,$model:expr,$id:expr,$other:expr,$tail:expr) => {
        $db.read::<$t, _>($s, |table| {
            let model = $model;
            let expected = model.iter().map(|(id, r)| (*id, *r)).collect::<Vec<_>>();
            assert_eq!(
                table
                    .rows((Unbounded, Unbounded), None, 32, |id, r| Ok((id, *r)))
                    .collect::<Result<Vec<_>>>()?,
                expected
            );
            assert_eq!(table.len(), model.len());
            assert_eq!(
                table.with_row($id, |r| r.copied())?,
                model.get(&$id).copied()
            );
            let mut score = model
                .iter()
                .map(|(id, r)| (r.score, *id))
                .collect::<Vec<_>>();
            score.sort();
            assert_eq!(
                table
                    .index::<Score>()
                    .entries((Unbounded, Unbounded), None, 32)?
                    .collect::<Result<Vec<_>>>()?,
                score
            );
            let mut down = model
                .iter()
                .map(|(id, r)| (cdk_rsx_ashroot::Desc(r.score), *id))
                .collect::<Vec<_>>();
            down.sort();
            assert_eq!(
                table
                    .index::<Down>()
                    .entries((Unbounded, Unbounded), None, 32)?
                    .collect::<Result<Vec<_>>>()?,
                down
            );
            let mut unique = model
                .iter()
                .map(|(id, r)| (r.unique, *id))
                .collect::<Vec<_>>();
            unique.sort();
            assert_eq!(
                table
                    .index::<Code>()
                    .entries((Unbounded, Unbounded), None, 32)?
                    .collect::<Result<Vec<_>>>()?,
                unique
            );
            let mut groups = model
                .iter()
                .filter(|(_, r)| r.active)
                .map(|(id, r)| (r.group, *id))
                .collect::<Vec<_>>();
            groups.sort();
            assert_eq!(
                table
                    .index::<Group>()
                    .entries((Unbounded, Unbounded), None, 32)?
                    .collect::<Result<Vec<_>>>()?,
                groups
            );
            let mut composite = model
                .iter()
                .map(|(id, r)| ((r.group, r.score), *id))
                .collect::<Vec<_>>();
            composite.sort();
            assert_eq!(
                table
                    .index::<Composite>()
                    .entries((Unbounded, Unbounded), None, 32)?
                    .collect::<Result<Vec<_>>>()?,
                composite
            );
            let bounds = (
                if $tail & 1 == 0 {
                    Included($id)
                } else {
                    Excluded($id)
                },
                Included($other),
            );
            let after = ($tail & 2 != 0).then_some($id);
            let n = ($tail as usize >> 2) % 5;
            let keys = model
                .keys()
                .copied()
                .filter(|k| in_bounds(*k, bounds) && after.is_none_or(|a| *k > a))
                .take(n)
                .collect::<Vec<_>>();
            let mut actual = [0u64; 4];
            let count = table.scan_keys(bounds, after, &mut actual[..n])?;
            assert_eq!(&actual[..count], keys);
            let indexed = table
                .index_rows::<Score, _>((Unbounded, Unbounded), None, n, |id, r| Ok((r.score, id)))?
                .collect::<Result<Vec<_>>>()?;
            assert_eq!(indexed, score.into_iter().take(n).collect::<Vec<_>>());
            Ok(())
        })
        .unwrap()
    };
}
pub fn run(data: &[u8]) {
    let (store, resources, ledger, minima) = support::mixed_store();
    let (actor, db) = root::install(store, &resources);
    let mut input = Input::new(data);
    let mut model = BTreeMap::<u64, Row>::new();
    let mut proposed = Vec::new();
    for _ in 0..MAX_STEPS.min(64) {
        let Some(op) = input.next() else { break };
        let raw = input.byte();
        let id = support::key(raw);
        let score = input.byte();
        let group = input.byte();
        let code = input.byte();
        let active = input.byte();
        let arg = input.byte();
        let tail = input.byte();
        let row = Row {
            score: u64::from(score),
            group: u64::from(group % 4),
            unique: u64::from(code % 16),
            active: active & 1 != 0,
        };
        if !matches!(op % 10, 7 | 9) || proposed.len() == 3 {
            proposed.clear();
        }
        match op % 10 {
            mode @ 0..=2 => {
                let mut next = model.clone();
                let expected = put(&mut next, mode, id, row);
                actor
                    .with(|s, _| {
                        Ok(ownership::scope(|o| {
                            macro_rules! apply {
                                ($t:ty,$r:expr) => {
                                    match mode {
                                        0 => {
                                            db.insert::<$t>(s, id, $r).map(|_| PutOutcome::Inserted)
                                        }
                                        1 => db
                                            .replace::<$t>(s, id, $r)
                                            .map(|_| PutOutcome::Replaced),
                                        _ => db.upsert::<$t>(s, id, $r),
                                    }
                                };
                            }
                            assert_eq!(apply!(Native, row), expected);
                            assert_eq!(apply!(Stable, row.into_stable(o)), expected);
                            assert_eq!(apply!(Hybrid, row), expected);
                        }))
                    })
                    .unwrap();
                model = next;
            }
            3 => {
                let mut next = model.clone();
                let expected = if !model.contains_key(&id) {
                    Err(Error::MissingRow)
                } else if arg & 1 != 0 {
                    Err(Error::InvalidKey)
                } else {
                    put(&mut next, 1, id, row).map(|_| ())
                };
                actor
                    .with(|s, _| {
                        Ok(ownership::scope(|o| {
                            macro_rules! apply {
                                ($t:ty,$r:expr) => {{
                                    let calls = Cell::new(0);
                                    let result = db.update_with::<$t>(s, id, |_| {
                                        calls.set(calls.get() + 1);
                                        if arg & 1 != 0 {
                                            Err(Error::InvalidKey)
                                        } else {
                                            Ok($r)
                                        }
                                    });
                                    assert_eq!(calls.get(), usize::from(model.contains_key(&id)));
                                    assert_eq!(result, expected);
                                }};
                            }
                            apply!(Native, row);
                            apply!(Stable, row.into_stable(o));
                            apply!(Hybrid, row);
                        }))
                    })
                    .unwrap();
                model = next;
            }
            4 => {
                let limits = support::limits(arg & 1 != 0);
                let expected = if arg & 1 != 0 {
                    Err(Error::Limit)
                } else if model.contains_key(&id) {
                    Ok(1)
                } else {
                    Err(Error::MissingRow)
                };
                actor
                    .with(|s, _| {
                        assert_eq!(db.remove::<Native>(s, id, limits), expected);
                        assert_eq!(db.remove::<Stable>(s, id, limits), expected);
                        assert_eq!(db.remove::<Hybrid>(s, id, limits), expected);
                        Ok(())
                    })
                    .unwrap();
                if expected.is_ok() {
                    model.remove(&id);
                }
            }
            5 => {
                let items = (0..3)
                    .map(|i| {
                        (
                            support::key(raw.wrapping_add(i)),
                            Row {
                                score: u64::from(score.wrapping_add(i)),
                                unique: u64::from(code.wrapping_add(i) % 16),
                                ..row
                            },
                        )
                    })
                    .collect::<Vec<_>>();
                let mode = arg % 3;
                let max = tail as usize % 4;
                let mut next = model.clone();
                let (expected, consumed) = batch(&mut next, mode, &items, max);
                actor
                    .with(|s, _| {
                        Ok(ownership::scope(|o| {
                            macro_rules! apply {
                                ($t:ty,$convert:expr) => {{
                                    let calls = Cell::new(0);
                                    let mut rows = items.iter().copied().map(|(id, row)| {
                                        calls.set(calls.get() + 1);
                                        (id, ($convert)(row))
                                    });
                                    let result = match mode {
                                        0 => db.insert_many::<$t, _>(s, &mut rows, max),
                                        1 => db.replace_many::<$t, _>(s, &mut rows, max),
                                        _ => db.upsert_many::<$t, _>(s, &mut rows, max),
                                    };
                                    assert_eq!(result, expected);
                                    assert_eq!(calls.get(), consumed);
                                    assert_eq!(
                                        rows.map(|(id, _)| id).collect::<Vec<_>>(),
                                        items[consumed..]
                                            .iter()
                                            .map(|(id, _)| *id)
                                            .collect::<Vec<_>>()
                                    );
                                }};
                            }
                            apply!(Native, |row| row);
                            apply!(Stable, |row: Row| row.into_stable(o));
                            apply!(Hybrid, |row| row);
                        }))
                    })
                    .unwrap();
                model = next;
            }
            6 => {
                let expected = if arg & 1 != 0 {
                    Err(Error::Limit)
                } else {
                    Ok(cdk_rsx_ashroot::RemoveOutcome {
                        deleted: model.len(),
                        nullified: 0,
                    })
                };
                actor
                    .with(|s, _| {
                        let limits = support::limits(arg & 1 != 0);
                        assert_eq!(db.clear_table::<Native>(s, limits), expected);
                        assert_eq!(db.clear_table::<Stable>(s, limits), expected);
                        assert_eq!(db.clear_table::<Hybrid>(s, limits), expected);
                        Ok(())
                    })
                    .unwrap();
                if expected.is_ok() {
                    model.clear();
                }
            }
            8 => {
                let expected = if arg & 1 != 0 {
                    Err(Error::Limit)
                } else {
                    Ok(3 * model.len())
                };
                actor
                    .with(|s, _| {
                        assert_eq!(db.clear_all(s, support::limits(arg & 1 != 0)), expected);
                        Ok(())
                    })
                    .unwrap();
                if expected.is_ok() {
                    model.clear();
                }
            }
            _ => {
                proposed.push((id, row));
                let max = tail as usize % 4;
                let live = ledger.borrow().clone();
                let blocks = minima.allocated_blocks();
                // Constructing Hylix input owners requires a write frame.
                // Only the borrowed inputs reach the three read-only checks.
                actor
                    .with(|s, _| {
                        Ok(ownership::scope(|o| {
                            let stable: Vec<_> = proposed
                                .iter()
                                .map(|&(id, row)| (id, row.into_stable(o)))
                                .collect();
                            let actual = db.check_inserts::<Native>(s, &proposed, max);
                            assert_eq!(db.check_inserts::<Stable>(s, &stable, max), actual);
                            assert_eq!(db.check_inserts::<Hybrid>(s, &proposed, max), actual);
                            support::assert_insert_check(&model, &proposed, max, put, actual);
                        }))
                    })
                    .unwrap();
                assert_eq!(*ledger.borrow(), live);
                assert_eq!(minima.allocated_blocks(), blocks);
            }
        }
        actor
            .read(|s, _| {
                audit!(db, s, Native, &model, id, support::key(arg), tail);
                audit!(db, s, Stable, &model, id, support::key(arg), tail);
                audit!(db, s, Hybrid, &model, id, support::key(arg), tail);
                Ok(())
            })
            .unwrap();
    }
    actor
        .with(|s, _| {
            assert_eq!(
                db.clear_all(s, cdk_rsx_ashroot::Limits::default()).unwrap(),
                3 * model.len()
            );
            Ok(())
        })
        .unwrap();
    drop(db);
    drop(actor);
    assert!(ledger.borrow().is_empty());
    assert_eq!(minima.allocated_blocks(), 0);
}
