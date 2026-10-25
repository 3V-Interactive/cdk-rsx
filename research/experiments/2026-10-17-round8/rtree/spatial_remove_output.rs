//! Ordinary API regression for removal across overlapping candidate subtrees.
mod support;

use cdk_rsx_collections::spatial::{RTree, Rect, SpatialEntry};
use cdk_rsx_store::{Error, HybridMemory, OwnerId, Result, Storage, Store, StoreWrite, VecMemory};

type Backing = HybridMemory<VecMemory, VecMemory>;
const OWNER: OwnerId = OwnerId(932);
const COUNT: u64 = 131;

fn contents(store: &Store<Backing>, tree: RTree, rect: Rect) -> Result<Vec<SpatialEntry>> {
    let page = store.read(OWNER, |read| tree.search_page(read, rect, 512, 2048, None))?;
    assert!(page.next.is_none());
    Ok(page.entries)
}

fn assert_bytes(store: &Store<Backing>, expected: &Backing) {
    assert_eq!(
        store.memory().retained().as_bytes(),
        expected.retained().as_bytes()
    );
    assert_eq!(
        store.memory().stable().as_bytes(),
        expected.stable().as_bytes()
    );
}

#[test]
fn overlapping_child_misses_preserve_state_before_a_late_match() -> Result<()> {
    for placement in [Storage::Retained, Storage::Stable] {
        let rect = Rect::point(17, -9);
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let tree = store.write(OWNER, |write| {
            write.with_storage(placement, |write| {
                let tree = RTree::create(write)?;
                for value in 0..COUNT {
                    tree.insert(write, rect, value)?;
                }
                Ok(tree)
            })
        })?;
        store = Store::open(store.into_memory())?;
        let original = contents(&store, tree, rect)?;
        assert_eq!(original.len(), COUNT as usize);
        // All branch bounds contain this rectangle. Choosing the last visited
        // unique value requires unsuccessful searches through earlier subtrees.
        let target = original.last().unwrap().value;
        let cursor = store
            .read(OWNER, |read| tree.search_page(read, rect, 1, 2048, None))?
            .next
            .unwrap();
        let before = store.memory().clone();
        for missing_rect in [rect, Rect::point(i64::MAX, i64::MIN)] {
            assert!(!store.write(OWNER, |write| {
                tree.remove_with_budget(write, missing_rect, u64::MAX, 2048)
            })?);
            assert_bytes(&store, &before);
            store.read(OWNER, |read| {
                tree.search_page(read, rect, 3, 2, Some(cursor.clone()))
            })?;
        }
        let mut expected: Vec<_> = original
            .into_iter()
            .filter(|entry| entry.value != target)
            .collect();
        expected.sort_by_key(|entry| entry.value);
        let mut completed = false;
        for budget in 1..256 {
            let mut attempt = Store::open(before.clone())?;
            match support::write(&mut attempt, OWNER, |write| {
                tree.remove_with_budget(write, rect, target, budget)
            }) {
                Err(Error::BudgetExceeded) => {
                    assert_bytes(&attempt, &before);
                    attempt.read(OWNER, |read| {
                        tree.search_page(read, rect, 3, 2, Some(cursor.clone()))
                    })?;
                }
                Ok(true) => {
                    assert!(
                        budget > 10,
                        "fixture must traverse earlier candidate subtrees"
                    );
                    attempt = Store::open(attempt.into_memory())?;
                    let mut actual = contents(&attempt, tree, rect)?;
                    actual.sort_by_key(|entry| entry.value);
                    assert_eq!(actual, expected);
                    assert_eq!(
                        attempt
                            .read(OWNER, |read| {
                                tree.search_page(read, rect, 3, 2, Some(cursor.clone()))
                            })
                            .unwrap_err(),
                        Error::StaleCursor
                    );
                    completed = true;
                    break;
                }
                other => panic!("unexpected removal at budget {budget}: {other:?}"),
            }
        }
        assert!(
            completed,
            "removal must complete within the fixture's bound"
        );
    }
    Ok(())
}
