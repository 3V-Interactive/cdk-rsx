//! Small neighborhoods stay flat. Large neighborhoods bound payload shifts to
//! one native leaf, with exact keys and ranks in a compact sorted directory.

use super::{EdgeKey, GraphEdge, Retained, Update};
use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};

type Edges = std::vec::Vec<GraphEdge, Nyxus>;
const FLAT_LIMIT: usize = 512;
const FLAT_RETURN: usize = 256;
// 16,000 B leaves leave space for the native allocator's local span header
// below its 16 KiB boundary. Exact 16 KiB payloads need the next buddy span.
const LEAF_CAPACITY: usize = 1000;
const LEAF_LOW: usize = LEAF_CAPACITY / 4;
const _: () = {
    assert!(FLAT_RETURN < FLAT_LIMIT);
    assert!(FLAT_LIMIT < LEAF_CAPACITY);
    assert!(LEAF_CAPACITY * core::mem::size_of::<GraphEdge>() == 16_000);
};

#[repr(C, u8)]
#[derive(NyxusData, cdk_rsx_memory_abi::Tagged)]
pub(super) enum Adjacency {
    Flat(Retained<GraphEdge>) = 0,
    Blocked(BlockedBox) = 1,
}

// Both payloads own only admitted native allocations. The box keeps the dense
// vertex row compact; the physical certificate follows its complete pointee.
#[repr(transparent)]
pub(super) struct BlockedBox(std::boxed::Box<Blocked, Nyxus>);
// SAFETY: the only pointee is Blocked, every allocation uses Nyxus, and no
// borrowed, Global, function, module or external provider pointer is retained.
unsafe impl NyxusData for BlockedBox {
    const __NYXUS_POLICY: [u8; 32] = super::GRAPH_POLICY;
}

#[repr(C)]
#[derive(NyxusData)]
struct Blocked {
    leaves: Retained<Leaf>,
    len: usize,
}

#[repr(C)]
#[derive(NyxusData)]
struct Leaf {
    max: EdgeKey,
    // Exclusive cumulative rank. Exact even when adjacent leaves have gaps in
    // their logical keys; filtered lengths never need a payload scan.
    end: usize,
    edges: Retained<GraphEdge>,
}

const _: () = {
    // Both layouts contain four pointer-sized words. Leaf also stores a fixed-width key.
    const WORDS: usize = 4 * core::mem::size_of::<usize>();
    assert!(core::mem::size_of::<Adjacency>() == WORDS);
    assert!(core::mem::size_of::<Leaf>() == 16 + WORDS);
};

impl Adjacency {
    pub(super) fn new() -> Self {
        Self::Flat(Retained(Edges::new_in(Nyxus)))
    }

    pub(super) fn edge(&self, key: EdgeKey) -> Option<u32> {
        match self {
            Self::Flat(edges) => position(&edges.0, key).ok().map(|i| edges.0[i].weight),
            Self::Blocked(blocked) => {
                let row = &blocked.0;
                let leaf = row.leaf_for(key);
                position(&row.leaves.0[leaf].edges.0, key)
                    .ok()
                    .map(|i| row.leaves.0[leaf].edges.0[i].weight)
            }
        }
    }

    pub(super) fn set(&mut self, key: EdgeKey, weight: u32) {
        match self {
            Self::Flat(edges) => {
                match position(&edges.0, key) {
                    Ok(i) => edges.0[i].weight = weight,
                    Err(i) => edges.0.insert(i, make_edge(key, weight)),
                }
                self.promote();
            }
            Self::Blocked(blocked) => blocked.0.set(key, weight),
        }
    }

