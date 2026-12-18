//! Native Store integration: private database ownership, exact indexes and errors.
#![feature(
    allocator_ext,
    arbitrary_self_types_pointers,
    core_intrinsics,
    rustc_attrs,
    type_info
)]
#![allow(internal_features)]

use cdk_rsx_ashroot::{
    Cascade, Database, DatabaseSpec, Desc, Descending, Error, Foreign, I0, I1, I2, I3, Limits,
    Ordered, Projection, Restrict, Result, TableSpec, Text, Unique,
    backend::{Nyxus, Resources},
};
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_store::{Actor, ReadScope, Scope};
use core::ops::Bound::{Excluded, Included, Unbounded};
use std::collections::BTreeMap;

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "ashroot-native-integration-v1",
    &[include_str!("tables.rs")],
);

// Rows intentionally have no Clone implementation. Primary storage owns them.
#[derive(NyxusData)]
struct Person {
    score: u32,
    name: Text<16>,
    note: u64,
}
#[derive(NyxusData)]
struct Post {
    person: u64,
}
#[derive(NyxusData)]
struct Note {
    person: u64,
}
#[derive(NyxusData)]
struct Leaf {
    post: u64,
    note: u64,
    lock_person: NullablePerson,
}
// Persisted enums need the SDK's explicit physical tag recipe. Option<u64> is
// appropriate for the transient projection but is not an admitted native layout.
#[repr(C, u8)]
#[derive(NyxusData, cdk_rsx_memory_abi::Tagged)]
enum NullablePerson {
    Absent = 0,
    Present(u64) = 1,
}
impl From<Option<u64>> for NullablePerson {
    fn from(value: Option<u64>) -> Self {
        match value {
            None => Self::Absent,
            Some(id) => Self::Present(id),
        }
    }
}
impl NullablePerson {
    fn get(&self) -> Option<u64> {
        match self {
            Self::Absent => None,
            Self::Present(id) => Some(*id),
        }
    }
}

struct People;
struct Posts;
struct Notes;
struct Leaves;
struct App;

unsafe impl TableSpec for People {
    type Key = u64;
    type Row = Person;
    type Backend = Nyxus;
    type Indexes = cdk_rsx_ashroot::list![Ordered<ByScore>, Descending<HighScore>, Unique<ByName>];
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn validate(row: &Person) -> Result<()> {
        if row.score > 1000 {
            Err(Error::InvalidKey)
        } else {
            Ok(())
        }
    }
}
unsafe impl TableSpec for Posts {
    type Key = u64;
    type Row = Post;
    type Backend = Nyxus;
    type Indexes = cdk_rsx_ashroot::list![Foreign<PostPerson, People, Cascade>,];
    type Position = I1;
    const POLICY: [u8; 32] = POLICY;
}
unsafe impl TableSpec for Notes {
    type Key = u64;
    type Row = Note;
    type Backend = Nyxus;
    type Indexes = cdk_rsx_ashroot::list![Foreign<NotePerson, People, Cascade>,];
    type Position = I2;
    const POLICY: [u8; 32] = POLICY;
}
unsafe impl TableSpec for Leaves {
    type Key = u64;
    type Row = Leaf;
    type Backend = Nyxus;
    type Indexes = cdk_rsx_ashroot::list![
        Foreign<LeafPost, Posts, Cascade>,
        Foreign<LeafNote, Notes, Cascade>,
        Foreign<LeafLock, People, Restrict>,
    ];
    type Position = I3;
    const POLICY: [u8; 32] = POLICY;
}
impl DatabaseSpec for App {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![People, Posts, Notes, Leaves];
    const POLICY: [u8; 32] = POLICY;
}

macro_rules! projection {
    ($name:ident, $table:ty, $key:ty, $pos:ty, $row:ident => $value:expr) => {
        struct $name;
        impl Projection<$table> for $name {
            type Key = $key;
            type Position = $pos;
            const POLICY: [u8; 32] = POLICY;
            fn project($row: &<$table as TableSpec>::Row) -> Result<Option<$key>> {
                Ok($value)
            }
        }
    };
}
projection!(ByScore, People, u32, I0, row => Some(row.score));
projection!(HighScore, People, u32, I1, row => Some(row.score));
projection!(ByName, People, Text<16>, I2, row => Some(row.name));
projection!(PostPerson, Posts, u64, I0, row => Some(row.person));
projection!(NotePerson, Notes, u64, I0, row => Some(row.person));
projection!(LeafPost, Leaves, u64, I0, row => Some(row.post));
projection!(LeafNote, Leaves, u64, I1, row => Some(row.note));
projection!(LeafLock, Leaves, u64, I2, row => row.lock_person.get());

mod root_memory {
    use super::*;
    use cdk_rsx_store::Store;

    cdk_rsx_store::module_memory! {
        owner = crate::root_memory,
        data = (),
        dependencies = [POLICY];
        pub(crate) struct Memory;
        pub struct Children {
            left: cdk_rsx_ashroot::Memory<App>,
            right: cdk_rsx_ashroot::Memory<App>,
        }
    }

    pub fn install() -> (Actor<Memory>, Database<App>, Database<App>) {
        let store = Store::default();
        let actor = store
            .install(&KEY, |scope| {
                let root = scope.create(&KEY, ())?;
                let reference = root.reference();
                let children = reference.children(scope, &KEY)?;
                children.left.attach(
                    scope,
                    Database::<App>::create(scope, &Resources::default()).unwrap(),
                )?;
                children.right.attach(
                    scope,
                    Database::<App>::create(scope, &Resources::default()).unwrap(),
                )?;
                drop(children);
                Ok(root)
            })
            .unwrap();
        let (left, right) = actor
            .read(|scope, root| {
                let children = root.children(scope, &KEY)?;
                let left = Database::bind(
                    scope,
                    children.left.reference(scope)?.unwrap(),
                    Resources::default(),
                )
                .unwrap();
                let right = Database::bind(
                    scope,
                    children.right.reference(scope)?.unwrap(),
                    Resources::default(),
                )
                .unwrap();
                Ok((left, right))
            })
            .unwrap();
        (actor, left, right)
    }
}

