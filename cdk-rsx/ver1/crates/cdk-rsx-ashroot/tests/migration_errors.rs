//! Migration failures retain their cause. Caught native panic is not rollback:
//! every failed fixture is discarded rather than used again.
#![feature(rustc_attrs)]
#![allow(internal_features)]

use cdk_rsx_ashroot::{
    Database, DatabaseSpec, Error, Foreign, I0, I1, Limits, Projection, Restrict, Result,
    TableSpec, Unique,
    backend::{Nyxus, Resources},
    migration::{self, Recode, Reindex, Sink},
};
use cdk_rsx_store::{Actor, Store};
use std::panic::{AssertUnwindSafe, catch_unwind};

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "ashroot-migration-errors-v1",
    &[include_str!("migration_errors.rs")],
);

macro_rules! table {
    ($name:ident, $position:ty, [$($index:ty),*]) => {
        struct $name;
        // SAFETY: scalar rows have no aliases; projections are pure and this
        // complete fixture, including its mappers, is captured by POLICY.
        unsafe impl TableSpec for $name {
            type Key = u64;
            type Row = u64;
            type Backend = Nyxus;
            type Indexes = cdk_rsx_ashroot::list![$($index),*];
            type Position = $position;
            const POLICY: [u8; 32] = POLICY;
        }
    };
}
table!(OldParents, I0, []);
table!(OldChildren, I1, []);
table!(Parents, I0, []);
table!(Children, I1, [Foreign<ParentId, Parents, Restrict>]);
table!(UniqueParents, I0, [Unique<Value>]);
table!(MappedChildren, I0, []);

struct ParentId;
impl Projection<Children> for ParentId {
    type Key = u64;
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &u64) -> Result<Option<u64>> {
        Ok(Some(*row))
    }
}
struct Value;
impl Projection<UniqueParents> for Value {
    type Key = u64;
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &u64) -> Result<Option<u64>> {
        Ok(Some(*row))
    }
}

macro_rules! database {
    ($name:ident, [$($table:ty),*]) => {
        struct $name;
        impl DatabaseSpec for $name {
            type Key = u64;
            type Tables = cdk_rsx_ashroot::list![$($table),*];
            const POLICY: [u8; 32] = POLICY;
        }
    };
}
database!(Original, [OldParents, OldChildren]);
database!(Related, [Parents, Children]);
database!(Distinct, [UniqueParents]);
database!(Mapped, [MappedChildren]);

mod root {
    use super::*;

    pub mod old {
        use super::*;
        cdk_rsx_store::module_memory! {
            owner = crate::root, data = (), dependencies = [POLICY];
            pub struct Memory;
            pub struct Children { pub(in crate::root) db: cdk_rsx_ashroot::Memory<Original> }
        }
    }

    pub fn install(parent: u64) -> Actor<old::Memory> {
        Store::default()
            .install(&old::KEY, |scope| {
                let root = scope.create(&old::KEY, ())?;
                let memory = Database::<Original>::create(scope, &Resources::default()).unwrap();
                let database =
                    Database::<Original>::bind(scope, memory.reference(), Resources::default())
                        .unwrap();
                database.insert::<OldParents>(scope, 1, 7).unwrap();
                database.insert::<OldParents>(scope, 2, 7).unwrap();
                database.insert::<OldChildren>(scope, 10, parent).unwrap();
                root.reference()
                    .children(scope, &old::KEY)?
                    .db
                    .attach(scope, memory)?;
                Ok(root)
            })
            .unwrap()
    }

    macro_rules! target {
        ($name:ident, $schema:ty, $actions:expr) => {
            pub mod $name {
                use super::*;
                cdk_rsx_store::module_memory! {
                    owner = crate::root, data = (), dependencies = [POLICY];
                    pub struct Memory;
                    pub struct Children { pub(in crate::root) db: cdk_rsx_ashroot::Memory<$schema> }
                }
            }
            pub fn $name(actor: Actor<old::Memory>) -> (Actor<$name::Memory>, Database<$schema>) {
                let actor = actor
                    .upgrade(
                        &old::KEY,
                        &$name::KEY,
                        |_, ()| Ok(()),
                        |upgrade, old, new| {
                            let source = old.db.take(upgrade.scope())?.unwrap();
                            let target = migration::migrate::<Original, $schema, _>(
                                upgrade,
                                source,
                                &Resources::default(),
                                $actions,
                                Limits::default(),
                            );
                            new.db.attach(upgrade.scope(), target)?;
                            Ok(())
                        },
                    )
                    .unwrap();
                let database = actor
                    .read(|scope, root| {
                        let reference = root
                            .children(scope, &$name::KEY)?
                            .db
                            .reference(scope)?
                            .unwrap();
                        Ok(Database::bind(scope, reference, Resources::default()).unwrap())
                    })
                    .unwrap();
                (actor, database)
            }
        };
    }
    target!(
        related,
        Related,
        cdk_rsx_ashroot::mappers!(
            migration::from::<OldParents, _>(Reindex),
            migration::from::<OldChildren, _>(Reindex),
        )
    );
    target!(
        distinct,
        Distinct,
        cdk_rsx_ashroot::mappers!(migration::from::<OldParents, _>(Reindex),)
    );
    target!(
        invalid,
        Mapped,
        cdk_rsx_ashroot::mappers!(migration::from::<OldChildren, _>(Recode(
            |_: &u64, _: &mut Sink<'_, '_, MappedChildren>| Err(Error::InvalidKey),
        )),)
    );
}

fn rejection(run: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(run)).expect_err("migration must trap");
    if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else {
        panic!("unexpected panic payload");
    }
}

#[test]
fn missing_parent_names_target_table_and_preserves_cause() {
    let actor = root::install(999);
    let message = rejection(|| {
        root::related(actor);
    });
    assert!(
        message.contains("validate failed (target table 1)"),
        "{message}"
    );
    assert!(message.contains("MissingParent { table: 0 }"), "{message}");
}

#[test]
fn unique_rebuild_names_both_tables_and_preserves_index() {
    let actor = root::install(1);
    let message = rejection(|| {
        root::distinct(actor);
    });
    assert!(
        message.contains("map failed (source table 0, target table 0)"),
        "{message}"
    );
    assert!(message.contains("Unique { index: 0 }"), "{message}");
}

#[test]
fn mapper_rejection_preserves_cause_with_reordered_source() {
    let actor = root::install(1);
    let message = rejection(|| {
        root::invalid(actor);
    });
    assert!(
        message.contains("map failed (source table 1, target table 0)"),
        "{message}"
    );
    assert!(message.contains("InvalidKey"), "{message}");
}

#[test]
fn valid_relationship_migration_still_preserves_rows() {
    let (actor, database) = root::related(root::install(1));
    actor
        .read(|scope, _| {
            database
                .read::<Parents, _>(scope, |table| {
                    assert_eq!(table.len(), 2);
                    table.with_row(1, |row| assert_eq!(row, Some(&7)))
                })
                .unwrap();
            database
                .read::<Children, _>(scope, |table| {
                    assert_eq!(table.len(), 1);
                    table.with_row(10, |row| assert_eq!(row, Some(&1)))
                })
                .unwrap();
            Ok(())
        })
        .unwrap();
}
