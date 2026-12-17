//! Relationship planning rejects complete candidate batches before any mutation.
#![feature(arbitrary_self_types_pointers, rustc_attrs)]
#![allow(internal_features)]

use cdk_rsx_ashroot::{
    Cascade, Database, DatabaseSpec, Error, Foreign, I0, I1, I2, I3, Limits, NullableProjection,
    Projection, RemoveOutcome, Restrict, Result, SetNull, TableSpec, Unique,
    backend::{Nyxus, Resources},
};
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_store::{Actor, ReadScope, Scope};
use core::ops::Bound::Unbounded;

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "ashroot-relationship-integration-v1",
    &[include_str!("relations.rs")],
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData)]
struct Parent {
    tag: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData)]
struct Row {
    a: u64,
    a_set: bool,
    b: u64,
    b_set: bool,
    c: u64,
    c_set: bool,
    code: u64,
    require_pair: bool,
}
impl Row {
    fn new(a: Option<u64>, b: Option<u64>, c: Option<u64>, code: u64) -> Self {
        Self {
            a: a.unwrap_or(0),
            a_set: a.is_some(),
            b: b.unwrap_or(0),
            b_set: b.is_some(),
            c: c.unwrap_or(0),
            c_set: c.is_some(),
            code,
            require_pair: false,
        }
    }
}
struct Parents;
struct Rows;
struct App;
struct A;
struct B;
struct C;
struct Composite;
unsafe impl TableSpec for Parents {
    type Key = u64;
    type Row = Parent;
    type Backend = Nyxus;
    type Indexes = cdk_rsx_ashroot::list![];
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
}
unsafe impl TableSpec for Rows {
    type Key = u64;
    type Row = Row;
    type Backend = Nyxus;
    type Position = I1;
    type Indexes = cdk_rsx_ashroot::list![Foreign<A,Parents,SetNull>, Foreign<B,Parents,SetNull>, Unique<Composite>, Foreign<C,Parents,Cascade>];
    const POLICY: [u8; 32] = POLICY;
    fn validate(row: &Row) -> Result<()> {
        if row.require_pair && row.a_set != row.b_set {
            Err(Error::InvalidKey)
        } else {
            Ok(())
        }
    }
}
impl DatabaseSpec for App {
    type Key = u64;
    type Tables = cdk_rsx_ashroot::list![Parents, Rows];
    const POLICY: [u8; 32] = POLICY;
}
macro_rules! nullable {
    ($projection:ident,$position:ty,$field:ident,$present:ident) => {
        impl Projection<Rows> for $projection {
            type Key = u64;
            type Position = $position;
            const POLICY: [u8; 32] = POLICY;
            fn project(row: &Row) -> Result<Option<u64>> {
                Ok(row.$present.then_some(row.$field))
            }
        }
        // Row is a resource-free Copy value. The candidate owns no aliases and
        // differs from the original only in this reference's presence flag.
        unsafe impl NullableProjection<Rows> for $projection {
            fn preview<R>(row: &Row, read: impl FnOnce(&Row) -> Result<R>) -> Result<R> {
                let mut candidate = *row;
                Self::clear(&mut candidate);
                read(&candidate)
            }
            fn clear(row: &mut Row) {
                row.$present = false;
            }
        }
    };
}
nullable!(A, I0, a, a_set);
nullable!(B, I1, b, b_set);
impl Projection<Rows> for C {
    type Key = u64;
    type Position = I3;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Row) -> Result<Option<u64>> {
        Ok(row.c_set.then_some(row.c))
    }
}
impl Projection<Rows> for Composite {
    type Key = (u64, u64, u64);
    type Position = I2;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &Row) -> Result<Option<Self::Key>> {
        Ok(Some((
            if row.a_set { row.a } else { 0 },
            if row.b_set { row.b } else { 0 },
            row.code,
        )))
    }
}

