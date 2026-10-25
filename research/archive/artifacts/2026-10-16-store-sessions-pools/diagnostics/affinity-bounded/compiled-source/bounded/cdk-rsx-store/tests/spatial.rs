mod support;
use cdk_rsx_store::collections::spatial::{RTree, Rect, SearchCursor, SpatialEntry};
use cdk_rsx_store::{Codec, Error, OwnerId, Store, StoreRead, StoreWrite, VecMemory};

const OWNER: OwnerId = OwnerId(30);

fn collect(
    store: &Store<VecMemory>,
    tree: RTree,
    query: Rect,
    limit: usize,
    budget: usize,
) -> (Vec<SpatialEntry>, usize) {
    let mut cursor = None;
    let mut entries = Vec::new();
    let mut visits = 0;
    for _ in 0..100_000 {
        let page = store
            .read(OWNER, |read| {
                tree.search_page(read, query, limit, budget, cursor.take())
            })
            .unwrap();
        assert!(page.visited_nodes <= budget);
        assert!(page.entries.len() <= limit);
        visits += page.visited_nodes;
        entries.extend(page.entries);
        cursor = page.next;
        if cursor.is_none() {
            return (entries, visits);
        }
    }
    panic!("query failed to finish");
}
fn sorted(mut entries: Vec<SpatialEntry>) -> Vec<SpatialEntry> {
    entries.sort_by_key(|entry| (entry.value, entry.rect.bounds()));
    entries
}
fn all() -> Rect {
    Rect::new(i64::MIN, i64::MIN, i64::MAX, i64::MAX).unwrap()
}
fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *seed
}
fn random_rect(seed: &mut u64) -> Rect {
    let x = (next(seed) % 2001) as i64 - 1000;
    let y = (next(seed) % 2001) as i64 - 1000;
    Rect::new(
        x,
        y,
        x + (next(seed) % 101) as i64,
        y + (next(seed) % 101) as i64,
    )
    .unwrap()
}

#[test]
fn rectangle_validation_boundary_touching_and_codec() {
    assert_eq!(
        Rect::new(2, 0, 1, 0),
        Err(Error::InvalidInput("reversed rectangle bounds"))
    );
    assert!(Rect::new(0, 2, 0, 1).is_err());
    assert!(
        Rect::new(0, 0, 10, 10)
            .unwrap()
            .intersects(Rect::new(10, 10, 20, 20).unwrap())
    );
    assert!(!Rect::point(i64::MIN, 0).intersects(Rect::point(i64::MAX, 0)));
    for rect in [
        all(),
        Rect::point(i64::MIN, i64::MAX),
        Rect::new(-1, -3, 2, 5).unwrap(),
    ] {
        let mut bytes = Vec::new();
        rect.encode(&mut bytes).unwrap();
        assert_eq!(Rect::decode(&bytes).unwrap(), rect);
        assert_eq!(bytes.len(), 32);
    }
    assert!(Rect::decode(&[0; 31]).is_err());
}

#[test]
fn random_splits_and_tiny_budget_queries_match_brute_force_after_reopen() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let tree = store.write(OWNER, |tx| RTree::create(tx)).unwrap();
    let mut seed = 0x0def_aced;
    let mut expected = Vec::new();
    store
        .write(OWNER, |tx| {
            for value in 0..700 {
                let rect = random_rect(&mut seed);
                tree.insert(tx, rect, value)?;
                expected.push(SpatialEntry { rect, value });
            }
            for (i, rect) in [
                all(),
                Rect::point(i64::MIN, i64::MIN),
                Rect::point(i64::MAX, i64::MAX),
            ]
            .into_iter()
            .enumerate()
            {
                tree.insert(tx, rect, 1000 + i as u64)?;
                expected.push(SpatialEntry {
                    rect,
                    value: 1000 + i as u64,
                });
            }
            Ok(())
        })
        .unwrap();
    let mut handle_bytes = Vec::new();
    tree.encode(&mut handle_bytes).unwrap();
    let tree = RTree::decode(&handle_bytes).unwrap();
    let store = Store::open(store.into_memory()).unwrap();
    assert_eq!(
        store.read(OWNER, |read| tree.len(read)).unwrap(),
        expected.len() as u64
    );
    assert_eq!(
        sorted(collect(&store, tree, all(), 3, 1).0),
        sorted(expected.clone())
    );
    for _ in 0..120 {
        let query = random_rect(&mut seed);
        let wanted = expected
            .iter()
            .copied()
            .filter(|entry| entry.rect.intersects(query))
            .collect();
        assert_eq!(sorted(collect(&store, tree, query, 2, 1).0), sorted(wanted));
    }
}

