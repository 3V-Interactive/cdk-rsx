//! Sorted Hylix storage for the small live node set of one execution.
//!
//! The common singleton allocates one row. Full sparse IDs remain keys rather
//! than allocation indices; larger live sets grow geometrically.
use super::current::{Node, NodeTable, PayloadContract};
use cdk_rsx_common::hylix::{Vec, retire};
use cdk_rsx_collections::hylix::{Edit, Read};
use std::{cmp::Ordering, ops::{Bound, RangeBounds}};

impl<D: PayloadContract, E: PayloadContract> NodeTable<D, E> {
    pub(crate) const fn new() -> Self {
        Self { entries: Vec::new() }
    }
    pub(crate) fn len(&self) -> usize { self.entries.len() }

    fn search(&self, id: u32) -> Result<usize, usize> {
        let (mut low, mut high) = (0, self.len());
        while low < high {
            let mid = low + (high - low) / 2;
            match (*self.entries.get_field(mid, Node::<D, E>::FIELDS.id).unwrap()).cmp(&id) {
                Ordering::Less => low = mid + 1,
                Ordering::Greater => high = mid,
                Ordering::Equal => return Ok(mid),
            }
        }
        Err(low)
    }

    pub(crate) fn get(&self, id: &u32) -> Option<Read<'_, Node<D, E>>> {
        // One fused row read avoids splitting first access into key + payload
        // for the common singleton. Larger sets probe only encoded keys.
        if self.len() == 1 {
            return self.entries.get(0).filter(|node| node.id == *id);
        }
        self.entries.get(self.search(*id).ok()?)
    }

    pub(crate) fn get_mut(&mut self, id: &u32) -> Option<Edit<'_, Node<D, E>>> {
        // Read the common singleton only once. Its guard retains normal write
        // publication even when the requested key does not match.
        if self.len() == 1 {
            let node = self.entries.get_mut(0).unwrap();
            return (node.id == *id).then_some(node);
        }
        let index = self.search(*id).ok()?;
        self.entries.get_mut(index)
    }

    pub(crate) fn insert(&mut self, node: Node<D, E>) -> Option<Node<D, E>> {
        if self.len() == 1 {
            let mut saved = self.entries.get_mut(0).unwrap();
            if saved.id == node.id {
                return Some(std::mem::replace(&mut *saved, node));
            }
        }
        let index = match self.search(node.id) {
            Ok(index) => {
                let mut saved = self.entries.get_mut(index).unwrap();
                return Some(std::mem::replace(&mut *saved, node));
            }
            Err(index) => index,
        };
        if self.len() == self.entries.capacity() {
            self.entries.reserve_exact(self.len().max(1));
        }
        self.entries.insert(index, node);
        None
    }

    pub(crate) fn remove(&mut self, id: &u32) -> Option<Node<D, E>> {
        let index = self.search(*id).ok()?;
        let node = self.entries.remove(index);
        if self.entries.is_empty() {
            // Completed executions retain their result, not an empty buffer.
            retire(std::mem::take(&mut self.entries));
        }
        Some(node)
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = Read<'_, Node<D, E>>> {
        self.entries.iter()
    }

    pub(crate) fn range(&self, range: impl RangeBounds<u32>) -> impl Iterator<Item = Read<'_, Node<D, E>>> {
        use Bound::{Excluded, Included, Unbounded};
        if let (Included(start) | Excluded(start), Included(end) | Excluded(end)) =
            (range.start_bound(), range.end_bound())
        {
            assert!(start <= end, "range start is greater than range end");
            assert!(start != end || !matches!((range.start_bound(), range.end_bound()),
                (Excluded(_), Excluded(_))), "range start and end are equal and excluded");
        }
        let start = match range.start_bound() {
            Unbounded => 0,
            Included(id) => self.search(*id).unwrap_or_else(|i| i),
            Excluded(id) => self.search(*id).map_or_else(|i| i, |i| i + 1),
        };
        let end = match range.end_bound() {
            Unbounded => self.len(),
            Included(id) => self.search(*id).map_or_else(|i| i, |i| i + 1),
            Excluded(id) => self.search(*id).unwrap_or_else(|i| i),
        };
        (start..end).map(move |index| self.entries.get(index).unwrap())
    }
}

#[cfg(test)]
#[path = "node_table_tests.rs"]
mod tests;
