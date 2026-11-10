//! Consuming in-order traversal and counted, key-preserving bulk conversion.
//! Kept under Map so its encoded frames and interpretation remain private.

use super::{EncodedNode, Key, Map, Node, must};
use cdk_rsx_engine_hylix::{Block, Error, HylixValue, with_storage};
use core::marker::PhantomData;

struct Frame {
    block: Block,
    node: EncodedNode,
    next: usize,
}
struct Drain<K: HylixValue, V: HylixValue> {
    frames: std::vec::Vec<Frame>,
    remaining: u64,
    types: PhantomData<fn() -> (K, V)>,
}
impl<K: HylixValue, V: HylixValue> Drain<K, V> {
    fn new(source: Map<K, V>) -> Self {
        let mut drain = Self {
            frames: std::vec::Vec::new(),
            remaining: source.len,
            types: PhantomData,
        };
        if !source.root.is_null() {
            drain.push(source.root);
        }
        drain
    }
    fn push(&mut self, block: Block) {
        let node = must(with_storage(|storage| {
            Map::<K, V>::read_encoded(storage, block)
        }));
        self.frames.push(Frame {
            block,
            node,
            next: 0,
        });
    }
    fn next(&mut self) -> Option<(K, V)> {
        loop {
            let frame = self.frames.last_mut()?;
            if frame.node.leaf {
                if frame.next < frame.node.count {
                    let index = frame.next;
                    frame.next += 1;
                    let row = (
                        must(Map::<K, V>::key_at(&frame.node, index)),
                        must(Map::<K, V>::value_at(&frame.node, index)),
                    );
                    self.remaining = self.remaining.checked_sub(1).expect("stable drain length");
                    return Some(row);
                }
            } else if frame.next <= frame.node.count * 2 {
                let event = frame.next;
                frame.next += 1;
                if event % 2 == 0 {
                    let child = must(Map::<K, V>::child_at(&frame.node, event / 2))
                        .expect("internal child");
                    self.push(child);
                    continue;
                }
                let index = event / 2;
                let row = (
                    must(Map::<K, V>::key_at(&frame.node, index)),
                    must(Map::<K, V>::value_at(&frame.node, index)),
                );
                self.remaining = self.remaining.checked_sub(1).expect("stable drain length");
                return Some(row);
            }
            let finished = self.frames.pop().unwrap();
            must(with_storage(|storage| storage.deallocate(finished.block)));
        }
    }
}

// With maximum fanout f=CAPACITY+1 and minimum fanout t=f/2, a nonroot
// subtree of height h has [t^(h+1)-1, f^(h+1)-1] keys. The selected minimum
// height fits n below its maximum. Internal child count c is chosen so that
// c*(minimum_child+1) <= n+1 <= c*(maximum_child+1), with c>=t (root c>=2).
// Thus distributing n-(c-1) keys evenly leaves every child within its bounds.
// This proves the final node valid up front; there is no underfull tail repair.
fn bounds(fanout: usize, height: usize) -> (u128, u128) {
    (
        (fanout as u128 / 2).pow((height + 1) as u32) - 1,
        (fanout as u128).pow((height + 1) as u32) - 1,
    )
}
fn height(fanout: usize, count: u64) -> usize {
    let mut height = 0;
    while bounds(fanout, height).1 < u128::from(count) {
        height += 1;
    }
    height
}
fn child_sizes(fanout: usize, height: usize, count: u64, root: bool) -> std::vec::Vec<u64> {
    let (min_child, max_child) = bounds(fanout, height - 1);
    let minimum_children = if root { 2 } else { fanout / 2 };
    let children = minimum_children.max((u128::from(count) + 1).div_ceil(max_child + 1) as usize);
    assert!(
        children <= fanout && u128::from(count) + 1 >= children as u128 * (min_child + 1),
        "stable sorted-builder shape"
    );
    let payload = count - (children as u64 - 1);
    let base = payload / children as u64;
    let extra = payload % children as u64;
    (0..children)
        .map(|index| base + u64::from((index as u64) < extra))
        .collect()
}
fn build<K: HylixValue, V: HylixValue>(
    height: usize,
    count: u64,
    root: bool,
    next: &mut impl FnMut() -> (K, V),
) -> Block {
    if count == 0 {
        return Block::NULL;
    }
    let mut node = Node::leaf();
    if height == 0 {
        for _ in 0..count {
            node.entries.push(next());
        }
    } else {
        let sizes = child_sizes(Map::<K, V>::CAPACITY + 1, height, count, root);
        for (index, size) in sizes.into_iter().enumerate() {
            if index != 0 {
                node.entries.push(next());
            }
            node.children
                .push(build::<K, V>(height - 1, size, false, next));
        }
    }
    must(with_storage(|storage| {
        Map::<K, V>::allocate_node(storage, &node)
    }))
}

/// Trusted transfer primitive. The public wrapper holds both source and target
/// loans throughout this operation, including across user value conversion.
pub fn values<K: Key, V: HylixValue, NV: HylixValue>(
    source: Map<K, V>,
    mut convert: impl FnMut(V) -> NV,
) -> Map<K, NV> {
    let len = source.len;
    let mut source = Drain::new(source);
    let root = build::<K, NV>(
        height(Map::<K, NV>::CAPACITY + 1, len),
        len,
        true,
        &mut || {
            let (key, value) = source
                .next()
                .unwrap_or_else(|| must::<(K, V)>(Err(Error::Corrupt("stable drain length"))));
            (key, convert(value))
        },
    );
    assert!(
        source.next().is_none() && source.remaining == 0,
        "stable drain length"
    );
    Map {
        root,
        len,
        marker: PhantomData,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn valid(fanout: usize, height: usize, count: u64, root: bool) {
        if height == 0 {
            assert!(count < fanout as u64);
            assert!(root || count >= fanout as u64 / 2 - 1);
            return;
        }
        let sizes = child_sizes(fanout, height, count, root);
        assert_eq!(sizes.iter().sum::<u64>() + sizes.len() as u64 - 1, count);
        assert!(sizes.len() >= if root { 2 } else { fanout / 2 });
        for size in sizes {
            valid(fanout, height - 1, size, false);
        }
    }
    #[test]
    fn counted_shape_never_leaves_a_short_final_nonroot_node() {
        for fanout in [4, 6, 8, 16, 32] {
            for count in 0..4096 {
                valid(fanout, height(fanout, count), count, true);
            }
            // Large counts exercise u128 shape arithmetic without allocating
            // giant trees. Every immediate child stays in its level's bounds.
            for count in [u32::MAX as u64, u64::MAX] {
                let h = height(fanout, count);
                let (min, max) = bounds(fanout, h - 1);
                for size in child_sizes(fanout, h, count, true) {
                    assert!((min..=max).contains(&u128::from(size)));
                }
            }
        }
    }
}
