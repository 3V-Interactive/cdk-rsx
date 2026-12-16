//! Independent nonordered index storage and its spatial-only read capability.
#![feature(rustc_attrs)]
#![allow(internal_features)]
use cdk_rsx_ashroot::{
    Database, DatabaseSpec, Error, I0, I1, Limits, Projection, Result, TableSpec, Unique,
    backend::{Nyxus, Resources},
    index::Definition,
};
use cdk_rsx_collections::nyxus::{NyxusData, Set};
use cdk_rsx_store::{Actor, Store};

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "ashroot-independent-grid-v1",
    &[include_str!("spatial.rs")],
);
#[derive(NyxusData)]
struct Point {
    x: u8,
    y: u8,
    label: u8,
    note: u64,
}
struct Points;
struct Grid;
struct ByLabel;
struct App;
unsafe impl TableSpec for Points {
    type Key = u64;
    type Row = Point;
    type Backend = Nyxus;
    type Indexes = cdk_rsx_ashroot::list![Grid, Unique<ByLabel>];
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
}
impl Projection<Points> for ByLabel {
    type Key = u8;
    type Position = I1;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Point) -> Result<Option<u8>> {
        Ok(Some(row.label))
    }
}
impl DatabaseSpec for App {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![Points,];
    const POLICY: [u8; 32] = POLICY;
}

// A fixed spatial partition of 16 separate retained sets. It has neither a
// total-order scan API nor a dependency on OrderedStorage or Engine::Ordered.
#[derive(NyxusData)]
struct GridState {
    cells: [Set<u64>; 16],
}
#[derive(Clone, Copy)]
struct GridDelta {
    old: Option<usize>,
    new: Option<usize>,
}
struct GridRead<'a> {
    state: &'a GridState,
}
impl GridRead<'_> {
    fn within(&self, min: (u8, u8), max: (u8, u8), out: &mut [u64]) -> Result<usize> {
        if min.0 > max.0 || min.1 > max.1 || max.0 >= 4 || max.1 >= 4 {
            return Err(Error::InvalidKey);
        }
        let mut count = 0;
        for y in min.1..=max.1 {
            for x in min.0..=max.0 {
                for &id in &self.state.cells[usize::from(y) * 4 + usize::from(x)] {
                    if count == out.len() {
                        return Err(Error::Limit);
                    }
                    out[count] = id;
                    count += 1;
                }
            }
        }
        Ok(count)
    }
}
fn cell(row: Option<&Point>) -> Result<Option<usize>> {
    row.map(|row| {
        if row.x < 4 && row.y < 4 {
            Ok(usize::from(row.y) * 4 + usize::from(row.x))
        } else {
            Err(Error::InvalidKey)
        }
    })
    .transpose()
}
// SAFETY: each row ID occurs exactly in its immutable point's cell. Preparation
// and rectangle queries are pure; commit applies only changed cells and traps
// on stale entries. State is private and its view provides no write capability.
// This index owns no relationship edge and POLICY covers all helpers and order.
unsafe impl Definition<Points> for Grid {
    type Storage = GridState;
    type Delta = GridDelta;
    type Position = I0;
    type Query<'a> = GridRead<'a>;
    const POLICY: [u8; 32] = POLICY;
    fn new() -> GridState {
        GridState {
            cells: core::array::from_fn(|_| Set::new()),
        }
    }
    fn prepare(
        _: &GridState,
        _: u64,
        old: Option<&Point>,
        new: Option<&Point>,
        _: &mut impl FnMut(usize, u64) -> Result<bool>,
    ) -> Result<GridDelta> {
        Ok(GridDelta {
            old: cell(old)?,
            new: cell(new)?,
        })
    }
    fn commit(state: &mut GridState, id: u64, delta: GridDelta) {
        if delta.old == delta.new {
            return;
        }
        if let Some(old) = delta.old {
            assert!(state.cells[old].remove(&id));
        }
        if let Some(new) = delta.new {
            assert!(state.cells[new].insert(id));
        }
    }
    fn clear(state: &mut GridState) {
        for cell in &mut state.cells {
            cell.clear();
        }
    }
    fn query(state: &GridState) -> GridRead<'_> {
        GridRead { state }
    }
}

