//! Nyxus self-graph with two Cascade, one immediate Restrict and two SetNull
//! references; nullable composite uniqueness and grouped validity are independent.
//! Nine-byte records [op,id,flags,a,b,restrict,null_a,null_b,code]. op%8:
//! insert,replace,upsert,remove,remove_many(id,a,b),clear_table,clear_all,audit.
//! flags bits0..4 enable the five references; bit5 requires the nullable pair
//! to have equal presence. code bit7 requests zero limits on delete/clear.
//! On valid graph deletions bit6 checks exact and one-short work limits.
//! Consecutive audits also propose inserts in groups of up to three. Each
//! checks the group so far with the top two code bits as its length limit.
//! Oracle computes complete closure/final candidates. If simultaneous final
//! candidates violate both validity and uniqueness, only those two causes are
//! accepted (their discovery order is not part of the public contract).
use super::ashroot_support::{self as support, POLICY};
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_ashroot::{
    Cascade, Database, DatabaseSpec, Error, Foreign, I0, I1, I2, I3, I4, I5, Limits, Projection,
    PutOutcome, RemoveOutcome, Restrict, Result, RowId, SetNull, TableSpec, Unique,
};
use cdk_rsx_store::{Actor, Store};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Bound::Unbounded,
};
cdk_rsx_ashroot::record! {pub struct Row {
    pub a:u64,pub a_set:bool,pub b:u64,pub b_set:bool,pub r:u64,pub r_set:bool,
    pub x:u64,pub x_set:bool,pub y:u64,pub y_set:bool,pub code:u64,pub pair:bool
}}
struct Nodes;
struct App;
struct A;
struct B;
struct R;
struct Code;
// SAFETY: immutable resource-free row, pure direct projections and clear helpers.
unsafe impl TableSpec for Nodes {
    type Key = u64;
    type Row = Row;
    type Backend = cdk_rsx_ashroot::backend::Nyxus;
    type Position = I0;
    type Indexes = cdk_rsx_ashroot::list![Foreign<A,Nodes,Cascade>,Foreign<B,Nodes,Cascade>,Foreign<R,Nodes,Restrict>,Foreign<X,Nodes,SetNull>,Foreign<Y,Nodes,SetNull>,Unique<Code>];
    const POLICY: [u8; 32] = POLICY;
    fn validate(r: &Row) -> Result<()> {
        if r.pair && r.x_set != r.y_set {
            Err(Error::InvalidKey)
        } else {
            Ok(())
        }
    }
}
macro_rules! project {
    ($name:ty,$pos:ty,$field:ident,$set:ident) => {
        impl Projection<Nodes> for $name {
            type Key = u64;
            type Position = $pos;
            const POLICY: [u8; 32] = POLICY;
            fn project(r: &Row) -> Result<Option<u64>> {
                Ok(r.$set.then_some(r.$field))
            }
        }
    };
}
project!(A, I0, a, a_set);
project!(B, I1, b, b_set);
project!(R, I2, r, r_set);
cdk_rsx_ashroot::nullable_projection! {pub X for Nodes [I3] {present:x_set,key:x,dependencies:[POLICY],}}
cdk_rsx_ashroot::nullable_projection! {pub Y for Nodes [I4] {present:y_set,key:y,dependencies:[POLICY],}}
fn unique(r: &Row) -> (u64, u64, u64) {
    (
        if r.x_set { r.x } else { 0 },
        if r.y_set { r.y } else { 0 },
        r.code,
    )
}
impl Projection<Nodes> for Code {
    type Key = (u64, u64, u64);
    type Position = I5;
    const POLICY: [u8; 32] = POLICY;
    fn project(r: &Row) -> Result<Option<Self::Key>> {
        Ok(Some(unique(r)))
    }
}
impl DatabaseSpec for App {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![Nodes];
    const POLICY: [u8; 32] = POLICY;
}
mod root {
    use super::*;
    cdk_rsx_store::module_memory! {owner=crate::targets::ashroot_relations::root,data=(),dependencies=[POLICY];
    pub(crate) struct Memory;pub struct Children{db:cdk_rsx_ashroot::Memory<App>}}
    pub fn install() -> (Actor<Memory>, Database<App>) {
        let actor = Store::default()
            .install(&KEY, |s| {
                let root = s.create(&KEY, ())?;
                root.reference()
                    .children(s, &KEY)?
                    .db
                    .attach(s, Database::create(s, &Default::default()).unwrap())?;
                Ok(root)
            })
            .unwrap();
        let db = actor
            .read(|s, r| {
                Ok(Database::bind(
                    s,
                    r.children(s, &KEY)?.db.reference(s)?.unwrap(),
                    Default::default(),
                )
                .unwrap())
            })
            .unwrap();
        (actor, db)
    }
}
fn links(r: &Row) -> [(bool, u64); 5] {
    [
        (r.a_set, r.a),
        (r.b_set, r.b),
        (r.r_set, r.r),
        (r.x_set, r.x),
        (r.y_set, r.y),
    ]
}
fn put(rows: &mut BTreeMap<u64, Row>, mode: u8, id: u64, row: Row) -> Result<PutOutcome> {
    let present = rows.contains_key(&id);
    if mode == 0 && present {
        return Err(Error::DuplicatePrimary);
    }
    if mode == 1 && !present {
        return Err(Error::MissingRow);
    }
    if row.pair && row.x_set != row.y_set {
        return Err(Error::InvalidKey);
    }
    if links(&row)
        .iter()
        .any(|(on, p)| *on && *p != id && !rows.contains_key(p))
    {
        return Err(Error::MissingParent { table: 0 });
    }
    if rows
        .iter()
        .any(|(k, r)| *k != id && unique(r) == unique(&row))
    {
        return Err(Error::Unique { index: 5 });
    }
    rows.insert(id, row);
    Ok(if present {
        PutOutcome::Replaced
    } else {
        PutOutcome::Inserted
    })
}
fn deletion(
    rows: &BTreeMap<u64, Row>,
    roots: &[u64],
    reject: bool,
) -> (BTreeMap<u64, Row>, RemoveOutcome, Vec<Error>) {
    if reject {
        return (rows.clone(), RemoveOutcome::default(), vec![Error::Limit]);
    }
    if roots.iter().any(|id| !rows.contains_key(id)) {
        return (
            rows.clone(),
            RemoveOutcome::default(),
            vec![Error::MissingRow],
        );
    }
    let mut deleted = roots.iter().copied().collect::<BTreeSet<_>>();
    loop {
        let old = deleted.len();
        for (id, r) in rows {
            if (r.a_set && deleted.contains(&r.a)) || (r.b_set && deleted.contains(&r.b)) {
                deleted.insert(*id);
            }
        }
        if old == deleted.len() {
            break;
        }
    }
    // Restrict is immediate, even if its dependent is also a root/cascade.
    if rows.values().any(|r| r.r_set && deleted.contains(&r.r)) {
        return (
            rows.clone(),
            RemoveOutcome::default(),
            vec![Error::Restricted { table: 0 }],
        );
    }
    let mut next = rows.clone();
    for id in &deleted {
        next.remove(id);
    }
    let mut count = 0;
    let mut errors = Vec::new();
    for r in next.values_mut() {
        let mut changed = false;
        if r.x_set && deleted.contains(&r.x) {
            r.x = 0;
            r.x_set = false;
            changed = true;
        }
        if r.y_set && deleted.contains(&r.y) {
            r.y = 0;
            r.y_set = false;
            changed = true;
        }
        if changed {
            count += 1;
            if r.pair && r.x_set != r.y_set && !errors.contains(&Error::InvalidKey) {
                errors.push(Error::InvalidKey);
            }
        }
    }
    let mut codes = BTreeSet::new();
    if next.values().any(|r| !codes.insert(unique(r))) {
        errors.push(Error::Unique { index: 5 });
    }
    if !errors.is_empty() {
        return (rows.clone(), RemoveOutcome::default(), errors);
    }
    (
        next,
        RemoveOutcome {
            deleted: deleted.len(),
            nullified: count,
        },
        errors,
    )
}
fn audit(actor: &Actor<root::Memory>, db: &Database<App>, rows: &BTreeMap<u64, Row>) {
    actor
        .read(|s, _| {
            Ok(db
                .read::<Nodes, _>(s, |t| {
                    assert_eq!(
                        t.rows((Unbounded, Unbounded), None, 32, |id, r| Ok((id, *r)))
                            .collect::<Result<Vec<_>>>()?,
                        rows.iter().map(|(id, r)| (*id, *r)).collect::<Vec<_>>()
                    );
                    assert_eq!(t.len(), rows.len());
                    macro_rules! index {
                        ($p:ty,$n:expr) => {{
                            let mut expected = rows
                                .iter()
                                .filter_map(|(id, r)| {
                                    let (on, key) = links(r)[$n];
                                    on.then_some((key, *id))
                                })
                                .collect::<Vec<_>>();
                            expected.sort();
                            assert_eq!(
                                t.index::<$p>()
                                    .entries((Unbounded, Unbounded), None, 64)?
                                    .collect::<Result<Vec<_>>>()?,
                                expected
                            );
                        }};
                    }
                    index!(A, 0);
                    index!(B, 1);
                    index!(R, 2);
                    index!(X, 3);
                    index!(Y, 4);
                    let mut expected = rows
                        .iter()
                        .map(|(id, r)| (unique(r), *id))
                        .collect::<Vec<_>>();
                    expected.sort();
                    assert_eq!(
                        t.index::<Code>()
                            .entries((Unbounded, Unbounded), None, 64)?
                            .collect::<Result<Vec<_>>>()?,
                        expected
                    );
                    for (id, r) in rows {
                        for (on, parent) in links(r) {
                            assert!(
                                !on || rows.contains_key(&parent),
                                "dangling reference on {id}"
                            );
                        }
                    }
                    Ok(())
                })
                .unwrap())
        })
        .unwrap();
}
// Compute successful planning work from the forward references alone. Rows
// count every distinct affected identity, but the input must also fit before
// deduplication. Repeated edges each count, even in cycles and diamonds.
fn boundaries(
    rows: &BTreeMap<u64, Row>,
    next: &BTreeMap<u64, Row>,
    roots: &[u64],
) -> (Limits, Vec<Limits>) {
    let affected = rows.iter().filter(|(k, v)| next.get(k) != Some(*v)).count();
    let mut edges = 0;
    let mut nullable = false;
    for row in rows.values() {
        for (index, (present, parent)) in links(row).into_iter().enumerate() {
            if present && !next.contains_key(&parent) {
                edges += 1;
                nullable |= index >= 3;
            }
        }
    }
    let mut exact = Limits {
        rows: affected.max(roots.len()).max(1),
        edges: edges.max(1),
        ..Limits::default()
    };
    // Temporary SetNull intent charges depend on discovery order. The
    // two-table integration test checks both orders with known byte totals.
    if !nullable {
        exact.bytes = (2 * affected * size_of::<RowId<u64>>()).max(1);
    }
    let mut short = vec![
        Limits {
            rows: exact.rows - 1,
            ..exact
        },
        Limits {
            edges: exact.edges - 1,
            ..exact
        },
    ];
    if !nullable {
        short.push(Limits {
            bytes: exact.bytes - 1,
            ..exact
        });
    }
    (exact, short)
}

