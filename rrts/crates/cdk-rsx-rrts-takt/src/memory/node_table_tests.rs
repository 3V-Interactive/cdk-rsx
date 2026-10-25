
use super::super::current::{Phase, StoredOption};
use super::*;
use cdk_rsx_common::hylix::{Payload, retire};
use std::collections::BTreeMap;
use std::ops::Bound;
fn frame(run: impl FnOnce()) {
    let store =
        cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xa9; 32]).unwrap();
    store
        .with(|_| {
            run();
            Ok(())
        })
        .unwrap();
}

fn node(id: u32, value: u64) -> Node<u64, u64> {
    Node {
        id,
        parent: StoredOption::None,
        step: 0,
        data: Payload::new(value),
        visit: 0,
        visit_finished: false,
        phase: Phase::Ready,
        task: StoredOption::None,
        wake: StoredOption::None,
        queued: false,
        continuation: StoredOption::None,
        producer: StoredOption::None,
        children: StoredOption::None,
        results: StoredOption::None,
        remaining: 0,
    }
}

fn entries(table: &NodeTable<u64, u64>) -> std::vec::Vec<(u32, u64)> {
    table.values().map(|node| (node.id, *node.data)).collect()
}

#[test]
fn singleton_replacement_and_removal_keep_sharing_without_spare_rows() {
    frame(|| {
        let mut table = NodeTable::new();
        assert!(table.entries.is_empty());
        assert_eq!(table.entries.capacity(), 0);
        let first = node(u32::MAX, 41);
        let shared = first.data.share();
        assert!(table.insert(first).is_none());
        assert_eq!(table.entries.len(), 1);
        assert_eq!(table.entries.capacity(), 1);
        assert!(Payload::ptr_eq(
            &table.get(&u32::MAX).unwrap().data,
            &shared
        ));
        let buffer = cdk_rsx_engine_hylix::encode(&table.entries);
        let old = table.insert(node(u32::MAX, 42)).unwrap();
        assert!(Payload::ptr_eq(&old.data, &shared));
        assert_eq!(cdk_rsx_engine_hylix::encode(&table.entries), buffer);
        retire(old);
        assert_eq!(table.entries.len(), 1);
        let removed = table.remove(&u32::MAX).unwrap();
        assert_eq!(*removed.data, 42);
        retire(removed);
        assert!(table.entries.is_empty());
        assert_eq!(table.entries.capacity(), 0);
        assert_eq!(table.len(), 0);
        assert!(table.get(&u32::MAX).is_none());
        assert!(table.remove(&u32::MAX).is_none());
        retire(shared);
        retire(table);
    });
}

#[test]
fn sparse_out_of_order_replacements_and_removals_match_ordered_map() {
    frame(|| {
        let mut table = NodeTable::new();
        let mut expected = BTreeMap::new();
        for i in 0u32..128 {
            let id = i.wrapping_mul(0x9e37_79b9);
            assert!(table.insert(node(id, u64::from(i))).is_none());
            expected.insert(id, u64::from(i));
        }
        assert_eq!(table.len(), 128);
        assert_eq!(
            entries(&table),
            expected
                .iter()
                .map(|(&id, &value)| (id, value))
                .collect::<std::vec::Vec<_>>()
        );
        let capacity = table.entries.capacity();
        for i in (0u32..128).step_by(3) {
            let id = i.wrapping_mul(0x9e37_79b9);
            let old = table.insert(node(id, u64::from(i) + 1000)).unwrap();
            assert_eq!(*old.data, expected.insert(id, u64::from(i) + 1000).unwrap());
            retire(old);
        }
        assert_eq!(table.entries.capacity(), capacity);
        for i in (0u32..128).step_by(2) {
            let id = i.wrapping_mul(0x9e37_79b9);
            let removed = table.remove(&id).unwrap();
            assert_eq!(*removed.data, expected.remove(&id).unwrap());
            retire(removed);
        }
        // Reinsert old sparse IDs after removals; append-only is not assumed.
        for id in [0, u32::MAX - 1, u32::MAX] {
            let old = table.insert(node(id, 2000)).map(|node| {
                let value = *node.data;
                retire(node);
                value
            });
            assert_eq!(old, expected.insert(id, 2000));
        }
        assert_eq!(
            entries(&table),
            expected
                .iter()
                .map(|(&id, &value)| (id, value))
                .collect::<std::vec::Vec<_>>()
        );
        for (&id, &value) in &expected {
            assert_eq!(*table.get(&id).unwrap().data, value);
        }
        retire(table);
    });
}

#[test]
fn inclusive_exclusive_and_maximum_id_ranges_keep_ascending_order() {
    frame(|| {
        use Bound::{Excluded, Included, Unbounded};
        let mut table = NodeTable::new();
        let mut expected = BTreeMap::new();
        for id in [u32::MAX, 9, 0, u32::MAX - 1, 3] {
            table.insert(node(id, u64::from(id)));
            expected.insert(id, u64::from(id));
        }
        for bounds in [
            (Unbounded, Unbounded),
            (Included(3), Excluded(u32::MAX)),
            (Excluded(3), Included(u32::MAX)),
            (Included(u32::MAX), Included(u32::MAX)),
            (Excluded(u32::MAX), Unbounded),
            (Included(4), Excluded(8)),
            (Included(9), Excluded(9)),
            (Excluded(9), Included(9)),
        ] {
            let actual = table
                .range(bounds)
                .map(|node| (node.id, *node.data))
                .collect::<std::vec::Vec<_>>();
            let reference = expected
                .range(bounds)
                .map(|(&id, &value)| (id, value))
                .collect::<std::vec::Vec<_>>();
            assert_eq!(actual, reference);
        }
        retire(table);
    });
}
