//! Immutable exact dictionaries with two 4 KiB bucket choices.
//!
//! Construction is deliberately separate from lookup. A finite, caller-bounded
//! input is sorted, placed and independently checked before stable blocks are
//! allocated. Failed placements never become a collection descriptor.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("frozen_hash.rs");

use crate::{Collection, Error, Fixed, FixedKey, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::{cmp::Ordering, marker::PhantomData};

const NODE_BYTES: usize = 4096;
const HEADER_BYTES: usize = 8;
const NODES_PER_BLOCK: u64 = 16;
const EMPTY: usize = usize::MAX;

/// Finite admission and construction limits, including adversarial key sets.
#[derive(Clone, Copy, Debug)]
pub struct HashBuildConfig {
    pub max_entries: usize,
    /// Requested occupancy before rounding up to whole 64 KiB blocks, 1..=95.
    pub target_load_percent: u8,
    /// Saved with the table. No process-global or randomized hash state is used.
    pub seed: u64,
    /// Attempts at each size. Each attempt visits each input at most once.
    pub reseed_attempts: u8,
    /// Maximum doublings after the initial size.
    pub max_growth_steps: u8,
    pub max_buckets: u64,
}

impl Default for HashBuildConfig {
    fn default() -> Self {
        Self {
            max_entries: 16_777_216,
            target_load_percent: 90,
            seed: 0x6d69_6e69_6d61_0001,
            reseed_attempts: 4,
            max_growth_steps: 3,
            max_buckets: 1_048_576,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HashBuildStats {
    pub entries: u64,
    pub buckets: u64,
    pub bucket_capacity: usize,
    pub primary_entries: u64,
    pub attempts: u32,
    pub growth_steps: u8,
}

/// Move-only Nyxus descriptor. All entry bytes live in its exclusive blocks.
pub struct FrozenHashMap<K: FixedKey, V: Fixed> {
    collection: Collection,
    len: u64,
    buckets: u64,
    seed: u64,
    primary_entries: u64,
    attempts: u32,
    growth_steps: u8,
    types: PhantomData<(K, V)>,
}

// SAFETY: Collection owns retained authority and its block directory. The other
// fields are inline integers and a zero-sized type marker; no decoded K or V,
// transient allocation, callback, or borrowed workspace is persisted.
unsafe impl<K: FixedKey, V: Fixed> NyxusData for FrozenHashMap<K, V> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey, V: Fixed> FrozenHashMap<K, V> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "minima-frozen-hash-map-v1",
        &[
            "4096-byte nodes; 8-byte count header; full fixed keys then values",
            "two distinct buckets; primary-first placement; sorted by FixedKey Ord",
            "seeded word hash v1; bounded reseed/double; exact verified coverage",
        ],
        &[
            crate::MINIMA_POLICY,
            SOURCE_POLICY,
            K::CONTRACT,
            V::CONTRACT,
        ],
    );

    /// Geometry is checked during monomorphization, before any builder runs.
    /// ```compile_fail
    /// use cdk_rsx_collections_minima::FrozenHashMap;
    /// const TOO_WIDE: usize = FrozenHashMap::<[u8; 4096], ()>::BUCKET_CAPACITY;
    /// ```
    pub const BUCKET_CAPACITY: usize = bucket_capacity(K::WIDTH, V::WIDTH);

    /// Rejects duplicate keys; there is no order-dependent overwrite policy.
    ///
    /// The input and builder index are transient and bounded by `config`.
    /// Publication is moving the returned complete descriptor into owner Data.
    pub fn build(
        storage: &mut dyn Storage,
        entries: Vec<(K, V)>,
        config: HashBuildConfig,
        workspace: &mut Workspace,
    ) -> Result<Self> {
        Self::build_entries(
            storage,
            entries,
            config,
            workspace,
            |entry| &entry.0,
            |entry| &entry.1,
        )
    }

    // Keep the caller's owned input allocation. A set supplies Vec<K> directly,
    // instead of allocating a second Vec<(K, ())> before placement starts.
    fn build_entries<T>(
        storage: &mut dyn Storage,
        mut entries: Vec<T>,
        config: HashBuildConfig,
        workspace: &mut Workspace,
        key_of: impl Fn(&T) -> &K,
        value_of: impl Fn(&T) -> &V,
    ) -> Result<Self> {
        let capacity = Self::BUCKET_CAPACITY;
        check_config(config, entries.len())?;
        entries.sort_unstable_by(|left, right| key_of(left).cmp(key_of(right)));
        if entries
            .windows(2)
            .any(|pair| key_of(&pair[0]) == key_of(&pair[1]))
        {
            return Err(Error::InvalidInput("duplicate frozen hash key"));
        }
        if entries.is_empty() {
            return Ok(Self {
                collection: Collection::new(storage)?,
                len: 0,
                buckets: 0,
                seed: config.seed,
                primary_entries: 0,
                attempts: 0,
                growth_steps: 0,
                types: PhantomData,
            });
        }

        let mut buckets = initial_buckets(entries.len(), capacity, config.target_load_percent)?;
        let mut attempts = 0u32;
        for growth_steps in 0..=config.max_growth_steps {
            if buckets > config.max_buckets {
                return Err(Error::Capacity);
            }
            for reseed in 0..config.reseed_attempts {
                attempts += 1;
                let seed = attempt_seed(config.seed, growth_steps, reseed);
                let Some(placement) = place(&entries, buckets, capacity, seed, workspace, &key_of)?
                else {
                    continue;
                };
                verify(&entries, &placement, seed, workspace, &key_of)?;

                // No stable payload allocation occurs until the complete
                // transient plan has passed the independent coverage check.
                let mut collection = Collection::new(storage)?;
                collection.ensure_nodes(storage, buckets)?;
                for bucket in 0..placement.counts.len() {
                    let count = placement.counts[bucket];
                    if count == 0 {
                        // Newly acquired blocks already contain the canonical
                        // empty header and zero payload, including reused blocks.
                        continue;
                    }
                    let node = workspace.bytes_mut();
                    node[..4].copy_from_slice(&(count as u32).to_le_bytes());
                    node[4..HEADER_BYTES].fill(0);
                    let values_at = HEADER_BYTES + capacity * K::WIDTH;
                    let end = if V::WIDTH == 0 {
                        HEADER_BYTES + count * K::WIDTH
                    } else {
                        node[HEADER_BYTES + count * K::WIDTH..values_at].fill(0);
                        values_at + count * V::WIDTH
                    };
                    for slot in 0..count {
                        let entry = &entries[placement.slots[bucket * capacity + slot]];
                        let at = HEADER_BYTES + slot * K::WIDTH;
                        key_of(entry).encode(&mut node[at..at + K::WIDTH]);
                        let at = HEADER_BYTES + capacity * K::WIDTH + slot * V::WIDTH;
                        value_of(entry).encode(&mut node[at..at + V::WIDTH]);
                    }
                    // Fixed encoders fill their complete occupied spans. The
                    // omitted node tail retains its initialized zero bytes.
                    collection.write_at(
                        storage,
                        bucket as u64 * NODE_BYTES as u64,
                        &node[..end],
                    )?;
                }
                return Ok(Self {
                    collection,
                    len: entries.len() as u64,
                    buckets,
                    seed,
                    primary_entries: placement.primary_entries,
                    attempts,
                    growth_steps,
                    types: PhantomData,
                });
            }
            if growth_steps != config.max_growth_steps {
                buckets = buckets.checked_mul(2).ok_or(Error::Capacity)?;
            }
        }
        Err(Error::Capacity)
    }

    /// Exact lookup: no allocation and at most two whole aligned node fetches.
    pub fn get(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<Option<V>> {
        let Some(slot) = self.find_slot::<true>(storage, key, workspace)? else {
            return Ok(None);
        };
        let at = HEADER_BYTES + Self::BUCKET_CAPACITY * K::WIDTH + slot * V::WIDTH;
        V::decode(&workspace.bytes()[at..at + V::WIDTH]).map(Some)
    }

    /// Look up arbitrary keys into their original caller-owned output positions.
    ///
    /// Requests are grouped by primary bucket, then primary misses are grouped
    /// by backup bucket. Each bucket is read once per pass; repeated keys still
    /// decode their values independently. All preparation is synchronous and
    /// uses one transient pair of bucket/index words per request. No stable
    /// bytes or borrowed values survive this call.
    ///
    /// Output length rejects before allocation, reads or output changes.
    /// Allocation failure returns Capacity. Later read/decode errors can leave
    /// completed output positions changed. Distant requests may not repay the
    /// grouping and sorting costs.
    pub fn get_many(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        out: &mut [Option<V>],
        workspace: &mut Workspace,
    ) -> Result<()> {
        if keys.len() != out.len() {
            return Err(Error::InvalidInput("frozen hash batch output length"));
        }
        self.find_many::<true>(storage, keys, workspace, |index, slot, node| {
            out[index] = match slot {
                Some(slot) => {
                    let at = HEADER_BYTES + Self::BUCKET_CAPACITY * K::WIDTH + slot * V::WIDTH;
                    Some(V::decode(&node[at..at + V::WIDTH])?)
                }
                None => None,
            };
            Ok(())
        })
    }

    fn find_many<const VALUES: bool>(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        workspace: &mut Workspace,
        mut emit: impl FnMut(usize, Option<usize>, &[u8; NODE_BYTES]) -> Result<()>,
    ) -> Result<()> {
        if keys.is_empty() || self.len == 0 {
            self.collection.validate(storage)?;
            for index in 0..keys.len() {
                emit(index, None, workspace.bytes())?;
            }
            return Ok(());
        }
        if keys.len() == 1 {
            let slot = self.find_slot::<VALUES>(storage, &keys[0], workspace)?;
            return emit(0, slot, workspace.bytes());
        }
        let mut requests = Vec::new();
        requests
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        for (index, key) in keys.iter().enumerate() {
            let hash = hash_key(key, self.seed, workspace);
            requests.push(BucketRequest {
                index,
                bucket: mix(hash) % self.buckets,
            });
        }
        requests.sort_unstable_by_key(|request| request.bucket);
        let misses =
            self.probe_many::<VALUES>(storage, keys, &mut requests, true, workspace, &mut emit)?;
        // Primary node views have ended before hashing can overwrite workspace.
        // Reuse the same allocation for misses; common primary hits need no
        // saved hash or backup computation.
        let requests = &mut requests[..misses];
        for request in requests.iter_mut() {
            let hash = hash_key(&keys[request.index], self.seed, workspace);
            request.bucket = backup_choice(hash, self.buckets, request.bucket);
        }
        requests.sort_unstable_by_key(|request| request.bucket);
        self.probe_many::<VALUES>(storage, keys, requests, false, workspace, &mut emit)?;
        Ok(())
    }

    fn probe_many<const VALUES: bool>(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        requests: &mut [BucketRequest],
        retry_misses: bool,
        workspace: &mut Workspace,
        emit: &mut impl FnMut(usize, Option<usize>, &[u8; NODE_BYTES]) -> Result<()>,
    ) -> Result<usize> {
        let mut cursor = 0;
        let mut misses = 0;
        while cursor < requests.len() {
            let bucket = requests[cursor].bucket;
            let mut end = cursor + 1;
            while end < requests.len() && requests[end].bucket == bucket {
                end += 1;
            }
            let node = self.read_bucket::<VALUES>(storage, bucket, workspace)?;
            let count = read_count(node, Self::BUCKET_CAPACITY)?;
            for at in cursor..end {
                let request = requests[at];
                let slot = search::<K>(node, &keys[request.index], count)?;
                if retry_misses && slot.is_none() {
                    // misses <= at: compaction cannot overwrite an unvisited
                    // request, even when every preceding request missed.
                    requests[misses] = request;
                    misses += 1;
                } else {
                    emit(request.index, slot, node)?;
                }
            }
            cursor = end;
        }
        Ok(misses)
    }

    /// Find a key while leaving its bucket in the caller's workspace. Computing
    /// the backup choice is unnecessary for the usual primary-bucket hit.
    #[inline(always)]
    fn find_slot<const VALUES: bool>(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<Option<usize>> {
        if self.len == 0 {
            self.collection.validate(storage)?;
            return Ok(None);
        }
        let hash = hash_key(key, self.seed, workspace);
        let primary = mix(hash) % self.buckets;
        if let Some(slot) = self.probe_bucket::<VALUES>(storage, key, primary, workspace)? {
            return Ok(Some(slot));
        }
        self.probe_bucket::<VALUES>(
            storage,
            key,
            backup_choice(hash, self.buckets, primary),
            workspace,
        )
    }

    #[inline(always)]
    fn probe_bucket<const VALUES: bool>(
        &self,
        storage: &dyn Storage,
        key: &K,
        bucket: u64,
        workspace: &mut Workspace,
    ) -> Result<Option<usize>> {
        let node = self.read_bucket::<VALUES>(storage, bucket, workspace)?;
        let count = read_count(node, Self::BUCKET_CAPACITY)?;
        search::<K>(node, key, count)
    }

    #[inline(always)]
    fn read_bucket<'w, const VALUES: bool>(
        &self,
        storage: &dyn Storage,
        bucket: u64,
        workspace: &'w mut Workspace,
    ) -> Result<&'w [u8; NODE_BYTES]> {
        if VALUES {
            self.collection.read_node(storage, bucket, workspace)
        } else {
            // Membership needs the count and complete fixed key area, never a
            // value. One covering prefix read retains first-read eligibility.
            let span = HEADER_BYTES + Self::BUCKET_CAPACITY * K::WIDTH;
            self.collection.read_at(
                storage,
                bucket
                    .checked_mul(NODE_BYTES as u64)
                    .ok_or(Error::Capacity)?,
                &mut workspace.bytes_mut()[..span],
            )?;
            Ok(workspace.bytes())
        }
    }

    pub fn contains_key(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        self.find_slot::<false>(storage, key, workspace)
            .map(|slot| slot.is_some())
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn block_count(&self) -> usize {
        self.collection.block_count()
    }

    pub fn stats(&self) -> HashBuildStats {
        HashBuildStats {
            entries: self.len,
            buckets: self.buckets,
            bucket_capacity: Self::BUCKET_CAPACITY,
            primary_entries: self.primary_entries,
            attempts: self.attempts,
            growth_steps: self.growth_steps,
        }
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.retire(storage)
    }
}

/// An exact set: the map's fixed value width is zero, without entry tags.
pub struct FrozenHashSet<K: FixedKey>(FrozenHashMap<K, ()>);

// SAFETY: the sole field satisfies the complete retained descriptor contract.
unsafe impl<K: FixedKey> NyxusData for FrozenHashSet<K> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey> FrozenHashSet<K> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "minima-frozen-hash-set-v1",
        &[],
        &[
            SOURCE_POLICY,
            crate::MINIMA_POLICY,
            FrozenHashMap::<K, ()>::CONTRACT,
        ],
    );

    pub fn build(
        storage: &mut dyn Storage,
        keys: Vec<K>,
        config: HashBuildConfig,
        workspace: &mut Workspace,
    ) -> Result<Self> {
        FrozenHashMap::build_entries(storage, keys, config, workspace, |key| key, |_| &()).map(Self)
    }

    pub fn contains(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        self.0.contains_key(storage, key, workspace)
    }

    /// Exact membership in original request order, grouped by primary then
    /// backup bucket. Scratch/error behavior matches FrozenHashMap::get_many.
    /// Output length rejects before any reads, allocation or output changes.
    pub fn contains_many(
        &self,
        storage: &dyn Storage,
        keys: &[K],
        out: &mut [bool],
        workspace: &mut Workspace,
    ) -> Result<()> {
        if keys.len() != out.len() {
            return Err(Error::InvalidInput("frozen hash batch output length"));
        }
        self.0
            .find_many::<false>(storage, keys, workspace, |index, slot, _| {
                out[index] = slot.is_some();
                Ok(())
            })
    }

    pub fn len(&self) -> u64 {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn block_count(&self) -> usize {
        self.0.block_count()
    }

    pub fn stats(&self) -> HashBuildStats {
        self.0.stats()
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.0.retire(storage)
    }
}

const fn bucket_capacity(key: usize, value: usize) -> usize {
    assert!(key != 0, "frozen hash keys must have positive fixed width");
    let Some(stride) = key.checked_add(value) else {
        panic!("frozen hash fixed stride overflow");
    };
    assert!(
        stride <= NODE_BYTES - HEADER_BYTES,
        "frozen hash entry exceeds one node"
    );
    (NODE_BYTES - HEADER_BYTES) / stride
}

fn check_config(config: HashBuildConfig, entries: usize) -> Result<()> {
    if entries > config.max_entries {
        return Err(Error::Capacity);
    }
    if !(1..=95).contains(&config.target_load_percent)
        || config.reseed_attempts == 0
        || config.max_buckets < NODES_PER_BLOCK
        || !config.max_buckets.is_multiple_of(NODES_PER_BLOCK)
    {
        return Err(Error::InvalidInput("frozen hash build limits"));
    }
    Ok(())
}

fn initial_buckets(entries: usize, capacity: usize, load: u8) -> Result<u64> {
    let numerator = (entries as u64).checked_mul(100).ok_or(Error::Capacity)?;
    let denominator = (capacity as u64) * u64::from(load);
    let nodes = numerator.div_ceil(denominator).max(2);
    nodes
        .div_ceil(NODES_PER_BLOCK)
        .checked_mul(NODES_PER_BLOCK)
        .ok_or(Error::Capacity)
}

fn attempt_seed(seed: u64, growth: u8, reseed: u8) -> u64 {
    mix(seed.wrapping_add((u64::from(growth) << 8) | u64::from(reseed)))
}

// This is an explicitly frozen, deterministic noncryptographic word hash.
// Construction checks actual placement; it assumes no probabilistic guarantee
// about an untrusted input chosen with knowledge of the saved seed.
fn mix(mut word: u64) -> u64 {
    word ^= word >> 30;
    word = word.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    word ^= word >> 27;
    word = word.wrapping_mul(0x94d0_49bb_1331_11eb);
    word ^ (word >> 31)
}

fn hash_key<K: FixedKey>(key: &K, seed: u64, workspace: &mut Workspace) -> u64 {
    let encoded = &mut workspace.bytes_mut()[..K::WIDTH];
    key.encode(encoded);
    let mut hash = seed ^ (K::WIDTH as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut words = encoded.chunks_exact(8);
    for word in &mut words {
        hash = hash.wrapping_add(u64::from_le_bytes(word.try_into().unwrap()));
        hash = hash.rotate_left(27).wrapping_mul(0x3c79_ac49_2ba7_b653);
    }
    let mut tail = [0; 8];
    tail[..words.remainder().len()].copy_from_slice(words.remainder());
    hash ^ u64::from_le_bytes(tail)
}

fn backup_choice(hash: u64, buckets: u64, primary: u64) -> u64 {
    let mut backup = mix(hash ^ 0xd1b5_4a32_d192_ed03) % buckets;
    if backup == primary {
        backup = (backup + 1) % buckets;
    }
    backup
}

#[cfg(test)]
fn choices<K: FixedKey>(key: &K, seed: u64, buckets: u64, workspace: &mut Workspace) -> (u64, u64) {
    let hash = hash_key(key, seed, workspace);
    let primary = mix(hash) % buckets;
    (primary, backup_choice(hash, buckets, primary))
}

struct Placement {
    slots: Vec<usize>,
    counts: Vec<usize>,
    capacity: usize,
    primary_entries: u64,
}

#[derive(Clone, Copy)]
struct BucketRequest {
    index: usize,
    bucket: u64,
}

fn filled<T: Clone>(len: usize, value: T) -> Result<Vec<T>> {
    let mut values = Vec::new();
    values.try_reserve_exact(len).map_err(|_| Error::Capacity)?;
    values.resize(len, value);
    Ok(values)
}

fn place<K: FixedKey, T>(
    entries: &[T],
    buckets: u64,
    capacity: usize,
    seed: u64,
    workspace: &mut Workspace,
    key_of: &impl Fn(&T) -> &K,
) -> Result<Option<Placement>> {
    let buckets = usize::try_from(buckets).map_err(|_| Error::Capacity)?;
    let slots = buckets.checked_mul(capacity).ok_or(Error::Capacity)?;
    let mut placement = Placement {
        slots: filled(slots, EMPTY)?,
        counts: filled(buckets, 0)?,
        capacity,
        primary_entries: 0,
    };
    for (entry, item) in entries.iter().enumerate() {
        let hash = hash_key(key_of(item), seed, workspace);
        let primary = (mix(hash) % buckets as u64) as usize;
        let bucket = if placement.counts[primary] < capacity {
            placement.primary_entries += 1;
            primary
        } else {
            let backup = backup_choice(hash, buckets as u64, primary as u64) as usize;
            if placement.counts[backup] == capacity {
                return Ok(None);
            }
            backup
        };
        let slot = bucket * capacity + placement.counts[bucket];
        placement.slots[slot] = entry;
        placement.counts[bucket] += 1;
    }
    Ok(Some(placement))
}

fn verify<K: FixedKey, T>(
    entries: &[T],
    placement: &Placement,
    seed: u64,
    workspace: &mut Workspace,
    key_of: &impl Fn(&T) -> &K,
) -> Result<()> {
    if placement.capacity == 0
        || placement.counts.len().checked_mul(placement.capacity) != Some(placement.slots.len())
    {
        return Err(Error::Corrupt("frozen hash placement dimensions"));
    }
    let mut seen = filled(entries.len(), false)?;
    let mut covered = 0usize;
    let mut primary_entries = 0u64;
    for (bucket, &count) in placement.counts.iter().enumerate() {
        if count > placement.capacity {
            return Err(Error::Corrupt("frozen hash placement count"));
        }
        let mut previous: Option<&K> = None;
        for slot in 0..count {
            let entry = placement.slots[bucket * placement.capacity + slot];
            if entry >= entries.len() || seen[entry] {
                return Err(Error::Corrupt("frozen hash placement coverage"));
            }
            let key = key_of(&entries[entry]);
            if previous.is_some_and(|previous| previous >= key) {
                return Err(Error::Corrupt("frozen hash placement ordering"));
            }
            previous = Some(key);
            let hash = hash_key(key, seed, workspace);
            let buckets = placement.counts.len() as u64;
            let primary = mix(hash) % buckets;
            if bucket as u64 != primary && bucket as u64 != backup_choice(hash, buckets, primary) {
                return Err(Error::Corrupt("frozen hash placement choice"));
            }
            primary_entries += u64::from(bucket as u64 == primary);
            seen[entry] = true;
            covered += 1;
        }
    }
    if covered != entries.len() || primary_entries != placement.primary_entries {
        return Err(Error::Corrupt("frozen hash placement coverage"));
    }
    Ok(())
}

fn read_count(node: &[u8; NODE_BYTES], capacity: usize) -> Result<usize> {
    let count = u32::from_le_bytes(node[..4].try_into().unwrap()) as usize;
    if count > capacity {
        return Err(Error::Corrupt("frozen hash bucket count"));
    }
    Ok(count)
}

fn search<K: FixedKey>(node: &[u8; NODE_BYTES], key: &K, count: usize) -> Result<Option<usize>> {
    let mut left = 0;
    let mut right = count;
    while left < right {
        let middle = left + (right - left) / 2;
        let at = HEADER_BYTES + middle * K::WIDTH;
        match K::decode(&node[at..at + K::WIDTH])?.cmp(key) {
            Ordering::Less => left = middle + 1,
            Ordering::Greater => right = middle,
            Ordering::Equal => return Ok(Some(middle)),
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry_key(entry: &(u64, u64)) -> &u64 {
        &entry.0
    }

    #[test]
    fn grouped_backup_probes_preserve_every_payload_and_duplicate_position() -> Result<()> {
        let mut storage = crate::Arena::format(cdk_rsx_platform::memory::VecMemory::new())?;
        let mut buffer = crate::NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let seed = attempt_seed(42, 0, 0);
        let entries: Vec<_> = (0..2_000_000u64)
            .filter(|key| choices(key, seed, 16, &mut workspace).0 == 0)
            .take(600)
            .map(|key| (key, !key))
            .collect();
        assert_eq!(entries.len(), 600);
        let config = HashBuildConfig {
            seed: 42,
            reseed_attempts: 1,
            max_growth_steps: 0,
            max_buckets: 16,
            ..HashBuildConfig::default()
        };
        let map = FrozenHashMap::build(&mut storage, entries.clone(), config, &mut workspace)?;
        let set = FrozenHashSet::build(
            &mut storage,
            entries.iter().map(|entry| entry.0).collect(),
            config,
            &mut workspace,
        )?;
        assert_eq!(
            map.stats().primary_entries,
            FrozenHashMap::<u64, u64>::BUCKET_CAPACITY as u64
        );
        assert_eq!(
            set.stats().primary_entries,
            FrozenHashMap::<u64, ()>::BUCKET_CAPACITY as u64
        );
        let mut keys: Vec<_> = entries.iter().rev().map(|entry| entry.0).collect();
        keys.extend([entries[0].0, entries[599].0, u64::MAX, u64::MAX]);
        let mut values = vec![None; keys.len()];
        let mut present = vec![false; keys.len()];
        map.get_many(&storage, &keys, &mut values, &mut workspace)?;
        set.contains_many(&storage, &keys, &mut present, &mut workspace)?;
        for ((key, actual), present) in keys.iter().zip(values).zip(present) {
            assert_eq!(actual, (*key != u64::MAX).then_some(!key));
            assert_eq!(present, *key != u64::MAX);
        }
        drop(map);
        drop(set);
        assert_eq!(storage.root().allocated_blocks(), 0);
        Ok(())
    }

    fn adversarial_entries(workspace: &mut Workspace) -> Vec<(u64, u64)> {
        let seed = attempt_seed(42, 0, 0);
        let needed = FrozenHashMap::<u64, u64>::BUCKET_CAPACITY * 2 + 1;
        let mut colliding = Vec::new();
        for key in 0..2_000_000u64 {
            if choices(&key, seed, 16, workspace) == (0, 1) {
                colliding.push((key, !key));
                if colliding.len() == needed {
                    break;
                }
            }
        }
        assert_eq!(colliding.len(), needed);
        colliding
    }

    #[test]
    fn coverage_verifier_rejects_missing_duplicate_and_illegal_placements() -> Result<()> {
        let entries: Vec<_> = (0..700u64).map(|key| (key, !key)).collect();
        let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
        let mut workspace = workspace_buffer.workspace();
        let seed = attempt_seed(13, 0, 0);
        let mut plan = place(&entries, 16, 255, seed, &mut workspace, &entry_key)?.unwrap();
        verify(&entries, &plan, seed, &mut workspace, &entry_key)?;

        let nonempty: Vec<_> = plan
            .counts
            .iter()
            .enumerate()
            .filter_map(|(bucket, count)| (*count > 0).then_some(bucket))
            .collect();
        let bucket = nonempty[0];
        let entry = plan.slots[bucket * plan.capacity];
        plan.counts[bucket] -= 1;
        assert!(verify(&entries, &plan, seed, &mut workspace, &entry_key).is_err());
        plan.counts[bucket] += 1;

        let second = plan.slots[bucket * plan.capacity + 1];
        plan.slots[bucket * plan.capacity + 1] = entry;
        assert!(verify(&entries, &plan, seed, &mut workspace, &entry_key).is_err());
        plan.slots[bucket * plan.capacity + 1] = second;

        let (primary, backup) = choices(&entries[entry].0, seed, 16, &mut workspace);
        let illegal = (0..16)
            .find(|bucket| *bucket != primary && *bucket != backup)
            .unwrap() as usize;
        let target = illegal * plan.capacity + plan.counts[illegal];
        let saved = plan.slots[target];
        plan.slots[target] = entry;
        plan.counts[illegal] += 1;
        assert!(verify(&entries, &plan, seed, &mut workspace, &entry_key).is_err());
        plan.slots[target] = saved;
        plan.counts[illegal] -= 1;
        verify(&entries, &plan, seed, &mut workspace, &entry_key)
    }

    #[test]
    fn adversarial_pair_exceeds_capacity_and_reseeding_can_change_choices() -> Result<()> {
        let capacity = FrozenHashMap::<u64, u64>::BUCKET_CAPACITY;
        let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
        let mut workspace = workspace_buffer.workspace();
        let seed = attempt_seed(42, 0, 0);
        let colliding = adversarial_entries(&mut workspace);
        assert!(place(&colliding, 16, capacity, seed, &mut workspace, &entry_key)?.is_none());
        let new_seed = attempt_seed(42, 0, 1);
        let repaired = place(
            &colliding,
            16,
            capacity,
            new_seed,
            &mut workspace,
            &entry_key,
        )?
        .unwrap();
        verify(&colliding, &repaired, new_seed, &mut workspace, &entry_key)
    }

    #[test]
    fn failed_build_publishes_nothing_and_successful_retry_keeps_exact_values() -> Result<()> {
        use cdk_rsx_platform::memory::{Memory, VecMemory};
        let mut storage = crate::Arena::format(VecMemory::new())?;
        let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
        let mut workspace = workspace_buffer.workspace();
        let existing = FrozenHashMap::build(
            &mut storage,
            vec![(7u64, 91u64)],
            HashBuildConfig::default(),
            &mut workspace,
        )?;
        let blocks = storage.root().allocated_blocks();
        let physical_bytes = storage.with_memory(Memory::len);
        let colliding = adversarial_entries(&mut workspace);
        let config = HashBuildConfig {
            seed: 42,
            reseed_attempts: 1,
            max_growth_steps: 0,
            max_buckets: 16,
            ..HashBuildConfig::default()
        };
        assert!(matches!(
            FrozenHashMap::build(&mut storage, colliding.clone(), config, &mut workspace),
            Err(Error::Capacity)
        ));
        assert_eq!(storage.root().allocated_blocks(), blocks);
        assert_eq!(storage.with_memory(Memory::len), physical_bytes);
        assert_eq!(existing.get(&storage, &7, &mut workspace)?, Some(91));

        let repaired = FrozenHashMap::build(
            &mut storage,
            colliding.clone(),
            HashBuildConfig {
                reseed_attempts: 2,
                ..config
            },
            &mut workspace,
        )?;
        assert_eq!(repaired.stats().attempts, 2);
        for (key, value) in &colliding {
            assert_eq!(repaired.get(&storage, key, &mut workspace)?, Some(*value));
        }
        let grown = FrozenHashMap::build(
            &mut storage,
            colliding.clone(),
            HashBuildConfig {
                max_growth_steps: 1,
                max_buckets: 32,
                ..config
            },
            &mut workspace,
        )?;
        assert_eq!(grown.stats().attempts, 2);
        assert_eq!(grown.stats().growth_steps, 1);
        assert_eq!(grown.stats().buckets, 32);
        assert_eq!(grown.len(), colliding.len() as u64);
        for (key, value) in &colliding {
            assert_eq!(grown.get(&storage, key, &mut workspace)?, Some(*value));
        }
        Ok(())
    }
}
