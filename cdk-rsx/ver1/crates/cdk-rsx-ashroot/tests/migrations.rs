//! Owner-local migration through actual private database/table module trees.
//! Native panic tests establish quarantine, not IC rollback.
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features)]

use cdk_rsx_ashroot::{
    Cascade, Database, DatabaseSpec, Error, Foreign, I0, I1, I2, I3, Limits, Ordered, Projection,
    Restrict, Result, TableSpec, Text, Unique,
    backend::{Nyxus, Resources},
    migration::{self, NativeValues, Recode, Reindex, Seed, Sink, TableSink},
};
use cdk_rsx_collections::nyxus::String as NativeString;
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_store::{Actor, Store};
use core::ops::Bound::Unbounded;
use std::{
    cell::{Cell, RefCell},
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
};

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "ashroot-native-migration-integration-v1",
    &[include_str!("migrations.rs")],
);

// No Clone on owning rows: Reindex must move the existing primary allocation.
#[derive(NyxusData)]
struct Person {
    score: u32,
    name: Text<16>,
    payload: NativeString,
}
#[derive(NyxusData)]
struct PersonV2 {
    points: u64,
    name: Text<16>,
    payload: NativeString,
    revision: u32,
}
// Explicit scalar tag avoids relying on a native Option representation.
#[derive(NyxusData)]
struct Post {
    parent: u64,
    linked: bool,
}
#[derive(NyxusData)]
struct PostV2 {
    owner: u64,
    active: bool,
    tag: u64,
    added: u32,
}
#[derive(NyxusData)]
struct Tag {
    value: u32,
}

// Diagnostic events observe ordering only; validity and projections depend on
// the candidate row alone. Owning rows intentionally remain non-Clone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NativeEvent {
    Convert(u32),
    Validate(u64),
    Project(u64),
}
thread_local! { static NATIVE_EVENTS: RefCell<Vec<NativeEvent>> = const { RefCell::new(Vec::new()) }; }
fn event(value: NativeEvent) {
    NATIVE_EVENTS.with_borrow_mut(|events| events.push(value));
}
fn native_events() -> Vec<NativeEvent> {
    NATIVE_EVENTS.with_borrow_mut(core::mem::take)
}
struct FusedPeople;
struct FusedPoints;
struct Fused;
// SAFETY: the same admitted immutable owning row as the existing converter;
// validation/projection decisions depend only on the row. POLICY includes this file.
unsafe impl TableSpec for FusedPeople {
    type Key = u64;
    type Row = PersonV2;
    type Backend = Nyxus;
    type Indexes = cdk_rsx_ashroot::list![Unique<FusedPoints>];
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn validate(row: &PersonV2) -> Result<()> {
        event(NativeEvent::Validate(row.points));
        if row.points == u64::MAX {
            Err(Error::InvalidKey)
        } else {
            Ok(())
        }
    }
}
impl Projection<FusedPeople> for FusedPoints {
    type Key = u64;
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &PersonV2) -> Result<Option<u64>> {
        event(NativeEvent::Project(row.points));
        Ok(Some(row.points))
    }
}
impl DatabaseSpec for Fused {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![FusedPeople];
    const POLICY: [u8; 32] = POLICY;
}

struct OldPeople;
struct OldPosts;
struct IndexedPeople;
struct IndexedPosts;
struct RecodedPeople;
struct RecodedPosts;
struct ConflictingPeople;
struct ConflictingPosts;
struct Original;
struct Indexed;
struct Recoded;
struct Conflicting;
struct EvolvedPeople;
struct EvolvedPosts;
struct Tags;
struct Audit;
struct DetachedPosts;
struct Evolved;
struct WithoutPeople;
struct SeedLeft;
struct SeedRight;
struct Seeded;

macro_rules! spec {
    ($table:ty, $row:ty, $position:ty, ($($indexes:ty),* $(,)?)) => {
        // SAFETY: rows own immutable scalar/text values with no mutable aliases;
        // all projections below are pure and this complete file is frozen.
        unsafe impl TableSpec for $table {
            type Key = u64;
            type Row = $row;
            type Backend = Nyxus;
            type Indexes = cdk_rsx_ashroot::list![$($indexes),*];
            type Position = $position;
            const POLICY: [u8; 32] = POLICY;
        }
    };
}
spec!(OldPeople, Person, I0, (Ordered<OldScore>,));
spec!(
    OldPosts,
    Post,
    I1,
    (Foreign<OldParent, OldPeople, Cascade>,)
);
spec!(
    IndexedPeople,
    Person,
    I0,
    (Ordered<TenScore>, Unique<IndexedName>)
);
spec!(
    IndexedPosts,
    Post,
    I1,
    (Foreign<IndexedParent, IndexedPeople, Cascade>,)
);
spec!(
    RecodedPeople,
    PersonV2,
    I0,
    (Ordered<Points>, Unique<RecodedName>)
);
spec!(
    RecodedPosts,
    Post,
    I1,
    (Foreign<RecodedParent, RecodedPeople, Cascade>,)
);
spec!(ConflictingPeople, Person, I0, (Unique<ConstantKey>,));
spec!(
    ConflictingPosts,
    Post,
    I1,
    (Foreign<ConflictingParent, ConflictingPeople, Cascade>,)
);

spec!(
    EvolvedPosts,
    PostV2,
    I0,
    (
        Foreign<NewPerson, EvolvedPeople, Restrict>,
        Foreign<NewTag, Tags, Restrict>
    )
);
spec!(Tags, Tag, I1, (Unique<TagValue>,));
spec!(EvolvedPeople, PersonV2, I2, (Unique<EvolvedName>,));
spec!(Audit, Tag, I3, ());
spec!(DetachedPosts, Post, I0, (Ordered<DetachedParent>,));
spec!(SeedLeft, Tag, I0, ());
spec!(SeedRight, Tag, I1, ());
impl DatabaseSpec for Seeded {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![SeedLeft, SeedRight];
    const POLICY: [u8; 32] = POLICY;
}
impl DatabaseSpec for Evolved {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![EvolvedPosts, Tags, EvolvedPeople, Audit];
    const POLICY: [u8; 32] = POLICY;
}
impl DatabaseSpec for WithoutPeople {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![DetachedPosts];
    const POLICY: [u8; 32] = POLICY;
}