mod root {
    use super::*;
    use cdk_rsx_store::Store;
    cdk_rsx_store::module_memory! { owner=crate::root,data=(),dependencies=[POLICY];
    pub(crate) struct Memory; pub struct Children { db:cdk_rsx_ashroot::Memory<App> } }
    pub fn install() -> (Actor<Memory>, Database<App>) {
        let actor = Store::default()
            .install(&KEY, |scope| {
                let root = scope.create(&KEY, ())?;
                root.reference().children(scope, &KEY)?.db.attach(
                    scope,
                    Database::create(scope, &Resources::default()).unwrap(),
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
type Entries = Vec<(u64, u64)>;
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    parents: Vec<u64>,
    rows: Vec<(u64, Row)>,
    unique: Vec<((u64, u64, u64), u64)>,
    references: [Entries; 3],
}
struct Fixture {
    actor: Actor<root::Memory>,
    db: Database<App>,
}
impl Fixture {
    fn new() -> Self {
        let (actor, db) = root::install();
        Self { actor, db }
    }
    fn write<R>(&self, call: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        self.actor.with(|scope, _| Ok(call(scope))).unwrap()
    }
    fn read<R>(&self, call: impl for<'s> FnOnce(&ReadScope<'s>) -> Result<R>) -> Result<R> {
        self.actor.read(|scope, _| Ok(call(scope))).unwrap()
    }
    fn parent(&self, id: u64) {
        self.write(|scope| self.db.insert::<Parents>(scope, id, Parent { tag: id }))
            .unwrap();
    }
    fn row(&self, id: u64, row: Row) {
        self.write(|scope| self.db.insert::<Rows>(scope, id, row))
            .unwrap();
    }
    fn remove(&self, id: u64, limits: Limits) -> Result<RemoveOutcome> {
        self.write(|scope| self.db.remove_with_effects::<Parents>(scope, id, limits))
    }
    fn snapshot(&self) -> Snapshot {
        self.read(|scope| {
            let parents = self.db.read::<Parents, _>(scope, |table| {
                let mut ids = [0; 16];
                let n = table.scan_keys((Unbounded, Unbounded), None, &mut ids)?;
                Ok(ids[..n].to_vec())
            })?;
            self.db.read::<Rows, _>(scope, |table| {
                let mut ids = [0; 16];
                let n = table.scan_keys((Unbounded, Unbounded), None, &mut ids)?;
                let mut rows = Vec::new();
                for &id in &ids[..n] {
                    rows.push((id, table.with_row(id, |row| *row.unwrap())?));
                }
                let mut unique = [((0, 0, 0), 0); 16];
                let n =
                    table
                        .index::<Composite>()
                        .scan((Unbounded, Unbounded), None, &mut unique)?;
                let unique = unique[..n].to_vec();
                let mut refs = [(0, 0); 16];
                let n = table
                    .index::<A>()
                    .scan((Unbounded, Unbounded), None, &mut refs)?;
                let a = refs[..n].to_vec();
                let n = table
                    .index::<B>()
                    .scan((Unbounded, Unbounded), None, &mut refs)?;
                let b = refs[..n].to_vec();
                let n = table
                    .index::<C>()
                    .scan((Unbounded, Unbounded), None, &mut refs)?;
                let c = refs[..n].to_vec();
                Ok(Snapshot {
                    parents,
                    rows,
                    unique,
                    references: [a, b, c],
                })
            })
        })
        .unwrap()
    }
}

#[test]
fn two_null_candidates_cannot_acquire_the_same_unique_key() {
    let f = Fixture::new();
    f.parent(1);
    f.row(10, Row::new(Some(1), None, None, 0));
    f.row(11, Row::new(None, Some(1), None, 0));
    let before = f.snapshot();
    assert_eq!(
        f.remove(1, Limits::default()),
        Err(Error::Unique { index: 2 })
    );
    assert_eq!(f.snapshot(), before);
}

#[test]
fn null_candidate_cannot_collide_with_an_unaffected_unique_owner() {
    let f = Fixture::new();
    f.parent(1);
    f.row(10, Row::new(Some(1), None, None, 0));
    f.row(11, Row::new(None, None, None, 0));
    let before = f.snapshot();
    assert_eq!(
        f.remove(1, Limits::default()),
        Err(Error::Unique { index: 2 })
    );
    assert_eq!(f.snapshot(), before);
}

#[test]
fn cascade_deletion_frees_a_unique_key_for_the_surviving_null_candidate() {
    let f = Fixture::new();
    f.parent(1);
    let mut survivor = Row::new(Some(1), None, None, 0);
    f.row(10, survivor);
    f.row(11, Row::new(None, None, Some(1), 0));
    assert_eq!(
        f.remove(1, Limits::default()),
        Ok(RemoveOutcome {
            deleted: 2,
            nullified: 1
        })
    );
    survivor.a_set = false;
    assert_eq!(
        f.snapshot(),
        Snapshot {
            parents: vec![],
            rows: vec![(10, survivor)],
            unique: vec![((0, 0, 0), 10)],
            references: [vec![], vec![], vec![]]
        }
    );
}

#[test]
fn all_null_fields_form_one_candidate_before_row_validation() {
    let f = Fixture::new();
    f.parent(1);
    let mut row = Row::new(Some(1), Some(1), None, 0);
    row.require_pair = true;
    f.row(10, row);
    assert_eq!(
        f.remove(1, Limits::default()),
        Ok(RemoveOutcome {
            deleted: 1,
            nullified: 1
        })
    );
    row.a_set = false;
    row.b_set = false;
    assert_eq!(f.snapshot().rows, vec![(10, row)]);
    assert_eq!(f.snapshot().references, [vec![], vec![], vec![]]);
}

#[test]
fn invalid_complete_null_candidate_rejects_without_any_primary_or_index_change() {
    let f = Fixture::new();
    f.parent(1);
    f.parent(2);
    let mut row = Row::new(Some(1), Some(2), None, 0);
    row.require_pair = true;
    f.row(10, row);
    let before = f.snapshot();
    assert_eq!(f.remove(1, Limits::default()), Err(Error::InvalidKey));
    assert_eq!(f.snapshot(), before);
}

#[test]
fn cascade_and_set_null_on_the_same_row_only_delete_it() {
    let f = Fixture::new();
    f.parent(1);
    f.row(10, Row::new(Some(1), Some(1), Some(1), 0));
    assert_eq!(
        f.remove(1, Limits::default()),
        Ok(RemoveOutcome {
            deleted: 2,
            nullified: 0
        })
    );
    assert!(f.snapshot().rows.is_empty());
    assert_eq!(f.snapshot().references, [vec![], vec![], vec![]]);
}

#[test]
fn row_edge_and_byte_limits_leave_every_part_of_the_relation_unchanged() {
    for limits in [
        Limits {
            rows: 1,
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
        let f = Fixture::new();
        f.parent(1);
        f.row(10, Row::new(Some(1), Some(1), None, 0));
        let before = f.snapshot();
        assert_eq!(f.remove(1, limits), Err(Error::Limit));
        assert_eq!(f.snapshot(), before);
    }
}

#[test]
fn exact_delete_limits_include_superseded_intents_and_grouped_survivors() {
    use cdk_rsx_ashroot::{RowId, index::Indexes, planner::Nullify};
    use core::mem::size_of;

    // Both tables have keys 1 and 2. A and B point to parent 1, C cascades
    // from parent 2. Reversing root order changes temporary planning work,
    // but leaves the same grouped edit on row 3 and the same final indexes.
    for roots in [[1, 2, 1], [2, 1, 2]] {
        let f = Fixture::new();
        for id in 1..=3 {
            f.parent(id);
        }
        f.row(1, Row::new(Some(1), Some(1), Some(2), 1));
        f.row(2, Row::new(Some(1), None, Some(2), 2));
        let mut survivor = Row::new(Some(1), Some(1), Some(3), 3);
        survivor.require_pair = true;
        f.row(3, survivor);
        let bystander = Row::new(Some(3), None, Some(3), 4);
        f.row(4, bystander);
        let before = f.snapshot();

        // Derive the logical charge from this fixed graph, independently of
        // the planner's reverse lookups. The first order stages three edits
        // on rows later deleted. Both orders clear two fields on one survivor.
        let (intents, staged_rows) = if roots[0] == 1 { (5, 3) } else { (2, 1) };
        let deleted = 4;
        let edits = 2;
        let planning = (2 * deleted + staged_rows) * size_of::<RowId<u64>>()
            + 2 * intents * size_of::<Nullify<u64>>();
        // The native preparation record carries a key, index delta and list
        // of field positions. Model the two copies and selected key sets too.
        type Delta = <<Rows as TableSpec>::Indexes as Indexes<Rows>>::Delta;
        let change = size_of::<(u64, Delta, Vec<usize>)>();
        let preparation =
            edits * (2 * change + size_of::<usize>()) + (edits + deleted) * size_of::<u64>();
        let exact = Limits {
            rows: deleted + 1,
            edges: 7,
            bytes: planning + preparation,
        };
        let remove = |limits| f.write(|scope| f.db.remove_many::<Parents>(scope, roots, limits));
        for short in [
            Limits {
                rows: exact.rows - 1,
                ..exact
            },
            Limits {
                edges: exact.edges - 1,
                ..exact
            },
            Limits {
                bytes: exact.bytes - 1,
                ..exact
            },
        ] {
            assert_eq!(remove(short), Err(Error::Limit), "{roots:?}, {short:?}");
            assert_eq!(f.snapshot(), before);
        }
        assert_eq!(
            remove(exact),
            Ok(RemoveOutcome {
                deleted,
                nullified: 1
            })
        );
        survivor.a_set = false;
        survivor.b_set = false;
        assert_eq!(
            f.snapshot(),
            Snapshot {
                parents: vec![3],
                rows: vec![(3, survivor), (4, bystander)],
                unique: vec![((0, 0, 3), 3), ((3, 0, 4), 4)],
                references: [vec![(3, 4)], vec![], vec![(3, 3), (3, 4)]],
            }
        );
    }
}

mod cyclic {
    use super::*;
    #[derive(Clone, Copy, Debug, PartialEq, Eq, NyxusData)]
    struct Node {
        parent: u64,
        parent_set: bool,
        lock: u64,
        lock_set: bool,
    }
    impl Node {
        fn new(parent: Option<u64>, lock: Option<u64>) -> Self {
            Self {
                parent: parent.unwrap_or(0),
                parent_set: parent.is_some(),
                lock: lock.unwrap_or(0),
                lock_set: lock.is_some(),
            }
        }
    }
    struct Nodes;
    struct Graph;
    struct ParentLink;
    struct Lock;
    unsafe impl TableSpec for Nodes {
        type Key = u64;
        type Row = Node;
        type Backend = Nyxus;
        type Position = I0;
        type Indexes =
            cdk_rsx_ashroot::list![Foreign<ParentLink,Nodes,Cascade>,Foreign<Lock,Nodes,Restrict>];
        const POLICY: [u8; 32] = POLICY;
    }
    impl Projection<Nodes> for ParentLink {
        type Key = u64;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Node) -> Result<Option<u64>> {
            Ok(row.parent_set.then_some(row.parent))
        }
    }
    impl Projection<Nodes> for Lock {
        type Key = u64;
        type Position = I1;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Node) -> Result<Option<u64>> {
            Ok(row.lock_set.then_some(row.lock))
        }
    }
    impl DatabaseSpec for Graph {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![Nodes];
        const POLICY: [u8; 32] = POLICY;
    }
    mod root {
        use super::*;
        use cdk_rsx_store::Store;
        cdk_rsx_store::module_memory! {owner=crate::cyclic::root,data=(),dependencies=[POLICY];
        pub(crate) struct Memory; pub struct Children{db:cdk_rsx_ashroot::Memory<Graph>}}
        pub fn install() -> (Actor<Memory>, Database<Graph>) {
            let actor = Store::default()
                .install(&KEY, |scope| {
                    let root = scope.create(&KEY, ())?;
                    root.reference().children(scope, &KEY)?.db.attach(
                        scope,
                        Database::create(scope, &Resources::default()).unwrap(),
                    )?;
                    Ok(root)
                })
                .unwrap();
            let db = actor
                .read(|scope, root| {
                    Ok(Database::bind(
                        scope,
                        root.children(scope, &KEY)?.db.reference(scope)?.unwrap(),
                        Resources::default(),
                    )
                    .unwrap())
                })
                .unwrap();
            (actor, db)
        }
    }
    #[test]
    fn real_cascade_cycle_terminates_and_counts_each_row_once() {
        let (actor, db) = root::install();
        actor
            .with(|scope, _| {
                db.insert::<Nodes>(scope, 1, Node::new(None, None)).unwrap();
                db.insert::<Nodes>(scope, 2, Node::new(Some(1), None))
                    .unwrap();
                db.replace::<Nodes>(scope, 1, Node::new(Some(2), None))
                    .unwrap();
                assert_eq!(
                    db.remove_with_effects::<Nodes>(scope, 1, Limits::default()),
                    Ok(RemoveOutcome {
                        deleted: 2,
                        nullified: 0
                    })
                );
                Ok(())
            })
            .unwrap();
        actor
            .read(|scope, _| {
                Ok(db
                    .read::<Nodes, _>(scope, |table| {
                        assert_eq!(table.len(), 0);
                        let mut out = [(0, 0); 4];
                        assert_eq!(
                            table.index::<ParentLink>().scan(
                                (Unbounded, Unbounded),
                                None,
                                &mut out
                            )?,
                            0
                        );
                        Ok(())
                    })
                    .unwrap())
            })
            .unwrap();
    }
    #[test]
    fn restrict_on_a_row_in_the_same_cascade_cycle_still_blocks_everything() {
        let (actor, db) = root::install();
        actor
            .with(|scope, _| {
                db.insert::<Nodes>(scope, 1, Node::new(None, None)).unwrap();
                db.insert::<Nodes>(scope, 2, Node::new(Some(1), Some(1)))
                    .unwrap();
                db.replace::<Nodes>(scope, 1, Node::new(Some(2), None))
                    .unwrap();
                assert_eq!(
                    db.remove_with_effects::<Nodes>(scope, 1, Limits::default()),
                    Err(Error::Restricted { table: 0 })
                );
                Ok(())
            })
            .unwrap();
        actor
            .read(|scope, _| {
                Ok(db
                    .read::<Nodes, _>(scope, |table| {
                        assert_eq!(table.len(), 2);
                        table
                            .with_row(1, |row| assert_eq!(row, Some(&Node::new(Some(2), None))))?;
                        table.with_row(2, |row| {
                            assert_eq!(row, Some(&Node::new(Some(1), Some(1))))
                        })?;
                        let mut out = [(0, 0); 4];
                        let n = table.index::<ParentLink>().scan(
                            (Unbounded, Unbounded),
                            None,
                            &mut out,
                        )?;
                        assert_eq!(&out[..n], &[(1, 2), (2, 1)]);
                        let n =
                            table
                                .index::<Lock>()
                                .scan((Unbounded, Unbounded), None, &mut out)?;
                        assert_eq!(&out[..n], &[(1, 2)]);
                        Ok(())
                    })
                    .unwrap())
            })
            .unwrap();
    }
}

#[cfg(feature = "hylix")]
mod stable {
    use super::*;
    use cdk_rsx_ashroot::backend::Hylix;
    use cdk_rsx_collections::hylix::{Blob, OwnedRecord, ownership};
    use cdk_rsx_engine_hylix::{Arena, Block, Codec, HylixValue, Storage};
    use cdk_rsx_platform::memory::VecMemory;
    use std::{cell::RefCell, collections::HashMap, rc::Rc};

    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Nested {
        blob: Blob,
    }
    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Stored {
        parent: u64,
        present: bool,
        nested: Nested,
    }
    struct StoredRows;
    struct StableApp;
    struct Link;
    unsafe impl TableSpec for StoredRows {
        type Key = u64;
        type Row = Stored;
        type Backend = Hylix;
        type Position = I1;
        type Indexes = cdk_rsx_ashroot::list![Foreign<Link,Parents,SetNull>];
        const POLICY: [u8; 32] = POLICY;
    }
    impl DatabaseSpec for StableApp {
        type Key = u64;
        type Tables = cdk_rsx_ashroot::list![Parents, StoredRows];
        const POLICY: [u8; 32] = POLICY;
    }
    impl Projection<StoredRows> for Link {
        type Key = u64;
        type Position = I0;
        const POLICY: [u8; 32] = POLICY;
        fn project(row: &Stored) -> Result<Option<u64>> {
            Ok(row.present.then_some(row.parent))
        }
    }
    // Hylix decoded descriptors are inert snapshots. Codec roundtripping makes
    // a candidate without duplicating an owning edge; clear edits only a bool.
    unsafe impl NullableProjection<StoredRows> for Link {
        fn preview<R>(row: &Stored, read: impl FnOnce(&Stored) -> Result<R>) -> Result<R> {
            let mut bytes = vec![0; Stored::SIZE];
            row.encode(&mut bytes);
            let mut candidate = Stored::decode(&bytes).map_err(|_| Error::Corrupt)?;
            Self::clear(&mut candidate);
            read(&candidate)
        }
        fn clear(row: &mut Stored) {
            row.present = false;
        }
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
    mod root {
        use super::*;
        use cdk_rsx_store::Store;
        cdk_rsx_store::module_memory! {owner=crate::stable::root,data=(),dependencies=[POLICY];
        pub(crate) struct Memory;pub struct Children{db:cdk_rsx_ashroot::Memory<StableApp>}}
        pub fn install() -> (Actor<Memory>, Database<StableApp>, Ledger) {
            let live = Rc::new(RefCell::new(HashMap::new()));
            let store = Store::default()
                .with_hylix(Counted {
                    arena: Arena::format(VecMemory::new(), [81; 32]).unwrap(),
                    live: live.clone(),
                })
                .unwrap();
            let actor = store
                .install(&KEY, |scope| {
                    let root = scope.create(&KEY, ())?;
                    root.reference().children(scope, &KEY)?.db.attach(
                        scope,
                        Database::create(scope, &Resources::default()).unwrap(),
                    )?;
                    Ok(root)
                })
                .unwrap();
            let db = actor
                .read(|scope, root| {
                    Ok(Database::bind(
                        scope,
                        root.children(scope, &KEY)?.db.reference(scope)?.unwrap(),
                        Resources::default(),
                    )
                    .unwrap())
                })
                .unwrap();
            (actor, db, live)
        }
    }
    fn descriptor(blob: &Blob) -> Vec<u8> {
        let mut out = vec![0; Blob::SIZE];
        blob.encode(&mut out);
        out
    }
    #[test]
    fn null_clear_preserves_nested_stable_payload_identity_and_retires_it_once() {
        let (actor, db, live) = root::install();
        actor
            .with(|scope, _| {
                db.insert::<Parents>(scope, 1, Parent { tag: 1 }).unwrap();
                ownership::scope(|owners| {
                    let nested = Nested::from_owned_fields(
                        owners,
                        NestedFields {
                            blob: owners.blob(&vec![0x5a; 317]),
                        },
                    );
                    db.insert::<StoredRows>(
                        scope,
                        10,
                        Stored::from_owned_fields(
                            owners,
                            StoredFields {
                                parent: owners.plain(1),
                                present: owners.plain(true),
                                nested,
                            },
                        ),
                    )
                    .unwrap();
                });
                Ok(())
            })
            .unwrap();
        let before = actor
            .read(|scope, _| {
                Ok(db
                    .read::<StoredRows, _>(scope, |table| {
                        table.with_row(10, |row| descriptor(&row.unwrap().nested.blob))
                    })
                    .unwrap())
            })
            .unwrap();
        assert_eq!(live.borrow().values().filter(|&&n| n == 317).count(), 1);
        actor
            .with(|scope, _| {
                assert_eq!(
                    db.remove_with_effects::<Parents>(scope, 1, Limits::default()),
                    Ok(RemoveOutcome {
                        deleted: 1,
                        nullified: 1
                    })
                );
                Ok(())
            })
            .unwrap();
        actor
            .read(|scope, _| {
                Ok(db
                    .read::<StoredRows, _>(scope, |table| {
                        let mut out = [(0, 0); 4];
                        assert_eq!(
                            table
                                .index::<Link>()
                                .scan((Unbounded, Unbounded), None, &mut out)?,
                            0
                        );
                        table.with_row(10, |row| {
                            let row = row.unwrap();
                            assert!(!row.present);
                            assert_eq!(row.parent, 1);
                            assert_eq!(descriptor(&row.nested.blob), before);
                            assert_eq!(row.nested.blob.to_transient(), vec![0x5a; 317]);
                        })
                    })
                    .unwrap())
            })
            .unwrap();
        assert_eq!(live.borrow().values().filter(|&&n| n == 317).count(), 1);
        drop(db);
        drop(actor);
        assert!(live.borrow().is_empty());
    }
}
