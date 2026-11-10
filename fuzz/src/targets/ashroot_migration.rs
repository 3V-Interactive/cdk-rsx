//! Synchronous actual V1→V2→V3 upgrades, with independent rows/index/edge oracle.
//! Header [people%21,flags,posts%21,obsolete%4], then3 bytes/person (score delta,
//! payload byte,length) and3 bytes/post (parent selector,linked,note). Flags bit0
//! uses u64::MAX as the last person key. Source rows are always valid; duplicate,
//! unique and missing-FK refusals are tested before conversion starts.
//! Native owning String payloads move twice with address/token preservation;
//! removed fields/tables retire owners. Stable HylixValues also moves real Blob
//! owners and retires a removed Blob through the actual balanced-map builder.
//! No expected consumed failure is caught or reused, and no rollback is modeled.
use super::ashroot_support::{self as support, POLICY};
use crate::input::Input;
use cdk_rsx_ashroot::{
    Cascade, Database, DatabaseSpec, Descending, Error, Foreign, I0, I1, I2, I3, Limits, Ordered,
    Projection, Restrict, Result, SetNull, TableSpec, Unique,
    migration::{self, NativeValues, New, Recode, Seed},
};
use cdk_rsx_collections::nyxus::String as NativeString;
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_store::{Actor, Store};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    ops::Bound::Unbounded,
};
thread_local! {static TOKENS:RefCell<BTreeSet<u64>>=const{RefCell::new(BTreeSet::new())};}
#[derive(NyxusData)]
struct Payload {
    bytes: NativeString,
    token: u64,
}
impl Payload {
    fn new(token: u64, text: &str) -> Self {
        TOKENS.with_borrow_mut(|t| assert!(t.insert(token)));
        Self {
            bytes: NativeString::from(text),
            token,
        }
    }
    fn observe(&self) -> (u64, Vec<u8>, usize) {
        (
            self.token,
            self.bytes.as_bytes().to_vec(),
            self.bytes.as_ptr().addr(),
        )
    }
}
impl Drop for Payload {
    fn drop(&mut self) {
        TOKENS.with_borrow_mut(|t| {
            let removed = t.remove(&self.token);
            if !std::thread::panicking() {
                assert!(removed, "owning payload retired twice");
            }
        })
    }
}
#[derive(NyxusData)]
struct Person1 {
    score: u64,
    payload: Payload,
    removed: [u8; 256],
}
#[derive(NyxusData)]
struct Person2 {
    points: u64,
    payload: Payload,
    revision: u64,
}
#[derive(NyxusData)]
struct Person3 {
    rank: u64,
    payload: Payload,
    enabled: bool,
}
#[derive(NyxusData)]
struct Trash {
    payload: Payload,
}
cdk_rsx_ashroot::record! {pub struct Post1{pub parent:u64,pub linked:bool,pub note:u64}}
cdk_rsx_ashroot::record! {pub struct Post2{pub owner:u64,pub active:bool,pub tag:u64,pub note:u64,pub added:u64}}
cdk_rsx_ashroot::record! {pub struct Post3{pub owner:u64,pub active:bool,pub stamp:u64}}
cdk_rsx_ashroot::record! {pub struct Tag{pub value:u64}}
struct People1;
struct Posts1;
struct Trash1;
struct V1;
struct Posts2;
struct Tags2;
struct People2;
struct Audit2;
struct V2;
struct People3;
struct Posts3;
struct V3;
struct Score1;
struct Unique1;
struct Owner1;
struct Points2;
struct Owner2;
struct TagRef2;
struct TagValue;
struct Rank3;
struct Unique3;
macro_rules! table {($t:ty,$r:ty,$p:ty,$($idx:ty),*)=>{
    // SAFETY: owning payloads move once; logical fields are immutable and all
    // projections/validators are pure. Drop only observes test owner retirement.
    unsafe impl TableSpec for $t {type Key=u64;type Row=$r;type Backend=cdk_rsx_ashroot::backend::Nyxus;
        type Position=$p;type Indexes=cdk_rsx_ashroot::list![$($idx),*];const POLICY:[u8;32]=POLICY;}
}}
table!(People1, Person1, I0, Ordered<Score1>, Unique<Unique1>);
table!(Posts1,Post1,I1,Foreign<Owner1,People1,Cascade>);
table!(Trash1, Trash, I2,);
table!(Posts2,Post2,I0,Foreign<Owner2,People2,Restrict>,Foreign<TagRef2,Tags2,Restrict>);
table!(Tags2, Tag, I1, Unique<TagValue>);
table!(People2, Person2, I2, Unique<Points2>);
table!(Audit2, Tag, I3,);
table!(People3, Person3, I0, Descending<Rank3>, Unique<Unique3>);
table!(Posts3,Post3,I1,Foreign<Owner3,People3,SetNull>);
macro_rules! project {
    ($p:ty,$t:ty,$at:ty,$row:ident=>$expr:expr) => {
        impl Projection<$t> for $p {
            type Key = u64;
            type Position = $at;
            const POLICY: [u8; 32] = POLICY;
            fn project($row: &<$t as TableSpec>::Row) -> Result<Option<u64>> {
                Ok($expr)
            }
        }
    };
}
project!(Score1,People1,I0,r=>Some(r.score));
project!(Unique1,People1,I1,r=>Some(r.score));
project!(Owner1,Posts1,I0,r=>r.linked.then_some(r.parent));
project!(Points2,People2,I0,r=>Some(r.points));
project!(Owner2,Posts2,I0,r=>r.active.then_some(r.owner));
project!(TagRef2,Posts2,I1,r=>r.active.then_some(r.tag));
project!(TagValue,Tags2,I0,r=>Some(r.value));
project!(Rank3,People3,I0,r=>Some(r.rank));
project!(Unique3,People3,I1,r=>Some(r.rank));
cdk_rsx_ashroot::nullable_projection! {pub Owner3 for Posts3 [I0]{present:active,key:owner,dependencies:[POLICY],}}
impl DatabaseSpec for V1 {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![People1, Posts1, Trash1];
    const POLICY: [u8; 32] = POLICY;
}
impl DatabaseSpec for V2 {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![Posts2, Tags2, People2, Audit2];
    const POLICY: [u8; 32] = POLICY;
}
impl DatabaseSpec for V3 {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![People3, Posts3];
    const POLICY: [u8; 32] = POLICY;
}
mod root {
    use super::*;
    pub mod v1 {
        use super::*;
        cdk_rsx_store::module_memory! {owner=crate::targets::ashroot_migration::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::targets::ashroot_migration::root) db:cdk_rsx_ashroot::Memory<V1>}}
    }
    pub mod v2 {
        use super::*;
        cdk_rsx_store::module_memory! {owner=crate::targets::ashroot_migration::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::targets::ashroot_migration::root) db:cdk_rsx_ashroot::Memory<V2>}}
    }
    pub mod v3 {
        use super::*;
        cdk_rsx_store::module_memory! {owner=crate::targets::ashroot_migration::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::targets::ashroot_migration::root) db:cdk_rsx_ashroot::Memory<V3>}}
    }
    pub fn install() -> (Actor<v1::Memory>, Database<V1>) {
        let actor = Store::default()
            .install(&v1::KEY, |s| {
                let r = s.create(&v1::KEY, ())?;
                r.reference()
                    .children(s, &v1::KEY)?
                    .db
                    .attach(s, Database::create(s, &Default::default()).unwrap())?;
                Ok(r)
            })
            .unwrap();
        let db = actor
            .read(|s, r| {
                Ok(Database::bind(
                    s,
                    r.children(s, &v1::KEY)?.db.reference(s)?.unwrap(),
                    Default::default(),
                )
                .unwrap())
            })
            .unwrap();
        (actor, db)
    }
    pub fn second(actor: Actor<v1::Memory>) -> (Actor<v2::Memory>, Database<V2>) {
        let actor = actor
            .upgrade(
                &v1::KEY,
                &v2::KEY,
                |_, ()| Ok(()),
                |u, old, new| {
                    let source = old.db.take(u.scope())?.unwrap();
                    let target = migration::migrate::<V1, V2, _>(
                        u,
                        source,
                        &Default::default(),
                        cdk_rsx_ashroot::mappers!(
                            migration::from::<Posts1, _>(Recode(
                                |r: &Post1, sink: &mut migration::Sink<'_, '_, Posts2>| sink.store(
                                    Post2 {
                                        owner: r.parent,
                                        active: r.linked,
                                        tag: 0,
                                        note: r.note,
                                        added: 42
                                    }
                                )
                            )),
                            Seed(|sink: &mut migration::TableSink<'_, '_, Tags2>| sink
                                .store(0, Tag { value: 7 })),
                            migration::from::<People1, _>(NativeValues(|r: Person1| {
                                let Person1 {
                                    score,
                                    payload,
                                    removed: _,
                                } = r;
                                Ok(Person2 {
                                    points: score * 2 + 1,
                                    payload,
                                    revision: 2,
                                })
                            })),
                            New
                        ),
                        Limits {
                            bytes: 0,
                            ..Limits::default()
                        },
                    );
                    new.db.attach(u.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap();
        let db = actor
            .read(|s, r| {
                Ok(Database::bind(
                    s,
                    r.children(s, &v2::KEY)?.db.reference(s)?.unwrap(),
                    Default::default(),
                )
                .unwrap())
            })
            .unwrap();
        (actor, db)
    }
    pub fn third(actor: Actor<v2::Memory>) -> (Actor<v3::Memory>, Database<V3>) {
        let actor = actor
            .upgrade(
                &v2::KEY,
                &v3::KEY,
                |_, ()| Ok(()),
                |u, old, new| {
                    let source = old.db.take(u.scope())?.unwrap();
                    let target = migration::migrate::<V2, V3, _>(
                        u,
                        source,
                        &Default::default(),
                        cdk_rsx_ashroot::mappers!(
                            migration::from::<People2, _>(NativeValues(|r: Person2| {
                                let Person2 {
                                    points,
                                    payload,
                                    revision: _,
                                } = r;
                                Ok(Person3 {
                                    rank: points + 5,
                                    payload,
                                    enabled: true,
                                })
                            })),
                            migration::from::<Posts2, _>(NativeValues(|r: Post2| Ok(Post3 {
                                owner: r.owner,
                                active: r.active,
                                stamp: r.note + r.added
                            })))
                        ),
                        Limits {
                            bytes: 0,
                            ..Limits::default()
                        },
                    );
                    new.db.attach(u.scope(), target)?;
                    Ok(())
                },
            )
            .unwrap();
        let db = actor
            .read(|s, r| {
                Ok(Database::bind(
                    s,
                    r.children(s, &v3::KEY)?.db.reference(s)?.unwrap(),
                    Default::default(),
                )
                .unwrap())
            })
            .unwrap();
        (actor, db)
    }
}
#[derive(Clone)]
struct Expected {
    score: u64,
    token: u64,
    bytes: Vec<u8>,
    pointer: usize,
    removed: u8,
}
fn token_set() -> BTreeSet<u64> {
    TOKENS.with_borrow(|t| t.clone())
}
fn audit_v1(
    actor: &Actor<root::v1::Memory>,
    db: &Database<V1>,
    people: &BTreeMap<u64, Expected>,
    children: &BTreeMap<u64, Post1>,
    trash: &BTreeMap<u64, u64>,
) {
    actor
        .read(|s, _| {
            db.read::<People1, _>(s, |t| {
                assert_eq!(
                    t.rows((Unbounded, Unbounded), None, 32, |id, r| Ok((
                        id,
                        r.score,
                        r.payload.observe(),
                        r.removed
                    )))
                    .collect::<Result<Vec<_>>>()?,
                    people
                        .iter()
                        .map(|(id, e)| (
                            *id,
                            e.score,
                            (e.token, e.bytes.clone(), e.pointer),
                            [e.removed; 256]
                        ))
                        .collect::<Vec<_>>()
                );
                let mut index = people
                    .iter()
                    .map(|(id, e)| (e.score, *id))
                    .collect::<Vec<_>>();
                index.sort();
                assert_eq!(
                    t.index::<Score1>()
                        .entries((Unbounded, Unbounded), None, 32)?
                        .collect::<Result<Vec<_>>>()?,
                    index
                );
                assert_eq!(
                    t.index::<Unique1>()
                        .entries((Unbounded, Unbounded), None, 32)?
                        .collect::<Result<Vec<_>>>()?,
                    index
                );
                Ok(())
            })
            .unwrap();
            db.read::<Posts1, _>(s, |t| {
                assert_eq!(
                    t.rows((Unbounded, Unbounded), None, 32, |id, r| Ok((id, *r)))
                        .collect::<Result<Vec<_>>>()?,
                    children.iter().map(|(id, r)| (*id, *r)).collect::<Vec<_>>()
                );
                let mut index = children
                    .iter()
                    .filter(|(_, r)| r.linked)
                    .map(|(id, r)| {
                        assert!(people.contains_key(&r.parent));
                        (r.parent, *id)
                    })
                    .collect::<Vec<_>>();
                index.sort();
                assert_eq!(
                    t.index::<Owner1>()
                        .entries((Unbounded, Unbounded), None, 32)?
                        .collect::<Result<Vec<_>>>()?,
                    index
                );
                Ok(())
            })
            .unwrap();
            db.read::<Trash1, _>(s, |t| {
                assert_eq!(
                    t.rows((Unbounded, Unbounded), None, 4, |id, r| Ok((
                        id,
                        r.payload.token,
                        r.payload.bytes.as_bytes().to_vec()
                    )))
                    .collect::<Result<Vec<_>>>()?,
                    trash
                        .iter()
                        .map(|(id, token)| (*id, *token, b"removed-table-owner".to_vec()))
                        .collect::<Vec<_>>()
                );
                Ok(())
            })
            .unwrap();
            Ok(())
        })
        .unwrap();
    assert_eq!(
        token_set(),
        people
            .values()
            .map(|e| e.token)
            .chain(trash.values().copied())
            .collect()
    );
}
fn audit_v3(
    actor: &Actor<root::v3::Memory>,
    db: &Database<V3>,
    people: &BTreeMap<u64, Expected>,
    children: &BTreeMap<u64, Post1>,
) {
    actor
        .read(|s, _| {
            db.read::<People3, _>(s, |t| {
                assert_eq!(
                    t.rows((Unbounded, Unbounded), None, 32, |id, r| Ok((
                        id,
                        r.rank,
                        r.enabled,
                        r.payload.observe()
                    )))
                    .collect::<Result<Vec<_>>>()?,
                    people
                        .iter()
                        .map(|(id, e)| (
                            *id,
                            e.score * 2 + 6,
                            true,
                            (e.token, e.bytes.clone(), e.pointer)
                        ))
                        .collect::<Vec<_>>()
                );
                let mut index = people
                    .iter()
                    .map(|(id, e)| (cdk_rsx_ashroot::Desc(e.score * 2 + 6), *id))
                    .collect::<Vec<_>>();
                index.sort();
                assert_eq!(
                    t.index::<Rank3>()
                        .entries((Unbounded, Unbounded), None, 32)?
                        .collect::<Result<Vec<_>>>()?,
                    index
                );
                let mut unique = people
                    .iter()
                    .map(|(id, e)| (e.score * 2 + 6, *id))
                    .collect::<Vec<_>>();
                unique.sort();
                assert_eq!(
                    t.index::<Unique3>()
                        .entries((Unbounded, Unbounded), None, 32)?
                        .collect::<Result<Vec<_>>>()?,
                    unique
                );
                Ok(())
            })
            .unwrap();
            db.read::<Posts3, _>(s, |t| {
                assert_eq!(
                    t.rows((Unbounded, Unbounded), None, 32, |id, r| Ok((id, *r)))
                        .collect::<Result<Vec<_>>>()?,
                    children
                        .iter()
                        .map(|(id, r)| (
                            *id,
                            Post3 {
                                owner: r.parent,
                                active: r.linked,
                                stamp: r.note + 42
                            }
                        ))
                        .collect::<Vec<_>>()
                );
                let mut refs = children
                    .iter()
                    .filter(|(_, r)| r.linked)
                    .map(|(id, r)| {
                        assert!(people.contains_key(&r.parent));
                        (r.parent, *id)
                    })
                    .collect::<Vec<_>>();
                refs.sort();
                assert_eq!(
                    t.index::<Owner3>()
                        .entries((Unbounded, Unbounded), None, 32)?
                        .collect::<Result<Vec<_>>>()?,
                    refs
                );
                Ok(())
            })
            .unwrap();
            Ok(())
        })
        .unwrap();
    assert_eq!(token_set(), people.values().map(|e| e.token).collect());
}
pub fn run(data: &[u8]) {
    assert!(token_set().is_empty());
    let mut input = Input::new(data);
    let count = input.byte() as usize % 21;
    let flags = input.byte();
    let posts = input.byte() as usize % 21;
    let obsolete = input.byte() as usize % 4;
    let (actor, db) = root::install();
    let mut people = BTreeMap::new();
    let mut children = BTreeMap::new();
    let mut trash = BTreeMap::new();
    audit_v1(&actor, &db, &people, &children, &trash);
    for i in 0..count {
        let score = (i * 32) as u64 + u64::from(input.byte() % 16);
        let fill = input.byte();
        let len = 1 + input.byte() as usize % 48;
        let text = format!(
            "{i}-{}",
            char::from(b'a' + fill % 26).to_string().repeat(len)
        );
        let id = if i + 1 == count && flags & 1 != 0 {
            u64::MAX
        } else {
            i as u64
        };
        let payload = Payload::new(i as u64 + 1, &text);
        let (token, bytes, pointer) = payload.observe();
        people.insert(
            id,
            Expected {
                score,
                token,
                bytes,
                pointer,
                removed: fill,
            },
        );
        actor
            .with(|s, _| {
                Ok(db.insert::<People1>(
                    s,
                    id,
                    Person1 {
                        score,
                        payload,
                        removed: [fill; 256],
                    },
                ))
            })
            .unwrap()
            .unwrap();
        audit_v1(&actor, &db, &people, &children, &trash);
    }
    let ids = people.keys().copied().collect::<Vec<_>>();
    for i in 0..posts {
        let pick = input.byte() as usize;
        let linked = input.byte() & 1 != 0 && !ids.is_empty();
        let note = u64::from(input.byte());
        let row = Post1 {
            parent: if linked { ids[pick % ids.len()] } else { 0 },
            linked,
            note,
        };
        children.insert(i as u64, row);
        actor
            .with(|s, _| Ok(db.insert::<Posts1>(s, i as u64, row)))
            .unwrap()
            .unwrap();
        audit_v1(&actor, &db, &people, &children, &trash);
    }
    for i in 0..obsolete {
        let token = 100 + i as u64;
        let payload = Payload::new(token, "removed-table-owner");
        actor
            .with(|s, _| Ok(db.insert::<Trash1>(s, i as u64, Trash { payload })))
            .unwrap()
            .unwrap();
        trash.insert(i as u64, token);
        audit_v1(&actor, &db, &people, &children, &trash);
    }
    if let Some((&id, expected)) = people.first_key_value() {
        for (key, token, error) in [
            (id, 1000, Error::DuplicatePrimary),
            (10000, 1001, Error::Unique { index: 1 }),
        ] {
            let payload = Payload::new(token, "rejected-owner");
            assert_eq!(
                actor
                    .with(|s, _| Ok(db.insert::<People1>(
                        s,
                        key,
                        Person1 {
                            score: expected.score,
                            payload,
                            removed: [0; 256]
                        }
                    )))
                    .unwrap(),
                Err(error)
            );
            audit_v1(&actor, &db, &people, &children, &trash);
        }
        assert_eq!(
            actor
                .with(|s, _| Ok(db.insert::<Posts1>(
                    s,
                    10000,
                    Post1 {
                        parent: 9988,
                        linked: true,
                        note: 0
                    }
                )))
                .unwrap(),
            Err(Error::MissingParent { table: 0 })
        );
        audit_v1(&actor, &db, &people, &children, &trash);
    }
    drop(db);
    let (actor, db) = root::second(actor);
    assert_eq!(token_set(), people.values().map(|e| e.token).collect());
    actor
        .read(|s, _| {
            db.read::<People2, _>(s, |t| {
                let expected = people
                    .iter()
                    .map(|(id, e)| {
                        (
                            *id,
                            e.score * 2 + 1,
                            2,
                            (e.token, e.bytes.clone(), e.pointer),
                        )
                    })
                    .collect::<Vec<_>>();
                assert_eq!(
                    t.rows((Unbounded, Unbounded), None, 32, |id, r| Ok((
                        id,
                        r.points,
                        r.revision,
                        r.payload.observe()
                    )))
                    .collect::<Result<Vec<_>>>()?,
                    expected
                );
                let mut index = people
                    .iter()
                    .map(|(id, e)| (e.score * 2 + 1, *id))
                    .collect::<Vec<_>>();
                index.sort();
                assert_eq!(
                    t.index::<Points2>()
                        .entries((Unbounded, Unbounded), None, 32)?
                        .collect::<Result<Vec<_>>>()?,
                    index
                );
                Ok(())
            })
            .unwrap();
            db.read::<Posts2, _>(s, |t| {
                assert_eq!(
                    t.rows((Unbounded, Unbounded), None, 32, |id, r| Ok((id, *r)))
                        .collect::<Result<Vec<_>>>()?,
                    children
                        .iter()
                        .map(|(id, r)| (
                            *id,
                            Post2 {
                                owner: r.parent,
                                active: r.linked,
                                tag: 0,
                                note: r.note,
                                added: 42
                            }
                        ))
                        .collect::<Vec<_>>()
                );
                let mut owners = children
                    .iter()
                    .filter(|(_, r)| r.linked)
                    .map(|(id, r)| (r.parent, *id))
                    .collect::<Vec<_>>();
                owners.sort();
                assert_eq!(
                    t.index::<Owner2>()
                        .entries((Unbounded, Unbounded), None, 32)?
                        .collect::<Result<Vec<_>>>()?,
                    owners
                );
                let tags = children
                    .iter()
                    .filter(|(_, r)| r.linked)
                    .map(|(id, _)| (0, *id))
                    .collect::<Vec<_>>();
                assert_eq!(
                    t.index::<TagRef2>()
                        .entries((Unbounded, Unbounded), None, 32)?
                        .collect::<Result<Vec<_>>>()?,
                    tags
                );
                Ok(())
            })
            .unwrap();
            db.read::<Tags2, _>(s, |t| {
                assert_eq!(
                    t.rows((Unbounded, Unbounded), None, 2, |id, r| Ok((id, *r)))
                        .collect::<Result<Vec<_>>>()?,
                    [(0, Tag { value: 7 })]
                );
                assert_eq!(t.index::<TagValue>().first(7), Some(0));
                Ok(())
            })
            .unwrap();
            db.read::<Audit2, _>(s, |t| {
                assert!(t.is_empty());
                Ok(())
            })
            .unwrap();
            Ok(())
        })
        .unwrap();
    drop(db);
    let (actor, db) = root::third(actor);
    audit_v3(&actor, &db, &people, &children);
    // Exercise the changed relationship after rebuilding, with a complete oracle.
    if let Some((&id, _)) = people.first_key_value() {
        let nullified = children
            .values()
            .filter(|r| r.linked && r.parent == id)
            .count();
        assert_eq!(
            actor
                .with(|s, _| Ok(db.remove_with_effects::<People3>(s, id, Limits::default())))
                .unwrap(),
            Ok(cdk_rsx_ashroot::RemoveOutcome {
                deleted: 1,
                nullified
            })
        );
        people.remove(&id);
        for r in children.values_mut() {
            if r.linked && r.parent == id {
                r.linked = false;
                r.parent = 0;
            }
        }
        audit_v3(&actor, &db, &people, &children);
    }
    assert_eq!(token_set(), people.values().map(|e| e.token).collect());
    drop(db);
    drop(actor);
    assert!(token_set().is_empty());
    stable::run(data);
}
mod stable {
    use super::*;
    use cdk_rsx_collections::hylix::{
        Blob, OwnedRecord,
        ownership::{self, Owned, Owners},
    };
    use cdk_rsx_engine_hylix::{Codec, HylixValue};
    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Old {
        label: u64,
        payload: Blob,
        obsolete: Blob,
        pad: [u8; 256],
    }
    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Next {
        label: u64,
        payload: Blob,
        added: u64,
    }
    struct OldTable;
    struct NextTable;
    struct OldDb;
    struct NextDb;
    struct Label;
    macro_rules! table {
        ($t:ty,$r:ty) => {
            unsafe impl TableSpec for $t {
                type Key = u64;
                type Row = $r;
                type Backend = cdk_rsx_ashroot::backend::Hylix;
                type Position = I0;
                type Indexes = cdk_rsx_ashroot::list![Unique<Label>];
                const POLICY: [u8; 32] = POLICY;
            }
            impl Projection<$t> for Label {
                type Key = u64;
                type Position = I0;
                const POLICY: [u8; 32] = POLICY;
                fn project(r: &$r) -> Result<Option<u64>> {
                    Ok(Some(r.label))
                }
            }
        };
    }
    table!(OldTable, Old);
    table!(NextTable, Next);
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
    fn convert<'s>(o: &'s Owners, row: Owned<'s, Old>) -> Result<Owned<'s, Next>> {
        let OldFields {
            label,
            payload,
            obsolete,
            pad,
        } = Old::split_owned(row);
        drop(obsolete);
        drop(pad);
        Ok(Next::from_owned_fields(
            o,
            NextFields {
                label: o.plain(label.into_plain() + 1),
                payload,
                added: o.plain(42),
            },
        ))
    }
    mod root {
        use super::*;
        pub mod old {
            use super::*;
            cdk_rsx_store::module_memory! {owner=crate::targets::ashroot_migration::stable::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::targets::ashroot_migration::stable::root) db:cdk_rsx_ashroot::Memory<OldDb>}}
        }
        pub mod next {
            use super::*;
            cdk_rsx_store::module_memory! {owner=crate::targets::ashroot_migration::stable::root,data=(),dependencies=[POLICY];pub struct Memory;pub struct Children{pub(in crate::targets::ashroot_migration::stable::root) db:cdk_rsx_ashroot::Memory<NextDb>}}
        }
        pub fn install() -> (Actor<old::Memory>, Database<OldDb>, support::Ledger) {
            let (store, ledger) = support::stable_store();
            let actor = store
                .install(&old::KEY, |s| {
                    let r = s.create(&old::KEY, ())?;
                    r.reference()
                        .children(s, &old::KEY)?
                        .db
                        .attach(s, Database::create(s, &Default::default()).unwrap())?;
                    Ok(r)
                })
                .unwrap();
            let db = actor
                .read(|s, r| {
                    Ok(Database::bind(
                        s,
                        r.children(s, &old::KEY)?.db.reference(s)?.unwrap(),
                        Default::default(),
                    )
                    .unwrap())
                })
                .unwrap();
            (actor, db, ledger)
        }
        pub fn convert(actor: Actor<old::Memory>) -> (Actor<next::Memory>, Database<NextDb>) {
            let actor = actor
                .upgrade(
                    &old::KEY,
                    &next::KEY,
                    |_, ()| Ok(()),
                    |u, old, new| {
                        let target = migration::migrate::<OldDb, NextDb, _>(
                            u,
                            old.db.take(u.scope())?.unwrap(),
                            &Default::default(),
                            cdk_rsx_ashroot::mappers!(migration::from::<OldTable, _>(
                                migration::HylixValues(super::convert)
                            )),
                            Limits::default(),
                        );
                        new.db.attach(u.scope(), target)?;
                        Ok(())
                    },
                )
                .unwrap();
            let db = actor
                .read(|s, r| {
                    Ok(Database::bind(
                        s,
                        r.children(s, &next::KEY)?.db.reference(s)?.unwrap(),
                        Default::default(),
                    )
                    .unwrap())
                })
                .unwrap();
            (actor, db)
        }
    }
    fn descriptor(blob: &Blob) -> Vec<u8> {
        let mut out = vec![0; <Blob as Codec>::SIZE];
        blob.encode(&mut out);
        out
    }
    pub fn run(data: &[u8]) {
        let mut input = Input::new(data);
        let count = input.byte() as usize % 19;
        let (actor, db, ledger) = root::install();
        let mut rows = BTreeMap::new();
        for id in 0..count {
            let fill = input.byte();
            let payload = vec![fill; 113 + id];
            let obsolete = vec![fill ^ 255; 619 + id];
            actor
                .with(|s, _| {
                    Ok(ownership::scope(|o| {
                        db.insert::<OldTable>(
                            s,
                            id as u64,
                            Old::from_owned_fields(
                                o,
                                OldFields {
                                    label: o.plain(id as u64 * 17),
                                    payload: o.blob(&payload),
                                    obsolete: o.blob(&obsolete),
                                    pad: o.plain([fill; 256]),
                                },
                            ),
                        )
                    }))
                })
                .unwrap()
                .unwrap();
            let desc = actor
                .read(|s, _| {
                    Ok(db
                        .read::<OldTable, _>(s, |t| {
                            t.with_row(id as u64, |r| descriptor(&r.unwrap().payload))
                        })
                        .unwrap())
                })
                .unwrap();
            rows.insert(id as u64, (id as u64 * 17 + 1, 42u64, payload, desc));
            actor
                .read(|s, _| {
                    Ok(db
                        .read::<OldTable, _>(s, |t| {
                            assert_eq!(
                                t.rows((Unbounded, Unbounded), None, 32, |id, r| Ok((
                                    id,
                                    (
                                        r.label + 1,
                                        42u64,
                                        r.payload.to_transient(),
                                        descriptor(&r.payload)
                                    )
                                )))
                                .collect::<Result<Vec<_>>>()?,
                                rows.iter()
                                    .map(|(id, r)| (*id, r.clone()))
                                    .collect::<Vec<_>>()
                            );
                            let mut index = rows
                                .iter()
                                .map(|(id, (label, _, _, _))| (*label - 1, *id))
                                .collect::<Vec<_>>();
                            index.sort();
                            assert_eq!(
                                t.index::<Label>()
                                    .entries((Unbounded, Unbounded), None, 32)?
                                    .collect::<Result<Vec<_>>>()?,
                                index
                            );
                            t.rows((Unbounded, Unbounded), None, 32, |id, r| {
                                assert_eq!(
                                    r.obsolete.to_transient(),
                                    vec![r.payload.to_transient()[0] ^ 255; 619 + id as usize]
                                );
                                assert_eq!(r.pad, [r.payload.to_transient()[0]; 256]);
                                Ok(())
                            })
                            .collect::<Result<Vec<_>>>()?;
                            Ok(())
                        })
                        .unwrap())
                })
                .unwrap();
        }
        drop(db);
        let (actor, db) = root::convert(actor);
        for id in 0..count {
            assert!(!ledger.borrow().values().any(|n| *n == (619 + id) as u64));
        }
        actor
            .read(|s, _| {
                Ok(db
                    .read::<NextTable, _>(s, |t| {
                        assert_eq!(
                            t.rows((Unbounded, Unbounded), None, 32, |id, r| Ok((
                                id,
                                (
                                    r.label,
                                    r.added,
                                    r.payload.to_transient(),
                                    descriptor(&r.payload)
                                )
                            )))
                            .collect::<Result<Vec<_>>>()?,
                            rows.iter()
                                .map(|(id, r)| (*id, r.clone()))
                                .collect::<Vec<_>>()
                        );
                        let mut index = rows
                            .iter()
                            .map(|(id, (label, _, _, _))| (*label, *id))
                            .collect::<Vec<_>>();
                        index.sort();
                        assert_eq!(
                            t.index::<Label>()
                                .entries((Unbounded, Unbounded), None, 32)?
                                .collect::<Result<Vec<_>>>()?,
                            index
                        );
                        Ok(())
                    })
                    .unwrap())
            })
            .unwrap();
        drop(db);
        drop(actor);
        assert!(ledger.borrow().is_empty());
    }
}
