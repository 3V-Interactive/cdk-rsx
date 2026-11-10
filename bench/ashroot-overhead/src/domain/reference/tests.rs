use super::*;
use crate::api::{Outcome, Request, table};
use cdk_rsx_store::{Actor, Store};

fn provider() -> (Store, Resources) {
    let store = Store::default();
    #[cfg(feature = "hylix")]
    let store = store
        .with_hylix(
            cdk_rsx_engine_hylix::Arena::format(
                cdk_rsx_platform::memory::VecMemory::new(),
                [61; 32],
            )
            .unwrap(),
        )
        .unwrap();
    #[cfg(not(feature = "minima"))]
    let resources = Resources::default();
    #[cfg(feature = "minima")]
    let resources = {
        let arena =
            cdk_rsx_engine_minima::Arena::format(cdk_rsx_platform::memory::VecMemory::new())
                .unwrap();
        Resources::minima(
            arena.root(),
            std::rc::Rc::new(std::cell::RefCell::new(arena)),
        )
        .unwrap()
    };
    (store, resources)
}
struct App {
    actor: Actor<Memory>,
    resources: Resources,
}
impl App {
    fn new() -> Self {
        let (store, resources) = provider();
        let actor = store
            .install(&memory::current::KEY, |scope| {
                Ok(create(scope, &resources).unwrap())
            })
            .unwrap();
        Self { actor, resources }
    }
    fn run(&self, request: Request) -> Result<Outcome> {
        self.actor
            .with(|scope, reference| {
                let bench = Bench::bind(scope, reference, self.resources.clone()).unwrap();
                Ok(bench.view(scope).run(request))
            })
            .unwrap()
    }
    fn page(&self, table: u8) -> Vec<(u64, api::Row)> {
        self.actor
            .read(|scope, reference| {
                let bench = Bench::bind(scope, reference, self.resources.clone()).unwrap();
                Ok(bench.view(scope).page(table, None, 256).unwrap())
            })
            .unwrap()
    }
    fn index(&self, table: u8, index: u8) -> Vec<(api::Key, u64)> {
        self.actor
            .read(|scope, reference| {
                let bench = Bench::bind(scope, reference, self.resources.clone()).unwrap();
                Ok(bench
                    .view(scope)
                    .index_page(table, index, None, 256)
                    .unwrap())
            })
            .unwrap()
    }
    fn insert(&self, table: u8, key: u64, row: api::Row) -> Result<Outcome> {
        self.run(Request {
            op: op::INSERT,
            table,
            key,
            row,
            ..Default::default()
        })
    }
}
#[test]
fn ordered_indexes_keep_descending_score_and_ascending_primary_ties() {
    let app = App::new();
    for id in [9, 1, 5] {
        let mut row = api::Row::seeded(id);
        row.score = 100;
        app.insert(table::FOUR, id, row).unwrap();
    }
    let mut row = api::Row::seeded(4);
    row.score = 200;
    app.insert(table::FOUR, 4, row).unwrap();
    assert_eq!(
        app.index(table::FOUR, 3)
            .iter()
            .map(|(key, id)| (key.a, *id))
            .collect::<Vec<_>>(),
        vec![(200, 4), (100, 1), (100, 5), (100, 9)]
    );
}
#[test]
fn uniqueness_and_late_foreign_refusals_leave_all_structures_unchanged() {
    let app = App::new();
    let row = api::Row::seeded(1);
    app.insert(table::UNIQUE, 1, row.clone()).unwrap();
    assert_eq!(
        app.insert(table::UNIQUE, 2, row),
        Err(Error::Unique { index: 0 })
    );
    assert_eq!(app.page(table::UNIQUE).len(), 1);
    assert_eq!(app.index(table::UNIQUE, 0).len(), 1);
    assert_eq!(app.index(table::UNIQUE, 1).len(), 1);
    app.insert(table::PARENTS, 1, api::Row::seeded(1)).unwrap();
    let mut child = api::Row::seeded(2);
    child.owner = 1;
    child.has_owner = true;
    child.car = 999;
    child.has_car = true;
    assert_eq!(
        app.insert(table::CASCADE, 2, child),
        Err(Error::MissingParent {
            table: table::PARENTS as usize
        })
    );
    assert!(app.page(table::CASCADE).is_empty());
    assert!(app.index(table::CASCADE, 0).is_empty());
}
#[test]
fn restricted_delete_refuses_before_cascades_and_grouped_nullification() {
    let app = App::new();
    app.insert(table::PARENTS, 1, api::Row::seeded(1)).unwrap();
    for t in [table::CASCADE, table::RESTRICT, table::NULLABLE] {
        let mut row = api::Row::seeded(t as u64 + 100);
        row.owner = 1;
        row.has_owner = true;
        app.insert(t, t as u64, row).unwrap();
    }
    assert_eq!(
        app.run(Request {
            op: op::REMOVE,
            table: table::PARENTS,
            key: 1,
            ..Default::default()
        }),
        Err(Error::Restricted {
            table: table::RESTRICT as usize
        })
    );
    for t in [
        table::PARENTS,
        table::CASCADE,
        table::RESTRICT,
        table::NULLABLE,
    ] {
        assert_eq!(app.page(t).len(), 1);
    }
    app.run(Request {
        op: op::REMOVE,
        table: table::RESTRICT,
        key: table::RESTRICT as u64,
        ..Default::default()
    })
    .unwrap();
    let out = app
        .run(Request {
            op: op::REMOVE_EFFECTS,
            table: table::PARENTS,
            key: 1,
            ..Default::default()
        })
        .unwrap();
    assert_eq!((out.deleted, out.nullified, out.changed), (2, 1, 3));
    assert!(app.page(table::PARENTS).is_empty());
    assert!(app.page(table::CASCADE).is_empty());
    assert!(!app.page(table::NULLABLE)[0].1.has_owner);
    assert!(app.index(table::NULLABLE, 0).is_empty());
}
#[test]
fn two_null_edges_apply_once_and_unique_collision_is_preflighted() {
    let app = App::new();
    app.insert(table::PARENTS, 1, api::Row::seeded(1)).unwrap();
    let mut row = api::Row::seeded(11);
    row.owner = 1;
    row.car = 1;
    row.has_owner = true;
    row.has_car = true;
    app.insert(table::NULLABLE, 11, row.clone()).unwrap();
    let mut detached = api::Row::seeded(12);
    detached.score = row.score;
    app.insert(table::NULLABLE, 12, detached).unwrap();
    assert_eq!(
        app.run(Request {
            op: op::REMOVE,
            table: table::PARENTS,
            key: 1,
            ..Default::default()
        }),
        Err(Error::Unique { index: 2 })
    );
    assert_eq!(app.page(table::PARENTS).len(), 1);
    assert!(app.page(table::NULLABLE)[0].1.has_owner);
    app.run(Request {
        op: op::REMOVE,
        table: table::NULLABLE,
        key: 12,
        ..Default::default()
    })
    .unwrap();
    let out = app
        .run(Request {
            op: op::REMOVE_EFFECTS,
            table: table::PARENTS,
            key: 1,
            ..Default::default()
        })
        .unwrap();
    assert_eq!((out.deleted, out.nullified), (1, 1));
    let row = &app.page(table::NULLABLE)[0].1;
    assert!(!row.has_owner && !row.has_car);
}
#[test]
fn batch_reports_failed_input_and_keeps_only_successful_prefix() {
    let app = App::new();
    let out = app
        .run(Request {
            op: op::INSERT_MANY,
            table: table::ZERO,
            rows: vec![
                (1, api::Row::seeded(1)),
                (1, api::Row::seeded(2)),
                (3, api::Row::seeded(3)),
            ],
            visits: 10,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        (out.inserted, out.changed, out.consumed, out.failed_key),
        (1, 1, 2, Some(1))
    );
    assert_ne!(out.code, 0);
    assert_eq!(app.page(table::ZERO).len(), 1);
}
#[test]
fn zero_take_is_lazy_and_filtered_rows_count_candidates_separately() {
    let app = App::new();
    for id in 1..=4 {
        let mut row = api::Row::seeded(id);
        row.score = id;
        app.insert(table::ZERO, id, row).unwrap();
    }
    assert_eq!(
        app.run(Request {
            op: op::ROWS,
            table: table::ZERO,
            limit: 0,
            visits: 4,
            fail_at: 1,
            ..Default::default()
        })
        .unwrap()
        .visited,
        0
    );
    let out = app
        .run(Request {
            op: op::ROWS,
            table: table::ZERO,
            limit: 1,
            visits: 4,
            filter: 3,
            ..Default::default()
        })
        .unwrap();
    assert_eq!((out.visited, out.returned), (2, 1));
    let out = app
        .run(Request {
            op: op::ROWS_HINT,
            table: table::ZERO,
            limit: 1,
            visits: 4,
            filter: 3,
            ..Default::default()
        })
        .unwrap();
    assert_eq!((out.visited, out.returned, out.hint_high), (1, 0, Some(3)));
    let out = app
        .run(Request {
            op: op::LOOKUP_HINT,
            table: table::ZERO,
            keys: vec![1, 2, 3],
            limit: 1,
            visits: 4,
            filter: 3,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        (out.visited, out.returned, out.consumed, out.hint_high),
        (1, 0, 1, Some(3))
    );
}
#[test]
fn independent_planner_matches_public_planner_on_cycles_duplicates_and_nullification() {
    use cdk_rsx_ashroot::{RowId, planner};
    let mut rows = Vec::new();
    for id in 0..20u64 {
        let mut row = api::Row::seeded(id);
        row.owner = (id + 19) % 20;
        row.has_owner = true;
        row.car = (id + 18) % 20;
        row.has_car = true;
        rows.push((id, row));
    }
    for filter in 0..3 {
        for cap in [1, 10, 20, 40] {
            let request = Request {
                op: op::PLANNER,
                rows: rows.clone(),
                keys: vec![0, 0],
                filter,
                limits: api::WorkLimits {
                    rows: cap,
                    edges: 100,
                    bytes: 1 << 20,
                },
                ..Default::default()
            };
            let input = crate::graph_input::GraphInput::new(&request);
            let expected = planner::plan(
                &input,
                request.keys.iter().map(|&key| RowId {
                    table: 0,
                    key: Id(key),
                }),
                request.limits.get(),
            );
            let actual = graph::inspect_prepared(&request, &input);
            match (expected, actual) {
                (Err(a), Err(b)) => assert_eq!(a, b),
                (Ok(a), Ok(b)) => {
                    assert_eq!(a.len() as u64, b.deleted);
                    assert_eq!(a.nullifies().len() as u64, b.nullified);
                    let mut out = Outcome::default();
                    out.mix(a.len() as u64);
                    out.mix(a.is_empty() as u64);
                    out.mix(a.logical_bytes() as u64);
                    for row in a.rows() {
                        out.mix(row.table as u64);
                        out.mix(row.key.0)
                    }
                    for edit in a.nullifies() {
                        out.mix(edit.row.table as u64);
                        out.mix(edit.row.key.0);
                        out.mix(edit.index as u64)
                    }
                    assert_eq!(out.digest, b.digest)
                }
                _ => panic!("planner disagreement"),
            }
        }
    }
}

#[cfg(not(feature = "v2"))]
mod migration {
    use super::*;
    mod old {
        use super::*;
        cdk_rsx_store::module_memory! {owner=crate::domain::implementation,data=(),dependencies=[];pub struct Memory;pub struct Children{pub domain:memory::v1::Memory,}}
    }
    mod new {
        use super::*;
        cdk_rsx_store::module_memory! {owner=crate::domain::implementation,data=(),dependencies=[];pub struct Memory;pub struct Children{pub domain:memory::v2::Memory,}}
    }
    #[test]
    fn whole_upgrade_reindexes_recodes_consumes_retires_seeds_and_moves_payload() {
        let mut modes = vec![20, 21, 22, 23, 24, 25, 26];
        if !cfg!(feature = "minima") {
            modes.push(12)
        }
        for mode in modes {
            let (store, resources) = provider();
            let actor = store
                .install(&old::KEY, |scope| {
                    let root = scope.create(&old::KEY, ())?;
                    root.reference()
                        .children(scope, &old::KEY)?
                        .domain
                        .attach(scope, create(scope, &resources).unwrap())?;
                    Ok(root)
                })
                .unwrap();
            let config = api::Config {
                migration_mode: mode,
                migration_rows: 17,
                ..Default::default()
            };
            actor
                .with(|scope, root| {
                    let reference = root
                        .children(scope, &old::KEY)?
                        .domain
                        .reference(scope)?
                        .unwrap();
                    let bench = Bench::bind(scope, reference, resources.clone()).unwrap();
                    bench.view(scope).prepare(config).unwrap();
                    Ok(())
                })
                .unwrap();
            let actor = actor
                .upgrade(
                    &old::KEY,
                    &new::KEY,
                    |_, ()| Ok(()),
                    |upgrade, old, new| {
                        new.domain.attach(
                            upgrade.scope(),
                            memory::v2::migrate(
                                upgrade,
                                old.domain.take(upgrade.scope())?.unwrap(),
                                &resources,
                                config,
                            ),
                        )?;
                        Ok(())
                    },
                )
                .unwrap();
            actor
                .read(|scope, root| {
                    let reference = root
                        .children(scope, &new::KEY)?
                        .domain
                        .reference(scope)?
                        .unwrap();
                    let handles = memory::v2::Handles::bind(scope, reference).unwrap();
                    macro_rules! inspect {
                        ($spec:ty,$row:ty,$check:expr) => {
                            <memory::v2::Handles as memory::Location<$spec, $row>>::read(
                                &handles,
                                scope,
                                |state| {
                                    assert_eq!(storage::len(&state.rows), 17);
                                    storage::visit(
                                        &state.rows,
                                        (core::ops::Bound::Unbounded, core::ops::Bound::Unbounded),
                                        None,
                                        17,
                                        &resources,
                                        |id, row| {
                                            $check(id, row);
                                            Ok(true)
                                        },
                                    )?;
                                    Ok(())
                                },
                            )
                            .unwrap()
                        };
                    }
                    match mode {
                        20 => inspect!(tables::Migrate20New, Row, |_: Id, _: &Row| {}),
                        21 => inspect!(
                            tables::Migrate21,
                            model::VersionedRow,
                            |_: Id, row: &model::VersionedRow| assert_eq!(
                                row.bonus,
                                row.base.score.wrapping_mul(2).wrapping_add(row.base.age)
                            )
                        ),
                        22 => inspect!(
                            tables::Migrate22,
                            model::VersionedRow,
                            |_: Id, row: &model::VersionedRow| assert_eq!(
                                row.bonus,
                                row.base
                                    .score
                                    .wrapping_mul(3)
                                    .wrapping_add(row.base.country)
                            )
                        ),
                        24 => inspect!(tables::Migrate24, Row, |_: Id, row: &Row| assert!(
                            row.has_owner
                        )),
                        26 => inspect!(tables::Migrate26, Row, |id: Id, _: &Row| assert!(
                            id.0 >= 3_000_000
                        )),
                        #[cfg(not(feature = "minima"))]
                        12 => inspect!(
                            tables::Owned,
                            owning::OwnedRowV2,
                            |id: Id, row: &owning::OwnedRowV2| {
                                assert_eq!(row.bonus, 42);
                                let mut out = Outcome::default();
                                row.body(&mut out);
                                let mut expected = Outcome::default();
                                let bytes = format!("payload-{}", id.0);
                                expected.mix(bytes.len() as u64);
                                for byte in bytes.bytes() {
                                    expected.mix(byte as u64)
                                }
                                assert_eq!(out.digest, expected.digest)
                            }
                        ),
                        _ => {}
                    }
                    Ok(())
                })
                .unwrap();
        }
    }
}

#[test]
fn complete_reset_checks_bounds_then_clears_restricted_graph_and_counter() {
    let app = App::new();
    app.insert(table::PARENTS, 1, api::Row::seeded(1)).unwrap();
    let mut row = api::Row::seeded(2);
    row.has_owner = true;
    row.owner = 1;
    app.insert(table::RESTRICT, 2, row).unwrap();
    app.insert(table::CUSTOM, 3, api::Row::seeded(3)).unwrap();
    assert_eq!(
        app.run(Request {
            op: op::CLEAR_ALL,
            limits: api::WorkLimits {
                rows: 2,
                edges: 0,
                bytes: 10000
            },
            ..Default::default()
        }),
        Err(Error::Limit)
    );
    assert_eq!(app.page(table::PARENTS).len(), 1);
    let out = app
        .run(Request {
            op: op::CLEAR_ALL,
            limits: api::WorkLimits {
                rows: 3,
                edges: 0,
                bytes: 10000,
            },
            ..Default::default()
        })
        .unwrap();
    assert_eq!((out.deleted, out.changed), (3, 3));
    assert!(app.page(table::PARENTS).is_empty());
    assert!(app.index(table::RESTRICT, 0).is_empty());
    assert_eq!(
        app.run(Request {
            op: op::QUERY_VIEW,
            table: table::CUSTOM,
            ..Default::default()
        })
        .unwrap(),
        Outcome::scalar(0)
    );
}
#[test]
fn sparse_updates_remove_and_restore_only_present_index_entries() {
    let app = App::new();
    let mut row = api::Row::seeded(42);
    row.enabled = false;
    app.insert(table::SPARSE, 42, row.clone()).unwrap();
    assert!(app.index(table::SPARSE, 0).is_empty());
    row.enabled = true;
    app.run(Request {
        op: op::REPLACE,
        table: table::SPARSE,
        key: 42,
        row: row.clone(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(app.index(table::SPARSE, 0).len(), 1);
    app.run(Request {
        op: op::REPLACE,
        table: table::SPARSE,
        key: 42,
        row: row.clone(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(app.index(table::SPARSE, 0).len(), 1);
    row.enabled = false;
    app.run(Request {
        op: op::UPDATE_WITH,
        table: table::SPARSE,
        key: 42,
        row,
        ..Default::default()
    })
    .unwrap();
    assert!(app.index(table::SPARSE, 0).is_empty());
}
#[test]
fn self_reference_cycles_and_duplicate_edges_are_bounded_before_commit() {
    let app = App::new();
    let mut one = api::Row::seeded(1);
    one.has_owner = true;
    one.owner = 1;
    one.has_car = true;
    one.car = 1;
    app.insert(table::CYCLE, 1, one.clone()).unwrap();
    let mut two = api::Row::seeded(2);
    two.has_owner = true;
    two.owner = 1;
    two.has_car = true;
    two.car = 1;
    app.insert(table::CYCLE, 2, two).unwrap();
    one.owner = 2;
    one.car = 2;
    app.run(Request {
        op: op::REPLACE,
        table: table::CYCLE,
        key: 1,
        row: one,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        app.run(Request {
            op: op::REMOVE,
            table: table::CYCLE,
            key: 1,
            limits: api::WorkLimits {
                rows: 2,
                edges: 3,
                bytes: 10000
            },
            ..Default::default()
        }),
        Err(Error::Limit)
    );
    assert_eq!(app.page(table::CYCLE).len(), 2);
    let out = app
        .run(Request {
            op: op::REMOVE,
            table: table::CYCLE,
            key: 1,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(out.deleted, 2);
    assert!(app.page(table::CYCLE).is_empty());
    assert!(app.index(table::CYCLE, 0).is_empty());
    assert!(app.index(table::CYCLE, 1).is_empty());
}

#[cfg(all(feature = "counted", not(any(feature = "hylix", feature = "minima"))))]
#[test]
fn counted_native_lazy_read_and_refusal_never_touch_owning_payload() {
    let app = App::new();
    app.run(Request {
        op: op::INSERT,
        table: table::OWNED,
        key: 1,
        row: api::Row::seeded(1),
        payload: b"payload".to_vec(),
        ..Default::default()
    })
    .unwrap();
    model::counts::reset();
    app.run(Request {
        op: op::ROWS,
        table: table::OWNED,
        filter: 2,
        visits: 10,
        limit: 0,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(model::counts::get()[model::counts::BODY_BYTES], 0);
    assert_eq!(model::counts::get()[model::counts::ID_COMPARE], 0);
    model::counts::reset();
    assert_eq!(
        app.run(Request {
            op: op::ROWS,
            table: table::OWNED,
            filter: 2,
            visits: 10,
            limit: 1,
            fail_at: 1,
            ..Default::default()
        }),
        Err(Error::InvalidKey)
    );
    assert_eq!(model::counts::get()[model::counts::BODY_BYTES], 0);
    model::counts::reset();
    app.run(Request {
        op: op::ROWS,
        table: table::OWNED,
        filter: 2,
        visits: 10,
        limit: 1,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(model::counts::get()[model::counts::BODY_BYTES], 7);
}

#[test]
fn unique_map_preserves_ordered_cursor_and_after_primary_tie_semantics() {
    let app = App::new();
    for (id, name) in [(20, "a"), (10, "b"), (30, "c")] {
        let mut row = api::Row::seeded(id);
        row.name = name.into();
        app.insert(table::UNIQUE, id, row).unwrap();
    }
    let after = |id| {
        app.actor
            .read(|scope, reference| {
                let bench = Bench::bind(scope, reference, app.resources.clone()).unwrap();
                Ok(bench
                    .view(scope)
                    .index_page(
                        table::UNIQUE,
                        0,
                        Some((
                            api::Key {
                                text: "b".into(),
                                ..Default::default()
                            },
                            id,
                        )),
                        256,
                    )
                    .unwrap())
            })
            .unwrap()
    };
    assert_eq!(
        after(9).iter().map(|(_, id)| *id).collect::<Vec<_>>(),
        vec![10, 30]
    );
    assert_eq!(
        after(10).iter().map(|(_, id)| *id).collect::<Vec<_>>(),
        vec![30]
    );
    assert_eq!(
        after(11).iter().map(|(_, id)| *id).collect::<Vec<_>>(),
        vec![30]
    );
    let mut row = api::Row::seeded(10);
    row.name = "d".into();
    app.run(Request {
        op: op::REPLACE,
        table: table::UNIQUE,
        key: 10,
        row,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        app.index(table::UNIQUE, 0)
            .iter()
            .map(|(key, id)| (key.text.as_str(), *id))
            .collect::<Vec<_>>(),
        vec![("a", 20), ("c", 30), ("d", 10)]
    );
}

#[test]
fn positive_leaf_byte_budget_checks_missing_row_before_admission() {
    let app = App::new();
    app.insert(table::ZERO, 1, api::Row::seeded(1)).unwrap();
    for op in [op::REMOVE, op::REMOVE_EFFECTS] {
        let request = |key, bytes| Request {
            op,
            table: table::ZERO,
            key,
            limits: api::WorkLimits {
                rows: 1,
                edges: 1,
                bytes,
            },
            ..Default::default()
        };
        assert_eq!(app.run(request(2, 1)), Err(Error::MissingRow));
        assert_eq!(app.run(request(1, 1)), Err(Error::Limit));
        assert_eq!(app.run(request(2, 0)), Err(Error::Limit));
    }
    assert_eq!(app.page(table::ZERO).len(), 1);
}

#[test]
fn streamed_delete_roots_refuse_missing_suffix_and_count_duplicate_admission() {
    let app = App::new();
    for id in 1..=2 {
        app.insert(table::ZERO, id, api::Row::seeded(id)).unwrap();
    }
    assert_eq!(
        app.run(Request {
            op: op::REMOVE_MANY,
            table: table::ZERO,
            keys: vec![1, 999],
            ..Default::default()
        }),
        Err(Error::MissingRow)
    );
    assert_eq!(app.page(table::ZERO).len(), 2);
    assert_eq!(
        app.run(Request {
            op: op::REMOVE_MANY,
            table: table::ZERO,
            keys: vec![1, 1, 2],
            limits: api::WorkLimits {
                rows: 2,
                edges: 2,
                bytes: 10000
            },
            ..Default::default()
        }),
        Err(Error::Limit)
    );
    assert_eq!(app.page(table::ZERO).len(), 2);
    let out = app
        .run(Request {
            op: op::REMOVE_MANY,
            table: table::ZERO,
            keys: vec![1, 1, 2],
            ..Default::default()
        })
        .unwrap();
    assert_eq!(out.deleted, 2);
    assert!(app.page(table::ZERO).is_empty());
}

#[test]
fn update_factory_admits_existing_row_before_constructing_replacement() {
    let app = App::new();
    for table in [table::ZERO, table::UNIQUE] {
        let mut invalid = api::Row::seeded(999);
        invalid.name = "x".repeat(25);
        assert_eq!(
            app.run(Request {
                op: op::UPDATE_WITH,
                table,
                key: 999,
                row: invalid,
                fail_at: 1,
                ..Default::default()
            }),
            Err(Error::MissingRow)
        );
        assert!(app.page(table).is_empty());
    }
}
#[test]
fn atomic_single_row_bridge_inserts_request_row_when_batch_is_empty() {
    let app = App::new();
    let out = app
        .run(Request {
            op: op::ATOMIC,
            table: table::FOUR,
            key: 7,
            row: api::Row::seeded(7),
            ..Default::default()
        })
        .unwrap();
    assert_eq!((out.inserted, out.changed, out.replaced), (1, 1, 0));
    assert_eq!(app.page(table::FOUR)[0].0, 7);
    for index in 0..4 {
        assert_eq!(app.index(table::FOUR, index).len(), 1);
    }
}

#[test]
fn remove_alias_reports_only_deletions_but_applies_nullification() {
    for op in [op::REMOVE, op::REMOVE_EFFECTS] {
        let app = App::new();
        app.insert(table::PARENTS, 1, api::Row::seeded(1)).unwrap();
        let mut row = api::Row::seeded(2);
        row.has_owner = true;
        row.owner = 1;
        app.insert(table::NULLABLE, 2, row).unwrap();
        let out = app
            .run(Request {
                op,
                table: table::PARENTS,
                key: 1,
                ..Default::default()
            })
            .unwrap();
        let reported = if op == op::REMOVE { 0 } else { 1 };
        assert_eq!(
            (out.deleted, out.nullified, out.changed),
            (1, reported, 1 + reported)
        );
        assert!(!app.page(table::NULLABLE)[0].1.has_owner);
        assert!(app.index(table::NULLABLE, 0).is_empty());
    }
}
#[test]
fn unreferenced_clear_has_exact_planner_byte_and_zero_limit_policy() {
    let app = App::new();
    for id in 1..=3 {
        app.insert(table::FOUR, id, api::Row::seeded(id)).unwrap();
    }
    let minimum = (6 * core::mem::size_of::<cdk_rsx_ashroot::RowId<Id>>()) as u64;
    for limits in [
        api::WorkLimits {
            rows: 2,
            edges: 1,
            bytes: minimum,
        },
        api::WorkLimits {
            rows: 3,
            edges: 1,
            bytes: minimum - 1,
        },
        api::WorkLimits {
            rows: 3,
            edges: 0,
            bytes: minimum,
        },
    ] {
        assert_eq!(
            app.run(Request {
                op: op::CLEAR_TABLE,
                table: table::FOUR,
                limits,
                ..Default::default()
            }),
            Err(Error::Limit)
        );
        assert_eq!(app.page(table::FOUR).len(), 3);
    }
    let out = app
        .run(Request {
            op: op::CLEAR_TABLE,
            table: table::FOUR,
            limits: api::WorkLimits {
                rows: 3,
                edges: 1,
                bytes: minimum,
            },
            ..Default::default()
        })
        .unwrap();
    assert_eq!((out.deleted, out.changed), (3, 3));
    for index in 0..4 {
        assert!(app.index(table::FOUR, index).is_empty());
    }
    assert_eq!(
        app.run(Request {
            op: op::CLEAR_TABLE,
            table: table::FOUR,
            limits: api::WorkLimits {
                rows: 1,
                edges: 1,
                bytes: 1
            },
            ..Default::default()
        })
        .unwrap()
        .deleted,
        0
    );
}
#[test]
fn ordinary_unique_batch_stops_at_collision_and_keeps_preceding_index_owners() {
    let app = App::new();
    let mut one = api::Row::seeded(1);
    one.name = "shared".into();
    let mut two = api::Row::seeded(2);
    two.name = "shared".into();
    let out = app
        .run(Request {
            op: op::INSERT_MANY,
            table: table::UNIQUE,
            rows: vec![(1, one), (2, two), (3, api::Row::seeded(3))],
            visits: 3,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        (out.changed, out.inserted, out.consumed, out.failed_key),
        (1, 1, 2, Some(2))
    );
    assert_eq!(
        out.code,
        api::Outcome::failure(Error::Unique { index: 0 }).code
    );
    assert_eq!(app.page(table::UNIQUE).len(), 1);
    assert_eq!(app.index(table::UNIQUE, 0).len(), 1);
    assert_eq!(app.index(table::UNIQUE, 1).len(), 1);
}