mod root {
    use super::*;
    cdk_rsx_store::module_memory! {
        owner=crate::root,data=(),dependencies=[POLICY];
        pub(crate) struct Memory;
        pub struct Children{db:cdk_rsx_ashroot::Memory<App>}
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
fn point(x: u8, y: u8, label: u8, note: u64) -> Point {
    Point { x, y, label, note }
}
fn within(
    actor: &Actor<root::Memory>,
    db: &Database<App>,
    min: (u8, u8),
    max: (u8, u8),
) -> Vec<u64> {
    actor
        .read(|scope, _| {
            Ok(db.read::<Points, _>(scope, |table| {
                let mut ids = [0; 16];
                let n = table.query::<Grid>().within(min, max, &mut ids)?;
                Ok(ids[..n].to_vec())
            }))
        })
        .unwrap()
        .unwrap()
}
#[test]
fn independent_spatial_capability_tracks_crud_and_preflight_rejections() {
    const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::Memory>();
    assert_eq!(CATALOG.module_count(), 3);
    let (actor, db) = root::install();
    for (id, row) in [
        (1, point(0, 0, 1, 0)),
        (2, point(2, 1, 2, 0)),
        (3, point(3, 3, 3, 0)),
    ] {
        actor
            .with(|scope, _| Ok(db.insert::<Points>(scope, id, row)))
            .unwrap()
            .unwrap();
    }
    assert_eq!(within(&actor, &db, (0, 0), (2, 1)), [1, 2]);
    assert_eq!(within(&actor, &db, (3, 3), (3, 3)), [3]);
    actor
        .with(|scope, _| Ok(db.replace::<Points>(scope, 2, point(1, 0, 2, 10))))
        .unwrap()
        .unwrap();
    assert_eq!(within(&actor, &db, (2, 1), (2, 1)), []);
    assert_eq!(within(&actor, &db, (0, 0), (1, 0)), [1, 2]);
    actor
        .with(|scope, _| Ok(db.replace::<Points>(scope, 2, point(1, 0, 2, 99))))
        .unwrap()
        .unwrap();
    assert_eq!(within(&actor, &db, (0, 0), (1, 0)), [1, 2]);
    assert_eq!(
        actor
            .with(|scope, _| Ok(db.replace::<Points>(scope, 2, point(2, 2, 1, 0))))
            .unwrap(),
        Err(Error::Unique { index: 1 })
    );
    actor
        .read(|scope, _| {
            let rows = [(5, point(2, 2, 5, 0)), (4, point(4, 0, 4, 0))];
            assert_eq!(
                db.check_inserts::<Points>(scope, &rows, 2),
                Err(Error::InvalidKey)
            );
            assert!(!db.contains_key::<Points>(scope, 5).unwrap());
            Ok(())
        })
        .unwrap();
    assert_eq!(
        actor
            .with(|scope, _| Ok(db.insert::<Points>(scope, 4, point(4, 0, 4, 0))))
            .unwrap(),
        Err(Error::InvalidKey)
    );
    assert_eq!(within(&actor, &db, (0, 0), (1, 0)), [1, 2]);
    assert_eq!(within(&actor, &db, (2, 2), (2, 2)), []);
    actor
        .read(|scope, _| {
            Ok(db.read::<Points, _>(scope, |table| {
                assert_eq!(table.index::<ByLabel>().first(2), Some(2));
                assert_eq!(table.with_row(2, |row| row.unwrap().note)?, 99);
                assert_eq!(
                    table.query::<Grid>().within((0, 0), (3, 3), &mut [0; 1]),
                    Err(Error::Limit)
                );
                Ok(())
            }))
        })
        .unwrap()
        .unwrap();
    assert_eq!(
        actor
            .with(|scope, _| Ok(db.remove::<Points>(scope, 2, Limits::default())))
            .unwrap(),
        Ok(1)
    );
    assert_eq!(within(&actor, &db, (0, 0), (1, 0)), [1]);
    assert_eq!(
        actor
            .with(|scope, _| Ok(db.clear_all(scope, Limits::default())))
            .unwrap(),
        Ok(2)
    );
    assert_eq!(within(&actor, &db, (0, 0), (3, 3)), []);
}
