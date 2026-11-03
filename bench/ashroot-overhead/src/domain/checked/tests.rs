//! Independent semantic assertions before any instruction measurements.
use super::*;
#[cfg(any(feature = "hylix", feature = "minima"))]
use cdk_rsx_platform::memory::VecMemory;
use cdk_rsx_store::{Actor, Store};
mod installed {
    cdk_rsx_store::module_memory! {
        owner=crate::domain::implementation::tests,data=(),dependencies=[super::schema::POLICY];
        pub struct Memory;
        pub struct Children{pub(in crate::domain::implementation::tests) db:super::Memory}
    }
}
fn platform() -> (Store, Resources) {
    #[cfg(feature = "hylix")]
    let store = Store::default()
        .with_hylix(cdk_rsx_engine_hylix::Arena::format(VecMemory::new(), [37; 32]).unwrap())
        .unwrap();
    #[cfg(not(feature = "hylix"))]
    let store = Store::default();
    #[cfg(feature = "minima")]
    let resources = {
        let arena = cdk_rsx_engine_minima::Arena::format(VecMemory::new()).unwrap();
        let root = arena.root();
        Resources::minima(root, std::rc::Rc::new(core::cell::RefCell::new(arena))).unwrap()
    };
    #[cfg(not(feature = "minima"))]
    let resources = Resources::default();
    (store, resources)
}
fn install() -> (Actor<installed::Memory>, Bench) {
    let (store, resources) = platform();
    let actor = store
        .install(&installed::KEY, |scope| {
            let root = scope.create(&installed::KEY, ())?;
            root.reference()
                .children(scope, &installed::KEY)?
                .db
                .attach(scope, create(scope, &resources).unwrap())?;
            Ok(root)
        })
        .unwrap();
    let bench = actor
        .read(|scope, root| {
            let reference = root
                .children(scope, &installed::KEY)?
                .db
                .reference(scope)?
                .unwrap();
            Ok(Bench::bind(scope, reference, resources).unwrap())
        })
        .unwrap();
    (actor, bench)
}
fn run(actor: &Actor<installed::Memory>, bench: &Bench, request: Request) -> Result<Outcome> {
    actor
        .with(|scope, _| Ok(bench.view(scope).run(request)))
        .unwrap()
}
fn insert(table: u8, id: u64) -> Request {
    Request {
        op: op::INSERT,
        table,
        key: id,
        row: api::Row::seeded(id),
        ..Default::default()
    }
}
#[test]
fn exact_indexes_replacement_and_prefix_refusal() {
    let (actor, bench) = install();
    for id in 1..=7 {
        run(&actor, &bench, insert(table::FOUR, id)).unwrap();
    }
    let mut replacement = insert(table::FOUR, 3);
    replacement.op = op::REPLACE;
    replacement.row.score = 90;
    replacement.row.country = 2;
    run(&actor, &bench, replacement).unwrap();
    actor
        .read(|scope, _| {
            let rows = bench.view(scope).page(table::FOUR, None, 256).unwrap();
            let scores = bench
                .view(scope)
                .index_page(table::FOUR, 3, None, 256)
                .unwrap();
            let mut expected = rows
                .iter()
                .map(|(id, row)| (row.score, *id))
                .collect::<Vec<_>>();
            expected.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
            assert_eq!(
                scores
                    .iter()
                    .map(|(key, id)| (key.a, *id))
                    .collect::<Vec<_>>(),
                expected
            );
            Ok(())
        })
        .unwrap();
    let req = Request {
        op: op::INSERT_MANY,
        table: table::ZERO,
        visits: 3,
        rows: vec![
            (1, api::Row::seeded(1)),
            (2, api::Row::seeded(2)),
            (1, api::Row::seeded(9)),
            (3, api::Row::seeded(3)),
        ],
        ..Default::default()
    };
    let out = run(&actor, &bench, req).unwrap();
    assert_eq!(
        (out.code, out.inserted, out.consumed, out.failed_key),
        (1, 2, 3, Some(1))
    );
    let out = run(
        &actor,
        &bench,
        Request {
            op: op::LEN,
            table: table::ZERO,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(out, Outcome::scalar(2));
}
#[test]
fn lazy_limits_missing_lookup_and_actual_hints() {
    let (actor, bench) = install();
    for id in 1..=8 {
        run(&actor, &bench, insert(table::ONE, id)).unwrap();
    }
    let out = run(
        &actor,
        &bench,
        Request {
            op: op::LOOKUP,
            table: table::ONE,
            keys: vec![1, 99, 2, 3],
            visits: 4,
            limit: 2,
            filter: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!((out.visited, out.returned, out.consumed), (2, 2, 2));
    let out = run(
        &actor,
        &bench,
        Request {
            op: op::ROWS,
            table: table::ONE,
            visits: 3,
            limit: 1,
            filter: 3,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!((out.visited, out.returned), (2, 1));
    let out = run(
        &actor,
        &bench,
        Request {
            op: op::ROWS_HINT,
            table: table::ZERO,
            visits: 10,
            limit: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!((out.hint_low, out.hint_high), (0, Some(0)));
    let out = run(
        &actor,
        &bench,
        Request {
            op: op::ROWS_HINT,
            table: table::ZERO,
            visits: 10,
            limit: 0,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!((out.hint_low, out.hint_high), (0, Some(10)));
    assert_eq!(
        run(
            &actor,
            &bench,
            Request {
                op: op::UPDATE_WITH,
                table: table::ZERO,
                key: 999,
                fail_at: 1,
                ..Default::default()
            }
        ),
        Err(Error::MissingRow)
    );
}
#[test]
fn cascading_diamond_restrict_and_coordinated_nullification() {
    let (actor, bench) = install();
    run(&actor, &bench, insert(table::PARENTS, 1)).unwrap();
    run(&actor, &bench, insert(table::PARENTS, 2)).unwrap();
    let mut child = insert(table::CASCADE, 10);
    child.row.owner = 1;
    child.row.has_owner = true;
    child.row.car = 1;
    child.row.has_car = true;
    run(&actor, &bench, child).unwrap();
    let mut child = insert(table::NULLABLE, 20);
    child.row.owner = 1;
    child.row.has_owner = true;
    child.row.car = 1;
    child.row.has_car = true;
    run(&actor, &bench, child).unwrap();
    let mut restricted = insert(table::RESTRICT, 30);
    restricted.row.owner = 1;
    restricted.row.has_owner = true;
    run(&actor, &bench, restricted).unwrap();
    let delete = Request {
        op: op::REMOVE_EFFECTS,
        table: table::PARENTS,
        key: 1,
        ..Default::default()
    };
    assert_eq!(
        run(&actor, &bench, delete.clone()),
        Err(Error::Restricted { table: 7 })
    );
    run(
        &actor,
        &bench,
        Request {
            op: op::REMOVE,
            table: table::RESTRICT,
            key: 30,
            ..Default::default()
        },
    )
    .unwrap();
    let out = run(&actor, &bench, delete).unwrap();
    assert_eq!((out.deleted, out.nullified, out.changed), (2, 1, 3));
    actor
        .read(|scope, _| {
            let view = bench.view(scope);
            assert!(view.page(table::CASCADE, None, 256).unwrap().is_empty());
            let rows = view.page(table::NULLABLE, None, 256).unwrap();
            assert_eq!(rows.len(), 1);
            assert!(!rows[0].1.has_owner && !rows[0].1.has_car);
            assert_eq!((rows[0].1.owner, rows[0].1.car), (0, 0));
            assert!(
                view.index_page(table::NULLABLE, 0, None, 256)
                    .unwrap()
                    .is_empty()
            );
            Ok(())
        })
        .unwrap();
}
#[test]
fn custom_index_and_cyclic_cascade() {
    let (actor, bench) = install();
    for id in 1..=5 {
        run(&actor, &bench, insert(table::CUSTOM, id)).unwrap();
    }
    assert_eq!(
        run(
            &actor,
            &bench,
            Request {
                op: op::QUERY_VIEW,
                table: table::CUSTOM,
                ..Default::default()
            }
        )
        .unwrap(),
        Outcome::scalar(5)
    );
    let mut root = insert(table::CYCLE, 1);
    root.row.owner = 1;
    root.row.has_owner = true;
    run(&actor, &bench, root).unwrap();
    let mut child = insert(table::CYCLE, 2);
    child.row.owner = 1;
    child.row.has_owner = true;
    run(&actor, &bench, child).unwrap();
    let out = run(
        &actor,
        &bench,
        Request {
            op: op::REMOVE_EFFECTS,
            table: table::CYCLE,
            key: 1,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(out.deleted, 2);
}
#[cfg(not(feature = "v2"))]
mod migrated {
    cdk_rsx_store::module_memory! {
        owner=crate::domain::implementation::tests,data=(),dependencies=[super::memory::v2::POLICY];
        pub struct Memory;
        pub struct Children{pub(in crate::domain::implementation::tests) db:super::memory::v2::Memory}
    }
}
#[cfg(not(feature = "v2"))]
#[test]
fn all_single_upgrade_mappers_preserve_keys_and_owners() {
    for mode in [
        table::MIG_REINDEX,
        table::MIG_RECODE,
        table::MIG_CONSUME,
        table::MIG_REMOVED,
        table::MIG_CHILD,
        table::MIG_NEW,
        table::MIG_SEED,
        table::OWNED,
    ] {
        if cfg!(feature = "minima") && mode == table::OWNED {
            continue;
        }
        let (actor, bench) = install();
        let resources = bench.resources.clone();
        let config = api::Config {
            migration_mode: mode,
            migration_rows: 8,
            fault: 0,
        };
        actor
            .with(|scope, _| Ok(bench.view(scope).prepare(config)))
            .unwrap()
            .unwrap();
        drop(bench);
        let actor = actor
            .upgrade(
                &installed::KEY,
                &migrated::KEY,
                |_, ()| Ok(()),
                |upgrade, source, target| {
                    let source = source.db.take(upgrade.scope())?.unwrap();
                    let converted = memory::v2::migrate(upgrade, source, &resources, config);
                    target.db.attach(upgrade.scope(), converted)?;
                    Ok(())
                },
            )
            .unwrap();
        actor
            .read(|scope, root| {
                let reference = root
                    .children(scope, &migrated::KEY)?
                    .db
                    .reference(scope)?
                    .unwrap();
                let db = Database::<memory::v2::Spec>::bind(scope, reference, resources.clone())
                    .unwrap();
                macro_rules! rows {
                    ($table:ty) => {
                        db.read::<$table, _>(scope, |view| {
                            let mut rows = Vec::new();
                            view.visit_rows(
                                (Bound::Unbounded, Bound::Unbounded),
                                None,
                                100,
                                |id, row| {
                                    rows.push((id.0, Data::output(row)));
                                    Ok(())
                                },
                            )?;
                            Ok(rows)
                        })
                        .unwrap()
                    };
                }
                let rows = match mode {
                    table::MIG_REINDEX | table::MIG_CHILD => rows!(memory::v2::ReindexRows),
                    table::MIG_RECODE => rows!(memory::v2::RecodeRows),
                    table::MIG_CONSUME => rows!(memory::v2::ConsumeRows),
                    table::MIG_SEED => rows!(memory::v2::SeedRows),
                    #[cfg(not(feature = "minima"))]
                    table::OWNED => rows!(memory::v2::OwnedRows),
                    _ => Vec::new(),
                };
                if matches!(mode, table::MIG_REMOVED | table::MIG_NEW) {
                    assert!(rows.is_empty())
                } else {
                    assert_eq!(rows.len(), 8);
                    for (id, row) in rows {
                        let expected = api::Row::seeded(id);
                        assert_eq!(row.score, expected.score);
                        assert_eq!(row.name, expected.name);
                        let bonus = match mode {
                            table::MIG_RECODE => row.score.wrapping_mul(2).wrapping_add(row.age),
                            table::MIG_CONSUME => {
                                row.score.wrapping_mul(3).wrapping_add(row.country)
                            }
                            table::OWNED => 42,
                            _ => 0,
                        };
                        assert_eq!(row.bonus, bonus);
                        assert_eq!(id / 1_000_000, if mode == table::MIG_SEED { 3 } else { 1 });
                    }
                }
                if mode == table::MIG_CHILD {
                    let children = rows!(memory::v2::ChildRows);
                    assert_eq!(children.len(), 8);
                    for (id, row) in children {
                        assert_eq!(row.owner, id - 1_000_000);
                        assert!(row.has_owner)
                    }
                }
                #[cfg(not(feature = "minima"))]
                if mode == table::OWNED {
                    db.read::<memory::v2::OwnedRows, _>(scope, |view| {
                        view.visit_rows(
                            (Bound::Unbounded, Bound::Unbounded),
                            None,
                            8,
                            |id, row| {
                                #[cfg(feature = "hylix")]
                                let bytes = row.body.to_transient();
                                #[cfg(not(feature = "hylix"))]
                                let bytes = row.body.as_slice();
                                let bytes: &[u8] = &bytes;
                                assert_eq!(bytes, format!("payload-{}", id.0).as_bytes());
                                Ok(())
                            },
                        )?;
                        Ok(())
                    })
                    .unwrap();
                }
                Ok(())
            })
            .unwrap();
    }
}