    pub(super) fn remove(&mut self, key: EdgeKey) {
        match self {
            Self::Flat(edges) => {
                if let Ok(i) = position(&edges.0, key) {
                    edges.0.remove(i);
                    if edges.0.is_empty() {
                        edges.0 = Edges::new_in(Nyxus);
                    }
                }
            }
            Self::Blocked(blocked) => {
                blocked.0.remove(key);
                if blocked.0.len <= FLAT_RETURN {
                    let mut edges = Edges::with_capacity_in(blocked.0.len, Nyxus);
                    for leaf in &blocked.0.leaves.0 {
                        edges.extend_from_slice(&leaf.edges.0);
                    }
                    *self = Self::Flat(Retained(edges));
                }
            }
        }
    }

    fn promote(&mut self) {
        let Self::Flat(edges) = self else { return };
        if edges.0.len() <= FLAT_LIMIT {
            return;
        }
        let mut leaves =
            std::vec::Vec::with_capacity_in(edges.0.len().div_ceil(LEAF_CAPACITY), Nyxus);
        let mut end = 0;
        for chunk in edges.0.chunks(LEAF_CAPACITY) {
            let mut payload = Edges::with_capacity_in(LEAF_CAPACITY, Nyxus);
            payload.extend_from_slice(chunk);
            end += chunk.len();
            leaves.push(Leaf {
                max: chunk.last().unwrap().key(),
                end,
                edges: Retained(payload),
            });
        }
        *self = Self::Blocked(BlockedBox(std::boxed::Box::new_in(
            Blocked {
                leaves: Retained(leaves),
                len: end,
            },
            Nyxus,
        )));
    }

    pub(super) fn apply_updates(&mut self, updates: &[Update]) {
        let Self::Flat(edges) = self else {
            // Sorted seed batches append at the tail. General batches still
            // mutate only their selected leaves and compact rank metadata.
            for update in updates {
                if let Some(weight) = update.weight {
                    self.set(update.key, weight);
                } else {
                    self.remove(update.key);
                }
            }
            return;
        };
        if edges.0.is_empty() {
            let count = updates.iter().filter(|u| u.weight.is_some()).count();
            let mut output = Edges::with_capacity_in(count, Nyxus);
            for update in updates {
                if let Some(weight) = update.weight {
                    output.push(make_edge(update.key, weight));
                }
            }
            edges.0 = output;
            self.promote();
            return;
        }
        if updates.len() < 8 || edges.0.len() < 64 {
            for update in updates {
                if let Some(weight) = update.weight {
                    self.set(update.key, weight);
                } else {
                    self.remove(update.key);
                }
            }
            return;
        }
        let mut count = edges.0.len();
        for update in updates {
            match (update.present, update.weight.is_some()) {
                (false, true) => count += 1,
                (true, false) => count -= 1,
                _ => {}
            }
        }
        let mut output = Edges::with_capacity_in(count, Nyxus);
        let mut old = 0;
        for update in updates {
            while old < edges.0.len() && edges.0[old].key() < update.key {
                output.push(edges.0[old]);
                old += 1;
            }
            if old < edges.0.len() && edges.0[old].key() == update.key {
                old += 1;
            }
            if let Some(weight) = update.weight {
                output.push(make_edge(update.key, weight));
            }
        }
        output.extend_from_slice(&edges.0[old..]);
        edges.0 = output;
        self.promote();
    }

    pub(super) fn neighbors(&self, relation: Option<u32>, after: Option<EdgeKey>) -> Neighbors<'_> {
        match self {
            Self::Flat(edges) => {
                let (start, end) = flat_bounds(&edges.0, relation, after);
                Neighbors {
                    current: edges.0[start..end].iter(),
                    rest: [].iter(),
                    remaining: end - start,
                }
            }
            Self::Blocked(blocked) => blocked.0.neighbors(relation, after),
        }
    }
}

fn make_edge(key: EdgeKey, weight: u32) -> GraphEdge {
    GraphEdge {
        target: key.target,
        relation: key.relation,
        weight,
    }
}

fn position(edges: &[GraphEdge], key: EdgeKey) -> core::result::Result<usize, usize> {
    edges.binary_search_by_key(&key, |edge| edge.key())
}