macro_rules! database {
    ($database:ty, $people:ty, $posts:ty) => {
        impl DatabaseSpec for $database {
            type Key = u64;
            type Tables = cdk_rsx_ashroot::list![$people, $posts];
            const POLICY: [u8; 32] = POLICY;
        }
    };
}
database!(Original, OldPeople, OldPosts);
database!(Indexed, IndexedPeople, IndexedPosts);
database!(Recoded, RecodedPeople, RecodedPosts);
database!(Conflicting, ConflictingPeople, ConflictingPosts);

macro_rules! project {
    ($name:ident, $table:ty, $key:ty, $position:ty, $row:ident => $value:expr) => {
        struct $name;
        impl Projection<$table> for $name {
            type Key = $key;
            type Position = $position;
            const POLICY: [u8; 32] = POLICY;
            fn project($row: &<$table as TableSpec>::Row) -> Result<Option<$key>> {
                Ok($value)
            }
        }
    };
}
project!(OldScore, OldPeople, u32, I0, row => Some(row.score));
project!(TenScore, IndexedPeople, u32, I0, row => Some(row.score * 10));
project!(IndexedName, IndexedPeople, Text<16>, I1, row => Some(row.name));
project!(Points, RecodedPeople, u64, I0, row => Some(row.points));
project!(RecodedName, RecodedPeople, Text<16>, I1, row => Some(row.name));
project!(ConstantKey, ConflictingPeople, u8, I0, _row => Some(0));
project!(OldParent, OldPosts, u64, I0, row => row.linked.then_some(row.parent));
project!(IndexedParent, IndexedPosts, u64, I0, row => row.linked.then_some(row.parent));
project!(RecodedParent, RecodedPosts, u64, I0, row => row.linked.then_some(row.parent));
project!(ConflictingParent, ConflictingPosts, u64, I0, row => row.linked.then_some(row.parent));
project!(NewPerson, EvolvedPosts, u64, I0, row => row.active.then_some(row.owner));
project!(NewTag, EvolvedPosts, u64, I1, row => Some(row.tag));
project!(TagValue, Tags, u32, I0, row => Some(row.value));
project!(EvolvedName, EvolvedPeople, Text<16>, I0, row => Some(row.name));
project!(DetachedParent, DetachedPosts, u64, I0, row => Some(row.parent));

