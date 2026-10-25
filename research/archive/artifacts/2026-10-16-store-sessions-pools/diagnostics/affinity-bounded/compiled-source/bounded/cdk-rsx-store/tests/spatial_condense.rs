mod support;
use cdk_rsx_store::collections::spatial::{RTree, Rect};
use cdk_rsx_store::{BlockId, Error, OwnerId, Store, StoreRead, VecMemory};
use std::collections::BTreeSet;

const OWNER: OwnerId = OwnerId(731);
const NODE_BYTES: usize = 16 + 8 * 48;

fn all() -> Rect {
    Rect::new(i64::MIN, i64::MIN, i64::MAX, i64::MAX).unwrap()
}

fn point(value: u64) -> Rect {
    Rect::point(value as i64 * 3, value as i64 * 3)
}

/// Independently inspect the stored shape: every non-root node must be at least
/// half full, every leaf at the declared height, and every branch box exact.
fn check_shape(store: &Store<VecMemory>, tree: RTree) -> (usize, usize, BTreeSet<u64>) {
    fn walk<R: StoreRead>(
        read: &R,
        tree: RTree,
        block: BlockId,
        level: usize,
        root: bool,
        seen: &mut BTreeSet<BlockId>,
        values: &mut BTreeSet<u64>,
    ) -> Rect {
        assert!(seen.insert(block), "node shared or cyclic");
        let mut bytes = [0; NODE_BYTES];
        read.read_block(tree.id(), block, 0, &mut bytes).unwrap();
        assert_eq!(&bytes[..4], b"RTN1");
        assert_eq!(bytes[4] == 1, level == 0);
        let count = usize::from(bytes[5]);
        assert!((if root { 1 } else { 4 }..=8).contains(&count));
        if root && level > 0 {
            assert!(count >= 2, "single-child root was not collapsed");
        }
        let mut bounds = None;
        for slot in bytes[16..].as_chunks::<48>().0.iter().take(count) {
            let mut coordinates = [0i64; 4];
            for (coordinate, chunk) in coordinates.iter_mut().zip(slot[..32].as_chunks::<8>().0) {
                *coordinate = i64::from_le_bytes(*chunk);
            }
            let [x0, y0, x1, y1] = coordinates;
            let rect = Rect::new(x0, y0, x1, y1).unwrap();
            let a = u64::from_le_bytes(slot[32..40].try_into().unwrap());
            let b = u64::from_le_bytes(slot[40..48].try_into().unwrap());
            if level == 0 {
                assert!(values.insert(a));
                assert_eq!(b, 0);
            } else {
                let actual = walk(
                    read,
                    tree,
                    BlockId {
                        offset: a,
                        incarnation: b,
                    },
                    level - 1,
                    false,
                    seen,
                    values,
                );
                assert_eq!(rect, actual);
            }
            bounds = Some(match bounds {
                None => rect,
                Some(previous) => {
                    let (px0, py0, px1, py1) = Rect::bounds(previous);
                    Rect::new(px0.min(x0), py0.min(y0), px1.max(x1), py1.max(y1)).unwrap()
                }
            });
        }
        bounds.unwrap()
    }

    store
        .read(OWNER, |read| {
            let meta = read.meta(tree.id())?;
            let mut seen = BTreeSet::new();
            let mut values = BTreeSet::new();
            if let Some(root) = meta.root {
                walk(
                    read,
                    tree,
                    root,
                    meta.aux[0] as usize - 1,
                    true,
                    &mut seen,
                    &mut values,
                );
            }
            assert_eq!(values.len() as u64, meta.len);
            Ok((seen.len(), meta.aux[0] as usize, values))
        })
        .unwrap()
}

fn populated(count: u64) -> (Store<VecMemory>, RTree) {
    let mut store = Store::format(VecMemory::new()).unwrap();
    let tree = store.write(OWNER, |tx| RTree::create(tx)).unwrap();
    for start in (0..count).step_by(64) {
        store
            .write(OWNER, |tx| {
                for value in start..(start + 64).min(count) {
                    tree.insert(tx, point(value), value)?;
                }
                Ok(())
            })
            .unwrap();
    }
    (store, tree)
}

/// Select a half-full leaf, preferring a chain of half-full ancestors so a
/// deletion must perform same-level reinsertion at several levels.
fn condense_target(store: &Store<VecMemory>, tree: RTree) -> Option<(usize, u64)> {
    store
        .read(OWNER, |read| {
            let mut stack = vec![(read.meta(tree.id())?.root.unwrap(), Vec::new())];
            let mut best: Option<(usize, u64)> = None;
            while let Some((block, mut path)) = stack.pop() {
                let mut bytes = [0; NODE_BYTES];
                read.read_block(tree.id(), block, 0, &mut bytes)?;
                let count = usize::from(bytes[5]);
                path.push(count);
                if bytes[4] == 1 {
                    if count == 4 {
                        let score = path.iter().rev().take_while(|&&n| n == 4).count();
                        let value = u64::from_le_bytes(bytes[48..56].try_into().unwrap());
                        best = Some(best.map_or((score, value), |old| old.max((score, value))));
                    }
                } else {
                    for slot in bytes[16..].as_chunks::<48>().0.iter().take(count) {
                        stack.push((
                            BlockId {
                                offset: u64::from_le_bytes(slot[32..40].try_into().unwrap()),
                                incarnation: u64::from_le_bytes(slot[40..48].try_into().unwrap()),
                            },
                            path.clone(),
                        ));
                    }
                }
            }
            Ok(best)
        })
        .unwrap()
}

