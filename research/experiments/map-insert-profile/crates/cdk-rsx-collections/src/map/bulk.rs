//! Streaming read helpers and explicit-work builders.
//!
//! Whole-collection helpers are synchronous. Callers with large inputs should
//! use cursors, `extend` with bounded input, or the bounded `clear`/`retain`
//! operations so work fits their message budget.

use super::{Codec, Map, Result, Set, StoreRead, StoreWrite, mutation};
use core::{cmp::Ordering, ops::Bound};

/// Progress from a bounded retain pass, including keys that were kept.
///
/// Resume with `Bound::Excluded(last_key.as_ref().unwrap())`. Keys inserted at
/// or before that key between passes are outside the resumed scan. This is a
/// key-based continuation, not a snapshot or a durable ownership pin.
#[derive(Debug, PartialEq, Eq)]
pub struct RetainProgress<K> {
    pub scanned: usize,
    pub removed: usize,
    pub last_key: Option<K>,
    pub has_more: bool,
}

/// Progress through a bounded copy or transformation into an existing map.
///
/// `written` counts output entries written, including overwrites. Resume from
/// `Bound::Excluded(last_key.as_ref().unwrap())` while `has_more` is true. The
/// continuation describes source keys, even when transformed keys differ.
/// It is not a snapshot or a persistent ownership pin.
#[derive(Debug, PartialEq, Eq)]
pub struct BulkProgress<K> {
    pub scanned: usize,
    pub written: usize,
    pub last_key: Option<K>,
    pub has_more: bool,
}

impl<K: Codec + Ord, V: Codec> Map<K, V> {
    /// Build a new independent map in the current allocation placement.
    /// Duplicate input keys keep their last value. Work is proportional to the
    /// entire input; provide a bounded iterator for bounded message work.
    /// Input iteration must not reenter bound storage while this operation
    /// holds the writer; compute input with pure adapters or beforehand.
    pub fn from_iter<S: StoreWrite + ?Sized>(
        store: &mut S,
        entries: impl IntoIterator<Item = (K, V)>,
    ) -> Result<Self> {
        mutation(store, |store| {
            let map = Self::new(store)?;
            map.extend(store, entries)?;
            Ok(map)
        })
    }

