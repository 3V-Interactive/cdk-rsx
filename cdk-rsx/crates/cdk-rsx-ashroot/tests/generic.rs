//! Application helpers need only the public database and table-membership bounds.
#![feature(rustc_attrs)]
#![allow(internal_features)]

use cdk_rsx_ashroot::{
    Database, DatabaseSpec, Error, Limits, Result, RowInput, TableIn,
    backend::{Nyxus, Resources},
};
use cdk_rsx_store::{Access, Actor, Scope, Store};

cdk_rsx_ashroot::record! { struct Row { score: u64 } }
cdk_rsx_ashroot::table! {
    unsafe First {
        key:u64,row:Row,backend:Nyxus,position:cdk_rsx_ashroot::I0,
        indexes:cdk_rsx_ashroot::list![cdk_rsx_ashroot::Unique<Score>],policy:Row::ASHROOT_POLICY,
    }
}
cdk_rsx_ashroot::table! {
    unsafe Second {
        key:u64,row:Row,backend:Nyxus,position:cdk_rsx_ashroot::I1,
        indexes:cdk_rsx_ashroot::list![],policy:Row::ASHROOT_POLICY,
    }
}
cdk_rsx_ashroot::projection! {
    Score for First [cdk_rsx_ashroot::I0] -> u64 {
        dependencies:[],project:|row| Ok(Some(row.score)),
    }
}
cdk_rsx_ashroot::database! {
    App {key:u64,tables:cdk_rsx_ashroot::list![First,Second],policy:Row::ASHROOT_POLICY}
}

fn put<'a, D: DatabaseSpec, S: TableIn<D>>(
    db: &Database<D>,
    scope: &Scope<'_>,
    id: S::Key,
    input: RowInput<'a, S>,
) -> Result<()> {
    db.upsert::<S>(scope, id, input).map(|_| ())
}

fn get<D: DatabaseSpec, S: TableIn<D>, R>(
    db: &Database<D>,
    access: &impl Access,
    id: S::Key,
    read: impl FnOnce(&S::Row) -> R,
) -> Result<Option<R>> {
    db.read::<S, _>(access, |table| table.with_row(id, |row| row.map(read)))
}

fn remove<D: DatabaseSpec, S: TableIn<D>>(
    db: &Database<D>,
    scope: &Scope<'_>,
    id: S::Key,
) -> Result<usize> {
    db.remove::<S>(scope, id, Limits::default())
}

mod root {
    use super::*;

    cdk_rsx_store::module_memory! {
        owner = crate::root,
        data = (),
        dependencies = [Row::ASHROOT_POLICY];
        pub struct Memory;
        pub struct Children { db: cdk_rsx_ashroot::Memory<App> }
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

#[test]
fn public_bounds_compose_checked_operations_at_different_table_positions() {
    let (actor, db) = root::install();
    actor
        .with(|scope, _| {
            put::<_, First>(&db, scope, 7, Row { score: 10 }).unwrap();
            put::<_, Second>(&db, scope, 7, Row { score: 20 }).unwrap();
            put::<_, First>(&db, scope, 8, Row { score: 30 }).unwrap();
            assert_eq!(
                put::<_, First>(&db, scope, 8, Row { score: 10 }),
                Err(Error::Unique { index: 0 })
            );
            assert_eq!(
                get::<_, First, _>(&db, scope, 8, |r| r.score).unwrap(),
                Some(30)
            );
            assert_eq!(remove::<_, First>(&db, scope, 7).unwrap(), 1);
            // Generic mutation preserved the unique index, freeing its key.
            put::<_, First>(&db, scope, 8, Row { score: 10 }).unwrap();
            Ok(())
        })
        .unwrap();
    actor
        .read(|scope, _| {
            assert_eq!(
                get::<_, First, _>(&db, scope, 7, |r| r.score).unwrap(),
                None
            );
            assert_eq!(
                get::<_, First, _>(&db, scope, 8, |r| r.score).unwrap(),
                Some(10)
            );
            assert_eq!(
                get::<_, Second, _>(&db, scope, 7, |r| r.score).unwrap(),
                Some(20)
            );
            Ok(())
        })
        .unwrap();
}