#[derive(Default)]
struct Coverage {
    restricted: bool,
    mixed: bool,
    duplicate_roots: bool,
}
pub fn check_boundary_seed(data: &[u8]) {
    let seen = exercise(data);
    assert!(seen.restricted && seen.mixed && seen.duplicate_roots);
}
pub fn run(data: &[u8]) {
    exercise(data);
}
fn exercise(data: &[u8]) -> Coverage {
    let mut coverage = Coverage::default();
    let (actor, db) = root::install();
    let mut rows = BTreeMap::new();
    let mut proposed = Vec::new();
    let mut input = Input::new(data);
    for _ in 0..MAX_STEPS.min(64) {
        let Some(op) = input.next() else { break };
        let id = support::key(input.byte());
        let flags = input.byte();
        let a = support::key(input.byte());
        let b = support::key(input.byte());
        let r = support::key(input.byte());
        let x = support::key(input.byte());
        let y = support::key(input.byte());
        let code = input.byte();
        let row = Row {
            a,
            a_set: flags & 1 != 0,
            b,
            b_set: flags & 2 != 0,
            r,
            r_set: flags & 4 != 0,
            x,
            x_set: flags & 8 != 0,
            y,
            y_set: flags & 16 != 0,
            code: u64::from(code % 8),
            pair: flags & 32 != 0,
        };
        if op % 8 != 7 || proposed.len() == 3 {
            proposed.clear();
        }
        match op % 8 {
            mode @ 0..=2 => {
                let mut next = rows.clone();
                let expected = put(&mut next, mode, id, row);
                actor
                    .with(|s, _| {
                        let actual = match mode {
                            0 => db.insert::<Nodes>(s, id, row).map(|_| PutOutcome::Inserted),
                            1 => db
                                .replace::<Nodes>(s, id, row)
                                .map(|_| PutOutcome::Replaced),
                            _ => db.upsert::<Nodes>(s, id, row),
                        };
                        assert_eq!(actual, expected);
                        Ok(())
                    })
                    .unwrap();
                rows = next;
            }
            3..=5 => {
                let roots = match op % 8 {
                    3 => vec![id],
                    4 => vec![id, a, b],
                    _ => rows.keys().copied().collect(),
                };
                let reject = code & 128 != 0;
                let (next, effects, errors) = deletion(&rows, &roots, reject);
                let remove = |limits| {
                    actor
                        .with(|s, _| {
                            Ok(match op % 8 {
                                3 => db.remove_with_effects::<Nodes>(s, id, limits),
                                4 => db.remove_many::<Nodes>(s, roots.iter().copied(), limits),
                                _ => db.clear_table::<Nodes>(s, limits),
                            })
                        })
                        .unwrap()
                };
                let limits = if errors.is_empty() && code & 64 != 0 {
                    let (exact, short) = boundaries(&rows, &next, &roots);
                    for limits in short {
                        assert_eq!(remove(limits), Err(Error::Limit), "{limits:?}");
                        audit(&actor, &db, &rows);
                    }
                    coverage.mixed |= effects
                        == RemoveOutcome {
                            deleted: 4,
                            nullified: 1,
                        }
                        && exact.edges == 8;
                    coverage.duplicate_roots |= roots.len() == 3
                        && effects.deleted == 1
                        && exact.bytes == 2 * size_of::<RowId<u64>>();
                    exact
                } else {
                    support::limits(reject)
                };
                let actual = remove(limits);
                coverage.restricted |= matches!(actual, Err(Error::Restricted { .. }));
                if errors.is_empty() {
                    assert_eq!(actual, Ok(effects));
                    rows = next;
                } else {
                    assert!(
                        actual.is_err_and(|e| errors.contains(&e)),
                        "unexpected graph refusal {actual:?}, wanted {errors:?}"
                    );
                }
            }
            6 => {
                let reject = code & 128 != 0;
                let expected = if reject {
                    Err(Error::Limit)
                } else {
                    Ok(rows.len())
                };
                assert_eq!(
                    actor
                        .with(|s, _| Ok(db.clear_all(s, support::limits(reject))))
                        .unwrap(),
                    expected
                );
                if !reject {
                    rows.clear();
                }
            }
            _ => {
                proposed.push((id, row));
                let max = usize::from(code >> 6);
                let actual = actor
                    .read(|s, _| Ok(db.check_inserts::<Nodes>(s, &proposed, max)))
                    .unwrap();
                support::assert_insert_check(&rows, &proposed, max, put, actual);
            }
        }
        audit(&actor, &db, &rows);
    }
    actor
        .with(|s, _| {
            assert_eq!(db.clear_all(s, Default::default()).unwrap(), rows.len());
            Ok(())
        })
        .unwrap();
    drop(db);
    drop(actor);
    coverage
}
