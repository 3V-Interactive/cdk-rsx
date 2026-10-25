//! Sorted storage for the small live node set of one execution. The saved
//! carrier is declared in v1; this interpretation is part of its source contract.
use super::current::{Node, NodeTable};
use cdk_rsx_collections::nyxus::{NyxusData, Vec};
use std::ops::{Bound, RangeBounds};

impl<D: NyxusData, E: NyxusData> NodeTable<D, E> {
    pub(crate) const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn get(&self, id: &u32) -> Option<&Node<D, E>> {
        self.entries
            .binary_search_by_key(id, |node| node.id)
            .ok()
            .map(|index| &self.entries[index])
    }

    /// Internal commit windows preserve the row's identity and sort position.
    pub(crate) fn get_mut(&mut self, id: &u32) -> Option<&mut Node<D, E>> {
        let index = self
            .entries
            .binary_search_by_key(id, |node| node.id)
            .ok()?;
        Some(&mut self.entries[index])
    }

    /// Existing rows are replaced without moving their neighbors or allocating.
    /// New monotonic IDs append; a reinserted old ID still gets sorted normally.
    pub(crate) fn insert(&mut self, node: Node<D, E>) -> Option<Node<D, E>> {
        if self.entries.last().is_none_or(|last| last.id < node.id) {
            self.reserve_one();
            self.entries.push(node);
            return None;
        }
        match self
            .entries
            .binary_search_by_key(&node.id, |saved| saved.id)
        {
            Ok(index) => Some(std::mem::replace(&mut self.entries[index], node)),
            Err(index) => {
                self.reserve_one();
                self.entries.insert(index, node);
                None
            }
        }
    }

    fn reserve_one(&mut self) {
        if self.entries.len() == self.entries.capacity() {
            // Vec's default minimum would reserve four large Nodes. Keep the
            // common singleton compact, then grow geometrically with live size.
            let additional = self.entries.len().max(1);
            self.entries.reserve_exact(additional);
        }
    }

    pub(crate) fn remove(&mut self, id: &u32) -> Option<Node<D, E>> {
        let index = self.entries.binary_search_by_key(id, |node| node.id).ok()?;
        let removed = self.entries.remove(index);
        if self.entries.is_empty() {
            // Completed executions retain their result, not an empty node buffer.
            self.entries = Vec::new();
        }
        Some(removed)
    }

    pub(crate) fn values(&self) -> std::slice::Iter<'_, Node<D, E>> {
        self.range(..)
    }

    pub(crate) fn range(&self, range: impl RangeBounds<u32>) -> std::slice::Iter<'_, Node<D, E>> {
        use Bound::{Excluded, Included, Unbounded};
        match (range.start_bound(), range.end_bound()) {
            (Included(start) | Excluded(start), Included(end) | Excluded(end)) => {
                assert!(start <= end, "range start is greater than range end");
                assert!(
                    start != end
                        || !matches!(
                            (range.start_bound(), range.end_bound()),
                            (Excluded(_), Excluded(_))
                        ),
                    "range start and end are equal and excluded"
                );
            }
            _ => {}
        }
        let start = match range.start_bound() {
            Unbounded => 0,
            Included(id) => self.entries.partition_point(|node| node.id < *id),
            Excluded(id) => self.entries.partition_point(|node| node.id <= *id),
        };
        let end = match range.end_bound() {
            Unbounded => self.entries.len(),
            Included(id) => self.entries.partition_point(|node| node.id <= *id),
            Excluded(id) => self.entries.partition_point(|node| node.id < *id),
        };
        self.entries[start..end].iter()
    }
}

#[cfg(test)]
mod tests {
    use super::super::current::{Phase, StoredOption};
    use super::*;
    use cdk_rsx_collections::nyxus::Rc;
    use std::collections::BTreeMap;

    fn node(id: u32, value: u64) -> Node<u64, u64> {
        Node {
            id,
            parent: StoredOption::None,
            step: 0,
            data: Rc::new(value),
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
        let mut table = NodeTable::new();
        assert_eq!(table.entries.capacity(), 0);
        let first = node(u32::MAX, 41);
        let shared = first.data.clone();
        assert!(table.insert(first).is_none());
        assert_eq!(table.entries.capacity(), 1);
        assert!(Rc::ptr_eq(&table.get(&u32::MAX).unwrap().data, &shared));
        let buffer = table.entries.as_ptr();
        let old = table.insert(node(u32::MAX, 42)).unwrap();
        assert!(Rc::ptr_eq(&old.data, &shared));
        assert_eq!(table.entries.as_ptr(), buffer);
        assert_eq!(table.entries.capacity(), 1);
        assert_eq!(*table.remove(&u32::MAX).unwrap().data, 42);
        assert_eq!(table.entries.capacity(), 0);
        assert_eq!(table.len(), 0);
        assert!(table.get(&u32::MAX).is_none());
        assert!(table.remove(&u32::MAX).is_none());
    }

    #[test]
    fn sparse_out_of_order_replacements_and_removals_match_ordered_map() {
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
        }
        assert_eq!(table.entries.capacity(), capacity);
        for i in (0u32..128).step_by(2) {
            let id = i.wrapping_mul(0x9e37_79b9);
            assert_eq!(
                *table.remove(&id).unwrap().data,
                expected.remove(&id).unwrap()
            );
        }
        // Reinsert old sparse IDs after removals; append-only is not assumed.
        for id in [0, u32::MAX - 1, u32::MAX] {
            let old = table.insert(node(id, 2000)).map(|node| *node.data);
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
    }

    #[test]
    fn inclusive_exclusive_and_maximum_id_ranges_keep_ascending_order() {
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
    }
}