struct Fixture {
    actor: Actor<root_memory::Memory>,
    db: Database<App>,
    other: Database<App>,
}
impl Fixture {
    fn new() -> Self {
        let (actor, db, other) = root_memory::install();
        Self { actor, db, other }
    }
    fn write<R>(&self, call: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        // Preserve the Ashroot business result inside a successful Store frame.
        // Returning an ordinary error does not roll retained mutations back.
        self.actor.with(|scope, _| Ok(call(scope))).unwrap()
    }
    fn read<R>(&self, call: impl for<'s> FnOnce(&ReadScope<'s>) -> Result<R>) -> Result<R> {
        self.actor.read(|scope, _| Ok(call(scope))).unwrap()
    }
    fn person(&self, id: u64) -> Option<PersonValue> {
        self.read(|scope| {
            self.db.read::<People, _>(scope, |table| {
                table.with_row(id, |row| row.map(PersonValue::from))
            })
        })
        .unwrap()
    }
    fn scores(&self) -> Vec<(u32, u64)> {
        self.read(|scope| {
            self.db.read::<People, _>(scope, |table| {
                let mut out = [(0, 0); 32];
                let count =
                    table
                        .index::<ByScore>()
                        .scan((Unbounded, Unbounded), None, &mut out)?;
                Ok(out[..count].to_vec())
            })
        })
        .unwrap()
    }
    fn high_scores(&self) -> Vec<(Desc<u32>, u64)> {
        self.read(|scope| {
            self.db.read::<People, _>(scope, |table| {
                let mut out = [(Desc(0), 0); 32];
                let count =
                    table
                        .index::<HighScore>()
                        .scan((Unbounded, Unbounded), None, &mut out)?;
                Ok(out[..count].to_vec())
            })
        })
        .unwrap()
    }
    fn names(&self) -> Vec<(Text<16>, u64)> {
        self.read(|scope| {
            self.db.read::<People, _>(scope, |table| {
                let mut out = [(Text::new("").unwrap(), 0); 32];
                let count = table
                    .index::<ByName>()
                    .scan((Unbounded, Unbounded), None, &mut out)?;
                Ok(out[..count].to_vec())
            })
        })
        .unwrap()
    }
    fn counts(&self) -> [usize; 4] {
        self.read(|scope| {
            Ok([
                self.db.read::<People, _>(scope, |table| Ok(table.len()))?,
                self.db.read::<Posts, _>(scope, |table| Ok(table.len()))?,
                self.db.read::<Notes, _>(scope, |table| Ok(table.len()))?,
                self.db.read::<Leaves, _>(scope, |table| Ok(table.len()))?,
            ])
        })
        .unwrap()
    }
    fn assert_people(&self, model: &BTreeMap<u64, PersonValue>) {
        let mut scores = model
            .iter()
            .map(|(&id, p)| (p.score, id))
            .collect::<Vec<_>>();
        scores.sort();
        assert_eq!(self.scores(), scores);
        let mut high = model
            .iter()
            .map(|(&id, p)| (Desc(p.score), id))
            .collect::<Vec<_>>();
        high.sort();
        assert_eq!(self.high_scores(), high);
        let mut names = model
            .iter()
            .map(|(&id, p)| (p.name, id))
            .collect::<Vec<_>>();
        names.sort();
        assert_eq!(self.names(), names);
        assert_eq!(self.counts()[0], model.len());
        for id in 0..=10 {
            assert_eq!(self.person(id), model.get(&id).copied());
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PersonValue {
    score: u32,
    name: Text<16>,
    note: u64,
}
impl From<&Person> for PersonValue {
    fn from(row: &Person) -> Self {
        Self {
            score: row.score,
            name: row.name,
            note: row.note,
        }
    }
}
fn person(score: u32, name: &str, note: u64) -> Person {
    Person {
        score,
        name: Text::new(name).unwrap(),
        note,
    }
}

#[test]
fn closed_catalog_covers_private_database_and_table_memories_once_per_type() {
    const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root_memory::Memory>();
    // Root + database + four table types. Two instances do not duplicate types.
    assert_eq!(CATALOG.module_count(), 6);
    let digest = CATALOG.digest(&[POLICY]);
    assert_ne!(digest, [0; 32]);
    assert_ne!(digest, CATALOG.digest(&[[0; 32]]));
}

#[test]
fn exact_ordered_unique_and_descending_indexes_follow_replacement() {
    let f = Fixture::new();
    f.write(|s| f.db.insert::<People>(s, 1, person(20, "alice", 0)))
        .unwrap();
    f.write(|s| f.db.insert::<People>(s, 2, person(10, "bob", 0)))
        .unwrap();
    f.write(|s| f.db.insert::<People>(s, 3, person(20, "carol", 0)))
        .unwrap();
    assert_eq!(f.scores(), [(10, 2), (20, 1), (20, 3)]);
    assert_eq!(
        f.high_scores(),
        [(Desc(20), 1), (Desc(20), 3), (Desc(10), 2)]
    );
    let before = (f.scores(), f.high_scores(), f.names());
    f.write(|s| f.db.replace::<People>(s, 1, person(20, "alice", 99)))
        .unwrap();
    assert_eq!((f.scores(), f.high_scores(), f.names()), before);
    assert_eq!(f.person(1).unwrap().note, 99);
    f.write(|s| f.db.replace::<People>(s, 1, person(5, "zoe", 100)))
        .unwrap();
    assert_eq!(f.scores(), [(5, 1), (10, 2), (20, 3)]);
    assert_eq!(
        f.names()
            .iter()
            .map(|(name, id)| (name.as_str(), *id))
            .collect::<Vec<_>>(),
        [("bob", 2), ("carol", 3), ("zoe", 1)]
    );
    assert_eq!(
        f.write(|s| f.db.remove::<People>(s, 2, Limits::default()))
            .unwrap(),
        1
    );
    assert_eq!(f.scores(), [(5, 1), (20, 3)]);
    assert_eq!(f.person(2), None);
}

#[test]
fn expected_rejections_leave_rows_and_all_indexes_unchanged() {
    let f = Fixture::new();
    f.write(|s| f.db.insert::<People>(s, 1, person(20, "alice", 7)))
        .unwrap();
    f.write(|s| f.db.insert::<People>(s, 2, person(10, "bob", 8)))
        .unwrap();
    let before = (
        f.person(1),
        f.person(2),
        f.scores(),
        f.high_scores(),
        f.names(),
    );
    assert_eq!(
        f.write(|s| f.db.insert::<People>(s, 1, person(99, "other", 0))),
        Err(Error::DuplicatePrimary)
    );
    assert_eq!(
        f.write(|s| f.db.replace::<People>(s, 7, person(99, "other", 0))),
        Err(Error::MissingRow)
    );
    assert_eq!(
        f.write(|s| f.db.insert::<People>(s, 3, person(99, "bob", 0))),
        Err(Error::Unique { index: 2 })
    );
    assert_eq!(
        f.write(|s| f.db.replace::<People>(s, 1, person(99, "bob", 0))),
        Err(Error::Unique { index: 2 })
    );
    assert_eq!(
        f.write(|s| f.db.replace::<People>(s, 1, person(1001, "other", 0))),
        Err(Error::InvalidKey)
    );
    assert_eq!(
        (
            f.person(1),
            f.person(2),
            f.scores(),
            f.high_scores(),
            f.names()
        ),
        before
    );
    assert_eq!(f.person(3), None);
    assert_eq!(
        f.write(|s| f.db.insert::<Posts>(s, 11, Post { person: 999 })),
        Err(Error::MissingParent { table: 0 })
    );
    assert_eq!(f.counts(), [2, 0, 0, 0]);
    // A later successful write proves ordinary rejections did not poison state.
    f.write(|s| f.db.insert::<Posts>(s, 11, Post { person: 1 }))
        .unwrap();
    assert_eq!(f.counts(), [2, 1, 0, 0]);
}

#[test]
fn index_bounds_and_pagination_preserve_equal_key_ties() {
    let f = Fixture::new();
    for id in 0..6 {
        f.write(|s| {
            f.db.insert::<People>(s, id, person((id / 2) as u32, &format!("p{id}"), 0))
        })
        .unwrap();
    }
    let pages = f
        .read(|scope| {
            f.db.read::<People, _>(scope, |table| {
                let index = table.index::<ByScore>();
                let mut page = [(0, 0); 2];
                let count = index.scan((Included(1), Included(2)), None, &mut page)?;
                assert_eq!(count, 2);
                assert_eq!(page, [(1, 2), (1, 3)]);
                let mut second = [(0, 0); 2];
                assert_eq!(
                    index.scan((Included(1), Included(2)), Some(page[1]), &mut second)?,
                    2
                );
                assert_eq!(second, [(2, 4), (2, 5)]);
                assert_eq!(
                    index.scan((Included(1), Included(2)), Some(second[1]), &mut page)?,
                    0
                );
                assert_eq!(index.scan((Excluded(1), Excluded(2)), None, &mut page)?, 0);
                assert_eq!(index.scan((Included(2), Included(1)), None, &mut page)?, 0);
                assert_eq!(index.scan((Unbounded, Unbounded), None, &mut [])?, 0);
                Ok(second)
            })
        })
        .unwrap();
    assert_eq!(pages, [(2, 4), (2, 5)]);
}

fn diamond(f: &Fixture, lock_person: Option<u64>) {
    f.write(|s| {
        f.db.insert::<People>(s, 1, person(20, "alice", 0))?;
        f.db.insert::<People>(s, 2, person(10, "bob", 0))?;
        f.db.insert::<Posts>(s, 11, Post { person: 1 })?;
        f.db.insert::<Notes>(s, 21, Note { person: 1 })?;
        f.db.insert::<Leaves>(
            s,
            31,
            Leaf {
                post: 11,
                note: 21,
                lock_person: lock_person.into(),
            },
        )?;
        Ok(())
    })
    .unwrap();
}

#[test]
fn cascade_diamond_deletes_shared_dependent_once_and_keeps_other_root() {
    let f = Fixture::new();
    diamond(&f, None);
    assert_eq!(f.counts(), [2, 1, 1, 1]);
    assert_eq!(
        f.write(|s| f.db.remove::<People>(s, 1, Limits::default()))
            .unwrap(),
        4
    );
    assert_eq!(f.counts(), [1, 0, 0, 0]);
    assert_eq!(f.person(1), None);
    assert_eq!(f.person(2).unwrap().name.as_str(), "bob");
    assert_eq!(f.scores(), [(10, 2)]);
}

#[test]
fn restriction_and_each_plan_limit_refuse_before_any_destructive_change() {
    let f = Fixture::new();
    diamond(&f, Some(1));
    let before = (f.counts(), f.scores(), f.names());
    // Restrict applies even when that leaf is also reachable by cascade.
    assert_eq!(
        f.write(|s| f.db.remove::<People>(s, 1, Limits::default())),
        Err(Error::Restricted { table: 3 })
    );
    assert_eq!((f.counts(), f.scores(), f.names()), before);
    f.write(|s| {
        f.db.replace::<Leaves>(
            s,
            31,
            Leaf {
                post: 11,
                note: 21,
                lock_person: NullablePerson::Absent,
            },
        )
    })
    .unwrap();
    for limits in [
        Limits {
            rows: 3,
            ..Limits::default()
        },
        Limits {
            edges: 1,
            ..Limits::default()
        },
        Limits {
            bytes: 1,
            ..Limits::default()
        },
    ] {
        assert_eq!(
            f.write(|s| f.db.remove::<People>(s, 1, limits)),
            Err(Error::Limit)
        );
        assert_eq!((f.counts(), f.scores(), f.names()), before);
    }
    assert_eq!(
        f.write(|s| f.db.remove::<People>(s, 1, Limits::default()))
            .unwrap(),
        4
    );
    assert_eq!(f.counts(), [1, 0, 0, 0]);
}

#[test]
fn nullable_and_retargeted_foreign_indexes_follow_current_row_only() {
    let f = Fixture::new();
    diamond(&f, None);
    f.write(|s| f.db.replace::<Posts>(s, 11, Post { person: 2 }))
        .unwrap();
    assert_eq!(
        f.write(|s| f.db.replace::<Posts>(s, 11, Post { person: 999 })),
        Err(Error::MissingParent { table: 0 })
    );
    // The failed retarget leaves person 2's reverse edge intact.
    assert_eq!(
        f.write(|s| f.db.remove::<People>(s, 1, Limits::default()))
            .unwrap(),
        3
    );
    assert_eq!(f.counts(), [1, 1, 0, 0]);
    assert_eq!(
        f.write(|s| f.db.remove::<People>(s, 2, Limits::default()))
            .unwrap(),
        2
    );
    assert_eq!(f.counts(), [0, 0, 0, 0]);
}

#[test]
fn complete_domain_clear_is_bounded_and_includes_restricting_rows() {
    let f = Fixture::new();
    diamond(&f, Some(1));
    assert_eq!(
        f.write(|s| f.db.clear_all(
            s,
            Limits {
                rows: 4,
                ..Limits::default()
            }
        )),
        Err(Error::Limit)
    );
    assert_eq!(f.counts(), [2, 1, 1, 1]);
    assert_eq!(
        f.write(|s| f.db.clear_all(s, Limits::default())).unwrap(),
        5
    );
    assert_eq!(f.counts(), [0, 0, 0, 0]);
    assert_eq!(f.scores(), []);
    assert_eq!(f.names(), []);
    f.write(|s| f.db.insert::<People>(s, 1, person(99, "alice", 7)))
        .unwrap();
    assert_eq!(f.scores(), [(99, 1)]);
}

#[test]
fn independent_database_instances_and_cloned_services_keep_ownership_separate() {
    let f = Fixture::new();
    let alias = f.db.clone();
    f.write(|s| alias.insert::<People>(s, 1, person(1, "same", 0)))
        .unwrap();
    f.write(|s| f.other.insert::<People>(s, 1, person(90, "same", 9)))
        .unwrap();
    f.write(|s| f.other.insert::<Posts>(s, 11, Post { person: 1 }))
        .unwrap();
    assert_eq!(
        f.write(|s| f.db.remove::<People>(s, 1, Limits::default()))
            .unwrap(),
        1
    );
    assert_eq!(f.counts(), [0, 0, 0, 0]);
    let other = f
        .read(|scope| {
            f.other.read::<People, _>(scope, |table| {
                table.with_row(1, |row| row.map(PersonValue::from))
            })
        })
        .unwrap()
        .unwrap();
    assert_eq!(other.score, 90);
    assert_eq!(
        f.read(|scope| f.other.read::<Posts, _>(scope, |table| Ok(table.len())))
            .unwrap(),
        1
    );
}

#[test]
fn a_query_read_gate_rejects_reentrant_writes_without_changes() {
    let f = Fixture::new();
    f.write(|s| f.db.insert::<People>(s, 1, person(20, "alice", 0)))
        .unwrap();
    f.write(|scope| {
        f.db.read::<People, _>(scope, |table| {
            assert_eq!(table.len(), 1);
            assert_eq!(
                f.db.insert::<People>(scope, 2, person(1, "bob", 0)),
                Err(Error::Store(cdk_rsx_store::Error::Borrowed))
            );
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(f.scores(), [(20, 1)]);
    f.write(|s| f.db.insert::<People>(s, 2, person(1, "bob", 0)))
        .unwrap();
    assert_eq!(f.scores(), [(1, 2), (20, 1)]);
}

#[test]
fn mixed_crud_matches_independent_primary_and_secondary_model_after_every_step() {
    let f = Fixture::new();
    let mut model = BTreeMap::<u64, PersonValue>::new();
    for step in 0..96u64 {
        let id = (step * 7) % 9;
        let score = ((step * 11) % 31) as u32;
        let name = Text::<16>::new(&format!("n{}", step % 5)).unwrap();
        let value = PersonValue {
            score,
            name,
            note: step,
        };
        let row = || Person {
            score,
            name,
            note: step,
        };
        match step % 4 {
            0 => {
                let expected = if model.contains_key(&id) {
                    Err(Error::DuplicatePrimary)
                } else if model.values().any(|p| p.name == name) {
                    Err(Error::Unique { index: 2 })
                } else {
                    Ok(())
                };
                assert_eq!(
                    f.write(|s| f.db.insert::<People>(s, id, row())),
                    expected,
                    "step {step}"
                );
                if expected.is_ok() {
                    model.insert(id, value);
                }
            }
            1 | 2 => {
                let expected = if !model.contains_key(&id) {
                    Err(Error::MissingRow)
                } else if model
                    .iter()
                    .any(|(&other, p)| other != id && p.name == name)
                {
                    Err(Error::Unique { index: 2 })
                } else {
                    Ok(())
                };
                assert_eq!(
                    f.write(|s| f.db.replace::<People>(s, id, row())),
                    expected,
                    "step {step}"
                );
                if expected.is_ok() {
                    model.insert(id, value);
                }
            }
            _ => {
                let expected = if model.contains_key(&id) {
                    Ok(1)
                } else {
                    Err(Error::MissingRow)
                };
                assert_eq!(
                    f.write(|s| f.db.remove::<People>(s, id, Limits::default())),
                    expected,
                    "step {step}"
                );
                if expected.is_ok() {
                    model.remove(&id);
                }
            }
        }
        f.assert_people(&model);
    }
}

#[test]
fn primary_key_ranges_are_bounded_and_handle_extreme_exclusions() {
    let f = Fixture::new();
    f.read(|scope| {
        f.db.read::<People, _>(scope, |table| {
            assert_eq!(
                table.scan_keys((Unbounded, Unbounded), None, &mut [0; 3])?,
                0
            );
            Ok(())
        })
    })
    .unwrap();
    for (id, name) in [(0, "minimum"), (1, "middle"), (u64::MAX, "maximum")] {
        f.write(|scope| f.db.insert::<People>(scope, id, person(10, name, id)))
            .unwrap();
    }
    f.read(|scope| {
        f.db.read::<People, _>(scope, |table| {
            let mut keys = [99; 4];
            assert_eq!(table.scan_keys((Unbounded, Unbounded), None, &mut keys)?, 3);
            assert_eq!(keys, [0, 1, u64::MAX, 99]);
            assert_eq!(
                table.scan_keys((Included(1), Included(u64::MAX)), None, &mut keys)?,
                2
            );
            assert_eq!(&keys[..2], &[1, u64::MAX]);
            assert_eq!(
                table.scan_keys((Unbounded, Unbounded), Some(u64::MAX), &mut keys)?,
                0
            );
            assert_eq!(
                table.scan_keys((Excluded(u64::MAX), Unbounded), None, &mut keys)?,
                0
            );
            assert_eq!(
                table.scan_keys((Unbounded, Excluded(0)), None, &mut keys)?,
                0
            );
            assert_eq!(
                table.scan_keys((Included(u64::MAX), Included(0)), None, &mut keys)?,
                0
            );
            assert_eq!(
                table.scan_keys((Included(1), Excluded(1)), None, &mut keys)?,
                0
            );
            assert_eq!(table.scan_keys((Unbounded, Unbounded), None, &mut [])?, 0);
            let mut one = [99];
            assert_eq!(table.scan_keys((Unbounded, Unbounded), None, &mut one)?, 1);
            assert_eq!(one, [0]);
            assert_eq!(
                table.scan_keys((Unbounded, Unbounded), Some(0), &mut one)?,
                1
            );
            assert_eq!(one, [1]);
            assert_eq!(
                table.scan_keys((Unbounded, Unbounded), Some(1), &mut one)?,
                1
            );
            assert_eq!(one, [u64::MAX]);
            assert_eq!(
                table.scan_keys((Unbounded, Included(1)), Some(1), &mut one)?,
                0
            );
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(f.person(1).unwrap().name.as_str(), "middle");
}

#[test]
fn primary_row_visits_seek_limit_and_preserve_nested_read_access() {
    let f = Fixture::new();
    for (id, name, score) in [
        (0, "minimum", 30),
        (1, "middle", 20),
        (u64::MAX, "maximum", 10),
    ] {
        f.write(|scope| f.db.insert::<People>(scope, id, person(score, name, id)))
            .unwrap();
    }
    let mut seen = Vec::new();
    assert_eq!(
        f.write(|scope| f.db.read::<People, _>(scope, |table| {
            table.visit_rows((Unbounded, Unbounded), None, 2, |id, row| {
                let last = f.db.read::<People, _>(scope, |nested| {
                    nested.with_row(u64::MAX, |row| row.unwrap().score)
                })?;
                assert_eq!(last, 10);
                assert_eq!(
                    f.db.replace::<People>(scope, id, person(99, "forbidden", 0)),
                    Err(Error::Store(cdk_rsx_store::Error::Borrowed))
                );
                seen.push((id, row.score));
                Ok(())
            })
        }))
        .unwrap(),
        2
    );
    assert_eq!(seen, [(0, 30), (1, 20)]);
    f.read(|scope| {
        f.db.read::<People, _>(scope, |table| {
            seen.clear();
            assert_eq!(
                table.visit_rows((Included(1), Included(u64::MAX)), Some(1), 1, |id, row| {
                    seen.push((id, row.score));
                    Ok(())
                })?,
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
                        "empty row scan visited"
                    ))?,
                    0
                );
            }
            seen.clear();
            assert_eq!(
                table.visit_rows((Unbounded, Unbounded), None, 3, |id, row| {
                    seen.push((id, row.score));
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
        })
    })
    .unwrap();
    assert_eq!(f.scores(), [(10, u64::MAX), (20, 1), (30, 0)]);
}

#[test]
fn leaf_removal_preserves_exact_budget_and_missing_precedence() {
    let charge = 2 * core::mem::size_of::<cdk_rsx_ashroot::RowId<u64>>();
    for effects in [false, true] {
        let f = Fixture::new();
        diamond(&f, Some(1));
        let remove = |id, limits| {
            f.write(|scope| {
                if effects {
                    f.db.remove_with_effects::<Leaves>(scope, id, limits)
                        .map(|outcome| outcome.deleted)
                } else {
                    f.db.remove::<Leaves>(scope, id, limits)
                }
            })
        };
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
            assert_eq!(remove(31, limits), Err(Error::Limit));
            assert_eq!(remove(999, limits), Err(Error::Limit));
        }
        for bytes in [1, charge - 1] {
            let limits = Limits {
                rows: 1,
                edges: 1,
                bytes,
            };
            assert_eq!(remove(999, limits), Err(Error::MissingRow));
            assert_eq!(remove(31, limits), Err(Error::Limit));
        }
        assert_eq!(f.counts(), [2, 1, 1, 1]);
        assert_eq!(
            remove(
                31,
                Limits {
                    rows: 1,
                    edges: 1,
                    bytes: charge
                }
            ),
            Ok(1)
        );
        assert_eq!(f.counts(), [2, 1, 1, 0]);
        // Removing this leaf also removes its outgoing Restrict edge.
        assert_eq!(
            f.write(|scope| f.db.remove::<People>(scope, 1, Limits::default())),
            Ok(3)
        );
        assert_eq!(f.counts(), [1, 0, 0, 0]);
    }
}

#[test]
fn fused_factories_preserve_refusal_order_and_can_read_another_owner() {
    let f = Fixture::new();
    f.write(|scope| {
        f.db.insert::<People>(scope, 1, person(10, "alice", 1))?;
        f.db.insert::<People>(scope, 2, person(20, "bob", 2))?;
        f.other.insert::<People>(scope, 9, person(9, "other", 90))
    })
    .unwrap();
    let calls = std::cell::Cell::new(0);
    f.write(|scope| {
        assert_eq!(
            f.db.update_with::<People>(scope, 999, |_| {
                calls.set(calls.get() + 1);
                Err(Error::InvalidKey)
            }),
            Err(Error::MissingRow)
        );
        assert_eq!(calls.get(), 0);
        assert_eq!(
            f.db.update_with::<People>(scope, 1, |_| {
                calls.set(calls.get() + 1);
                Err(Error::InvalidKey)
            }),
            Err(Error::InvalidKey)
        );
        assert_eq!(calls.get(), 1);
        f.db.update_with::<People>(scope, 1, |old| {
            calls.set(calls.get() + 1);
            let note = f
                .other
                .with_row::<People, _>(scope, 9, |row| row.map(|row| row.note))?
                .ok_or(Error::MissingRow)?;
            Ok(Person {
                score: old.score + 1,
                name: old.name,
                note,
            })
        })
    })
    .unwrap();
    assert_eq!(calls.get(), 2);
    assert_eq!(
        f.person(1),
        Some(PersonValue {
            score: 11,
            name: Text::new("alice").unwrap(),
            note: 90
        })
    );
    let before = (f.person(1), f.scores(), f.high_scores(), f.names());
    assert_eq!(
        f.write(|scope| f
            .db
            .update_with::<People>(scope, 1, |_| Ok(person(30, "bob", 0)))),
        Err(Error::Unique { index: 2 })
    );
    assert_eq!(
        (f.person(1), f.scores(), f.high_scores(), f.names()),
        before
    );
}

#[test]
fn fused_cross_table_foreign_updates_preserve_reverse_edges() {
    let f = Fixture::new();
    f.write(|scope| {
        f.db.insert::<People>(scope, 1, person(10, "alice", 0))?;
        f.db.insert::<People>(scope, 2, person(20, "bob", 0))?;
        f.db.insert::<Posts>(scope, 11, Post { person: 1 })?;
        f.db.update_with::<Posts>(scope, 11, |old| {
            assert_eq!(old.person, 1);
            Ok(Post { person: 2 })
        })?;
        assert_eq!(
            f.db.update_with::<Posts>(scope, 11, |_| Ok(Post { person: 999 })),
            Err(Error::MissingParent { table: 0 })
        );
        Ok(())
    })
    .unwrap();
    assert_eq!(
        f.write(|scope| f.db.remove::<People>(scope, 1, Limits::default())),
        Ok(1)
    );
    assert_eq!(f.counts(), [1, 1, 0, 0]);
    assert_eq!(
        f.write(|scope| f.db.remove::<People>(scope, 2, Limits::default())),
        Ok(2)
    );
    assert_eq!(f.counts(), [0, 0, 0, 0]);
}

mod self_foreign {
    use super::*;
    #[derive(NyxusData)]
    struct Node {
        parent: NullablePerson,
    }
    struct Nodes;
    struct NodesApp;
    struct Parent;
    // SAFETY: immutable native rows, pure nullable IDs and the standard index.
    unsafe impl TableSpec for Nodes {
        type Key = u64;
        type Row = Node;
        type Backend = Nyxus;
        type Position = I0;
        type Indexes = cdk_rsx_ashroot::list![Foreign<Parent,Nodes,Cascade>];
        const POLICY: [u8; 32] = POLICY;
    }
    impl Projection<Nodes> for Parent {
        type Key = u64;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Node) -> Result<Option<u64>> {
            Ok(row.parent.get())
        }
    }
    impl DatabaseSpec for NodesApp {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![Nodes];
        const POLICY: [u8; 32] = POLICY;
    }
    mod root {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner=crate::self_foreign::root,data=(),dependencies=[POLICY];
            pub(super) struct Memory;
            pub struct Children { db:cdk_rsx_ashroot::Memory<NodesApp> }
        }
        pub(super) fn install() -> (Actor<Memory>, Database<NodesApp>) {
            let actor = cdk_rsx_store::Store::default()
                .install(&KEY, |scope| {
                    let root = scope.create(&KEY, ())?;
                    root.reference().children(scope, &KEY)?.db.attach(
                        scope,
                        Database::<NodesApp>::create(scope, &Resources::default()).unwrap(),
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
    #[test]
    fn check_inserts_follows_scalar_order_for_same_table_parents() {
        let (actor, db) = root::install();
        actor
            .with(|scope, _| {
                let node = |parent: u64| Node {
                    parent: Some(parent).into(),
                };
                let mut rows = [(2, node(3)), (3, node(3))];
                assert_eq!(
                    db.check_inserts::<Nodes>(scope, &rows, 2),
                    Err(Error::MissingParent { table: 0 })
                );
                rows.reverse();
                db.check_inserts::<Nodes>(scope, &rows, 2).unwrap();
                for (id, value) in rows {
                    db.insert::<Nodes>(scope, id, value).unwrap();
                }
                db.check_inserts::<Nodes>(scope, &[(1, node(2))], 1)
                    .unwrap();
                assert_eq!(db.remove::<Nodes>(scope, 3, Limits::default()).unwrap(), 2);
                Ok(())
            })
            .unwrap();
    }
    #[test]
    fn same_table_parent_reads_keep_two_phase_mutation_and_graph_deletion() {
        let (actor, db) = root::install();
        actor
            .with(|scope, _| {
                db.insert::<Nodes>(
                    scope,
                    1,
                    Node {
                        parent: Some(1).into(),
                    },
                )
                .unwrap();
                db.insert::<Nodes>(
                    scope,
                    2,
                    Node {
                        parent: Some(1).into(),
                    },
                )
                .unwrap();
                assert_eq!(
                    db.update_with::<Nodes>(scope, 2, |_| Ok(Node {
                        parent: Some(999).into()
                    })),
                    Err(Error::MissingParent { table: 0 })
                );
                db.insert::<Nodes>(
                    scope,
                    3,
                    Node {
                        parent: Some(2).into(),
                    },
                )
                .unwrap();
                db.update_with::<Nodes>(scope, 1, |old| {
                    assert_eq!(old.parent.get(), Some(1));
                    Ok(Node {
                        parent: Some(3).into(),
                    })
                })
                .unwrap();
                assert_eq!(
                    db.remove_with_effects::<Nodes>(scope, 1, Limits::default())
                        .unwrap(),
                    cdk_rsx_ashroot::RemoveOutcome {
                        deleted: 3,
                        nullified: 0
                    }
                );
                assert!(!db.contains_key::<Nodes>(scope, 2).unwrap());
                assert!(!db.contains_key::<Nodes>(scope, 3).unwrap());
                Ok(())
            })
            .unwrap();
    }
}

#[test]
fn bulk_leaf_clear_keeps_parents_and_rebuilds_outgoing_indexes_on_reuse() {
    let f = Fixture::new();
    diamond(&f, Some(1));
    let charge = 2 * core::mem::size_of::<cdk_rsx_ashroot::RowId<u64>>();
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
        Limits {
            bytes: charge - 1,
            ..Limits::default()
        },
    ] {
        assert_eq!(
            f.write(|scope| f.db.clear_table::<Leaves>(scope, limits)),
            Err(Error::Limit)
        );
        assert_eq!(f.counts(), [2, 1, 1, 1]);
    }
    let exact = Limits {
        rows: 1,
        edges: 1,
        bytes: charge,
    };
    assert_eq!(
        f.write(|scope| f.db.clear_table::<Leaves>(scope, exact))
            .unwrap(),
        cdk_rsx_ashroot::RemoveOutcome {
            deleted: 1,
            nullified: 0
        }
    );
    assert_eq!(f.counts(), [2, 1, 1, 0]);
    f.read(|scope| {
        f.db.read::<Leaves, _>(scope, |table| {
            assert_eq!(table.index::<LeafPost>().len(), 0);
            assert_eq!(table.index::<LeafNote>().len(), 0);
            assert_eq!(table.index::<LeafLock>().len(), 0);
            Ok(())
        })
    })
    .unwrap();
    f.write(|scope| {
        f.db.insert::<Leaves>(
            scope,
            31,
            Leaf {
                post: 11,
                note: 21,
                lock_person: Some(1).into(),
            },
        )?;
        f.db.read::<Leaves, _>(scope, |table| {
            assert_eq!(table.index::<LeafPost>().first(11), Some(31));
            assert_eq!(table.index::<LeafLock>().first(1), Some(31));
            Ok(())
        })?;
        f.db.clear_table::<Leaves>(scope, exact)?;
        assert_eq!(
            f.db.clear_table::<Leaves>(
                scope,
                Limits {
                    rows: 1,
                    edges: 1,
                    bytes: 1
                }
            )?,
            cdk_rsx_ashroot::RemoveOutcome::default()
        );
        Ok(())
    })
    .unwrap();
    assert_eq!(
        f.write(|scope| f.db.remove::<People>(scope, 1, Limits::default())),
        Ok(3)
    );
    assert_eq!(f.counts(), [1, 0, 0, 0]);
}

#[test]
fn table_clear_with_incoming_references_keeps_graph_policies() {
    let f = Fixture::new();
    diamond(&f, Some(1));
    assert_eq!(
        f.write(|scope| f.db.clear_table::<People>(scope, Limits::default())),
        Err(Error::Restricted { table: 3 })
    );
    assert_eq!(f.counts(), [2, 1, 1, 1]);
    f.write(|scope| {
        f.db.replace::<Leaves>(
            scope,
            31,
            Leaf {
                post: 11,
                note: 21,
                lock_person: None.into(),
            },
        )
    })
    .unwrap();
    assert_eq!(
        f.write(|scope| f.db.clear_table::<People>(scope, Limits::default()))
            .unwrap(),
        cdk_rsx_ashroot::RemoveOutcome {
            deleted: 5,
            nullified: 0
        }
    );
    assert_eq!(f.counts(), [0, 0, 0, 0]);
}

#[test]
fn table_clear_preserves_enumeration_and_write_loan_error_order() {
    let f = Fixture::new();
    diamond(&f, None);
    f.write(|scope| {
        f.db.read::<Leaves, _>(scope, |_table| {
            assert_eq!(
                f.db.clear_table::<Leaves>(
                    scope,
                    Limits {
                        rows: 0,
                        ..Limits::default()
                    }
                ),
                Err(Error::Limit)
            );
            let positive_short = 2 * core::mem::size_of::<cdk_rsx_ashroot::RowId<u64>>() - 1;
            assert_eq!(
                f.db.clear_table::<Leaves>(
                    scope,
                    Limits {
                        bytes: positive_short,
                        ..Limits::default()
                    }
                ),
                Err(Error::Store(cdk_rsx_store::Error::Borrowed))
            );
            Ok(())
        })
    })
    .unwrap();
    assert_eq!(f.counts(), [2, 1, 1, 1]);
}

#[cfg(feature = "minima")]
mod shared_workspace {
    use super::*;
    use cdk_rsx_ashroot::backend::Minima;
    struct Numbers;
    struct NumbersApp;
    // SAFETY: resource-free scalar rows, no indexes or hidden aliases.
    unsafe impl TableSpec for Numbers {
        type Key = u64;
        type Row = u64;
        type Backend = Minima;
        type Position = I0;
        type Indexes = cdk_rsx_ashroot::list![];
        const POLICY: [u8; 32] = POLICY;
    }
    impl DatabaseSpec for NumbersApp {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![Numbers];
        const POLICY: [u8; 32] = POLICY;
    }
    mod root {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner=crate::shared_workspace::root,data=(),dependencies=[POLICY];
            pub(super) struct Memory;
            pub struct Children { left:cdk_rsx_ashroot::Memory<NumbersApp>,right:cdk_rsx_ashroot::Memory<NumbersApp> }
        }
        pub(super) fn install() -> (Actor<Memory>, Database<NumbersApp>, Database<NumbersApp>) {
            let arena =
                cdk_rsx_engine_minima::Arena::format(cdk_rsx_platform::memory::VecMemory::new())
                    .unwrap();
            let resources = Resources::minima(
                arena.root(),
                std::rc::Rc::new(std::cell::RefCell::new(arena)),
            )
            .unwrap();
            let actor = cdk_rsx_store::Store::default()
                .install(&KEY, |scope| {
                    let root = scope.create(&KEY, ())?;
                    let children = root.reference().children(scope, &KEY)?;
                    children.left.attach(
                        scope,
                        Database::<NumbersApp>::create(scope, &resources).unwrap(),
                    )?;
                    children.right.attach(
                        scope,
                        Database::<NumbersApp>::create(scope, &resources).unwrap(),
                    )?;
                    Ok(root)
                })
                .unwrap();
            let (left, right) = actor
                .read(|scope, root| {
                    let children = root.children(scope, &KEY)?;
                    Ok((
                        Database::bind(
                            scope,
                            children.left.reference(scope)?.unwrap(),
                            resources.clone(),
                        )
                        .unwrap(),
                        Database::bind(scope, children.right.reference(scope)?.unwrap(), resources)
                            .unwrap(),
                    ))
                })
                .unwrap();
            (actor, left, right)
        }
    }
    #[test]
    fn batch_producer_can_read_another_database_sharing_its_workspace() {
        let (actor, db, other) = root::install();
        actor
            .with(|scope, _| {
                other.insert::<Numbers>(scope, 7, 70).unwrap();
                let calls = std::cell::Cell::new(0);
                let mut rows = (1..=3).map(|id| {
                    calls.set(calls.get() + 1);
                    let value = other
                        .with_row::<Numbers, _>(scope, 7, |row| row.copied())
                        .unwrap()
                        .unwrap();
                    (id, value + id)
                });
                assert_eq!(
                    db.insert_many::<Numbers, _>(scope, &mut rows, 0)
                        .unwrap()
                        .len(),
                    0
                );
                assert_eq!(calls.get(), 0);
                assert_eq!(
                    db.insert_many::<Numbers, _>(scope, &mut rows, 2)
                        .unwrap()
                        .inserted,
                    2
                );
                assert_eq!(calls.get(), 2);
                assert_eq!(rows.next(), Some((3, 73)));
                let mut rows = [4, 4, 5].into_iter().map(|id| {
                    let value = other
                        .with_row::<Numbers, _>(scope, 7, |row| row.copied())
                        .unwrap()
                        .unwrap();
                    (id, value + id)
                });
                let error = db
                    .insert_many::<Numbers, _>(scope, &mut rows, 3)
                    .unwrap_err();
                assert_eq!(error.completed.inserted, 1);
                assert_eq!(error.key, Some(4));
                assert_eq!(error.error, Error::DuplicatePrimary);
                assert_eq!(rows.next(), Some((5, 75)));
                db.read::<Numbers, _>(scope, |table| {
                    assert_eq!(table.len(), 3);
                    assert_eq!(table.with_row(2, |row| row.copied())?, Some(72));
                    Ok(())
                })
                .unwrap();
                Ok(())
            })
            .unwrap();
    }
}