    /// Insert all supplied entries, returning how many keys were newly added.
    /// Existing keys are replaced. Does not collect the iterator in memory.
    /// Input iteration must not reenter bound storage while this operation
    /// holds the writer.
    pub fn extend<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        entries: impl IntoIterator<Item = (K, V)>,
    ) -> Result<u64> {
        mutation(store, |store| {
            let mut inserted = 0u64;
            for (key, value) in entries {
                inserted += u64::from(self.insert(store, key, value)?);
            }
            Ok(inserted)
        })
    }

    /// Copy all entries into an independent tree in the current placement.
    /// This copies keys and values, while nested handles continue to alias the
    /// same resources and acquire another persistent reference. `Clone` on a
    /// map itself only copies its handle.
    pub fn copied<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<Self> {
        self.filter_map(store, |key, value| Ok(Some((key, value))))
    }

    /// Copy at most `limit` entries into an existing, different map.
    ///
    /// Existing destination keys are replaced. Create and attach the target
    /// once, then resume by the returned source key in later calls. Nested
    /// handles remain aliases with independently retained references. A zero
    /// limit reports whether source entries remain but makes no progress.
    pub fn copy_into<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        target: Self,
        lower: Bound<&K>,
        limit: usize,
    ) -> Result<BulkProgress<K>> {
        self.filter_map_into(store, target, lower, limit, |key, value| {
            Ok(Some((key, value)))
        })
    }

    /// Transform at most `limit` source entries into an existing, different map.
    ///
    /// Skipped entries still advance the continuation. Destination keys not
    /// produced by this page are unchanged; duplicate outputs overwrite prior
    /// values. Work uses bounded cursor caches and only one codec-copied source
    /// continuation key, without requiring `K: Clone` or collecting a page.
    ///
    /// The callback must not reenter bound storage. A callback failure can occur
    /// after earlier destination writes, so it traps through the Store mutation
    /// boundary; the IC rolls back that call. The source remains unchanged.
    pub fn filter_map_into<W: Codec, S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        target: Map<K, W>,
        lower: Bound<&K>,
        limit: usize,
        mut transform: impl FnMut(K, V) -> Result<Option<(K, W)>>,
    ) -> Result<BulkProgress<K>> {
        self.filter_map_into_with(store, target, lower, limit, |_, key, value| {
            transform(key, value)
        })
    }

    // The read view is only for statically compiled sibling algorithms such as
    // bounded set intersection. Public callbacks never receive the Store.
    fn filter_map_into_with<W: Codec, S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        target: Map<K, W>,
        lower: Bound<&K>,
        limit: usize,
        mut transform: impl FnMut(&S, K, V) -> Result<Option<(K, W)>>,
    ) -> Result<BulkProgress<K>> {
        if target.id() == self.id() {
            return Err(cdk_rsx_store::Error::InvalidInput(
                "source and target maps must differ",
            ));
        }
        target.meta(store)?;
        let mut cursor = self.cursor(store, lower)?;
        if limit == 0 {
            return Ok(BulkProgress {
                scanned: 0,
                written: 0,
                last_key: None,
                has_more: cursor.next_key_admitted(store)?.is_some(),
            });
        }
        mutation(store, |store| {
            let mut progress = BulkProgress {
                scanned: 0,
                written: 0,
                last_key: None,
                has_more: false,
            };
            while progress.scanned < limit {
                let Some((key, value)) = cursor.next_admitted(store)? else {
                    break;
                };
                progress.scanned += 1;
                cursor.prepare_leaf(store)?;
                progress.has_more = !cursor.entries.is_empty();
                if progress.scanned == limit || !progress.has_more {
                    // Preserve the source key before a transform can move or
                    // replace it. One bounded codec copy per nonempty page.
                    let encoded = super::EncodedBytes::from_value(&key)?;
                    progress.last_key = Some(K::decode(encoded.as_slice())?);
                }
                if let Some((key, value)) = transform(store, key, value)? {
                    target.put(store, key, value)?;
                    progress.written += 1;
                }
                if !progress.has_more {
                    break;
                }
            }
            Ok(progress)
        })
    }

    /// Build an independent map by transforming or omitting each entry.
    ///
    /// Entries are visited in ascending source-key order. Transformed duplicate
    /// keys keep their last value. The destination uses the current allocation
    /// placement; the source is unchanged. Work covers the entire source, with
    /// a bounded cursor cache rather than a full-map snapshot.
    /// The callback must be pure with respect to bound storage: do not reenter
    /// service methods from it while this operation holds the writer.
    pub fn filter_map<W: Codec, S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        mut transform: impl FnMut(K, V) -> Result<Option<(K, W)>>,
    ) -> Result<Map<K, W>> {
        mutation(store, |store| {
            let mut cursor = self.cursor(store, Bound::Unbounded)?;
            let target = Map::<K, W>::new(store)?;
            // Only the newly created target is mutated. The source's admitted
            // cursor remains valid throughout this uninterrupted traversal.
            while let Some((key, value)) = cursor.next_admitted(store)? {
                if let Some((key, value)) = transform(key, value)? {
                    target.put(store, key, value)?;
                }
            }
            Ok(target)
        })
    }

    /// Remove at most `limit` entries, starting from the smallest key.
    ///
    /// Keeps this map's identity usable, releases references through ordinary
    /// deletion, and returns the number removed. Each removal descends directly
    /// to the first entry without decoding its value or collecting a key page;
    /// work is `O(limit * log(len))`. Repeat until fewer than
    /// `limit` entries are removed (use a nonzero limit to make progress).
    pub fn clear<S: StoreWrite + ?Sized>(&self, store: &mut S, limit: usize) -> Result<usize> {
        mutation(store, |store| {
            let mut removed = 0;
            while removed < limit {
                // Select the first entry during deletion itself. There is no
                // separate lookup, key snapshot, or value decoding pass.
                if !self.remove_entry(store, &super::First, &mut |_, _| Ok(()))? {
                    break;
                }
                removed += 1;
            }
            Ok(removed)
        })
    }

    /// Keep entries accepted by `keep`, examining at most `limit` entries.
    ///
    /// Values are streamed; only scanned keys and decisions are buffered until
    /// traversal ends. Deletion then preserves cursor safety and reference
    /// ownership without requiring keys to implement `Clone`. The predicate
    /// cannot mutate this store. See [`RetainProgress`] for resuming by key.
    /// Do not reenter bound storage from the predicate.
    pub fn retain<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        lower: Bound<&K>,
        limit: usize,
        mut keep: impl FnMut(&K, &V) -> Result<bool>,
    ) -> Result<RetainProgress<K>> {
        let mut cursor = self.cursor(store, lower)?;
        let mut decisions = Vec::with_capacity(limit.min(32));
        while decisions.len() < limit {
            let Some((key, value)) = cursor.next_admitted(store)? else {
                break;
            };
            let retained = keep(&key, &value)?;
            decisions.push((key, retained));
        }
        let has_more = cursor.next_key_admitted(store)?.is_some();
        let scanned = decisions.len();
        // Pure callback rejection returns normally before the first persistent
        // write. Once deletion starts, Store's mutation failures trap.
        mutation(store, |store| {
            let mut removed = 0;
            let mut last_key = None;
            for (key, retained) in decisions {
                if !retained {
                    removed += usize::from(self.remove(store, &key)?);
                }
                last_key = Some(key);
            }
            Ok(RetainProgress {
                scanned,
                removed,
                last_key,
                has_more,
            })
        })
    }

    /// Find the first ascending entry accepted by a fallible predicate.
    /// Stops immediately at a match; an unsuccessful search visits every entry.
    pub fn find<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        mut predicate: impl FnMut(&K, &V) -> Result<bool>,
    ) -> Result<Option<(K, V)>> {
        let mut cursor = self.cursor(store, Bound::Unbounded)?;
        while let Some((key, value)) = cursor.next_admitted(store)? {
            if predicate(&key, &value)? {
                return Ok(Some((key, value)));
            }
        }
        Ok(None)
    }

    /// Whether any entry matches; short-circuits at the first match.
    pub fn any<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        predicate: impl FnMut(&K, &V) -> Result<bool>,
    ) -> Result<bool> {
        Ok(self.find(store, predicate)?.is_some())
    }

    /// Whether every entry matches; short-circuits at the first rejection.
    /// Returns true for an empty map.
    pub fn all<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        mut predicate: impl FnMut(&K, &V) -> Result<bool>,
    ) -> Result<bool> {
        Ok(!self.any(store, |key, value| Ok(!predicate(key, value)?))?)
    }

    /// Visit all entries in ascending key order, stopping on the first error.
    pub fn for_each<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        mut visit: impl FnMut(K, V) -> Result<()>,
    ) -> Result<()> {
        let mut cursor = self.cursor(store, Bound::Unbounded)?;
        while let Some((key, value)) = cursor.next_admitted(store)? {
            visit(key, value)?;
        }
        Ok(())
    }

    /// Fold all entries in ascending key order, stopping on the first error.
    pub fn fold<T, S: StoreRead + ?Sized>(
        &self,
        store: &S,
        mut initial: T,
        mut step: impl FnMut(T, K, V) -> Result<T>,
    ) -> Result<T> {
        let mut cursor = self.cursor(store, Bound::Unbounded)?;
        while let Some((key, value)) = cursor.next_admitted(store)? {
            initial = step(initial, key, value)?;
        }
        Ok(initial)
    }
}