mod root {
    use super::*;
    pub mod v1 {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner = crate::root, data = (), dependencies = [POLICY];
            pub struct Memory;
            pub struct Children { pub(in crate::root) db: cdk_rsx_ashroot::Memory<Original> }
        }
    }
    pub mod fused {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner = crate::root, data = (), dependencies = [POLICY];
            pub struct Memory;
            pub struct Children { pub(in crate::root) db: cdk_rsx_ashroot::Memory<Fused> }
        }
    }
    pub fn native_values(
        actor: Actor<v1::Memory>,
        map: impl FnMut(Person) -> Result<PersonV2>,
    ) -> (Actor<fused::Memory>, Database<Fused>) {
        let actor = actor
            .upgrade(
                &v1::KEY,
                &fused::KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old.db.take(upgrade.scope())?.unwrap();
                    let target = migration::migrate::<Original, Fused, _>(
                        upgrade,
                        source,
                        &Resources::default(),
                        cdk_rsx_ashroot::mappers!(migration::from::<OldPeople, _>(NativeValues(
                            map
                        ))),
                        Limits::default(),
                    );
                    new.db.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap();
        let db = actor
            .read(|scope, root| {
                let reference = root
                    .children(scope, &fused::KEY)?
                    .db
                    .reference(scope)?
                    .unwrap();
                Ok(Database::bind(scope, reference, Resources::default()).unwrap())
            })
            .unwrap();
        (actor, db)
    }
    pub mod indexed {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner = crate::root, data = (), dependencies = [POLICY];
            pub struct Memory;
            pub struct Children { pub(in crate::root) db: cdk_rsx_ashroot::Memory<Indexed> }
        }
    }
    pub mod recoded {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner = crate::root, data = (), dependencies = [POLICY];
            pub struct Memory;
            pub struct Children { pub(in crate::root) db: cdk_rsx_ashroot::Memory<Recoded> }
        }
    }
    pub mod conflicting {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner = crate::root, data = (), dependencies = [POLICY];
            pub struct Memory;
            pub struct Children { pub(in crate::root) db: cdk_rsx_ashroot::Memory<Conflicting> }
        }
    }

    pub mod evolved {
        use super::*;
        cdk_rsx_store::module_memory! {owner=crate::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::root) db:cdk_rsx_ashroot::Memory<Evolved>}}
    }
    pub mod without_people {
        use super::*;
        cdk_rsx_store::module_memory! {owner=crate::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::root) db:cdk_rsx_ashroot::Memory<WithoutPeople>}}
    }
    pub mod seeded {
        use super::*;
        cdk_rsx_store::module_memory! {owner=crate::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::root) db:cdk_rsx_ashroot::Memory<Seeded>}}
    }
    pub fn seed_both<F, G>(
        actor: Actor<v1::Memory>,
        left: F,
        right: G,
        limits: Limits,
    ) -> Actor<seeded::Memory>
    where
        F: FnMut(&mut TableSink<'_, '_, SeedLeft>) -> Result<()>,
        G: FnMut(&mut TableSink<'_, '_, SeedRight>) -> Result<()>,
    {
        actor
            .upgrade(
                &v1::KEY,
                &seeded::KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old.db.take(upgrade.scope())?.unwrap();
                    let target = migration::migrate::<Original, Seeded, _>(
                        upgrade,
                        source,
                        &Resources::default(),
                        cdk_rsx_ashroot::mappers!(Seed(left), Seed(right)),
                        limits,
                    );
                    new.db.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap()
    }
    pub fn seed_then_map<F, G>(
        actor: Actor<v1::Memory>,
        left: F,
        right: G,
        limits: Limits,
    ) -> Actor<seeded::Memory>
    where
        F: FnMut(&mut TableSink<'_, '_, SeedLeft>) -> Result<()>,
        G: FnMut(&Post, &mut Sink<'_, '_, SeedRight>) -> Result<()>,
    {
        actor
            .upgrade(
                &v1::KEY,
                &seeded::KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old.db.take(upgrade.scope())?.unwrap();
                    let target = migration::migrate::<Original, Seeded, _>(
                        upgrade,
                        source,
                        &Resources::default(),
                        cdk_rsx_ashroot::mappers!(
                            Seed(left),
                            migration::from::<OldPosts, _>(Recode(right))
                        ),
                        limits,
                    );
                    new.db.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap()
    }
    pub fn seeded_db(actor: &Actor<seeded::Memory>) -> Database<Seeded> {
        actor
            .read(|scope, root| {
                let reference = root
                    .children(scope, &seeded::KEY)?
                    .db
                    .reference(scope)?
                    .unwrap();
                Ok(Database::bind(scope, reference, Resources::default()).unwrap())
            })
            .unwrap()
    }
    pub fn evolve(actor: Actor<v1::Memory>, valid_seed: bool) -> Actor<evolved::Memory> {
        actor
            .upgrade(
                &v1::KEY,
                &evolved::KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old.db.take(upgrade.scope())?.unwrap();
                    let target = migration::migrate::<Original, Evolved, _>(
                        upgrade,
                        source,
                        &Resources::default(),
                        cdk_rsx_ashroot::mappers!(
                            migration::from::<OldPosts, _>(Recode(
                                |row: &Post, sink: &mut Sink<'_, '_, EvolvedPosts>| sink.store(
                                    PostV2 {
                                        owner: row.parent,
                                        active: row.linked,
                                        tag: 77,
                                        added: 1
                                    }
                                )
                            )),
                            Seed(|sink: &mut TableSink<'_, '_, Tags>| sink
                                .store(if valid_seed { 77 } else { 78 }, Tag { value: 7 })),
                            migration::from::<OldPeople, _>(NativeValues(|row: Person| Ok(
                                PersonV2 {
                                    points: u64::from(row.score) * 100,
                                    name: row.name,
                                    payload: row.payload,
                                    revision: 3
                                }
                            ))),
                            migration::New
                        ),
                        Limits::default(),
                    );
                    new.db.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap()
    }
    pub fn evolved_db(actor: &Actor<evolved::Memory>) -> Database<Evolved> {
        actor
            .read(|scope, root| {
                let reference = root
                    .children(scope, &evolved::KEY)?
                    .db
                    .reference(scope)?
                    .unwrap();
                Ok(Database::bind(scope, reference, Resources::default()).unwrap())
            })
            .unwrap()
    }
    pub fn drop_people(actor: Actor<v1::Memory>) -> Actor<without_people::Memory> {
        actor
            .upgrade(
                &v1::KEY,
                &without_people::KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old.db.take(upgrade.scope())?.unwrap();
                    let target = migration::migrate::<Original, WithoutPeople, _>(
                        upgrade,
                        source,
                        &Resources::default(),
                        cdk_rsx_ashroot::mappers!(migration::from::<OldPosts, _>(Reindex)),
                        Limits::default(),
                    );
                    new.db.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap()
    }
    pub fn detached_posts_db(actor: &Actor<without_people::Memory>) -> Database<WithoutPeople> {
        actor
            .read(|scope, root| {
                let reference = root
                    .children(scope, &without_people::KEY)?
                    .db
                    .reference(scope)?
                    .unwrap();
                Ok(Database::bind(scope, reference, Resources::default()).unwrap())
            })
            .unwrap()
    }

    pub fn install() -> (Actor<v1::Memory>, Database<Original>) {
        let actor = Store::default()
            .install(&v1::KEY, |scope| {
                let root = scope.create(&v1::KEY, ())?;
                root.reference().children(scope, &v1::KEY)?.db.attach(
                    scope,
                    Database::<Original>::create(scope, &Resources::default()).unwrap(),
                )?;
                Ok(root)
            })
            .unwrap();
        let db = actor
            .read(|scope, root| {
                let reference = root
                    .children(scope, &v1::KEY)?
                    .db
                    .reference(scope)?
                    .unwrap();
                Ok(Database::bind(scope, reference, Resources::default()).unwrap())
            })
            .unwrap();
        (actor, db)
    }

    pub fn reindex(actor: Actor<v1::Memory>, limits: Limits) -> Actor<indexed::Memory> {
        actor
            .upgrade(
                &v1::KEY,
                &indexed::KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old.db.take(upgrade.scope())?.unwrap();
                    let target = migration::migrate::<Original, Indexed, _>(
                        upgrade,
                        source,
                        &Resources::default(),
                        cdk_rsx_ashroot::mappers!(
                            migration::from::<OldPeople, _>(Reindex),
                            migration::from::<OldPosts, _>(Reindex)
                        ),
                        limits,
                    );
                    new.db.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap()
    }

    pub fn recode<F, G>(
        actor: Actor<v1::Memory>,
        people: F,
        posts: G,
        limits: Limits,
    ) -> Actor<recoded::Memory>
    where
        F: FnMut(&Person, &mut Sink<'_, '_, RecodedPeople>) -> Result<()>,
        G: FnMut(&Post, &mut Sink<'_, '_, RecodedPosts>) -> Result<()>,
    {
        actor
            .upgrade(
                &v1::KEY,
                &recoded::KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old.db.take(upgrade.scope())?.unwrap();
                    let target = migration::migrate::<Original, Recoded, _>(
                        upgrade,
                        source,
                        &Resources::default(),
                        cdk_rsx_ashroot::mappers!(
                            migration::from::<OldPeople, _>(Recode(people)),
                            migration::from::<OldPosts, _>(Recode(posts))
                        ),
                        limits,
                    );
                    new.db.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap()
    }

    pub fn conflict(actor: Actor<v1::Memory>) -> Actor<conflicting::Memory> {
        actor
            .upgrade(
                &v1::KEY,
                &conflicting::KEY,
                |_, ()| Ok(()),
                |upgrade, old, new| {
                    let source = old.db.take(upgrade.scope())?.unwrap();
                    let target = migration::migrate::<Original, Conflicting, _>(
                        upgrade,
                        source,
                        &Resources::default(),
                        cdk_rsx_ashroot::mappers!(
                            migration::from::<OldPeople, _>(Reindex),
                            migration::from::<OldPosts, _>(Reindex)
                        ),
                        Limits::default(),
                    );
                    new.db.attach(upgrade.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap()
    }

    pub fn indexed_db(actor: &Actor<indexed::Memory>) -> Database<Indexed> {
        actor
            .read(|scope, root| {
                let reference = root
                    .children(scope, &indexed::KEY)?
                    .db
                    .reference(scope)?
                    .unwrap();
                Ok(Database::bind(scope, reference, Resources::default()).unwrap())
            })
            .unwrap()
    }
    pub fn recoded_db(actor: &Actor<recoded::Memory>) -> Database<Recoded> {
        actor
            .read(|scope, root| {
                let reference = root
                    .children(scope, &recoded::KEY)?
                    .db
                    .reference(scope)?
                    .unwrap();
                Ok(Database::bind(scope, reference, Resources::default()).unwrap())
            })
            .unwrap()
    }
}

fn populate(actor: &Actor<root::v1::Memory>, db: &Database<Original>) {
    actor
        .with(|scope, _| {
            for (id, score, name, payload) in [(1, 7, "alice", "one"), (2, 4, "bob", "two")] {
                db.insert::<OldPeople>(
                    scope,
                    id,
                    Person {
                        score,
                        name: Text::new(name).unwrap(),
                        payload: NativeString::from(payload),
                    },
                )
                .unwrap();
            }
            db.insert::<OldPosts>(
                scope,
                11,
                Post {
                    parent: 1,
                    linked: true,
                },
            )
            .unwrap();
            db.insert::<OldPosts>(
                scope,
                12,
                Post {
                    parent: 999,
                    linked: false,
                },
            )
            .unwrap();
            Ok(())
        })
        .unwrap();
}

fn move_person(row: Person, points: u64) -> PersonV2 {
    event(NativeEvent::Convert(row.score));
    PersonV2 {
        points,
        name: row.name,
        payload: row.payload,
        revision: 4,
    }
}

#[test]
fn native_values_validates_and_indexes_each_owner_before_mapping_the_next() {
    let (actor, old_db) = root::install();
    populate(&actor, &old_db);
    let source_payload = actor
        .read(|scope, _| {
            Ok(old_db
                .with_row::<OldPeople, _>(scope, 1, |row| row.unwrap().payload.as_ptr() as usize)
                .unwrap())
        })
        .unwrap();
    native_events();
    let (actor, db) = root::native_values(actor, |row| {
        let points = u64::from(row.score);
        Ok(move_person(row, points))
    });
    assert_eq!(
        native_events(),
        vec![
            NativeEvent::Convert(7),
            NativeEvent::Validate(7),
            NativeEvent::Project(7),
            NativeEvent::Convert(4),
            NativeEvent::Validate(4),
            NativeEvent::Project(4),
        ]
    );
    actor
        .read(|scope, _| {
            db.with_row::<FusedPeople, _>(scope, 1, |row| {
                let row = row.unwrap();
                assert_eq!(row.payload.as_ptr() as usize, source_payload);
                assert_eq!(row.payload.as_str(), "one");
                assert_eq!((row.points, row.revision), (7, 4));
            })
            .unwrap();
            db.read::<FusedPeople, _>(scope, |table| {
                assert_eq!(table.len(), 2);
                assert_eq!(table.index::<FusedPoints>().first(4), Some(2));
                assert_eq!(table.index::<FusedPoints>().first(7), Some(1));
                Ok(())
            })
            .unwrap();
            Ok(())
        })
        .unwrap();
}

#[test]
fn native_values_stops_mapping_at_first_validation_or_unique_rejection() {
    for invalid in [false, true] {
        let (actor, old_db) = root::install();
        populate(&actor, &old_db);
        actor
            .with(|scope, _| {
                old_db
                    .insert::<OldPeople>(
                        scope,
                        3,
                        Person {
                            score: 9,
                            name: Text::new("carol").unwrap(),
                            payload: NativeString::from("three"),
                        },
                    )
                    .unwrap();
                Ok(())
            })
            .unwrap();
        let store = actor.store().clone();
        native_events();
        let result = catch_unwind(AssertUnwindSafe(|| {
            root::native_values(actor, |row| {
                Ok(move_person(row, if invalid { u64::MAX } else { 7 }))
            })
        }));
        assert!(result.is_err());
        assert_poisoned(&store);
        let events = native_events();
        if invalid {
            assert_eq!(
                events,
                vec![NativeEvent::Convert(7), NativeEvent::Validate(u64::MAX)]
            );
        } else {
            assert_eq!(
                events,
                vec![
                    NativeEvent::Convert(7),
                    NativeEvent::Validate(7),
                    NativeEvent::Project(7),
                    NativeEvent::Convert(4),
                    NativeEvent::Validate(7),
                    NativeEvent::Project(7),
                ]
            );
        }
        // The owning failed Store is discarded. Catching this native panic did
        // not roll it back; no row/index or provider in it is read again.
    }
}

fn recode_person(row: &Person, sink: &mut Sink<'_, '_, RecodedPeople>) -> Result<()> {
    sink.store(PersonV2 {
        points: u64::from(row.score) * 100,
        name: row.name,
        payload: NativeString::from(row.payload.as_str()),
        revision: 2,
    })
}
fn recode_post(row: &Post, sink: &mut Sink<'_, '_, RecodedPosts>) -> Result<()> {
    sink.store(Post {
        parent: row.parent,
        linked: row.linked,
    })
}

#[test]
fn reindex_moves_noncloneable_primary_allocations_and_rebuilds_all_reverse_indexes() {
    const OLD: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::v1::Memory>();
    const NEW: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::indexed::Memory>();
    assert_eq!(OLD.module_count(), 4);
    assert_eq!(NEW.module_count(), 4);
    let (actor, old_db) = root::install();
    populate(&actor, &old_db);
    let before = actor
        .read(|scope, _| {
            Ok(old_db
                .read::<OldPeople, _>(scope, |table| {
                    table.with_row(1, |row| {
                        let row = row.unwrap();
                        (row as *const Person as usize, row.payload.as_ptr() as usize)
                    })
                })
                .unwrap())
        })
        .unwrap();

    let actor = root::reindex(actor, Limits::default());
    let db = root::indexed_db(&actor);
    actor
        .read(|scope, _| {
            assert_eq!(
                old_db.read::<OldPeople, _>(scope, |_| Ok(())),
                Err(Error::Store(cdk_rsx_store::Error::Stale))
            );
            db.read::<IndexedPeople, _>(scope, |table| {
                let mut out = [(0, 0); 4];
                let n = table
                    .index::<TenScore>()
                    .scan((Unbounded, Unbounded), None, &mut out)?;
                assert_eq!(&out[..n], &[(40, 2), (70, 1)]);
                assert_eq!(
                    table
                        .index::<IndexedName>()
                        .first(Text::new("alice").unwrap()),
                    Some(1)
                );
                table.with_row(1, |row| {
                    let row = row.unwrap();
                    assert_eq!(
                        (row as *const Person as usize, row.payload.as_ptr() as usize),
                        before
                    );
                    assert_eq!(row.payload.as_str(), "one");
                })
            })
            .unwrap();
            Ok(())
        })
        .unwrap();
    actor
        .with(|scope, _| {
            assert_eq!(
                db.remove::<IndexedPeople>(scope, 1, Limits::default())
                    .unwrap(),
                2
            );
            Ok(())
        })
        .unwrap();
    actor
        .read(|scope, _| {
            Ok(db
                .read::<IndexedPosts, _>(scope, |table| {
                    assert_eq!(table.len(), 1);
                    table.with_row(12, |row| assert!(!row.unwrap().linked))
                })
                .unwrap())
        })
        .unwrap();
}

#[test]
fn recode_changes_row_representation_preserving_ids_payloads_and_sparse_foreign_facts() {
    let (actor, old_db) = root::install();
    populate(&actor, &old_db);
    let actor = root::recode(actor, recode_person, recode_post, Limits::default());
    let db = root::recoded_db(&actor);
    actor
        .read(|scope, _| {
            db.read::<RecodedPeople, _>(scope, |table| {
                assert_eq!(table.len(), 2);
                let mut out = [(0, 0); 4];
                let n = table
                    .index::<Points>()
                    .scan((Unbounded, Unbounded), None, &mut out)?;
                assert_eq!(&out[..n], &[(400, 2), (700, 1)]);
                table.with_row(2, |row| {
                    let row = row.unwrap();
                    assert_eq!(
                        (row.points, row.revision, row.payload.as_str()),
                        (400, 2, "two")
                    );
                })
            })
            .unwrap();
            db.read::<RecodedPosts, _>(scope, |table| {
                assert_eq!(table.len(), 2);
                table.with_row(12, |row| {
                    let row = row.unwrap();
                    assert_eq!((row.parent, row.linked), (999, false));
                })
            })
            .unwrap();
            Ok(())
        })
        .unwrap();
    actor
        .with(|scope, _| {
            assert_eq!(
                db.remove::<RecodedPeople>(scope, 1, Limits::default())
                    .unwrap(),
                2
            );
            Ok(())
        })
        .unwrap();
}

fn assert_poisoned(store: &Store) {
    assert_eq!(store.read(|_| Ok(())), Err(cdk_rsx_store::Error::Poisoned));
}

#[test]
fn empty_migration_needs_no_row_edge_or_reference_staging_budget() {
    let (actor, _) = root::install();
    let actor = root::recode(
        actor,
        recode_person,
        recode_post,
        Limits {
            rows: 0,
            edges: 0,
            bytes: 0,
        },
    );
    let db = root::recoded_db(&actor);
    actor
        .read(|scope, _| {
            assert!(
                db.read::<RecodedPeople, _>(scope, |table| Ok(table.is_empty()))
                    .unwrap()
            );
            assert!(
                db.read::<RecodedPosts, _>(scope, |table| Ok(table.is_empty()))
                    .unwrap()
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn global_limits_reject_and_fk_streaming_needs_no_reference_staging() {
    for limits in [
        Limits {
            rows: 3,
            ..Limits::default()
        },
        Limits {
            rows: 0,
            ..Limits::default()
        },
        Limits {
            edges: 0,
            ..Limits::default()
        },
        Limits {
            edges: 1,
            ..Limits::default()
        },
    ] {
        let (actor, old_db) = root::install();
        populate(&actor, &old_db);
        let store = actor.store().clone();
        let calls = Rc::new(Cell::new(0));
        let observed = calls.clone();
        let result = catch_unwind(AssertUnwindSafe(|| {
            root::recode(
                actor,
                move |row, sink| {
                    observed.set(observed.get() + 1);
                    recode_person(row, sink)
                },
                recode_post,
                limits,
            )
        }));
        assert!(result.is_err());
        assert_eq!(
            calls.get(),
            if limits.rows < 4 { 0 } else { 2 },
            "source bounds precede mapping; target constraints precede publication"
        );
        assert_poisoned(&store);
    }
    let (actor, old_db) = root::install();
    populate(&actor, &old_db);
    let exact = Limits {
        rows: 4,
        edges: 2,
        bytes: 0, // Reference validation streams without a staging allocation.
    };
    let actor = root::recode(actor, recode_person, recode_post, exact);
    let db = root::recoded_db(&actor);
    assert_eq!(
        actor
            .read(|scope, _| Ok(db
                .read::<RecodedPosts, _>(scope, |table| Ok(table.len()))
                .unwrap()))
            .unwrap(),
        2
    );
}

#[test]
fn changed_present_and_sparse_foreign_facts_validate_against_complete_target() {
    for change in 0..3 {
        let (actor, old_db) = root::install();
        populate(&actor, &old_db);
        let result = catch_unwind(AssertUnwindSafe(|| {
            root::recode(
                actor,
                recode_person,
                move |row, sink| {
                    let (parent, linked) = match change {
                        0 if row.linked => (2, true),
                        1 if row.linked => (row.parent, false),
                        2 if !row.linked => (1, true),
                        _ => (row.parent, row.linked),
                    };
                    sink.store(Post { parent, linked })
                },
                Limits::default(),
            )
        }));
        let actor = result.expect("valid target references may change during migration");
        let db = root::recoded_db(&actor);
        actor
            .read(|scope, _| {
                Ok(db
                    .read::<RecodedPosts, _>(scope, |table| {
                        table.with_row(if change == 2 { 12 } else { 11 }, |row| {
                            let row = row.unwrap();
                            let expected = match change {
                                0 => (2, true),
                                1 => (1, false),
                                _ => (1, true),
                            };
                            assert_eq!((row.parent, row.linked), expected);
                        })
                    })
                    .unwrap())
            })
            .unwrap();
    }
    let (actor, old_db) = root::install();
    populate(&actor, &old_db);
    let store = actor.store().clone();
    assert!(
        catch_unwind(AssertUnwindSafe(|| root::recode(
            actor,
            recode_person,
            |_, sink| sink.store(Post {
                parent: 777,
                linked: true
            }),
            Limits::default()
        )))
        .is_err()
    );
    assert_poisoned(&store);
}

#[test]
fn zero_or_double_sink_write_and_late_unique_conflict_are_traps_not_partial_success() {
    for writes in [0, 2] {
        let (actor, old_db) = root::install();
        populate(&actor, &old_db);
        let store = actor.store().clone();
        let result = catch_unwind(AssertUnwindSafe(|| {
            root::recode(
                actor,
                move |row, sink| {
                    for _ in 0..writes {
                        recode_person(row, sink)?;
                    }
                    Ok(())
                },
                recode_post,
                Limits::default(),
            )
        }));
        assert!(result.is_err());
        assert_poisoned(&store);
    }
    let (actor, old_db) = root::install();
    populate(&actor, &old_db);
    let store = actor.store().clone();
    assert!(catch_unwind(AssertUnwindSafe(|| root::conflict(actor))).is_err());
    assert_poisoned(&store);
}

#[test]
fn reorder_add_seed_change_relations_and_move_native_fields_in_one_upgrade() {
    const TARGET: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::evolved::Memory>();
    assert_eq!(TARGET.module_count(), 6);
    let (actor, old_db) = root::install();
    populate(&actor, &old_db);
    let payload = actor
        .read(|scope, _| {
            Ok(old_db
                .read::<OldPeople, _>(scope, |table| {
                    table.with_row(1, |row| row.unwrap().payload.as_ptr() as usize)
                })
                .unwrap())
        })
        .unwrap();
    let actor = root::evolve(actor, true);
    let db = root::evolved_db(&actor);
    actor
        .read(|scope, _| {
            assert_eq!(
                old_db.read::<OldPeople, _>(scope, |_| Ok(())),
                Err(Error::Store(cdk_rsx_store::Error::Stale))
            );
            db.read::<EvolvedPeople, _>(scope, |table| {
                table.with_row(1, |row| {
                    let row = row.unwrap();
                    assert_eq!(row.payload.as_ptr() as usize, payload);
                    assert_eq!(
                        (row.points, row.revision, row.payload.as_str()),
                        (700, 3, "one")
                    );
                })
            })
            .unwrap();
            db.read::<EvolvedPosts, _>(scope, |table| {
                table.with_row(11, |row| {
                    let row = row.unwrap();
                    assert_eq!(
                        (row.owner, row.active, row.tag, row.added),
                        (1, true, 77, 1)
                    );
                })
            })
            .unwrap();
            assert_eq!(
                db.read::<Tags, _>(scope, |table| Ok(table.len())).unwrap(),
                1
            );
            assert_eq!(
                db.read::<Audit, _>(scope, |table| Ok(table.len())).unwrap(),
                0
            );
            Ok(())
        })
        .unwrap();
    actor
        .with(|scope, _| {
            assert_eq!(
                db.remove::<EvolvedPeople>(scope, 1, Limits::default()),
                Err(Error::Restricted { table: 0 })
            );
            assert_eq!(
                db.remove::<Tags>(scope, 77, Limits::default()),
                Err(Error::Restricted { table: 0 })
            );
            assert_eq!(
                db.remove::<EvolvedPosts>(scope, 11, Limits::default())
                    .unwrap(),
                1
            );
            assert_eq!(
                db.remove::<EvolvedPosts>(scope, 12, Limits::default())
                    .unwrap(),
                1
            );
            assert_eq!(db.remove::<Tags>(scope, 77, Limits::default()).unwrap(), 1);
            assert_eq!(
                db.remove::<EvolvedPeople>(scope, 1, Limits::default())
                    .unwrap(),
                1
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn dropped_tables_retire_and_removed_relationships_do_not_validate_old_targets() {
    let (actor, old_db) = root::install();
    populate(&actor, &old_db);
    let actor = root::drop_people(actor);
    let db = root::detached_posts_db(&actor);
    actor
        .read(|scope, _| {
            Ok(db
                .read::<DetachedPosts, _>(scope, |table| {
                    assert_eq!(table.len(), 2);
                    assert_eq!(table.index::<DetachedParent>().first(1), Some(11));
                    table.with_row(11, |row| assert_eq!(row.unwrap().parent, 1))
                })
                .unwrap())
        })
        .unwrap();
    assert_eq!(
        actor
            .with(|scope, _| Ok(db.remove::<DetachedPosts>(scope, 11, Limits::default())))
            .unwrap()
            .unwrap(),
        1
    );
}

#[test]
fn added_nonnullable_relationship_requires_seeded_target_before_publication() {
    let (actor, old_db) = root::install();
    populate(&actor, &old_db);
    let store = actor.store().clone();
    assert!(catch_unwind(AssertUnwindSafe(|| root::evolve(actor, false))).is_err());
    assert_poisoned(&store);
}

#[test]
fn seed_tables_share_one_construction_limit_and_reject_before_the_excess_put() {
    for limit in [3, 4] {
        let (actor, _old_db) = root::install();
        let store = actor.store().clone();
        let accepted = Rc::new(Cell::new(0));
        let left_accepted = accepted.clone();
        let right_accepted = accepted.clone();
        let rejection = Rc::new(Cell::new(None));
        let observed = rejection.clone();
        let result = catch_unwind(AssertUnwindSafe(|| {
            root::seed_both(
                actor,
                move |sink| {
                    for id in 1..=2 {
                        sink.store(id, Tag { value: id as u32 })?;
                        left_accepted.set(left_accepted.get() + 1);
                    }
                    Ok(())
                },
                move |sink| {
                    for id in 1..=2 {
                        if let Err(error) = sink.store(
                            id,
                            Tag {
                                value: id as u32 + 2,
                            },
                        ) {
                            observed.set(Some(error));
                            return Err(error);
                        }
                        right_accepted.set(right_accepted.get() + 1);
                    }
                    Ok(())
                },
                Limits {
                    rows: limit,
                    ..Limits::default()
                },
            )
        }));
        assert_eq!(accepted.get(), limit);
        if limit == 3 {
            assert!(result.is_err());
            assert_eq!(rejection.get(), Some(Error::Limit));
            assert_poisoned(&store);
            // A caught native trap is quarantine, not an allocation rollback or
            // an orphan-free old image. No partial target is published.
        } else {
            assert_eq!(rejection.get(), None);
            let actor = result.unwrap();
            let db = root::seeded_db(&actor);
            actor
                .read(|scope, _| {
                    assert_eq!(
                        db.read::<SeedLeft, _>(scope, |table| Ok(table.len()))
                            .unwrap(),
                        2
                    );
                    assert_eq!(
                        db.read::<SeedRight, _>(scope, |table| Ok(table.len()))
                            .unwrap(),
                        2
                    );
                    Ok(())
                })
                .unwrap();
        }
    }
}

#[test]
fn fixed_source_population_reserves_remaining_construction_budget_before_mapping() {
    let (actor, db) = root::install();
    actor
        .with(|scope, _| {
            for id in 1..=2 {
                db.insert::<OldPosts>(
                    scope,
                    id,
                    Post {
                        parent: 0,
                        linked: false,
                    },
                )
                .unwrap();
            }
            Ok(())
        })
        .unwrap();
    let store = actor.store().clone();
    let calls = Rc::new(Cell::new(0));
    let observed = calls.clone();
    let result = catch_unwind(AssertUnwindSafe(|| {
        root::seed_then_map(
            actor,
            |sink| {
                sink.store(1, Tag { value: 1 })?;
                sink.store(2, Tag { value: 2 })
            },
            move |_, sink| {
                observed.set(observed.get() + 1);
                sink.store(Tag { value: 3 })
            },
            Limits {
                rows: 3,
                ..Limits::default()
            },
        )
    }));
    assert!(result.is_err());
    assert_eq!(
        calls.get(),
        0,
        "the two-row source cannot fit the one remaining slot"
    );
    assert_poisoned(&store);
}

#[cfg(feature = "hylix")]
mod stable_transfer {
    use super::*;
    use cdk_rsx_ashroot::{backend::Hylix, migration::HylixValues};
    use cdk_rsx_collections::hylix::{
        Blob, OwnedRecord,
        ownership::{self, Owned, Owners},
    };
    use cdk_rsx_engine_hylix::{Arena, Block, Codec, HylixValue, Storage};
    use cdk_rsx_platform::memory::VecMemory;
    use std::{cell::RefCell, collections::HashMap};

    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Old {
        label: u64,
        payload: Blob,
        obsolete: Blob,
    }
    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Next {
        label: u64,
        payload: Blob,
        added: u32,
    }
    struct OldTable;
    struct NextTable;
    struct OldDb;
    struct NextDb;
    struct OldLabel;
    struct NextLabel;
    unsafe impl TableSpec for OldTable {
        type Key = u64;
        type Row = Old;
        type Backend = Hylix;
        type Position = I0;
        type Indexes = cdk_rsx_ashroot::list![Unique<OldLabel>];
        const POLICY: [u8; 32] = POLICY;
    }
    unsafe impl TableSpec for NextTable {
        type Key = u64;
        type Row = Next;
        type Backend = Hylix;
        type Position = I0;
        type Indexes = cdk_rsx_ashroot::list![Unique<NextLabel>];
        const POLICY: [u8; 32] = POLICY;
    }
    impl Projection<OldTable> for OldLabel {
        type Key = u64;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Old) -> Result<Option<u64>> {
            Ok(Some(row.label))
        }
    }
    impl Projection<NextTable> for NextLabel {
        type Key = u64;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Next) -> Result<Option<u64>> {
            Ok(Some(row.label))
        }
    }
    impl DatabaseSpec for OldDb {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![OldTable];
        const POLICY: [u8; 32] = POLICY;
    }
    impl DatabaseSpec for NextDb {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![NextTable];
        const POLICY: [u8; 32] = POLICY;
    }
    type Ledger = Rc<RefCell<HashMap<Block, u64>>>;
    struct Counted {
        arena: Arena<VecMemory>,
        live: Ledger,
    }
    impl Storage for Counted {
        fn frame_begin(&self, w: bool) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_begin(w)
        }
        fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.frame_finish()
        }
        fn frame_discard(&self) {
            self.arena.frame_discard()
        }
        fn allocate(&mut self, n: u64) -> cdk_rsx_engine_hylix::Result<Block> {
            let b = self.arena.allocate(n)?;
            assert!(self.live.borrow_mut().insert(b, n).is_none());
            Ok(b)
        }
        fn deallocate(&mut self, b: Block) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.deallocate(b)?;
            assert!(self.live.borrow_mut().remove(&b).is_some());
            Ok(())
        }
        fn resize(&mut self, b: Block, n: u64) -> cdk_rsx_engine_hylix::Result<Block> {
            let next = self.arena.resize(b, n)?;
            assert!(self.live.borrow_mut().remove(&b).is_some());
            assert!(self.live.borrow_mut().insert(next, n).is_none());
            Ok(next)
        }
        fn len(&self, b: Block) -> cdk_rsx_engine_hylix::Result<u64> {
            self.arena.len(b)
        }
        fn read(&self, b: Block, a: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.read(b, a, out)
        }
        fn write(&mut self, b: Block, a: u64, v: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
            self.arena.write(b, a, v)
        }
    }
    fn convert<'s>(owners: &'s Owners, row: Owned<'s, Old>) -> Result<Owned<'s, Next>> {
        let OldFields {
            label,
            payload,
            obsolete,
        } = Old::split_owned(row);
        drop(obsolete);
        Ok(Next::from_owned_fields(
            owners,
            NextFields {
                label,
                payload,
                added: owners.plain(42),
            },
        ))
    }
    mod root {
        use super::*;
        pub mod old {
            use super::*;
            cdk_rsx_store::module_memory! {owner=crate::stable_transfer::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::stable_transfer::root) db:cdk_rsx_ashroot::Memory<OldDb>}}
        }
        pub mod next {
            use super::*;
            cdk_rsx_store::module_memory! {owner=crate::stable_transfer::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::stable_transfer::root) db:cdk_rsx_ashroot::Memory<NextDb>}}
        }
        pub fn install() -> (Actor<old::Memory>, Database<OldDb>, Ledger) {
            let live = Rc::new(RefCell::new(HashMap::new()));
            let store = Store::default()
                .with_hylix(Counted {
                    arena: Arena::format(VecMemory::new(), [77; 32]).unwrap(),
                    live: live.clone(),
                })
                .unwrap();
            let actor = store
                .install(&old::KEY, |scope| {
                    let root = scope.create(&old::KEY, ())?;
                    root.reference().children(scope, &old::KEY)?.db.attach(
                        scope,
                        Database::<OldDb>::create(scope, &Resources::default()).unwrap(),
                    )?;
                    Ok(root)
                })
                .unwrap();
            let db = actor
                .read(|scope, root| {
                    let reference = root
                        .children(scope, &old::KEY)?
                        .db
                        .reference(scope)?
                        .unwrap();
                    Ok(Database::bind(scope, reference, Resources::default()).unwrap())
                })
                .unwrap();
            (actor, db, live)
        }
        pub fn migrate(actor: Actor<old::Memory>) -> (Actor<next::Memory>, Database<NextDb>) {
            let actor = actor
                .upgrade(
                    &old::KEY,
                    &next::KEY,
                    |_, ()| Ok(()),
                    |u, old, new| {
                        let source = old.db.take(u.scope())?.unwrap();
                        let target = migration::migrate::<OldDb, NextDb, _>(
                            u,
                            source,
                            &Resources::default(),
                            cdk_rsx_ashroot::mappers!(migration::from::<OldTable, _>(HylixValues(
                                convert
                            ))),
                            Limits::default(),
                        );
                        new.db.attach(u.scope(), target)?;
                        Ok(())
                    },
                )
                .unwrap();
            let db = actor
                .read(|scope, root| {
                    let reference = root
                        .children(scope, &next::KEY)?
                        .db
                        .reference(scope)?
                        .unwrap();
                    Ok(Database::bind(scope, reference, Resources::default()).unwrap())
                })
                .unwrap();
            (actor, db)
        }
    }
    fn descriptor(blob: &Blob) -> Vec<u8> {
        let mut bytes = vec![0; <Blob as Codec>::SIZE];
        blob.encode(&mut bytes);
        bytes
    }
    #[test]
    fn owned_stable_bulk_conversion_moves_payload_and_retires_removed_field_once() {
        const TARGET: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::next::Memory>();
        assert_eq!(TARGET.module_count(), 3);
        let (actor, db, live) = root::install();
        actor
            .with(|scope, _| {
                Ok(ownership::scope(|owners| {
                    db.insert::<OldTable>(
                        scope,
                        5,
                        Old::from_owned_fields(
                            owners,
                            OldFields {
                                label: owners.plain(9),
                                payload: owners.blob(&vec![0x51; 113]),
                                obsolete: owners.blob(&vec![0x72; 619]),
                            },
                        ),
                    )
                }))
            })
            .unwrap()
            .unwrap();
        let old_descriptor = actor
            .read(|scope, _| {
                Ok(db
                    .read::<OldTable, _>(scope, |table| {
                        table.with_row(5, |row| descriptor(&row.unwrap().payload))
                    })
                    .unwrap())
            })
            .unwrap();
        assert!(live.borrow().values().any(|n| *n == 619));
        let (actor, next) = root::migrate(actor);
        actor
            .read(|scope, _| {
                Ok(next
                    .read::<NextTable, _>(scope, |table| {
                        assert_eq!(table.index::<NextLabel>().first(9), Some(5));
                        table.with_row(5, |row| {
                            let row = row.unwrap();
                            assert_eq!(row.added, 42);
                            assert_eq!(descriptor(&row.payload), old_descriptor);
                            assert_eq!(row.payload.to_transient(), vec![0x51; 113]);
                        })
                    })
                    .unwrap())
            })
            .unwrap();
        assert!(!live.borrow().values().any(|n| *n == 619));
        assert_eq!(live.borrow().values().filter(|n| **n == 113).count(), 1);
        drop(next);
        drop(db);
        drop(actor);
        assert!(live.borrow().is_empty());
    }
}