fn flat_bounds(
    edges: &[GraphEdge],
    relation: Option<u32>,
    after: Option<EdgeKey>,
) -> (usize, usize) {
    let Some(relation) = relation else {
        return (
            after.map_or(0, |a| edges.partition_point(|e| e.key() <= a)),
            edges.len(),
        );
    };
    if after.is_some_and(|a| a.relation > relation) {
        return (0, 0);
    }
    let Some(first) = edges.first() else {
        return (0, 0);
    };
    let last = edges.last().unwrap();
    if relation < first.relation || relation > last.relation {
        return (0, 0);
    }
    // Uniform-relation rows need no relation search. Mixed rows retain exact
    // lower/upper bounds, and an anchor searches only that relation's targets.
    let mut start = if first.relation == relation {
        0
    } else {
        edges.partition_point(|e| e.relation < relation)
    };
    let end = if last.relation == relation {
        edges.len()
    } else {
        edges.partition_point(|e| e.relation <= relation)
    };
    if let Some(anchor) = after.filter(|a| a.relation == relation) {
        start += edges[start..end].partition_point(|e| e.target <= anchor.target);
    }
    (start, end)
}

#[derive(Clone, Copy)]
struct Rank {
    leaf: usize,
    offset: usize,
    absolute: usize,
}

impl Blocked {
    fn leaf_for(&self, key: EdgeKey) -> usize {
        self.leaves
            .0
            .partition_point(|leaf| leaf.max < key)
            .min(self.leaves.0.len() - 1)
    }

    fn set(&mut self, key: EdgeKey, weight: u32) {
        let mut leaf = self.leaf_for(key);
        let index = match position(&self.leaves.0[leaf].edges.0, key) {
            Ok(i) => {
                self.leaves.0[leaf].edges.0[i].weight = weight;
                return;
            }
            Err(i) => i,
        };
        let mut index = index;
        if self.leaves.0[leaf].edges.0.len() == LEAF_CAPACITY {
            if leaf + 1 == self.leaves.0.len() && index == LEAF_CAPACITY {
                // Monotonic growth fills old leaves completely. Do not halve a
                // full tail and double its spare capacity on every seed batch.
                self.leaves.0.push(Leaf {
                    max: key,
                    end: self.len,
                    edges: Retained(Edges::with_capacity_in(LEAF_CAPACITY, Nyxus)),
                });
                leaf += 1;
                index = 0;
            } else {
                let split_leaf = leaf;
                let old = &mut self.leaves.0[leaf];
                let mid = LEAF_CAPACITY / 2;
                let mut right = Edges::with_capacity_in(LEAF_CAPACITY, Nyxus);
                right.extend_from_slice(&old.edges.0[mid..]);
                old.edges.0.truncate(mid);
                let new = Leaf {
                    max: old.max,
                    end: old.end,
                    edges: Retained(right),
                };
                old.max = old.edges.0.last().unwrap().key();
                old.end -= LEAF_CAPACITY - mid;
                if index >= mid {
                    index -= mid;
                    leaf += 1;
                }
                // The inserted right leaf belongs after the original left,
                // independent of which half receives the new logical edge.
                self.leaves.0.insert(split_leaf + 1, new);
            }
        }
        let row = &mut self.leaves.0[leaf];
        row.edges.0.insert(index, make_edge(key, weight));
        row.max = row.edges.0.last().unwrap().key();
        for row in &mut self.leaves.0[leaf..] {
            row.end += 1;
        }
        self.len += 1;
    }

