//! Consuming owner-local transformations with bounded transient row space.
//!
//! These helpers move child edges without whole-map heap buffers or ownership
//! differences. `values` preserves keys/count and builds a balanced target in
//! one pass. The general `map` helper supports filtering/key changes through
//! O(n log n) pop/insert paths. Both use bounded tree-spine and row scratch.

use super::{
    HylixValue, Key, Map,
    ownership::{Owned, Owners},
};

/// Convert every value while preserving the existing keys, ordering and count.
/// Reads each source node once, progressively reclaims consumed nodes, and
/// writes each balanced target node once. Temporary decoded space is bounded
/// by source/target tree spines; no whole-map heap buffer or extra shared edge.
pub fn values<'s, K: Key, V: HylixValue, NV: HylixValue>(
    owners: &'s Owners,
    source: Owned<'s, Map<K, V>>,
    mut convert: impl FnMut(Owned<'s, V>) -> Owned<'s, NV>,
) -> Owned<'s, Map<K, NV>> {
    source.transfer(|source| {
        owners.produce(|| {
            super::map::build::values(source, |value| {
                convert(owners.owned(value)).transfer(core::convert::identity)
            })
        })
    })
}

/// Consume a source map in ascending order. Returning None retires that input's
/// untransferred owners; duplicate output keys retire the replaced value.
/// The callback can move unchanged children with tuple split/pair and field
/// take/replace helpers, without retain/release for the moved edges.
pub fn map<'s, K: Key, V: HylixValue, NK: Key, NV: HylixValue>(
    owners: &'s Owners,
    mut source: Owned<'s, Map<K, V>>,
    mut transform: impl FnMut(Owned<'s, K>, Owned<'s, V>) -> Option<(Owned<'s, NK>, Owned<'s, NV>)>,
) -> Owned<'s, Map<NK, NV>> {
    let mut target = owners.map();
    while let Some(entry) = source.pop_first() {
        let (key, value) = entry.split();
        if let Some((key, value)) = transform(key, value) {
            drop(target.insert(key, value));
        }
    }
    target
}
