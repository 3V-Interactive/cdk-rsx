//! Generated nullable projections keep their preview and committed edit equal.
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features, unused_features)]

use cdk_rsx_ashroot::backend::Resources;
use cdk_rsx_ashroot::{
    Database, DatabaseSpec, I0, I1, Limits, NullableProjection, Projection, Result,
};
use cdk_rsx_store::{Actor, Store};
use core::ops::Bound::Unbounded;
const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "ashroot-nullable-macro-test-v1",
    &[include_str!("nullable.rs")],
);
cdk_rsx_ashroot::record! { pub struct Car {pub has_owner:bool,pub owner:u64,pub price:u64} }
cdk_rsx_ashroot::record! { pub struct Person {pub stamp:u64} }
cdk_rsx_ashroot::table! {unsafe pub Cars {
    key:u64,row:Car,backend:cdk_rsx_ashroot::backend::Nyxus,position:I0,
    // Keep the nullable edge after an ordinary index to exercise the complete
    // metadata walk used by per-table grouped-null specialization.
    indexes:cdk_rsx_ashroot::list![cdk_rsx_ashroot::Ordered<Price>,cdk_rsx_ashroot::Foreign<Owner,People,cdk_rsx_ashroot::SetNull>],policy:POLICY,
}}
cdk_rsx_ashroot::table! {unsafe pub People {
    key:u64,row:Person,backend:cdk_rsx_ashroot::backend::Nyxus,position:I1,indexes:cdk_rsx_ashroot::list![],policy:POLICY,
}}
cdk_rsx_ashroot::nullable_projection! {pub Owner for Cars [I1] {
    present:has_owner,key:owner,dependencies:[POLICY],
}}
cdk_rsx_ashroot::projection! {pub Price for Cars [I0] -> u64 {
    dependencies:[POLICY],project:|row|Ok(Some(row.price)),
}}
cdk_rsx_ashroot::database! {pub App {key:u64,tables:cdk_rsx_ashroot::list![Cars,People],policy:POLICY}}
mod root {
    use super::*;
    cdk_rsx_store::module_memory! {
        owner=crate::root,data=(),dependencies=[POLICY];
        pub(crate) struct Memory;
        pub struct Children {db:cdk_rsx_ashroot::Memory<App>}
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
fn nullable_macro_preview_preserves_source_and_matches_generated_clear() {
    let original = Car {
        has_owner: true,
        owner: 23,
        price: 45,
    };
    assert_eq!(Owner::project(&original).unwrap(), Some(23));
    let preview = Owner::preview(&original, |candidate| {
        assert_eq!(Owner::project(candidate)?, None);
        Ok(*candidate)
    })
    .unwrap();
    assert_eq!(
        preview,
        Car {
            has_owner: false,
            owner: 0,
            price: 45
        }
    );
    assert_eq!(
        original,
        Car {
            has_owner: true,
            owner: 23,
            price: 45
        }
    );
    let mut actual = original;
    Owner::clear(&mut actual);
    assert_eq!(actual, preview);
    Owner::clear(&mut actual);
    assert_eq!(actual, preview);
    let absent = Car {
        has_owner: false,
        owner: 99,
        price: 45,
    };
    assert_eq!(Owner::project(&absent).unwrap(), None);
    assert_eq!(
        Owner::preview(&absent, |candidate| Ok(*candidate)).unwrap(),
        preview
    );
    assert_eq!(absent.owner, 99);
}

#[test]
fn generated_nullable_projection_drives_actual_foreign_set_null_deletion() {
    let (actor, db) = root::install();
    actor
        .with(|scope, _| {
            Ok((|| {
                db.insert::<People>(scope, 23, Person { stamp: 1 })?;
                for (id, price) in [(1, 45), (2, 55)] {
                    db.insert::<Cars>(
                        scope,
                        id,
                        Car {
                            has_owner: true,
                            owner: 23,
                            price,
                        },
                    )?;
                }
                assert_eq!(
                    db.remove_with_effects::<People>(scope, 23, Limits::default())?,
                    cdk_rsx_ashroot::RemoveOutcome {
                        deleted: 1,
                        nullified: 2
                    }
                );
                Ok::<_, cdk_rsx_ashroot::Error>(())
            })())
        })
        .unwrap()
        .unwrap();
    actor
        .read(|scope, _| {
            Ok(db.read::<Cars, _>(scope, |table| {
                let rows = table
                    .rows((Unbounded, Unbounded), None, 2, |id, row| Ok((id, *row)))
                    .collect::<Result<Vec<_>>>()?;
                assert_eq!(
                    rows,
                    [
                        (
                            1,
                            Car {
                                has_owner: false,
                                owner: 0,
                                price: 45
                            }
                        ),
                        (
                            2,
                            Car {
                                has_owner: false,
                                owner: 0,
                                price: 55
                            }
                        )
                    ]
                );
                assert_eq!(
                    table
                        .index::<Owner>()
                        .entries((Unbounded, Unbounded), None, 2)?
                        .collect::<Result<Vec<_>>>()?,
                    []
                );
                assert_eq!(
                    table
                        .index::<Price>()
                        .entries((Unbounded, Unbounded), None, 2)?
                        .collect::<Result<Vec<_>>>()?,
                    [(45, 1), (55, 2)]
                );
                Ok(())
            }))
        })
        .unwrap()
        .unwrap();
}