#[test]
fn removal_duplicate_pairs_reinsertion_and_root_collapse() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let tree = store.write(OWNER, |tx| RTree::create(tx)).unwrap();
    let mut seed = 9876;
    let mut expected = Vec::new();
    for value in 0..350 {
        let rect = random_rect(&mut seed);
        store
            .write(OWNER, |tx| tree.insert(tx, rect, value))
            .unwrap();
        expected.push(SpatialEntry { rect, value });
    }
    for _ in 0..17 {
        store
            .write(OWNER, |tx| tree.insert(tx, Rect::point(0, 0), 42))
            .unwrap();
        expected.push(SpatialEntry {
            rect: Rect::point(0, 0),
            value: 42,
        });
    }
    let mut removed = 0;
    while !expected.is_empty() {
        let index = next(&mut seed) as usize % expected.len();
        let entry = expected.swap_remove(index);
        assert!(
            store
                .write(OWNER, |tx| tree.remove(tx, entry.rect, entry.value))
                .unwrap()
        );
        removed += 1;
        if removed % 37 == 0 {
            store = Store::open(store.into_memory()).unwrap();
            assert_eq!(
                sorted(collect(&store, tree, all(), 10, 4).0),
                sorted(expected.clone())
            );
        }
    }
    assert!(store.read(OWNER, |read| tree.is_empty(read)).unwrap());
    assert!(
        store
            .read(OWNER, |read| read.meta(tree.id()))
            .unwrap()
            .root
            .is_none()
    );
    assert!(
        !store
            .write(OWNER, |tx| tree.remove(tx, Rect::point(0, 0), 42))
            .unwrap()
    );
    store.write(OWNER, |tx| tree.insert(tx, all(), 99)).unwrap();
    assert_eq!(
        collect(&store, tree, all(), 1, 1).0,
        vec![SpatialEntry {
            rect: all(),
            value: 99
        }]
    );
}

#[test]
fn cursor_is_persistable_and_committed_mutations_invalidate_it() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let tree = store.write(OWNER, |tx| RTree::create(tx)).unwrap();
    store
        .write(OWNER, |tx| {
            for value in 0..50 {
                tree.insert(tx, Rect::point(value as i64, 0), value)?;
            }
            Ok(())
        })
        .unwrap();
    let first = store
        .read(OWNER, |read| tree.search_page(read, all(), 1, 100, None))
        .unwrap();
    let cursor = first.next.unwrap();
    let mut bytes = Vec::new();
    cursor.encode(&mut bytes).unwrap();
    let restored = SearchCursor::decode(&bytes).unwrap();
    assert_eq!(restored, cursor);
    store = Store::open(store.into_memory()).unwrap();
    assert!(
        store
            .read(OWNER, |read| tree.search_page(
                read,
                all(),
                1,
                100,
                Some(restored.clone())
            ))
            .is_ok()
    );
    let failed: cdk_rsx_store::Result<()> = support::write(&mut store, OWNER, |tx| {
        tree.insert(tx, Rect::point(100, 0), 100)?;
        Err(Error::InvalidInput("abort"))
    });
    assert!(failed.is_err());
    assert!(
        store
            .read(OWNER, |read| tree.search_page(
                read,
                all(),
                1,
                100,
                Some(restored.clone())
            ))
            .is_ok()
    );
    store
        .write(OWNER, |tx| tree.insert(tx, Rect::point(100, 0), 100))
        .unwrap();
    assert_eq!(
        store
            .read(OWNER, |read| tree.search_page(
                read,
                all(),
                1,
                100,
                Some(restored)
            ))
            .unwrap_err(),
        Error::StaleCursor
    );
    let cursor = store
        .read(OWNER, |read| tree.search_page(read, all(), 1, 100, None))
        .unwrap()
        .next
        .unwrap();
    store
        .write(OWNER, |tx| tree.remove(tx, Rect::point(0, 0), 0))
        .unwrap();
    assert_eq!(
        store
            .read(OWNER, |read| tree.search_page(
                read,
                all(),
                1,
                100,
                Some(cursor)
            ))
            .unwrap_err(),
        Error::StaleCursor
    );
}

#[test]
fn matching_tree_histories_in_distinct_stores_do_not_share_cursors() {
    fn populated_tree() -> (Store<VecMemory>, RTree) {
        let mut store = Store::format(VecMemory::new()).unwrap();
        let tree = store
            .write(OWNER, |tx| {
                let tree = RTree::create(tx)?;
                for value in 0..20 {
                    tree.insert(tx, Rect::point(value as i64, 0), value)?;
                }
                Ok(tree)
            })
            .unwrap();
        (store, tree)
    }
    let (left, a) = populated_tree();
    let (right, b) = populated_tree();
    assert_eq!(a.id().slot(), b.id().slot());
    assert_eq!(a.id().serial(), b.id().serial());
    let cursor = left
        .read(OWNER, |read| a.search_page(read, all(), 1, 100, None))
        .unwrap()
        .next
        .unwrap();
    let bytes = cdk_rsx_store::codec::to_bytes(&cursor).unwrap();
    let restored = SearchCursor::decode(&bytes).unwrap();
    assert_eq!(
        right
            .read(OWNER, |read| b.search_page(
                read,
                all(),
                1,
                100,
                Some(restored)
            ))
            .unwrap_err(),
        Error::StaleCursor
    );
    assert_eq!(
        right.read(OWNER, |read| a.len(read)),
        Err(Error::WrongStore)
    );
}

