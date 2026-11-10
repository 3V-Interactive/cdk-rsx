//! Bulk-built sorted directory with densely packed, contiguous leaves.
//!
//! Point lookup reads one aligned node per level. A bounded ordered scan seeks
//! once and then streams adjacent leaves without directory or sibling reads.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("frozen_sorted.rs");

use crate::{Collection, Error, Fixed, FixedKey, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::{cmp::Ordering, marker::PhantomData};

const NODE_BYTES: usize = 4096;
const HEADER_BYTES: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct SortedBuildConfig {
    pub max_entries: usize,
}

impl Default for SortedBuildConfig {
    fn default() -> Self {
        Self {
            max_entries: 16_777_216,
        }
    }
}

/// Move-only Nyxus descriptor; keys and values never use retained heap objects.
pub struct FrozenSortedMap<K: FixedKey, V: Fixed> {
    collection: Collection,
    len: u64,
    leaves: u64,
    nodes: u64,
    root: u64,
    height: u8,
    types: PhantomData<(K, V)>,
}

// SAFETY: the complete live ownership is Collection; all other fields are
// integers or a zero-sized type marker. No decoded key/value or loan persists.
unsafe impl<K: FixedKey, V: Fixed> NyxusData for FrozenSortedMap<K, V> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey, V: Fixed> FrozenSortedMap<K, V> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "minima-frozen-sorted-map-v1",
        &[
            "4096-byte nodes; 8-byte count header; fixed keys then values",
            "FixedKey Ord; unique keys; directory keys are child maxima",
            "contiguous full leaves; bottom-up directories; u64 child indices",
        ],
        &[
            crate::MINIMA_POLICY,
            SOURCE_POLICY,
            K::CONTRACT,
            V::CONTRACT,
        ],
    );

    pub const LEAF_CAPACITY: usize = leaf_capacity(K::WIDTH, V::WIDTH);
    /// A directory must shrink each level; singleton fanout is inadmissible.
    /// ```compile_fail
    /// use cdk_rsx_collections_minima::FrozenSortedMap;
    /// const NO_FANOUT: usize = FrozenSortedMap::<[u8; 2040], ()>::DIRECTORY_CAPACITY;
    /// ```
    pub const DIRECTORY_CAPACITY: usize = directory_capacity(K::WIDTH);

    /// Sorts the finite input and rejects duplicate keys before stable writes.
    pub fn build(
        storage: &mut dyn Storage,
        mut entries: Vec<(K, V)>,
        config: SortedBuildConfig,
        workspace: &mut Workspace,
    ) -> Result<Self> {
        let _ = (Self::LEAF_CAPACITY, Self::DIRECTORY_CAPACITY);
        if entries.len() > config.max_entries {
            return Err(Error::Capacity);
        }
        entries.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        Self::from_sorted(storage, entries, config, workspace)
    }

    /// A sorted input avoids sorting work; validation still checks every key.
    /// Equal or descending adjacent keys reject before stable allocation.
    pub fn from_sorted(
        storage: &mut dyn Storage,
        entries: Vec<(K, V)>,
        config: SortedBuildConfig,
        workspace: &mut Workspace,
    ) -> Result<Self> {
        let leaf_capacity = Self::LEAF_CAPACITY;
        let directory_capacity = Self::DIRECTORY_CAPACITY;
        if entries.len() > config.max_entries {
            return Err(Error::Capacity);
        }
        if entries.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
            return Err(Error::InvalidInput("frozen sorted keys must increase"));
        }
        let leaves = entries.len().div_ceil(leaf_capacity) as u64;
        let (nodes, height) = shape(leaves, directory_capacity)?;
        let mut collection = Collection::new(storage)?;
        collection.ensure_nodes(storage, nodes)?;
        for (leaf, chunk) in entries.chunks(leaf_capacity).enumerate() {
            let node = workspace.bytes_mut();
            node[..4].copy_from_slice(&(chunk.len() as u32).to_le_bytes());
            node[4..HEADER_BYTES].fill(0);
            let values_at = HEADER_BYTES + leaf_capacity * K::WIDTH;
            let end = if V::WIDTH == 0 {
                HEADER_BYTES + chunk.len() * K::WIDTH
            } else {
                node[HEADER_BYTES + chunk.len() * K::WIDTH..values_at].fill(0);
                values_at + chunk.len() * V::WIDTH
            };
            for (slot, (key, value)) in chunk.iter().enumerate() {
                let at = HEADER_BYTES + slot * K::WIDTH;
                key.encode(&mut node[at..at + K::WIDTH]);
                let at = HEADER_BYTES + leaf_capacity * K::WIDTH + slot * V::WIDTH;
                value.encode(&mut node[at..at + V::WIDTH]);
            }
            // One exact occupied prefix; the initialized node tail stays zero.
            collection.write_at(storage, leaf as u64 * NODE_BYTES as u64, &node[..end])?;
        }
        // All leaves and each successive directory level are contiguous. Child
        // maxima are therefore borrowed directly from the original sorted input;
        // no cloned keys or temporary vectors are needed for directory levels.
        let mut level_start = 0;
        let mut level_nodes = leaves;
        let mut entries_per_child = leaf_capacity;
        let mut next_node = leaves;
        while level_nodes > 1 {
            let parent_start = next_node;
            let parents = level_nodes.div_ceil(directory_capacity as u64);
            for parent in 0..parents {
                let first_child = parent * directory_capacity as u64;
                let count = (level_nodes - first_child).min(directory_capacity as u64) as usize;
                let node = workspace.bytes_mut();
                node[..4].copy_from_slice(&(count as u32).to_le_bytes());
                node[4..HEADER_BYTES].fill(0);
                let children_at = HEADER_BYTES + directory_capacity * K::WIDTH;
                node[HEADER_BYTES + count * K::WIDTH..children_at].fill(0);
                let end = children_at + count * 8;
                for slot in 0..count {
                    let child = first_child + slot as u64;
                    // child+1 <= leaves <= entries.len(), so conversion/addition
                    // fit usize. Saturation is the correct capped product: any
                    // larger subtree ends at entries.len() as well.
                    let end = (child as usize + 1)
                        .saturating_mul(entries_per_child)
                        .min(entries.len());
                    let maximum = &entries[end - 1].0;
                    let at = HEADER_BYTES + slot * K::WIDTH;
                    maximum.encode(&mut node[at..at + K::WIDTH]);
                    let at = HEADER_BYTES + directory_capacity * K::WIDTH + slot * 8;
                    node[at..at + 8].copy_from_slice(&(level_start + child).to_le_bytes());
                }
                collection.write_at(storage, next_node * NODE_BYTES as u64, &node[..end])?;
                next_node += 1;
            }
            level_start = parent_start;
            level_nodes = parents;
            entries_per_child = entries_per_child
                .saturating_mul(directory_capacity)
                .min(entries.len());
        }
        if next_node != nodes {
            return Err(Error::Corrupt("frozen sorted construction shape"));
        }
        Ok(Self {
            collection,
            len: entries.len() as u64,
            leaves,
            nodes,
            root: nodes.saturating_sub(1),
            height,
            types: PhantomData,
        })
    }

    pub fn get(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<Option<V>> {
        let Some(leaf) = self.seek(storage, key, workspace)? else {
            return Ok(None);
        };
        let node = self.collection.read_node(storage, leaf, workspace)?;
        let count = count(node, Self::LEAF_CAPACITY)?;
        let mut left = 0;
        let mut right = count;
        while left < right {
            let middle = left + (right - left) / 2;
            let at = HEADER_BYTES + middle * K::WIDTH;
            match K::decode(&node[at..at + K::WIDTH])?.cmp(key) {
                Ordering::Less => left = middle + 1,
                Ordering::Greater => right = middle,
                Ordering::Equal => {
                    let at = HEADER_BYTES + Self::LEAF_CAPACITY * K::WIDTH + middle * V::WIDTH;
                    return V::decode(&node[at..at + V::WIDTH]).map(Some);
                }
            }
        }
        Ok(None)
    }

    /// Look up arbitrary keys into their corresponding caller-owned positions.
    ///
    /// A transient permutation sorts requests by key, leaving `keys` unchanged.
    /// Each selected leaf is read once; directory descent is repeated only for
    /// the first request in the next leaf. Duplicate requests retain distinct
    /// output positions and decode their stored values independently. No stable
    /// node cache or borrowed value survives the synchronous call.
    ///
    /// Output length rejects before allocation, reads or output changes. Scratch
    /// is one `usize` per key plus the caller's workspace; a singleton uses a
    /// stack index without allocating or sorting. Allocation failure
    /// returns Capacity; a later read/decode error can leave completed positions
    /// changed. Grouping and sorting can cost more than scalar distant lookups.
    pub fn get_many(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        out: &mut [Option<V>],
        workspace: &mut Workspace,
    ) -> Result<()> {
        if keys.len() != out.len() {
            return Err(Error::InvalidInput("frozen sorted batch output length"));
        }
        if keys.is_empty() || self.len == 0 {
            self.collection.validate(storage)?;
            out.fill(None);
            return Ok(());
        }
        let singleton = [0];
        let mut permutation = Vec::new();
        let order = if keys.len() == 1 {
            &singleton[..]
        } else {
            permutation
                .try_reserve_exact(keys.len())
                .map_err(|_| Error::Capacity)?;
            permutation.extend(0..keys.len());
            permutation.sort_unstable_by(|&left, &right| {
                keys[left].cmp(&keys[right]).then_with(|| left.cmp(&right))
            });
            &permutation[..]
        };
        let mut cursor = 0;
        while cursor < order.len() {
            let Some(leaf) = self.seek(storage, &keys[order[cursor]], workspace)? else {
                // Requests are now nondecreasing, so all remaining keys exceed
                // the directory's maximum as well.
                for &index in &order[cursor..] {
                    out[index] = None;
                }
                return Ok(());
            };
            let node = self.collection.read_node(storage, leaf, workspace)?;
            let count = count(node, Self::LEAF_CAPACITY)?;
            let maximum_at = HEADER_BYTES + (count - 1) * K::WIDTH;
            let maximum = K::decode(&node[maximum_at..maximum_at + K::WIDTH])?;
            if leaf == self.leaves - 1 && keys[order[cursor]] > maximum {
                for &index in &order[cursor..] {
                    out[index] = None;
                }
                return Ok(());
            }
            let mut group_end = cursor + 1;
            while group_end < order.len() && keys[order[group_end]] <= maximum {
                group_end += 1;
            }
            let mut lower = 0;
            for &index in &order[cursor..group_end] {
                let key = &keys[index];
                let mut left = lower;
                let mut right = count;
                let mut found = None;
                while left < right {
                    let middle = left + (right - left) / 2;
                    let at = HEADER_BYTES + middle * K::WIDTH;
                    match K::decode(&node[at..at + K::WIDTH])?.cmp(key) {
                        Ordering::Less => left = middle + 1,
                        Ordering::Greater => right = middle,
                        Ordering::Equal => {
                            found = Some(middle);
                            left = middle;
                            break;
                        }
                    }
                }
                lower = left;
                out[index] = match found {
                    Some(slot) => {
                        let at = HEADER_BYTES + Self::LEAF_CAPACITY * K::WIDTH + slot * V::WIDTH;
                        Some(V::decode(&node[at..at + V::WIDTH])?)
                    }
                    None => None,
                };
            }
            cursor = group_end;
            if leaf == self.leaves - 1 {
                // The last leaf's maximum is already decoded. Do not fetch that
                // same source node again for a sorted above-maximum suffix.
                for &index in &order[cursor..] {
                    out[index] = None;
                }
                return Ok(());
            }
        }
        Ok(())
    }

    /// Calls `visit` in key order, starting at the first key >= `start`.
    ///
    /// At most `limit` owned records are decoded. `false` stops immediately.
    /// With no start, no directory nodes are read. The workspace is reused for
    /// each leaf and no node view escapes this synchronous operation.
    pub fn scan(
        &self,
        storage: &dyn Storage,
        start: Option<&K>,
        limit: usize,
        mut visit: impl FnMut(K, V) -> bool,
        workspace: &mut Workspace,
    ) -> Result<usize> {
        if self.len == 0 || limit == 0 {
            self.collection.validate(storage)?;
            return Ok(0);
        }
        let mut leaf = match start {
            Some(start) => match self.seek(storage, start, workspace)? {
                Some(leaf) => leaf,
                None => return Ok(0),
            },
            None => 0,
        };
        let mut first = true;
        let mut visited = 0;
        while leaf < self.leaves && visited < limit {
            let remaining = limit - visited;
            let node = if (!first || start.is_none()) && remaining < Self::LEAF_CAPACITY {
                // Starting at slot zero needs all searchable keys but only the
                // selected value prefix. One covering read preserves the source
                // node's first-read eligibility; the untouched tail is unused.
                let span = HEADER_BYTES + Self::LEAF_CAPACITY * K::WIDTH + remaining * V::WIDTH;
                self.collection.read_at(
                    storage,
                    leaf.checked_mul(NODE_BYTES as u64).ok_or(Error::Capacity)?,
                    &mut workspace.bytes_mut()[..span],
                )?;
                workspace.bytes()
            } else {
                self.collection.read_node(storage, leaf, workspace)?
            };
            let count = count(node, Self::LEAF_CAPACITY)?;
            let begin = if first {
                match start {
                    Some(start) => lower_bound::<K>(node, start, count)?,
                    None => 0,
                }
            } else {
                0
            };
            first = false;
            for slot in begin..count {
                let at = HEADER_BYTES + slot * K::WIDTH;
                let key = K::decode(&node[at..at + K::WIDTH])?;
                let at = HEADER_BYTES + Self::LEAF_CAPACITY * K::WIDTH + slot * V::WIDTH;
                let value = V::decode(&node[at..at + V::WIDTH])?;
                visited += 1;
                if !visit(key, value) || visited == limit {
                    return Ok(visited);
                }
            }
            leaf += 1;
        }
        Ok(visited)
    }

    /// Descends directories only, leaving the leaf's first fetch to the caller.
    fn seek(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<Option<u64>> {
        if self.len == 0 {
            self.collection.validate(storage)?;
            return Ok(None);
        }
        let mut current = self.root;
        for remaining in (2..=self.height).rev() {
            let node = self.collection.read_node(storage, current, workspace)?;
            let count = count(node, Self::DIRECTORY_CAPACITY)?;
            let slot = lower_bound::<K>(node, key, count)?;
            if slot == count {
                return Ok(None);
            }
            let at = HEADER_BYTES + Self::DIRECTORY_CAPACITY * K::WIDTH + slot * 8;
            let child = u64::from_le_bytes(node[at..at + 8].try_into().unwrap());
            if child >= current
                || child >= self.nodes
                || (remaining == 2 && child >= self.leaves)
                || (remaining > 2 && child < self.leaves)
            {
                return Err(Error::Corrupt("frozen sorted child index"));
            }
            current = child;
        }
        if current >= self.leaves {
            return Err(Error::Corrupt("frozen sorted leaf index"));
        }
        Ok(Some(current))
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn height(&self) -> u8 {
        self.height
    }

    pub fn node_count(&self) -> u64 {
        self.nodes
    }

    pub fn leaf_count(&self) -> u64 {
        self.leaves
    }

    pub fn block_count(&self) -> usize {
        self.collection.block_count()
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.retire(storage)
    }
}

const fn leaf_capacity(key: usize, value: usize) -> usize {
    assert!(
        key != 0,
        "frozen sorted keys must have positive fixed width"
    );
    let Some(stride) = key.checked_add(value) else {
        panic!("frozen sorted fixed stride overflow");
    };
    assert!(
        stride <= NODE_BYTES - HEADER_BYTES,
        "frozen sorted entry exceeds one node"
    );
    (NODE_BYTES - HEADER_BYTES) / stride
}

const fn directory_capacity(key: usize) -> usize {
    let Some(stride) = key.checked_add(8) else {
        panic!("frozen sorted directory stride overflow");
    };
    assert!(
        key > 0 && stride <= (NODE_BYTES - HEADER_BYTES) / 2,
        "frozen sorted directory requires at least two children"
    );
    (NODE_BYTES - HEADER_BYTES) / stride
}

fn shape(leaves: u64, capacity: usize) -> Result<(u64, u8)> {
    if leaves == 0 {
        return Ok((0, 0));
    }
    let mut nodes = leaves;
    let mut level = leaves;
    let mut height = 1u8;
    while level > 1 {
        level = level.div_ceil(capacity as u64);
        nodes = nodes.checked_add(level).ok_or(Error::Capacity)?;
        height = height.checked_add(1).ok_or(Error::Capacity)?;
    }
    Ok((nodes, height))
}

fn count(node: &[u8; NODE_BYTES], capacity: usize) -> Result<usize> {
    let count = u32::from_le_bytes(node[..4].try_into().unwrap()) as usize;
    if count == 0 || count > capacity {
        return Err(Error::Corrupt("frozen sorted node count"));
    }
    Ok(count)
}

// Directories and scan starts need only an insertion position, so keep their
// search free of exact-match status and its extra branch on each comparison.
fn lower_bound<K: FixedKey>(node: &[u8; NODE_BYTES], key: &K, count: usize) -> Result<usize> {
    let mut left = 0;
    let mut right = count;
    while left < right {
        let middle = left + (right - left) / 2;
        let at = HEADER_BYTES + middle * K::WIDTH;
        match K::decode(&node[at..at + K::WIDTH])?.cmp(key) {
            Ordering::Less => left = middle + 1,
            Ordering::Equal | Ordering::Greater => right = middle,
        }
    }
    Ok(left)
}