impl<K: Codec + Ord> Set<K> {
    /// Build an independent set from all supplied keys in the current placement.
    pub fn from_iter<S: StoreWrite + ?Sized>(
        store: &mut S,
        keys: impl IntoIterator<Item = K>,
    ) -> Result<Self> {
        Ok(Self(Map::from_iter(
            store,
            keys.into_iter().map(|key| (key, ())),
        )?))
    }

    /// Insert supplied keys, returning the number that were newly added.
    pub fn extend<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        keys: impl IntoIterator<Item = K>,
    ) -> Result<u64> {
        self.0.extend(store, keys.into_iter().map(|key| (key, ())))
    }

    /// Copy this set's entries into an independent tree in the current placement.
    /// Nested handle keys remain aliases, with independently retained references.
    pub fn copied<S: StoreWrite + ?Sized>(&self, store: &mut S) -> Result<Self> {
        Ok(Self(self.0.copied(store)?))
    }

    /// Copy at most `limit` source keys into an existing, different set.
    /// Resume using [`BulkProgress`]. A bounded union is two independent passes:
    /// copy each source into the same target, maintaining each source's cursor.
    pub fn copy_into<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        target: Self,
        lower: Bound<&K>,
        limit: usize,
    ) -> Result<BulkProgress<K>> {
        self.0.copy_into(store, target.0, lower, limit)
    }

    /// Copy at most `limit` source keys that also occur in `other` into `target`.
    /// The target must differ from both inputs. Each source key uses one indexed
    /// membership test in `other`; resumable work is bounded by `limit`.
    pub fn intersection_into<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        other: &Self,
        target: Self,
        lower: Bound<&K>,
        limit: usize,
    ) -> Result<BulkProgress<K>> {
        self.combine_into(store, other, target, lower, limit, true)
    }

    /// Copy at most `limit` source keys absent from `other` into `target`.
    /// The target must differ from both inputs; existing unrelated target keys
    /// are unchanged. Resume by the returned source key, even on all-skipped pages.
    pub fn difference_into<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        other: &Self,
        target: Self,
        lower: Bound<&K>,
        limit: usize,
    ) -> Result<BulkProgress<K>> {
        self.combine_into(store, other, target, lower, limit, false)
    }

    fn combine_into<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        other: &Self,
        target: Self,
        lower: Bound<&K>,
        limit: usize,
        intersection: bool,
    ) -> Result<BulkProgress<K>> {
        if other.id() == target.id() {
            return Err(cdk_rsx_store::Error::InvalidInput(
                "set target must differ from both sources",
            ));
        }
        other.0.meta(store)?;
        self.0
            .filter_map_into_with(store, target.0, lower, limit, |store, key, ()| {
                let contained = other.contains(store, &key)?;
                Ok((contained == intersection).then_some((key, ())))
            })
    }

    /// Remove at most `limit` smallest keys while preserving this set's identity.
    /// See [`Map::clear`] for the work and temporary-memory bounds.
    pub fn clear<S: StoreWrite + ?Sized>(&self, store: &mut S, limit: usize) -> Result<usize> {
        self.0.clear(store, limit)
    }

    /// Examine at most `limit` keys, retaining those accepted by `keep`.
    /// Resume from the returned key as described by [`RetainProgress`].
    pub fn retain<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        lower: Bound<&K>,
        limit: usize,
        mut keep: impl FnMut(&K) -> Result<bool>,
    ) -> Result<RetainProgress<K>> {
        self.0.retain(store, lower, limit, |key, ()| keep(key))
    }

    /// Build the union in a new independent set using two key-only cursors.
    /// Work is proportional to both inputs plus ordinary destination insertion;
    /// the traversal keeps only bounded cursor caches, not full-set snapshots.
    pub fn union<S: StoreWrite + ?Sized>(&self, store: &mut S, other: &Self) -> Result<Self> {
        self.combine(store, other, SetOperation::Union)
    }

    /// Build the intersection in a new independent set using key-only cursors.
    pub fn intersection<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        other: &Self,
    ) -> Result<Self> {
        self.combine(store, other, SetOperation::Intersection)
    }

    /// Build keys present in this set and absent from `other`, without changing
    /// either input. The destination uses the current allocation placement.
    pub fn difference<S: StoreWrite + ?Sized>(&self, store: &mut S, other: &Self) -> Result<Self> {
        self.combine(store, other, SetOperation::Difference)
    }

    fn combine<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        other: &Self,
        operation: SetOperation,
    ) -> Result<Self> {
        mutation(store, |store| {
            let mut left = self.0.cursor(store, Bound::Unbounded)?;
            let mut right = other.0.cursor(store, Bound::Unbounded)?;
            let target = Self::new(store)?;
            let mut a = left.next_key_admitted(store)?;
            let mut b = right.next_key_admitted(store)?;
            loop {
                if matches!(operation, SetOperation::Intersection) && (a.is_none() || b.is_none())
                    || matches!(operation, SetOperation::Difference) && a.is_none()
                {
                    break;
                }
                let ordering = match (&a, &b) {
                    (Some(a), Some(b)) => a.cmp(b),
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => break,
                };
                match ordering {
                    Ordering::Less => {
                        let key = a.take().unwrap();
                        if !matches!(operation, SetOperation::Intersection) {
                            target.insert(store, key)?;
                        }
                        a = left.next_key_admitted(store)?;
                    }
                    Ordering::Equal => {
                        let key = a.take().unwrap();
                        if !matches!(operation, SetOperation::Difference) {
                            target.insert(store, key)?;
                        }
                        a = left.next_key_admitted(store)?;
                        b = right.next_key_admitted(store)?;
                    }
                    Ordering::Greater => {
                        let key = b.take().unwrap();
                        if matches!(operation, SetOperation::Union) {
                            target.insert(store, key)?;
                        }
                        b = right.next_key_admitted(store)?;
                    }
                }
            }
            Ok(target)
        })
    }
}

#[derive(Clone, Copy)]
enum SetOperation {
    Union,
    Intersection,
    Difference,
}