#[test]
fn budgets_fail_safely_even_when_application_catches_mutation_error() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let tree = store.write(OWNER, |tx| RTree::create(tx)).unwrap();
    store
        .write(OWNER, |tx| {
            for value in 0..100 {
                tree.insert(tx, Rect::point(value as i64, 0), value)?;
            }
            Ok(())
        })
        .unwrap();
    let before = sorted(collect(&store, tree, all(), 1000, 1000).0);
    let result = support::write(&mut store, OWNER, |tx| {
        assert_eq!(
            tree.remove_with_budget(tx, Rect::point(50, 0), 50, 1),
            Err(Error::BudgetExceeded)
        );
        Ok(())
    });
    assert_eq!(result, Err(Error::BudgetExceeded));
    assert_eq!(sorted(collect(&store, tree, all(), 1000, 1000).0), before);
    assert!(
        store
            .read(OWNER, |read| tree.search_page(read, all(), 0, 1, None))
            .is_err()
    );
    assert!(
        store
            .read(OWNER, |read| tree.search_page(read, all(), 1, 0, None))
            .is_err()
    );
}

#[test]
fn isolated_queries_prune_and_retirement_reclaims_all_tree_nodes() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let tree = store.write(OWNER, |tx| RTree::create(tx)).unwrap();
    let empty_blocks = store.stats().unwrap().allocated_blocks;
    store
        .write(OWNER, |tx| {
            for x in 0..32 {
                for y in 0..32 {
                    tree.insert(tx, Rect::point(x * 100, y * 100), (x * 32 + y) as u64)?;
                }
            }
            Ok(())
        })
        .unwrap();
    let (results, visits) = collect(&store, tree, Rect::point(0, 0), 100, 100_000);
    assert_eq!(results.len(), 1);
    assert!(visits < 64, "isolated query loaded {visits} nodes");
    let all_visits = collect(&store, tree, all(), 10_000, 100_000).1;
    assert!(visits < all_visits);
    store.write(OWNER, |tx| tree.retire(tx)).unwrap();
    assert_eq!(
        store.read(OWNER, |read| tree.len(read)),
        Err(Error::Retired)
    );
    for _ in 0..1000 {
        if store.stats().unwrap().retired_resources == 0 {
            break;
        }
        let reclaimed = store.write(OWNER, |tx| tx.reclaim_step(7)).unwrap();
        assert!(reclaimed <= 7);
    }
    let stats = store.stats().unwrap();
    assert_eq!(stats.retired_resources, 0);
    assert_eq!(stats.live_resources, 0);
    assert_eq!(stats.allocated_blocks, empty_blocks);
    let replacement = store.write(OWNER, |tx| RTree::create(tx)).unwrap();
    assert_ne!(replacement.id(), tree.id());
    assert_eq!(
        store.read(OWNER, |read| tree.len(read)),
        Err(Error::StaleHandle)
    );
}

#[test]
fn owner_kind_and_schema_are_checked_on_every_open() {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let tree = store.write(OWNER, |tx| RTree::create(tx)).unwrap();
    assert_eq!(
        store.read(OwnerId(999), |read| tree.len(read)),
        Err(Error::WrongOwner)
    );
    let wrong_kind = store.write(OWNER, |tx| tx.create(900, 42)).unwrap();
    assert_eq!(
        store.read(OWNER, |read| RTree::open(read, wrong_kind)),
        Err(Error::WrongKind)
    );
    let wrong_schema = store.write(OWNER, |tx| tx.create(30, 42)).unwrap();
    assert_eq!(
        store.read(OWNER, |read| RTree::open(read, wrong_schema)),
        Err(Error::SchemaMismatch)
    );
}

#[test]
fn collinear_points_and_lines_keep_point_search_local() {
    const N: usize = 2048;
    for vertical in [false, true] {
        for segment in [false, true] {
            let rect = |i: usize| {
                let a = (i as i64) * 4;
                let b = a + i64::from(segment);
                if vertical {
                    Rect::new(0, a, 0, b).unwrap()
                } else {
                    Rect::new(a, 0, b, 0).unwrap()
                }
            };
            let mut store = Store::format(VecMemory::new()).unwrap();
            let tree = store.write(OWNER, |w| RTree::create(w)).unwrap();
            let mut order: Vec<usize> = (0..N).collect();
            let mut seed = 19;
            for i in (1..N).rev() {
                let j = next(&mut seed) as usize % (i + 1);
                order.swap(i, j);
            }
            for batch in order.chunks(128) {
                store
                    .write(OWNER, |w| {
                        for &i in batch {
                            tree.insert(w, rect(i), i as u64)?;
                        }
                        Ok(())
                    })
                    .unwrap();
            }
            let store = Store::open(store.into_memory()).unwrap();
            for i in [0, 1, 257, 1023, 1537, N - 1] {
                let (entries, visits) = collect(&store, tree, rect(i), 1, 1);
                assert_eq!(
                    entries,
                    vec![SpatialEntry {
                        rect: rect(i),
                        value: i as u64
                    }]
                );
                assert!(
                    visits <= 32,
                    "point search loaded {visits} nodes from {N} collinear entries"
                );
            }
        }
    }
}