    fn remove(&mut self, key: EdgeKey) {
        let leaf = self.leaf_for(key);
        let Ok(index) = position(&self.leaves.0[leaf].edges.0, key) else {
            return;
        };
        let row = &mut self.leaves.0[leaf];
        row.edges.0.remove(index);
        if row.edges.0.is_empty() {
            self.leaves.0.remove(leaf);
        } else {
            row.max = row.edges.0.last().unwrap().key();
        }
        for row in &mut self.leaves.0[leaf..] {
            row.end -= 1;
        }
        self.len -= 1;
        if self.leaves.0.len() > 1 {
            let leaf = leaf.min(self.leaves.0.len() - 1);
            if self.leaves.0[leaf].edges.0.len() < LEAF_LOW {
                let left = if leaf + 1 < self.leaves.0.len() {
                    leaf
                } else {
                    leaf - 1
                };
                let right = left + 1;
                if self.leaves.0[left].edges.0.len() + self.leaves.0[right].edges.0.len()
                    <= LEAF_CAPACITY
                {
                    let removed = self.leaves.0.remove(right);
                    let row = &mut self.leaves.0[left];
                    row.edges.0.extend_from_slice(&removed.edges.0);
                    row.max = removed.max;
                    row.end = removed.end;
                }
            }
        }
    }

    fn rank(&self, key: EdgeKey, inclusive: bool) -> Rank {
        let leaf = self.leaves.0.partition_point(|leaf| {
            if inclusive {
                leaf.max <= key
            } else {
                leaf.max < key
            }
        });
        if leaf == self.leaves.0.len() {
            return Rank {
                leaf,
                offset: 0,
                absolute: self.len,
            };
        }
        let row = &self.leaves.0[leaf];
        let offset = row.edges.0.partition_point(|edge| {
            if inclusive {
                edge.key() <= key
            } else {
                edge.key() < key
            }
        });
        Rank {
            leaf,
            offset,
            absolute: if leaf == 0 {
                0
            } else {
                self.leaves.0[leaf - 1].end
            } + offset,
        }
    }

    fn neighbors(&self, relation: Option<u32>, after: Option<EdgeKey>) -> Neighbors<'_> {
        if relation.is_none() && after.is_none() {
            // Counts need only this row's metadata. Delay the first leaf
            // descriptor and every payload read until actual iteration.
            return Neighbors {
                current: [].iter(),
                rest: self.leaves.0.iter(),
                remaining: self.len,
            };
        }
        if relation.is_some_and(|r| after.is_some_and(|a| a.relation > r)) {
            return Neighbors::empty();
        }
        let start = if let Some(anchor) = after.filter(|a| relation.is_none_or(|r| a.relation == r))
        {
            self.rank(anchor, true)
        } else if let Some(relation) = relation {
            self.rank(
                EdgeKey {
                    relation,
                    target: 0,
                },
                false,
            )
        } else {
            Rank {
                leaf: 0,
                offset: 0,
                absolute: 0,
            }
        };
        let end = relation.map_or(self.len, |relation| {
            self.rank(
                EdgeKey {
                    relation,
                    target: u64::MAX,
                },
                true,
            )
            .absolute
        });
        let remaining = end - start.absolute;
        if remaining == 0 {
            return Neighbors::empty();
        }
        let (first, rest) = self.leaves.0[start.leaf..].split_first().unwrap();
        Neighbors {
            current: first.edges.0[start.offset..].iter(),
            rest: rest.iter(),
            remaining,
        }
    }
}

pub struct Neighbors<'a> {
    current: core::slice::Iter<'a, GraphEdge>,
    rest: core::slice::Iter<'a, Leaf>,
    remaining: usize,
}

impl Neighbors<'_> {
    fn empty() -> Self {
        Self {
            current: [].iter(),
            rest: [].iter(),
            remaining: 0,
        }
    }
}

impl Iterator for Neighbors<'_> {
    type Item = GraphEdge;
    fn next(&mut self) -> Option<GraphEdge> {
        if self.remaining == 0 {
            return None;
        }
        let edge = loop {
            if let Some(edge) = self.current.next() {
                break Some(*edge);
            }
            self.current = self
                .rest
                .next()
                .expect("graph adjacency rank exceeds payload")
                .edges
                .0
                .iter();
        };
        self.remaining -= 1;
        edge
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
    fn count(self) -> usize {
        self.remaining
    }
}
impl ExactSizeIterator for Neighbors<'_> {
    fn len(&self) -> usize {
        self.remaining
    }
}
impl core::iter::FusedIterator for Neighbors<'_> {}
