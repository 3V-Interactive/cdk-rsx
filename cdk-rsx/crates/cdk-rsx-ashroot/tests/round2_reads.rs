//! Direct point reads preserve lending, engine ownership and public composition.
#![feature(rustc_attrs)]
#![allow(internal_features)]

use cdk_rsx_ashroot::{Database, DatabaseSpec, TableIn};
use cdk_rsx_store::{Actor, ModuleMemory};

// The helper names only the public closed-schema membership proof. Owning rows
// need no Clone: callers explicitly choose the owned result extracted from a loan.
fn check<D, S, M>(
    actor: &Actor<M>,
    db: &Database<D>,
    project: impl Fn(&S::Row) -> Vec<u8>,
    expected: &[u8],
) where
    D: DatabaseSpec<Key = u64>,
    S: TableIn<D>,
    M: ModuleMemory,
{
    actor
        .read(|scope, _| {
            assert!(db.contains_key::<S>(scope, 7).unwrap());
            assert!(!db.contains_key::<S>(scope, 8).unwrap());
            let once = std::string::String::from("owned callback capture");
            let (value, capture) = db
                .with_row::<S, _>(scope, 7, move |row| (project(row.unwrap()), once))
                .unwrap();
            assert_eq!(capture, "owned callback capture");
            assert_eq!(value, expected);
            let mut calls = 0;
            assert_eq!(
                db.with_row::<S, _>(scope, 8, |row| {
                    calls += 1;
                    row.map(|_| 1)
                })
                .unwrap(),
                None
            );
            assert_eq!(calls, 1, "missing-row callback runs exactly once");
            Ok(())
        })
        .unwrap();
}

macro_rules! app {
    ($owner:path, $backend:ty) => {
        use cdk_rsx_ashroot::{Database, backend::Resources};
        use cdk_rsx_store::{Actor, Store};
        const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
        cdk_rsx_ashroot::table! { unsafe Rows {
            key: u64, row: Row, backend: $backend, position: cdk_rsx_ashroot::I0,
            indexes: cdk_rsx_ashroot::list![], policy: POLICY,
        } }
        cdk_rsx_ashroot::database! { App { key: u64, tables: [Rows], policy: POLICY } }
        mod root {
            use super::*;
            cdk_rsx_store::module_memory! {
                owner = $owner, data = (), dependencies = [POLICY];
                pub(super) struct Memory;
                pub struct Children { db: cdk_rsx_ashroot::Memory<App> }
            }
            pub(super) fn install(
                store: Store,
                resources: Resources,
            ) -> (Actor<Memory>, Database<App>) {
                let actor = store
                    .install(&KEY, |scope| {
                        let root = scope.create(&KEY, ())?;
                        root.reference()
                            .children(scope, &KEY)?
                            .db
                            .attach(scope, Database::<App>::create(scope, &resources).unwrap())?;
                        Ok(root)
                    })
                    .unwrap();
                let db = actor
                    .read(|scope, root| {
                        let reference = root.children(scope, &KEY)?.db.reference(scope)?.unwrap();
                        Ok(Database::<App>::bind(scope, reference, resources).unwrap())
                    })
                    .unwrap();
                (actor, db)
            }
        }
    };
}

mod native {
    use cdk_rsx_collections::nyxus::{NyxusData, String};
    #[derive(NyxusData)]
    struct Row {
        text: String,
    }
    app!(crate::native::root, cdk_rsx_ashroot::backend::Nyxus);

    #[test]
    fn native_owned_row_is_only_lent_to_the_direct_callback() {
        let (actor, db) = root::install(Store::default(), Resources::default());
        actor
            .with(|scope, _| {
                db.insert::<Rows>(
                    scope,
                    7,
                    Row {
                        text: String::from("native payload"),
                    },
                )
                .unwrap();
                // Point reads use the existing write frame too; no new scope opens.
                assert!(db.contains_key::<Rows>(scope, 7).unwrap());
                Ok(())
            })
            .unwrap();
        super::check::<_, Rows, _>(
            &actor,
            &db,
            |row| row.text.as_bytes().to_vec(),
            b"native payload",
        );
    }
}

#[cfg(feature = "hylix")]
mod stable {
    use cdk_rsx_collections::hylix::{Blob, OwnedRecord, ownership};
    use cdk_rsx_engine_hylix::{Arena, Codec, HylixValue};
    use cdk_rsx_platform::memory::VecMemory;
    #[derive(Codec, HylixValue, OwnedRecord)]
    struct Row {
        text: Blob,
    }
    app!(crate::stable::root, cdk_rsx_ashroot::backend::Hylix);

    #[test]
    fn stable_owned_payload_is_projected_without_adopting_its_descriptor() {
        let store = Store::default()
            .with_hylix(Arena::format(VecMemory::new(), [61; 32]).unwrap())
            .unwrap();
        let (actor, db) = root::install(store, Resources::default());
        actor
            .with(|scope, _| {
                ownership::scope(|owners| {
                    db.insert::<Rows>(
                        scope,
                        7,
                        Row::from_owned_fields(
                            owners,
                            RowFields {
                                text: owners.blob(b"stable payload"),
                            },
                        ),
                    )
                    .unwrap();
                });
                Ok(())
            })
            .unwrap();
        super::check::<_, Rows, _>(
            &actor,
            &db,
            |row| row.text.to_transient(),
            b"stable payload",
        );
        // Reading twice must leave the owning payload attached and readable.
        super::check::<_, Rows, _>(
            &actor,
            &db,
            |row| row.text.to_transient(),
            b"stable payload",
        );
    }
}

#[cfg(feature = "minima")]
mod minima {
    use cdk_rsx_engine_minima::Arena;
    use cdk_rsx_platform::memory::VecMemory;
    use std::{cell::RefCell, rc::Rc};
    cdk_rsx_ashroot::record! { struct Row { bytes: (u64, u64) } }
    app!(crate::minima::root, cdk_rsx_ashroot::backend::Minima);

    #[test]
    fn minima_fixed_payload_uses_the_same_public_point_read() {
        let arena = Arena::format(VecMemory::new()).unwrap();
        let resources = Resources::minima(arena.root(), Rc::new(RefCell::new(arena))).unwrap();
        let (actor, db) = root::install(Store::default(), resources);
        actor
            .with(|scope, _| {
                db.insert::<Rows>(scope, 7, Row { bytes: (42, 19) })
                    .unwrap();
                Ok(())
            })
            .unwrap();
        super::check::<_, Rows, _>(
            &actor,
            &db,
            |row| vec![row.bytes.0 as u8, row.bytes.1 as u8],
            &[42, 19],
        );
    }
}