#[test]
fn repeated_deletions_condense_every_level_and_shrink_after_reopen() {
    let (mut store, tree) = populated(2048);
    let (initial_nodes, initial_height, _) = check_shape(&store, tree);
    assert!(initial_height >= 4);
    let mut expected: BTreeSet<_> = (0..2048).collect();

    // A permutation spreads deletions across the original leaves. Merely pruning
    // empty nodes would retain hundreds of sparse nodes and fail occupancy checks.
    for batch in 0..32 {
        store
            .write(OWNER, |tx| {
                for index in batch * 64..(batch + 1) * 64 {
                    let value = (index * 541) % 2048;
                    assert!(tree.remove_with_budget(tx, point(value), value, 128)?);
                    expected.remove(&value);
                }
                Ok(())
            })
            .unwrap();
        store = Store::open(store.into_memory()).unwrap();
        let (nodes, height, actual) = check_shape(&store, tree);
        assert_eq!(actual, expected);
        if batch == 30 {
            assert!(nodes < initial_nodes / 10);
            assert!(height < initial_height);
        }
        let mut cursor = None;
        let mut queried = BTreeSet::new();
        loop {
            let page = store
                .read(OWNER, |read| {
                    tree.search_page(read, all(), 11, 3, cursor.take())
                })
                .unwrap();
            queried.extend(page.entries.into_iter().map(|entry| entry.value));
            cursor = page.next;
            if cursor.is_none() {
                break;
            }
        }
        assert_eq!(queried, expected);
    }
    assert_eq!(check_shape(&store, tree), (0, 0, BTreeSet::new()));
}

#[test]
fn budget_exhaustion_during_condensing_rolls_back_and_preserves_cursors() {
    let (mut store, tree) = populated(9);
    let (_, target) = condense_target(&store, tree).unwrap();
    let before = check_shape(&store, tree);
    let cursor = store
        .read(OWNER, |read| tree.search_page(read, all(), 1, 100, None))
        .unwrap()
        .next
        .unwrap();

    // Insertion splits nine entries into leaves of four and five. The two-load
    // budget reaches and modifies the half-full leaf, then expires during
    // condensing rather than during the search.
    assert_eq!(
        support::write(&mut store, OWNER, |tx| {
            assert_eq!(
                tree.remove_with_budget(tx, point(target), target, 2),
                Err(Error::BudgetExceeded)
            );
            Ok(())
        }),
        Err(Error::BudgetExceeded)
    );
    store = Store::open(store.into_memory()).unwrap();
    assert_eq!(check_shape(&store, tree), before);
    store
        .read(OWNER, |read| {
            tree.search_page(read, all(), 100, 100, Some(cursor.clone()))
        })
        .unwrap();

    assert!(
        store
            .write(OWNER, |tx| {
                tree.remove_with_budget(tx, point(target), target, 32)
            })
            .unwrap()
    );
    let (nodes, height, values) = check_shape(&store, tree);
    assert_eq!((nodes, height), (1, 1));
    assert_eq!(values, (0..9).filter(|&value| value != target).collect());
    assert_eq!(
        store
            .read(OWNER, |read| tree.search_page(
                read,
                all(),
                100,
                100,
                Some(cursor)
            ))
            .unwrap_err(),
        Error::StaleCursor
    );
}

#[test]
fn every_budget_failure_during_multilevel_reinsertion_restores_the_tree() {
    let (mut store, tree) = populated(512);
    let mut expected: BTreeSet<_> = (0..512).collect();
    let target = loop {
        if let Some((condensed_levels, target)) = condense_target(&store, tree)
            && condensed_levels >= 2
        {
            break target;
        }
        assert!(expected.len() > 8, "fixture must detach an internal node");
        let value = *expected.first().unwrap();
        store
            .write(OWNER, |tx| tree.remove(tx, point(value), value))
            .unwrap();
        expected.remove(&value);
    };
    expected.remove(&target);
    let before = check_shape(&store, tree);
    let cursor = store
        .read(OWNER, |read| tree.search_page(read, all(), 1, 100, None))
        .unwrap()
        .next
        .unwrap();
    let snapshot = store.into_memory();
    let mut last_failed_budget = 0;
    for budget in 1..128 {
        let mut store = Store::open(snapshot.clone()).unwrap();
        let result = support::write(&mut store, OWNER, |tx| {
            tree.remove_with_budget(tx, point(target), target, budget)
        });
        match result {
            Ok(true) => {
                // Some failed attempts must have exhausted their budget after
                // finishing the initial search and multiple reinsertion loads.
                assert!(last_failed_budget > before.1 + 4);
                let (_, _, values) = check_shape(&store, tree);
                assert_eq!(values, expected);
                return;
            }
            Err(Error::BudgetExceeded) => {
                last_failed_budget = budget;
                store = Store::open(store.into_memory()).unwrap();
                assert_eq!(check_shape(&store, tree), before);
                store
                    .read(OWNER, |read| {
                        tree.search_page(read, all(), 10, 10, Some(cursor.clone()))
                    })
                    .unwrap();
            }
            other => panic!("unexpected removal result at budget {budget}: {other:?}"),
        }
    }
    panic!("bounded deletion did not finish");
}
